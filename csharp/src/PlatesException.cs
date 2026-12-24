// Copyright (c) 2026 Kevin J. Rice
using System.Text;

namespace RiceMath.PlatesShells;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>The core refused an input.</summary>
    InvalidInput = 1,

    /// <summary>A pointer argument was null.</summary>
    NullPointer = 2,

    /// <summary>The library had an internal error.</summary>
    Panic = 3,

    /// <summary>An error that the library does not know.</summary>
    UnknownError = 4,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    BadStdDev = 5,

    /// <summary>The correlation matrix is not valid.</summary>
    BadCorrelation = 6,

    /// <summary>An output is unavailable, or no output is available.</summary>
    Unavailable = 7,
}

/// <summary>The fields of the error detail of the C library.</summary>
public readonly record struct ErrorDetail(
    int Code,
    uint Set,
    ulong Expected,
    ulong Found,
    ulong Index,
    double ExpectedValue,
    double FoundValue,
    string Field,
    string Reason);

/// <summary>Thrown when the C library refuses a call.</summary>
public sealed class PlatesException : Exception
{
    /// <summary>Creates the exception.</summary>
    public PlatesException(ErrorKind kind, ErrorDetail detail)
        : base($"{kind}: {detail.Field}: {detail.Reason}")
    {
        Kind = kind;
        Detail = detail;
    }

    /// <summary>The kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The detail that the C library wrote.</summary>
    public ErrorDetail Detail { get; }

    /// <summary>The name of the faulty argument.</summary>
    public string Field => Detail.Field;

    /// <summary>The reason text of the library.</summary>
    public string Reason => Detail.Reason;

    internal static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }

    internal static PlatesException Make(ErrorKind kind, string field, string reason) =>
        new(kind, new ErrorDetail((int)kind, 0, 0, 0, 0, 0.0, 0.0, field, reason));

    internal static PlatesException From(int code, in Detail detail)
    {
        int kind = code & 255;
        ErrorKind value = kind is (>= 1 and <= 3) or (>= 5 and <= 7) ? (ErrorKind)kind : ErrorKind.UnknownError;
        ReadOnlySpan<byte> field = detail.Field;
        ReadOnlySpan<byte> reason = detail.Reason;
        return new PlatesException(
            value,
            new ErrorDetail(
                detail.Code, detail.Set, detail.Expected, detail.Found, detail.Index,
                detail.ExpectedValue, detail.FoundValue, Text(field), Text(reason)));
    }
}
