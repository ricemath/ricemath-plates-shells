// Copyright (c) 2026 Kevin J. Rice
using System.Runtime.InteropServices;

namespace RiceMath.PlatesShells;

/// <summary>How the rim of a round plate is held.</summary>
public enum Edge
{
    /// <summary>The rim may rotate.</summary>
    SimplySupported = 0,

    /// <summary>The rim cannot rotate.</summary>
    Clamped = 1,
}

/// <summary>Edge of a ring plate, in the order of the C library.</summary>
public enum AnnularEdge
{
    /// <summary>Zero deflection and radial moment.</summary>
    SimplySupported = 0,

    /// <summary>Zero deflection and slope.</summary>
    Clamped = 1,

    /// <summary>Zero slope and shear.</summary>
    Guided = 2,

    /// <summary>Zero radial moment and shear.</summary>
    Free = 3,
}

/// <summary>Edge of a rectangular plate for the Levy series, in the order of the C library.</summary>
public enum LevyEdge
{
    /// <summary>Zero deflection and normal moment.</summary>
    SimplySupported = 0,

    /// <summary>Zero deflection and slope.</summary>
    Clamped = 1,

    /// <summary>Zero normal moment and effective shear.</summary>
    Free = 2,
}

/// <summary>The term of a series: the term with the given index, counted from 0.</summary>
public delegate double Term(uint index);

/// <summary>The sum of a series and the number of terms used.</summary>
public readonly record struct SeriesResult(double Sum, uint Terms);

public static partial class PlatesShells
{
    private static ref readonly T Slice<T>(ReadOnlySpan<T> values, int length, string name)
    {
        if (values.Length != length)
        {
            throw new ArgumentException($"{name} must have exactly {length} entries, not {values.Length}.", name);
        }

        return ref MemoryMarshal.GetReference(values);
    }

    private static void EdgeCodes<T>(ReadOnlySpan<T> edges, Span<int> codes)
        where T : struct, Enum
    {
        if (edges.Length != 2)
        {
            throw new ArgumentException($"edges must have exactly 2 entries, not {edges.Length}.", nameof(edges));
        }

        codes[0] = Convert.ToInt32(edges[0], System.Globalization.CultureInfo.InvariantCulture);
        codes[1] = Convert.ToInt32(edges[1], System.Globalization.CultureInfo.InvariantCulture);
    }

    private static void Check(int code, in Detail detail)
    {
        if (code != 0)
        {
            throw PlatesException.From(code, in detail);
        }
    }

    /// <summary>The version of the C library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.version()) ?? string.Empty;

    /// <summary>The kind of an encoded error code of the C library.</summary>
    public static ErrorKind ErrorKind(int code)
    {
        int kind = Native.error_kind(code);
        return kind is (>= 1 and <= 3) or (>= 5 and <= 7) ? (ErrorKind)kind : RiceMath.PlatesShells.ErrorKind.UnknownError;
    }

    /// <summary>The name of the kind of an encoded error code of the C library.</summary>
    public static string ErrorKindName(int code) => Marshal.PtrToStringUTF8(Native.error_kind_name(code)) ?? "unknown";

    /// <summary>Sums terms until a term is at most relTol times the partial sum (method ST).</summary>
    public static SeriesResult SeriesSumSt(Term term, uint maxTerms, double relTol) =>
        Series(Native.series_sum_st, term, maxTerms, relTol);

    /// <summary>Sums terms with Aitken delta-squared extrapolation; needs maxTerms of 3 or more.</summary>
    public static SeriesResult SeriesSumAitken(Term term, uint maxTerms, double relTol) =>
        Series(Native.series_sum_aitken, term, maxTerms, relTol);

    private delegate int SeriesCall(NativeTerm term, nint context, uint maxTerms, double relTol, out double sum, out uint terms, ref Detail detail);

    private static SeriesResult Series(SeriesCall call, Term term, uint maxTerms, double relTol)
    {
        ArgumentNullException.ThrowIfNull(term);
        Exception? failure = null;
        double Wrapped(uint index, nint context)
        {
            try
            {
                return term(index);
            }
            catch (Exception error)
            {
                failure ??= error;
                return double.NaN;
            }
        }

        NativeTerm native = Wrapped;
        Detail detail = default;
        int code = call(native, 0, maxTerms, relTol, out double sum, out uint terms, ref detail);
        GC.KeepAlive(native);
        if (failure is not null)
        {
            System.Runtime.ExceptionServices.ExceptionDispatchInfo.Capture(failure).Throw();
        }

        Check(code, in detail);
        return new SeriesResult(sum, terms);
    }
}
