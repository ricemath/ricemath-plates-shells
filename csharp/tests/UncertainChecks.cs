// Copyright (c) 2026 Kevin J. Rice
using System.Globalization;
using System.Text.RegularExpressions;
using RiceMath.PlatesShells;

namespace RiceMath.PlatesShells.Tests;

/// <summary>Checks of the overloads for numbers with an uncertainty.</summary>
internal static class UncertainChecks
{
    private static readonly string[] Names5 = ["w", "slope", "mr", "mt", "shear"];
    private static readonly string[] Names2 = ["n_meridian", "n_hoop"];

    private static double[] Numbers(string text) =>
        text.Split(',').Select(t => double.Parse(t, CultureInfo.InvariantCulture)).ToArray();

    private static bool Close(double actual, double expected) =>
        Math.Abs(actual - expected) <= 1e-9 * Math.Max(Math.Abs(expected), 1e-13);

    private static (UncertainOutput[] Outputs, IReadOnlyList<string> Warnings) Call(string name, Edge edge, double[] x, double[] u)
    {
        Measured M(int i) => new(x[i], u[i]);
        MeasuredPlate P() => new(M(0), M(1), M(2));
        switch (name)
        {
            case "circular_uniform":
                return Five(PlatesShells.CircularUniform(P(), edge, M(3), M(4), M(5)));
            case "annular_uniform":
                return Five(PlatesShells.AnnularUniform(P(), edge, M(3), M(4), M(5), M(6)));
            case "annular_inner_load":
                return Five(PlatesShells.AnnularInnerLoad(P(), edge, M(3), M(4), M(5), M(6)));
            case "circular_point":
                return Five(PlatesShells.CircularPoint(P(), edge, M(3), M(4), M(5)));
            case "circular_patch":
                return Five(PlatesShells.CircularPatch(P(), edge, M(3), M(4), M(5), M(6)));
            case "spherical_dome_weight":
                return Two(PlatesShells.SphericalDomeWeight(M(0), M(1), M(2)));
            case "spherical_dome_snow":
                return Two(PlatesShells.SphericalDomeSnow(M(0), M(1), M(2)));
            case "conical_roof_weight":
                return Two(PlatesShells.ConicalRoofWeight(M(0), M(1), M(2)));
            case "sphere_pressure":
                return Two(PlatesShells.SpherePressure(M(0), M(1)));
            case "cylinder_pressure":
                return Two(PlatesShells.CylinderPressure(M(0), M(1)));
            case "cone_pressure":
                return Two(PlatesShells.ConePressure(M(0), M(1), M(2)));
            case "ellipsoid_pressure":
                return Two(PlatesShells.EllipsoidPressure(M(0), M(1), M(2), M(3)));
            case "torus_pressure":
                return Two(PlatesShells.TorusPressure(M(0), M(1), M(2), M(3)));
            default:
                throw new InvalidOperationException("unknown function " + name);
        }
    }

    private static (UncertainOutput[], IReadOnlyList<string>) Five(Uncertain5 r) =>
        ([r.W, r.Slope, r.Mr, r.Mt, r.Shear], r.Warnings);

    private static (UncertainOutput[], IReadOnlyList<string>) Two(Uncertain2 r) => ([r.NMeridian, r.NHoop], r.Warnings);

    /// <summary>Replays tests/data/uncertain_reference.tsv through the overloads.</summary>
    internal static int Replay(string root, Action<bool, string> require)
    {
        int rows = 0;
        foreach (string line in File.ReadLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv")))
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

            double[] x = Numbers(c[2]);
            double[] u = Numbers(c[3]);
            Edge edge = c[1] == "ss" ? Edge.SimplySupported : Edge.Clamped;
            int index = int.Parse(c[4], CultureInfo.InvariantCulture);
            string id = c[0] + ":" + c[1] + ":" + index;
            (UncertainOutput[] outputs, IReadOnlyList<string> _) = Call(c[0], edge, x, u);
            UncertainOutput output = outputs[index];
            double[] plain = Dispatch.Calculate(c[0], false, edge, x);
            require(BitConverter.DoubleToInt64Bits(output.Value) == BitConverter.DoubleToInt64Bits(plain[index]), id + " value bits");
            require(Close(output.Value, double.Parse(c[5], CultureInfo.InvariantCulture)), id + " value");
            require(Close(output.StdDev, double.Parse(c[7], CultureInfo.InvariantCulture)), id + " std_dev");
            double[] gradient = output.Gradient;
            double[] expected = Numbers(c[6]);
            require(gradient.Length == expected.Length, id + " gradient length");
            for (int i = 0; i < Math.Min(gradient.Length, expected.Length); i++)
            {
                require(Close(gradient[i], expected[i]), id + " gradient " + i);
            }

            // All inputs exact gives std_dev 0.
            (UncertainOutput[] exact, IReadOnlyList<string> _) = Call(c[0], edge, x, new double[u.Length]);
            require(exact[index].StdDev == 0.0, id + " exact std_dev");
            rows++;
        }

        return rows;
    }

    /// <summary>Plain calls with double and float arguments must still compile and keep their bits.</summary>
    internal static void PlainCalls(Action<bool, string> require)
    {
        var plate = new Plate(210e9, 0.01, 0.3);
        var plateF = new PlateF32(210e9f, 0.01f, 0.3f);
        Result5 d = PlatesShells.CircularUniform(plate, Edge.Clamped, 0.5, 1e4, 0.25);
        Result5F32 f = PlatesShells.CircularUniform(plateF, Edge.Clamped, 0.5f, 1e4f, 0.25f);
        Result2 s = PlatesShells.SpherePressure(100.0, 2.0);
        Result2F32 sf = PlatesShells.SpherePressure(100f, 2f);
        Uncertain5 u = PlatesShells.CircularUniform(
            new MeasuredPlate(Measured.Exact(210e9), Measured.Exact(0.01), Measured.Exact(0.3)),
            Edge.Clamped, Measured.Exact(0.5), Measured.Exact(1e4), Measured.Exact(0.25));
        Uncertain2 us = PlatesShells.SpherePressure(Measured.Exact(100.0), Measured.Exact(2.0));
        require(BitConverter.DoubleToInt64Bits(u.W.Value) == BitConverter.DoubleToInt64Bits(d.W), "plain double bits");
        require(BitConverter.DoubleToInt64Bits(us.NHoop.Value) == BitConverter.DoubleToInt64Bits(s.NHoop), "plain shell bits");
        require(float.IsFinite(f.W) && float.IsFinite(sf.NHoop), "plain float calls");
    }

    internal static void Contracts(Action<bool, string> require)
    {
        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            try
            {
                _ = new Measured(1.0, bad);
                require(false, "bad std_dev accepted: " + bad);
            }
            catch (PlatesException error)
            {
                require(error.Kind == ErrorKind.BadStdDev && error.Field == "std_dev", "bad std_dev error " + error.Message);
            }
        }

        var plate = new MeasuredPlate(Measured.Exact(210e9), Measured.Exact(0.01), Measured.Exact(0.3));
        Uncertain5 near = PlatesShells.CircularUniform(plate, Edge.Clamped, Measured.Exact(0.5), Measured.Exact(1e4), new Measured(0.0, 0.01));
        require(near.Warnings.Count == 1 && near.Warnings[0].Contains("input r", StringComparison.Ordinal), "near_limit names r: " + near);
        require(near.ToString().Contains("warnings=", StringComparison.Ordinal), "ToString shows warnings");
        require(near.W.IsAvailable && near.W.Name == "w", "output available");
        try
        {
            PlatesShells.SpherePressure(Measured.Exact(100.0), Measured.Exact(-1.0));
            require(false, "negative radius accepted");
        }
        catch (PlatesException error)
        {
            require(error.Kind == ErrorKind.InvalidInput && error.Field == "radius", "plain error kinds stay " + error.Message);
        }

        double[] v = [3.0, 2.0];
        double[] s = [0.0003, 0.0002];
        Uncertain2 none = PlatesShells.SpherePressurePropagate(v, s, default);
        Uncertain2 identity = PlatesShells.SpherePressurePropagate(v, s, [1.0, 0.0, 0.0, 1.0]);
        Uncertain2 linked = PlatesShells.SpherePressurePropagate(v, s, [1.0, 1.0, 1.0, 1.0]);
        require(none.NMeridian.StdDev == identity.NMeridian.StdDev, "identity matrix equals none");
        require(linked.NMeridian.StdDev > none.NMeridian.StdDev, "correlation changes std_dev");
        try
        {
            PlatesShells.SpherePressurePropagate(v, s, [1.0, 0.0, 1.0]);
            require(false, "bad matrix size accepted");
        }
        catch (PlatesException error)
        {
            require(error.Kind == ErrorKind.BadCorrelation, "bad matrix kind");
        }

        try
        {
            PlatesShells.SpherePressurePropagate(v, [0.1, -0.1], default);
            require(false, "negative std_dev accepted");
        }
        catch (PlatesException error)
        {
            require(error.Kind == ErrorKind.BadStdDev, "propagate std_dev kind");
        }
    }

    /// <summary>The uncertain example of csharp/README.md is the code of this method and prints its output.</summary>
    internal static string PageExample()
    {
        var plate = new MeasuredPlate(Measured.Exact(210e9), Measured.Exact(0.01), Measured.Exact(0.3));
        Uncertain5 result = PlatesShells.CircularUniform(
            plate, Edge.Clamped, Measured.Exact(0.5), new Measured(1e4, 500.0), Measured.Exact(0.0));
        return $"w={result.W.Value:F10} std_dev={result.W.StdDev:F10}\n";
    }

    /// <summary>Compares the example block and the output block of the page with this program.</summary>
    internal static void Page(string root, Action<bool, string> require)
    {
        string page = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        Match match = Regex.Match(page, "```csharp\\n(using RiceMath.PlatesShells;\\n\\nvar plate = new MeasuredPlate.*?)```\\n\\nOutput of the uncertain example:\\n\\n```text\\n(.*?)```", RegexOptions.Singleline);
        require(match.Success, "page has the uncertain example");
        if (match.Success)
        {
            require(match.Groups[2].Value.ReplaceLineEndings("\n") == PageExample(), "page output equals the run: " + PageExample());
            require(match.Groups[1].Value.Contains("PlatesShells.CircularUniform(", StringComparison.Ordinal)
                && match.Groups[1].Value.Contains("new Measured(1e4, 500.0)", StringComparison.Ordinal), "page code");
        }
    }
}
