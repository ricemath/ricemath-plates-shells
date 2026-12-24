// Copyright (c) 2026 Kevin J. Rice
using System.Runtime.InteropServices;

namespace RiceMath.PlatesShells;

// The _propagate functions of the C library. Pointers are pinned by the caller.
internal static unsafe partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_platesshells_circular_uniform_propagate")]
    internal static partial int circular_uniform_propagate(int edge, double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_annular_uniform_propagate")]
    internal static partial int annular_uniform_propagate(int edge, double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_annular_inner_load_propagate")]
    internal static partial int annular_inner_load_propagate(int edge, double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_circular_point_propagate")]
    internal static partial int circular_point_propagate(int edge, double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_circular_patch_propagate")]
    internal static partial int circular_patch_propagate(int edge, double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_spherical_dome_weight_propagate")]
    internal static partial int spherical_dome_weight_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_spherical_dome_snow_propagate")]
    internal static partial int spherical_dome_snow_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_conical_roof_weight_propagate")]
    internal static partial int conical_roof_weight_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_sphere_pressure_propagate")]
    internal static partial int sphere_pressure_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_cylinder_pressure_propagate")]
    internal static partial int cylinder_pressure_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_cone_pressure_propagate")]
    internal static partial int cone_pressure_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_ellipsoid_pressure_propagate")]
    internal static partial int ellipsoid_pressure_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_torus_pressure_propagate")]
    internal static partial int torus_pressure_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ref Detail detail);
}
