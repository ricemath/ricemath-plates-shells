// Copyright (c) 2026 Kevin J. Rice
using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.PlatesShells;

namespace RiceMath.PlatesShells.Tests;

internal static class Program
{
    private static int failures;

    private static void Require(bool condition, string message)
    {
        if (!condition)
        {
            failures++;
            Console.Error.WriteLine("FAIL: " + message);
        }
    }

    private static string FindRoot()
    {
        var dir = new DirectoryInfo(AppContext.BaseDirectory);
        while (dir is not null)
        {
            if (File.Exists(Path.Combine(dir.FullName, "capi", "include", "ricemath_platesshells.h")))
            {
                return dir.FullName;
            }

            dir = dir.Parent;
        }

        throw new InvalidOperationException("repository root not found");
    }

    private static double Number(string text) => text.ToLowerInvariant() switch
    {
        "nan" => double.NaN,
        "inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        _ => double.Parse(text, CultureInfo.InvariantCulture),
    };

    private static int Main()
    {
        string root = FindRoot();
        if (string.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_PLATES_SHELLS_LIB")))
        {
            string file = OperatingSystem.IsWindows() ? "ricemath_plates_shells_capi.dll"
                : OperatingSystem.IsMacOS() ? "libricemath_plates_shells_capi.dylib" : "libricemath_plates_shells_capi.so";
            Environment.SetEnvironmentVariable("RICEMATH_PLATES_SHELLS_LIB", Path.Combine(root, "target", "release", file));
        }

        try
        {
            Coverage(root);
            Replay(root, false);
            Replay(root, true);
            Offcentre(root);
            Errors();
            Series();
            Edges();
            Threads();
            UncertainChecks.PlainCalls(Require);
            int rows = UncertainChecks.Replay(root, Require);
            Require(rows >= 60, "uncertain reference rows " + rows);
            UncertainChecks.Contracts(Require);
            UncertainChecks.Page(root, Require);
            Console.WriteLine("uncertain: " + rows + " reference rows");
        }
        catch (Exception error)
        {
            Require(false, "unexpected exception: " + error);
        }

        Console.WriteLine(failures == 0 ? "csharp tests passed" : "csharp tests failed: " + failures);
        return failures == 0 ? 0 : 1;
    }

    private static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_platesshells.h"));
        string page = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        var listed = new HashSet<string>();
        foreach (string line in page.Split('\n'))
        {
            if (line.StartsWith("Not in this language:", StringComparison.Ordinal))
            {
                foreach (string item in line["Not in this language:".Length..].Split(',', StringSplitOptions.TrimEntries | StringSplitOptions.RemoveEmptyEntries))
                {
                    listed.Add(item.Trim('`', '.', ' '));
                }
            }
        }

        MethodInfo[] methods = typeof(PlatesShells).GetMethods(BindingFlags.Public | BindingFlags.Static);
        int count = 0;
        foreach (Match match in Regex.Matches(header, @"rm_platesshells_(\w+)\("))
        {
            string symbol = match.Groups[1].Value;
            // The forms of this language come with its own task; require the plain export.
            if ((symbol.EndsWith("_ratio", StringComparison.Ordinal) || symbol.EndsWith("_i64", StringComparison.Ordinal))
                && header.Contains("rm_platesshells_" + symbol[..symbol.LastIndexOf('_')] + "(", StringComparison.Ordinal)) continue;
            bool f32 = symbol.EndsWith("_f32", StringComparison.Ordinal);
            string baseName = f32 ? symbol[..^4] : symbol;
            string method = string.Concat(baseName.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
            bool found = methods.Any(m => m.Name == method
                && (!f32 || m.GetParameters().Any(p => p.ParameterType.Name.Contains("Single", StringComparison.Ordinal) || p.ParameterType.Name.Contains("F32", StringComparison.Ordinal) || p.ParameterType.ToString().Contains("Single", StringComparison.Ordinal))));
            Require(found || listed.Contains(symbol) || listed.Contains(baseName), "no method or listed reason for " + symbol);
            count++;
        }

        Require(count >= 50, "header function count " + count);
        Console.WriteLine("coverage: " + count + " header functions");
    }

    // Given the off-centre reference data, when each row is called, then it agrees at the Rust tolerance.
    private static void Offcentre(string root)
    {
        int rows = 0;
        foreach (string line in File.ReadLines(Path.Combine(root, "tests", "data", "circular_offcentre.tsv")))
        {
            string[] c = line.Split('\t');
            if (line.StartsWith('#') || c[0] != "circular_offcentre")
            {
                continue;
            }

            double[] a = c[3].Split(',').Select(Number).ToArray();
            var edge = c[1] == "clamped" ? Edge.Clamped : Edge.SimplySupported;
            var r = PlatesShells.CircularOffcentre(new Plate(a[0], a[1], a[2]), edge, a[3], a[4], a[5], new[] { a[6], a[7] }, (uint)a[8]);
            double got = new[] { r.W, r.Mr, r.Mt, r.Mrt }[int.Parse(c[4], CultureInfo.InvariantCulture)];
            Require(Math.Abs(got - Number(c[6])) <= Number(c[8]) * (Math.BitIncrement(1.0) - 1.0) * Number(c[7]), "offcentre " + line);
            rows++;
        }

        Require(rows == 432, "offcentre rows " + rows);
        var plate = new PlateF32(12f, 1f, 0.3f);
        var f = PlatesShells.CircularOffcentre(plate, Edge.Clamped, 1f, 1f, 0.5f, new[] { 0.5f, 1f }, 60);
        Require(f.W > 0f, "offcentre f32");
        var error = Assert<PlatesException>(() => PlatesShells.CircularOffcentre(new Plate(12, 1, 0.3), Edge.Clamped, 1, 1, 0.5, new[] { 0.5, 1.0 }, 0));
        Require(error is not null && error.Kind == ErrorKind.InvalidInput && error.Field == "terms", "offcentre terms error");
    }

    private static void Replay(string root, bool f32)
    {
        int rows = 0, errors = 0, routeX = 0;
        var functions = new HashSet<string>();
        string path = Path.Combine(root, "tests", "fixtures", f32 ? "cases_f32.tsv" : "cases.tsv");
        double ulp = f32 ? MathF.BitIncrement(1f) - 1f : Math.BitIncrement(1.0) - 1.0;
        foreach (string line in File.ReadLines(path))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal))
            {
                continue;
            }

            string[] c = line.Split('\t');
            if (c[0] == "plate")
            {
                continue;
            }

            double[] inputs = c[3].Split(',').Select(Number).ToArray();
            string id = c[0] + ":" + c[1] + ":" + c[2] + ":" + c[4] + ":" + f32;
            try
            {
                double[] result = Dispatch.Calculate(c[0], f32, c[1] == "clamped" ? Edge.Clamped : Edge.SimplySupported, inputs);
                Require(c[5] == "-", id + " expected rejection");
                double got = result[int.Parse(c[4], CultureInfo.InvariantCulture)];
                double expected = Number(c[6]);
                double bound = Number(c[8]) * ulp * Number(c[7]);
                Require(double.IsFinite(got) && Math.Abs(got - expected) <= bound, id + " got=" + got + " expected=" + expected + " bound=" + bound);
                if (c[9] != "-")
                {
                    double x = Number(c[9]);
                    Require(Math.Abs(got - x) <= bound + Math.Abs(x - expected), id + " route X");
                    routeX++;
                }
            }
            catch (PlatesException error)
            {
                Require(c[5] != "-", id + " unexpected " + error.Message);
                Require(error.Kind == ErrorKind.InvalidInput, id + " error kind");
                Require(error.Field == c[5].Split(':')[1], id + " error field " + error.Message);
                Require(error.Reason.Length > 0, id + " reason");
                errors++;
            }

            rows++;
            functions.Add(c[0]);
        }

        Require(functions.Count == 19 && rows > 5000 && errors > 0 && routeX > 0, "replay coverage " + functions.Count + " " + rows);
        Console.WriteLine("replay " + (f32 ? "f32" : "f64") + ": " + rows + " rows, " + errors + " errors, " + routeX + " cross-checks");
    }

    private static void Errors()
    {
        var error = Assert<PlatesException>(() => PlatesShells.SpherePressure(100.0, -1.0));
        Require(error is not null && error.Kind == ErrorKind.InvalidInput && error.Field == "radius", "sphere error");
        Require(PlatesShells.ErrorKind(1) == ErrorKind.InvalidInput, "error kind of code 1");
        Require(PlatesShells.ErrorKindName(1).Length > 0, "kind name");
        Require(PlatesShells.Version().Length > 0, "version");
        Assert<ArgumentException>(() => PlatesShells.NavierUniform(new Plate(1, 1, 0.3), new double[] { 1 }, 1, new double[] { 0.5, 0.5 }, 5));
        Console.WriteLine("errors ok");
    }

    private static T? Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T error)
        {
            return error;
        }

        Require(false, "expected " + typeof(T).Name);
        return null;
    }

    private static void Series()
    {
        SeriesResult st = PlatesShells.SeriesSumSt(k => Math.Pow(0.5, k + 1), 200, 1e-12);
        Require(Math.Abs(st.Sum - 1.0) < 1e-9 && st.Terms > 3, "series ST");
        SeriesResult ai = PlatesShells.SeriesSumAitken(k => Math.Pow(0.5, k + 1), 200, 1e-12);
        Require(Math.Abs(ai.Sum - 1.0) < 1e-9, "series Aitken");
        var marker = new InvalidOperationException("from term");
        var thrown = Assert<InvalidOperationException>(() => PlatesShells.SeriesSumSt(k => throw marker, 10, 1e-9));
        Require(ReferenceEquals(thrown, marker), "callback exception is thrown again");
        Assert<PlatesException>(() => PlatesShells.SeriesSumSt(k => 1.0, 0, 1e-9));
        Console.WriteLine("series ok");
    }

    private static void Edges()
    {
        var p = new Plate(12, 1, 0.3);
        var ae = new[] { AnnularEdge.Clamped, AnnularEdge.Free };
        var le = new[] { LevyEdge.Clamped, LevyEdge.Free };
        double[] size = { 2, 3 };
        double[] at = { 1, 0 };
        Require(Math.Abs(PlatesShells.AnnularUniformEdges(p, ae, 1, .2, 1, .5).W - 0.0132129412) < 1e-9, "annular edges");
        Require(Math.Abs(PlatesShells.AnnularRing(p, ae, 1, .2, 1, .6, .5).W - 0.0037226879) < 1e-9, "annular ring");
        Require(Math.Abs(PlatesShells.LevyEdgesUniform(p, le, size, 1, at, 21).W - 0.1271466928) < 1e-9, "levy uniform");
        Require(Math.Abs(PlatesShells.LevyEdgesHydrostatic(p, le, size, new double[] { 1, 2 }, at, 21).W - 0.2025362161) < 1e-9, "levy hydrostatic");
        Require(Math.Abs(PlatesShells.LevyEdgesPoint(p, le, size, 1, new double[] { 1, .3 }, at, 21).W - 0.0529118730) < 1e-9, "levy point");
        var pf = new PlateF32(12, 1, 0.3f);
        Require(Math.Abs(PlatesShells.AnnularUniformEdges(pf, ae, 1f, .2f, 1f, .5f).W - 0.0132129412) < 1e-5, "annular edges f32");
        Console.WriteLine("edge-pair functions ok");
    }

    private static void Threads()
    {
        var plate = new Plate(210e9, 0.01, 0.3);
        Result5 expected = PlatesShells.CircularUniform(plate, Edge.Clamped, 0.5, 1e4, 0.2);
        int bad = 0;
        var threads = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
        {
            for (int i = 0; i < 500; i++)
            {
                if (PlatesShells.CircularUniform(plate, Edge.Clamped, 0.5, 1e4, 0.2) != expected)
                {
                    Interlocked.Increment(ref bad);
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Require(bad == 0, "thread results differ: " + bad);
        Console.WriteLine("4 threads ok");
    }
}
