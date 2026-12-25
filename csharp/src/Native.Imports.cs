// Copyright (c) 2026 Kevin J. Rice
using System.Runtime.InteropServices;

namespace RiceMath.PlatesShells;

internal static partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_platesshells_circular_uniform")]
    internal static partial int circular_uniform(in Plate plate, int edge, double a, double q, double r, out Result5 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_circular_uniform_f32")]
    internal static partial int circular_uniform_f32(in PlateF32 plate, int edge, float a, float q, float r, out Result5F32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_annular_uniform")]
    internal static partial int annular_uniform(in Plate plate, int edge, double a, double b, double q, double r, out Result5 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_annular_uniform_f32")]
    internal static partial int annular_uniform_f32(in PlateF32 plate, int edge, float a, float b, float q, float r, out Result5F32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_annular_inner_load")]
    internal static partial int annular_inner_load(in Plate plate, int edge, double a, double b, double p, double r, out Result5 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_annular_inner_load_f32")]
    internal static partial int annular_inner_load_f32(in PlateF32 plate, int edge, float a, float b, float p, float r, out Result5F32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_circular_point")]
    internal static partial int circular_point(in Plate plate, int edge, double a, double p, double r, out Result5 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_circular_point_f32")]
    internal static partial int circular_point_f32(in PlateF32 plate, int edge, float a, float p, float r, out Result5F32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_circular_patch")]
    internal static partial int circular_patch(in Plate plate, int edge, double a, double q, double c, double r, out Result5 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_circular_patch_f32")]
    internal static partial int circular_patch_f32(in PlateF32 plate, int edge, float a, float q, float c, float r, out Result5F32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_cylinder_edge")]
    internal static partial int cylinder_edge(in Plate plate, double radius, in double loads, double x, out Result4 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_cylinder_edge_f32")]
    internal static partial int cylinder_edge_f32(in PlateF32 plate, float radius, in float loads, float x, out Result4F32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_spherical_dome_weight")]
    internal static partial int spherical_dome_weight(double g, double radius, double phi, out Result2 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_spherical_dome_weight_f32")]
    internal static partial int spherical_dome_weight_f32(float g, float radius, float phi, out Result2F32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_spherical_dome_snow")]
    internal static partial int spherical_dome_snow(double s, double radius, double phi, out Result2 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_spherical_dome_snow_f32")]
    internal static partial int spherical_dome_snow_f32(float s, float radius, float phi, out Result2F32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_conical_roof_weight")]
    internal static partial int conical_roof_weight(double g, double alpha, double s, out Result2 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_conical_roof_weight_f32")]
    internal static partial int conical_roof_weight_f32(float g, float alpha, float s, out Result2F32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_levy_simply_supported")]
    internal static partial int levy_simply_supported(in Plate plate, in double size, double q, in double at, uint terms, out ResultMoments result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_levy_simply_supported_f32")]
    internal static partial int levy_simply_supported_f32(in PlateF32 plate, in float size, float q, in float at, uint terms, out ResultMomentsF32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_levy_clamped")]
    internal static partial int levy_clamped(in Plate plate, in double size, double q, in double at, uint terms, out ResultMoments result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_levy_clamped_f32")]
    internal static partial int levy_clamped_f32(in PlateF32 plate, in float size, float q, in float at, uint terms, out ResultMomentsF32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_sphere_pressure")]
    internal static partial int sphere_pressure(double p, double radius, out Result2 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_sphere_pressure_f32")]
    internal static partial int sphere_pressure_f32(float p, float radius, out Result2F32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_cylinder_pressure")]
    internal static partial int cylinder_pressure(double p, double radius, out Result2 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_cylinder_pressure_f32")]
    internal static partial int cylinder_pressure_f32(float p, float radius, out Result2F32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_cone_pressure")]
    internal static partial int cone_pressure(double p, double alpha, double r0, out Result2 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_cone_pressure_f32")]
    internal static partial int cone_pressure_f32(float p, float alpha, float r0, out Result2F32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_ellipsoid_pressure")]
    internal static partial int ellipsoid_pressure(double p, double a, double b, double phi, out Result2 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_ellipsoid_pressure_f32")]
    internal static partial int ellipsoid_pressure_f32(float p, float a, float b, float phi, out Result2F32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_torus_pressure")]
    internal static partial int torus_pressure(double p, double a, double r0, double phi, out Result2 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_torus_pressure_f32")]
    internal static partial int torus_pressure_f32(float p, float a, float r0, float phi, out Result2F32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_navier_uniform")]
    internal static partial int navier_uniform(in Plate plate, in double size, double q, in double at, uint terms, out ResultMoments result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_navier_uniform_f32")]
    internal static partial int navier_uniform_f32(in PlateF32 plate, in float size, float q, in float at, uint terms, out ResultMomentsF32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_navier_patch")]
    internal static partial int navier_patch(in Plate plate, in double size, double q, in double patch, in double at, uint terms, out ResultMoments result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_navier_patch_f32")]
    internal static partial int navier_patch_f32(in PlateF32 plate, in float size, float q, in float patch, in float at, uint terms, out ResultMomentsF32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_circular_offcentre")]
    internal static partial int circular_offcentre(in Plate plate, int edge, double a, double p, double c, in double at, uint terms, out ResultOffcentre result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_circular_offcentre_f32")]
    internal static partial int circular_offcentre_f32(in PlateF32 plate, int edge, float a, float p, float c, in float at, uint terms, out ResultOffcentreF32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_navier_point")]
    internal static partial int navier_point(in Plate plate, in double size, double p, in double load, in double at, uint terms, out ResultMoments result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_navier_point_f32")]
    internal static partial int navier_point_f32(in PlateF32 plate, in float size, float p, in float load, in float at, uint terms, out ResultMomentsF32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_annular_uniform_edges")]
    internal static partial int annular_uniform_edges(in Plate plate, in int edges, double a, double b, double q, double r, out Result5 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_annular_uniform_edges_f32")]
    internal static partial int annular_uniform_edges_f32(in PlateF32 plate, in int edges, float a, float b, float q, float r, out Result5F32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_annular_ring")]
    internal static partial int annular_ring(in Plate plate, in int edges, double a, double b, double p, double c, double r, out Result5 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_annular_ring_f32")]
    internal static partial int annular_ring_f32(in PlateF32 plate, in int edges, float a, float b, float p, float c, float r, out Result5F32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_levy_edges_uniform")]
    internal static partial int levy_edges_uniform(in Plate plate, in int edges, in double size, double q, in double at, uint terms, out ResultMoments result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_levy_edges_uniform_f32")]
    internal static partial int levy_edges_uniform_f32(in PlateF32 plate, in int edges, in float size, float q, in float at, uint terms, out ResultMomentsF32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_levy_edges_hydrostatic")]
    internal static partial int levy_edges_hydrostatic(in Plate plate, in int edges, in double size, in double q, in double at, uint terms, out ResultMoments result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_levy_edges_hydrostatic_f32")]
    internal static partial int levy_edges_hydrostatic_f32(in PlateF32 plate, in int edges, in float size, in float q, in float at, uint terms, out ResultMomentsF32 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_levy_edges_point")]
    internal static partial int levy_edges_point(in Plate plate, in int edges, in double size, double p, in double loadAt, in double at, uint terms, out ResultMoments result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_platesshells_levy_edges_point_f32")]
    internal static partial int levy_edges_point_f32(in PlateF32 plate, in int edges, in float size, float p, in float loadAt, in float at, uint terms, out ResultMomentsF32 result, ref Detail detail);
}
