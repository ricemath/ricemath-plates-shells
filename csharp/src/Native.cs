// Copyright (c) 2026 Kevin J. Rice
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.PlatesShells;

[InlineArray(32)]
internal struct Chars32
{
    private byte first;
}

[InlineArray(128)]
internal struct Chars128
{
    private byte first;
}

/// <summary>The error detail struct of the C library, written once by a failing call.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct Detail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public Chars32 Field;
    public Chars128 Reason;
}

[UnmanagedFunctionPointer(CallingConvention.Cdecl)]
internal delegate double NativeTerm(uint index, nint context);

internal static partial class Native
{
    internal const string Lib = "ricemath_plates_shells_capi";
    internal const string EnvironmentVariable = "RICEMATH_PLATES_SHELLS_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    /// <summary>The file name of the C library on this operating system.</summary>
    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_plates_shells_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_plates_shells_capi.dylib"
        : "libricemath_plates_shells_capi.so";

    private static string RuntimeId()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture switch
        {
            Architecture.Arm64 => "arm64",
            Architecture.X64 => "x64",
            _ => RuntimeInformation.ProcessArchitecture.ToString().ToUpperInvariant(),
        };
        return os + "-" + arch;
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Lib)
        {
            return 0;
        }

        string? fromEnvironment = Environment.GetEnvironmentVariable(EnvironmentVariable);
        if (!string.IsNullOrEmpty(fromEnvironment))
        {
            if (NativeLibrary.TryLoad(fromEnvironment, out nint handle))
            {
                return handle;
            }

            throw new DllNotFoundException(
                $"The file named by {EnvironmentVariable} ('{fromEnvironment}') cannot be loaded; expected the file {FileName}.");
        }

        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", RuntimeId(), "native", FileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out nint packagedHandle))
        {
            return packagedHandle;
        }

        if (NativeLibrary.TryLoad(FileName, assembly, searchPath, out nint systemHandle))
        {
            return systemHandle;
        }

        throw new DllNotFoundException(
            $"The C library {FileName} was not found. Set the environment variable {EnvironmentVariable} to the full path of the file {FileName}, or install the package that carries it.");
    }

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_error_kind")]
    internal static partial int error_kind(int code);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_error_kind_name")]
    internal static partial nint error_kind_name(int code);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_version")]
    internal static partial nint version();

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_series_sum_st")]
    internal static partial int series_sum_st(NativeTerm term, nint context, uint maxTerms, double relTol, out double sum, out uint terms, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_series_sum_aitken")]
    internal static partial int series_sum_aitken(NativeTerm term, nint context, uint maxTerms, double relTol, out double sum, out uint terms, ref Detail detail);
}
