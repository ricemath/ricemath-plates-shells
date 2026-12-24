// Copyright (c) 2026 Kevin J. Rice
using System.Globalization;

namespace RiceMath.PlatesShells;

/// <summary>One measured number: a value and its standard deviation, in the unit of the value.</summary>
public readonly record struct Measured
{
    /// <summary>Makes a measured number. Throws <see cref="PlatesException"/> of kind BadStdDev if
    /// <paramref name="stdDev"/> is negative, infinite or NaN.</summary>
    public Measured(double value, double stdDev)
    {
        if (!(stdDev >= 0.0) || double.IsInfinity(stdDev))
        {
            throw PlatesException.Make(ErrorKind.BadStdDev, "std_dev", "std_dev is negative, infinite or NaN");
        }

        Value = value;
        StdDev = stdDev;
    }

    /// <summary>The nominal value.</summary>
    public double Value { get; }

    /// <summary>The standard deviation; zero is an exact input.</summary>
    public double StdDev { get; }

    /// <summary>Makes an exact input: standard deviation zero.</summary>
    public static Measured Exact(double x) => new(x, 0.0);
}

/// <summary>Measured material inputs: modulus, thickness and Poisson ratio.</summary>
public readonly record struct MeasuredPlate(Measured E, Measured H, Measured Nu);

/// <summary>One output of an uncertain call: value, standard deviation and gradient.
/// An output can be unavailable (a jump across a seam); reading it then throws.</summary>
public sealed class UncertainOutput
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;
    private readonly string? reason;

    internal UncertainOutput(string name, double value, double stdDev, double[] gradient, string? reason, string? warning)
    {
        Name = name;
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        this.reason = reason;
        Warning = warning;
    }

    /// <summary>The name of the output.</summary>
    public string Name { get; }

    /// <summary>True when value and standard deviation can be read.</summary>
    public bool IsAvailable => reason is null;

    internal string? Warning { get; }

    /// <summary>The value; it has the same bits as the plain result. Throws if unavailable.</summary>
    public double Value => Need(value);

    /// <summary>The standard deviation, in the unit of the value. Throws if unavailable.</summary>
    public double StdDev => Need(stdDev);

    /// <summary>The partial derivatives over all inputs in the plain order (a copy). Throws if unavailable.</summary>
    public double[] Gradient
    {
        get
        {
            Need(0.0);
            return (double[])gradient.Clone();
        }
    }

    private double Need(double x) =>
        reason is null ? x : throw PlatesException.Make(ErrorKind.Unavailable, Name, reason);

    /// <inheritdoc />
    public override string ToString() => reason is null
        ? string.Create(CultureInfo.InvariantCulture, $"{Name}={value:R} +/- {stdDev:R}")
        : $"{Name}=unavailable ({reason})";
}

/// <summary>Uncertain plate result with the five components of <see cref="Result5"/>.</summary>
public sealed record Uncertain5(
    UncertainOutput W,
    UncertainOutput Slope,
    UncertainOutput Mr,
    UncertainOutput Mt,
    UncertainOutput Shear,
    IReadOnlyList<string> Warnings)
{
    /// <inheritdoc />
    public override string ToString() =>
        $"Uncertain5[{W}, {Slope}, {Mr}, {Mt}, {Shear}{Suffix.Of(Warnings)}]";
}

/// <summary>Uncertain shell result with the two components of <see cref="Result2"/>.</summary>
public sealed record Uncertain2(UncertainOutput NMeridian, UncertainOutput NHoop, IReadOnlyList<string> Warnings)
{
    /// <inheritdoc />
    public override string ToString() => $"Uncertain2[{NMeridian}, {NHoop}{Suffix.Of(Warnings)}]";
}

internal static class Suffix
{
    internal static string Of(IReadOnlyList<string> warnings) =>
        warnings.Count == 0 ? string.Empty : "; warnings=[" + string.Join("; ", warnings) + "]";
}
