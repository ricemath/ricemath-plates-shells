// Copyright (c) 2026 Kevin J. Rice
namespace RiceMath.PlatesShells;

/// <summary>Calculations with numbers that have an uncertainty.</summary>
public static unsafe partial class PlatesShells
{
    private static readonly string[] Out5 = ["w", "slope", "mr", "mt", "shear"];
    private static readonly string[] Out2 = ["n_meridian", "n_hoop"];
    private static readonly string[] InCircularUniform = ["e", "h", "nu", "a", "q", "r"];
    private static readonly string[] InAnnularUniform = ["e", "h", "nu", "a", "b", "q", "r"];
    private static readonly string[] InAnnularInnerLoad = ["e", "h", "nu", "a", "b", "p", "r"];
    private static readonly string[] InCircularPoint = ["e", "h", "nu", "a", "p", "r"];
    private static readonly string[] InCircularPatch = ["e", "h", "nu", "a", "q", "c", "r"];
    private static readonly string[] InSphericalDomeWeight = ["g", "radius", "phi"];
    private static readonly string[] InSphericalDomeSnow = ["s", "radius", "phi"];
    private static readonly string[] InConicalRoofWeight = ["g", "alpha", "s"];
    private static readonly string[] InPressure2 = ["p", "radius"];
    private static readonly string[] InConePressure = ["p", "alpha", "r0"];
    private static readonly string[] InEllipsoidPressure = ["p", "a", "b", "phi"];
    private static readonly string[] InTorusPressure = ["p", "a", "r0", "phi"];

    private unsafe delegate int EdgeCall(int edge, double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ref Detail detail);

    private unsafe delegate int PlainCall(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ref Detail detail);

    private static (double[] Value, double[] StdDev) Join(MeasuredPlate? plate, params Measured[] rest)
    {
        int offset = plate is null ? 0 : 3;
        var value = new double[offset + rest.Length];
        var stdDev = new double[offset + rest.Length];
        if (plate is { } p)
        {
            Measured[] head = [p.E, p.H, p.Nu];
            for (int i = 0; i < 3; i++)
            {
                value[i] = head[i].Value;
                stdDev[i] = head[i].StdDev;
            }
        }

        for (int i = 0; i < rest.Length; i++)
        {
            value[offset + i] = rest[i].Value;
            stdDev[offset + i] = rest[i].StdDev;
        }

        return (value, stdDev);
    }

    private static unsafe UncertainOutput[] Propagate(
        EdgeCall? withEdge, PlainCall? plain, string[] inputs, string[] outputs, int edge,
        ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        int n = inputs.Length;
        int m = outputs.Length;
        if (value.Length != n || stdDev.Length != n)
        {
            throw new ArgumentException($"Expected {n} inputs, got {value.Length} values and {stdDev.Length} standard deviations.", nameof(value));
        }

        foreach (double s in stdDev)
        {
            if (!(s >= 0.0) || double.IsInfinity(s))
            {
                throw PlatesException.Make(RiceMath.PlatesShells.ErrorKind.BadStdDev, "std_dev", "std_dev is negative, infinite or NaN");
            }
        }

        if (corr.Length != 0 && corr.Length != n * n)
        {
            throw PlatesException.Make(RiceMath.PlatesShells.ErrorKind.BadCorrelation, "corr", "the correlation matrix must be n by n, row-major");
        }

        var outValue = new double[m];
        var outStd = new double[m];
        var outNote = new int[m];
        var outGrad = new double[m * n];
        Detail detail = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pov = outValue, pos = outStd, pog = outGrad)
        fixed (int* pon = outNote)
        {
            double* corrPointer = corr.Length == 0 ? null : pc;
            code = withEdge is not null
                ? withEdge(edge, pv, ps, corrPointer, pov, pos, pon, pog, ref detail)
                : plain!(pv, ps, corrPointer, pov, pos, pon, pog, ref detail);
        }

        Check(code, in detail);
        var result = new UncertainOutput[m];
        for (int k = 0; k < m; k++)
        {
            int kind = outNote[k] & 255;
            int position = (outNote[k] >> 8) - 1;
            string input = position >= 0 && position < n ? inputs[position] : "an input";
            string? reason = kind == 2 ? "unavailable: the output jumps across a seam near input " + input : null;
            string? warning = kind == 1 ? "near_limit: input " + input + " is within 2 standard deviations of a limit of its range" : null;
            result[k] = new UncertainOutput(outputs[k], outValue[k], outStd[k], outGrad[(k * n)..((k + 1) * n)], reason, warning);
        }

        return result;
    }

    private static List<string> WarningsOf(UncertainOutput[] outputs)
    {
        var found = new List<string>();
        foreach (UncertainOutput output in outputs)
        {
            if (output.Warning is { } text && !found.Contains(text))
            {
                found.Add(text);
            }
        }

        return found;
    }

    private static Uncertain5 Make5(UncertainOutput[] o) => new(o[0], o[1], o[2], o[3], o[4], WarningsOf(o));

    private static Uncertain2 Make2(UncertainOutput[] o) => new(o[0], o[1], WarningsOf(o));

    private static Uncertain5 Run5(EdgeCall call, string[] inputs, Edge edge, MeasuredPlate plate, params Measured[] rest)
    {
        (double[] v, double[] s) = Join(plate, rest);
        return Make5(Propagate(call, null, inputs, Out5, (int)edge, v, s, default));
    }

    private static Uncertain2 Run2(PlainCall call, string[] inputs, params Measured[] all)
    {
        (double[] v, double[] s) = Join(null, all);
        return Make2(Propagate(null, call, inputs, Out2, -1, v, s, default));
    }

    /// <summary>Calculates <c>CircularUniform</c> from spans: all inputs in the plain order (plate e, h, nu first),
    /// their standard deviations, and a row-major correlation matrix (empty for independent inputs).</summary>
    public static Uncertain5 CircularUniformPropagate(Edge edge, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Make5(Propagate(Native.circular_uniform_propagate, null, InCircularUniform, Out5, (int)edge, value, stdDev, corr));

    /// <summary>Calculates <c>CircularUniform</c> for measured numbers; the value of each output equals the plain result.</summary>
    public static Uncertain5 CircularUniform(MeasuredPlate plate, Edge edge, Measured a, Measured q, Measured r) =>
        Run5(Native.circular_uniform_propagate, InCircularUniform, edge, plate, a, q, r);

    /// <summary>Calculates <c>AnnularUniform</c> from spans; see <see cref="CircularUniformPropagate"/>.</summary>
    public static Uncertain5 AnnularUniformPropagate(Edge edge, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Make5(Propagate(Native.annular_uniform_propagate, null, InAnnularUniform, Out5, (int)edge, value, stdDev, corr));

    /// <summary>Calculates <c>AnnularUniform</c> for measured numbers.</summary>
    public static Uncertain5 AnnularUniform(MeasuredPlate plate, Edge edge, Measured a, Measured b, Measured q, Measured r) =>
        Run5(Native.annular_uniform_propagate, InAnnularUniform, edge, plate, a, b, q, r);

    /// <summary>Calculates <c>AnnularInnerLoad</c> from spans; see <see cref="CircularUniformPropagate"/>.</summary>
    public static Uncertain5 AnnularInnerLoadPropagate(Edge edge, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Make5(Propagate(Native.annular_inner_load_propagate, null, InAnnularInnerLoad, Out5, (int)edge, value, stdDev, corr));

    /// <summary>Calculates <c>AnnularInnerLoad</c> for measured numbers.</summary>
    public static Uncertain5 AnnularInnerLoad(MeasuredPlate plate, Edge edge, Measured a, Measured b, Measured p, Measured r) =>
        Run5(Native.annular_inner_load_propagate, InAnnularInnerLoad, edge, plate, a, b, p, r);

    /// <summary>Calculates <c>CircularPoint</c> from spans; see <see cref="CircularUniformPropagate"/>.</summary>
    public static Uncertain5 CircularPointPropagate(Edge edge, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Make5(Propagate(Native.circular_point_propagate, null, InCircularPoint, Out5, (int)edge, value, stdDev, corr));

    /// <summary>Calculates <c>CircularPoint</c> for measured numbers.</summary>
    public static Uncertain5 CircularPoint(MeasuredPlate plate, Edge edge, Measured a, Measured p, Measured r) =>
        Run5(Native.circular_point_propagate, InCircularPoint, edge, plate, a, p, r);

    /// <summary>Calculates <c>CircularPatch</c> from spans; see <see cref="CircularUniformPropagate"/>.</summary>
    public static Uncertain5 CircularPatchPropagate(Edge edge, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Make5(Propagate(Native.circular_patch_propagate, null, InCircularPatch, Out5, (int)edge, value, stdDev, corr));

    /// <summary>Calculates <c>CircularPatch</c> for measured numbers.</summary>
    public static Uncertain5 CircularPatch(MeasuredPlate plate, Edge edge, Measured a, Measured q, Measured c, Measured r) =>
        Run5(Native.circular_patch_propagate, InCircularPatch, edge, plate, a, q, c, r);

    /// <summary>Calculates <c>SphericalDomeWeight</c> from spans; see <see cref="CircularUniformPropagate"/>.</summary>
    public static Uncertain2 SphericalDomeWeightPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Make2(Propagate(null, Native.spherical_dome_weight_propagate, InSphericalDomeWeight, Out2, -1, value, stdDev, corr));

    /// <summary>Calculates <c>SphericalDomeWeight</c> for measured numbers.</summary>
    public static Uncertain2 SphericalDomeWeight(Measured g, Measured radius, Measured phi) =>
        Run2(Native.spherical_dome_weight_propagate, InSphericalDomeWeight, g, radius, phi);

    /// <summary>Calculates <c>SphericalDomeSnow</c> from spans; see <see cref="CircularUniformPropagate"/>.</summary>
    public static Uncertain2 SphericalDomeSnowPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Make2(Propagate(null, Native.spherical_dome_snow_propagate, InSphericalDomeSnow, Out2, -1, value, stdDev, corr));

    /// <summary>Calculates <c>SphericalDomeSnow</c> for measured numbers.</summary>
    public static Uncertain2 SphericalDomeSnow(Measured s, Measured radius, Measured phi) =>
        Run2(Native.spherical_dome_snow_propagate, InSphericalDomeSnow, s, radius, phi);

    /// <summary>Calculates <c>ConicalRoofWeight</c> from spans; see <see cref="CircularUniformPropagate"/>.</summary>
    public static Uncertain2 ConicalRoofWeightPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Make2(Propagate(null, Native.conical_roof_weight_propagate, InConicalRoofWeight, Out2, -1, value, stdDev, corr));

    /// <summary>Calculates <c>ConicalRoofWeight</c> for measured numbers.</summary>
    public static Uncertain2 ConicalRoofWeight(Measured g, Measured alpha, Measured s) =>
        Run2(Native.conical_roof_weight_propagate, InConicalRoofWeight, g, alpha, s);

    /// <summary>Calculates <c>SpherePressure</c> from spans; see <see cref="CircularUniformPropagate"/>.</summary>
    public static Uncertain2 SpherePressurePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Make2(Propagate(null, Native.sphere_pressure_propagate, InPressure2, Out2, -1, value, stdDev, corr));

    /// <summary>Calculates <c>SpherePressure</c> for measured numbers.</summary>
    public static Uncertain2 SpherePressure(Measured p, Measured radius) =>
        Run2(Native.sphere_pressure_propagate, InPressure2, p, radius);

    /// <summary>Calculates <c>CylinderPressure</c> from spans; see <see cref="CircularUniformPropagate"/>.</summary>
    public static Uncertain2 CylinderPressurePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Make2(Propagate(null, Native.cylinder_pressure_propagate, InPressure2, Out2, -1, value, stdDev, corr));

    /// <summary>Calculates <c>CylinderPressure</c> for measured numbers.</summary>
    public static Uncertain2 CylinderPressure(Measured p, Measured radius) =>
        Run2(Native.cylinder_pressure_propagate, InPressure2, p, radius);

    /// <summary>Calculates <c>ConePressure</c> from spans; see <see cref="CircularUniformPropagate"/>.</summary>
    public static Uncertain2 ConePressurePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Make2(Propagate(null, Native.cone_pressure_propagate, InConePressure, Out2, -1, value, stdDev, corr));

    /// <summary>Calculates <c>ConePressure</c> for measured numbers.</summary>
    public static Uncertain2 ConePressure(Measured p, Measured alpha, Measured r0) =>
        Run2(Native.cone_pressure_propagate, InConePressure, p, alpha, r0);

    /// <summary>Calculates <c>EllipsoidPressure</c> from spans; see <see cref="CircularUniformPropagate"/>.</summary>
    public static Uncertain2 EllipsoidPressurePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Make2(Propagate(null, Native.ellipsoid_pressure_propagate, InEllipsoidPressure, Out2, -1, value, stdDev, corr));

    /// <summary>Calculates <c>EllipsoidPressure</c> for measured numbers.</summary>
    public static Uncertain2 EllipsoidPressure(Measured p, Measured a, Measured b, Measured phi) =>
        Run2(Native.ellipsoid_pressure_propagate, InEllipsoidPressure, p, a, b, phi);

    /// <summary>Calculates <c>TorusPressure</c> from spans; see <see cref="CircularUniformPropagate"/>.</summary>
    public static Uncertain2 TorusPressurePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Make2(Propagate(null, Native.torus_pressure_propagate, InTorusPressure, Out2, -1, value, stdDev, corr));

    /// <summary>Calculates <c>TorusPressure</c> for measured numbers.</summary>
    public static Uncertain2 TorusPressure(Measured p, Measured a, Measured r0, Measured phi) =>
        Run2(Native.torus_pressure_propagate, InTorusPressure, p, a, r0, phi);
}
