// Copyright (c) 2026 Kevin J. Rice
using System.Runtime.InteropServices;

namespace RiceMath.PlatesShells;

/// <summary>Plate and shell calculations.</summary>
public static partial class PlatesShells
{
    /// <summary>Calls <c>rm_platesshells_circular_uniform</c>.</summary>
    public static Result5 CircularUniform(Plate plate, Edge edge, double a, double q, double r)
    {
        Detail detail = default;
        int code = Native.circular_uniform(in plate, (int)edge, a, q, r, out Result5 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_circular_uniform_f32</c>.</summary>
    public static Result5F32 CircularUniform(PlateF32 plate, Edge edge, float a, float q, float r)
    {
        Detail detail = default;
        int code = Native.circular_uniform_f32(in plate, (int)edge, a, q, r, out Result5F32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_annular_uniform</c>.</summary>
    public static Result5 AnnularUniform(Plate plate, Edge edge, double a, double b, double q, double r)
    {
        Detail detail = default;
        int code = Native.annular_uniform(in plate, (int)edge, a, b, q, r, out Result5 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_annular_uniform_f32</c>.</summary>
    public static Result5F32 AnnularUniform(PlateF32 plate, Edge edge, float a, float b, float q, float r)
    {
        Detail detail = default;
        int code = Native.annular_uniform_f32(in plate, (int)edge, a, b, q, r, out Result5F32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_annular_inner_load</c>.</summary>
    public static Result5 AnnularInnerLoad(Plate plate, Edge edge, double a, double b, double p, double r)
    {
        Detail detail = default;
        int code = Native.annular_inner_load(in plate, (int)edge, a, b, p, r, out Result5 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_annular_inner_load_f32</c>.</summary>
    public static Result5F32 AnnularInnerLoad(PlateF32 plate, Edge edge, float a, float b, float p, float r)
    {
        Detail detail = default;
        int code = Native.annular_inner_load_f32(in plate, (int)edge, a, b, p, r, out Result5F32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_circular_point</c>.</summary>
    public static Result5 CircularPoint(Plate plate, Edge edge, double a, double p, double r)
    {
        Detail detail = default;
        int code = Native.circular_point(in plate, (int)edge, a, p, r, out Result5 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_circular_point_f32</c>.</summary>
    public static Result5F32 CircularPoint(PlateF32 plate, Edge edge, float a, float p, float r)
    {
        Detail detail = default;
        int code = Native.circular_point_f32(in plate, (int)edge, a, p, r, out Result5F32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_circular_patch</c>.</summary>
    public static Result5 CircularPatch(Plate plate, Edge edge, double a, double q, double c, double r)
    {
        Detail detail = default;
        int code = Native.circular_patch(in plate, (int)edge, a, q, c, r, out Result5 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_circular_patch_f32</c>.</summary>
    public static Result5F32 CircularPatch(PlateF32 plate, Edge edge, float a, float q, float c, float r)
    {
        Detail detail = default;
        int code = Native.circular_patch_f32(in plate, (int)edge, a, q, c, r, out Result5F32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_cylinder_edge</c>.</summary>
    public static Result4 CylinderEdge(Plate plate, double radius, ReadOnlySpan<double> loads, double x)
    {
        Detail detail = default;
        int code = Native.cylinder_edge(in plate, radius, in Slice(loads, 2, nameof(loads)), x, out Result4 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_cylinder_edge_f32</c>.</summary>
    public static Result4F32 CylinderEdge(PlateF32 plate, float radius, ReadOnlySpan<float> loads, float x)
    {
        Detail detail = default;
        int code = Native.cylinder_edge_f32(in plate, radius, in Slice(loads, 2, nameof(loads)), x, out Result4F32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_spherical_dome_weight</c>.</summary>
    public static Result2 SphericalDomeWeight(double g, double radius, double phi)
    {
        Detail detail = default;
        int code = Native.spherical_dome_weight(g, radius, phi, out Result2 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_spherical_dome_weight_f32</c>.</summary>
    public static Result2F32 SphericalDomeWeight(float g, float radius, float phi)
    {
        Detail detail = default;
        int code = Native.spherical_dome_weight_f32(g, radius, phi, out Result2F32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_spherical_dome_snow</c>.</summary>
    public static Result2 SphericalDomeSnow(double s, double radius, double phi)
    {
        Detail detail = default;
        int code = Native.spherical_dome_snow(s, radius, phi, out Result2 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_spherical_dome_snow_f32</c>.</summary>
    public static Result2F32 SphericalDomeSnow(float s, float radius, float phi)
    {
        Detail detail = default;
        int code = Native.spherical_dome_snow_f32(s, radius, phi, out Result2F32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_conical_roof_weight</c>.</summary>
    public static Result2 ConicalRoofWeight(double g, double alpha, double s)
    {
        Detail detail = default;
        int code = Native.conical_roof_weight(g, alpha, s, out Result2 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_conical_roof_weight_f32</c>.</summary>
    public static Result2F32 ConicalRoofWeight(float g, float alpha, float s)
    {
        Detail detail = default;
        int code = Native.conical_roof_weight_f32(g, alpha, s, out Result2F32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_levy_simply_supported</c>.</summary>
    public static ResultMoments LevySimplySupported(Plate plate, ReadOnlySpan<double> size, double q, ReadOnlySpan<double> at, uint terms)
    {
        Detail detail = default;
        int code = Native.levy_simply_supported(in plate, in Slice(size, 2, nameof(size)), q, in Slice(at, 2, nameof(at)), terms, out ResultMoments result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_levy_simply_supported_f32</c>.</summary>
    public static ResultMomentsF32 LevySimplySupported(PlateF32 plate, ReadOnlySpan<float> size, float q, ReadOnlySpan<float> at, uint terms)
    {
        Detail detail = default;
        int code = Native.levy_simply_supported_f32(in plate, in Slice(size, 2, nameof(size)), q, in Slice(at, 2, nameof(at)), terms, out ResultMomentsF32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_levy_clamped</c>.</summary>
    public static ResultMoments LevyClamped(Plate plate, ReadOnlySpan<double> size, double q, ReadOnlySpan<double> at, uint terms)
    {
        Detail detail = default;
        int code = Native.levy_clamped(in plate, in Slice(size, 2, nameof(size)), q, in Slice(at, 2, nameof(at)), terms, out ResultMoments result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_levy_clamped_f32</c>.</summary>
    public static ResultMomentsF32 LevyClamped(PlateF32 plate, ReadOnlySpan<float> size, float q, ReadOnlySpan<float> at, uint terms)
    {
        Detail detail = default;
        int code = Native.levy_clamped_f32(in plate, in Slice(size, 2, nameof(size)), q, in Slice(at, 2, nameof(at)), terms, out ResultMomentsF32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_sphere_pressure</c>.</summary>
    public static Result2 SpherePressure(double p, double radius)
    {
        Detail detail = default;
        int code = Native.sphere_pressure(p, radius, out Result2 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_sphere_pressure_f32</c>.</summary>
    public static Result2F32 SpherePressure(float p, float radius)
    {
        Detail detail = default;
        int code = Native.sphere_pressure_f32(p, radius, out Result2F32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_cylinder_pressure</c>.</summary>
    public static Result2 CylinderPressure(double p, double radius)
    {
        Detail detail = default;
        int code = Native.cylinder_pressure(p, radius, out Result2 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_cylinder_pressure_f32</c>.</summary>
    public static Result2F32 CylinderPressure(float p, float radius)
    {
        Detail detail = default;
        int code = Native.cylinder_pressure_f32(p, radius, out Result2F32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_cone_pressure</c>.</summary>
    public static Result2 ConePressure(double p, double alpha, double r0)
    {
        Detail detail = default;
        int code = Native.cone_pressure(p, alpha, r0, out Result2 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_cone_pressure_f32</c>.</summary>
    public static Result2F32 ConePressure(float p, float alpha, float r0)
    {
        Detail detail = default;
        int code = Native.cone_pressure_f32(p, alpha, r0, out Result2F32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_ellipsoid_pressure</c>.</summary>
    public static Result2 EllipsoidPressure(double p, double a, double b, double phi)
    {
        Detail detail = default;
        int code = Native.ellipsoid_pressure(p, a, b, phi, out Result2 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_ellipsoid_pressure_f32</c>.</summary>
    public static Result2F32 EllipsoidPressure(float p, float a, float b, float phi)
    {
        Detail detail = default;
        int code = Native.ellipsoid_pressure_f32(p, a, b, phi, out Result2F32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_torus_pressure</c>.</summary>
    public static Result2 TorusPressure(double p, double a, double r0, double phi)
    {
        Detail detail = default;
        int code = Native.torus_pressure(p, a, r0, phi, out Result2 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_torus_pressure_f32</c>.</summary>
    public static Result2F32 TorusPressure(float p, float a, float r0, float phi)
    {
        Detail detail = default;
        int code = Native.torus_pressure_f32(p, a, r0, phi, out Result2F32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_navier_uniform</c>.</summary>
    public static ResultMoments NavierUniform(Plate plate, ReadOnlySpan<double> size, double q, ReadOnlySpan<double> at, uint terms)
    {
        Detail detail = default;
        int code = Native.navier_uniform(in plate, in Slice(size, 2, nameof(size)), q, in Slice(at, 2, nameof(at)), terms, out ResultMoments result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_navier_uniform_f32</c>.</summary>
    public static ResultMomentsF32 NavierUniform(PlateF32 plate, ReadOnlySpan<float> size, float q, ReadOnlySpan<float> at, uint terms)
    {
        Detail detail = default;
        int code = Native.navier_uniform_f32(in plate, in Slice(size, 2, nameof(size)), q, in Slice(at, 2, nameof(at)), terms, out ResultMomentsF32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_navier_patch</c>.</summary>
    public static ResultMoments NavierPatch(Plate plate, ReadOnlySpan<double> size, double q, ReadOnlySpan<double> patch, ReadOnlySpan<double> at, uint terms)
    {
        Detail detail = default;
        int code = Native.navier_patch(in plate, in Slice(size, 2, nameof(size)), q, in Slice(patch, 4, nameof(patch)), in Slice(at, 2, nameof(at)), terms, out ResultMoments result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_navier_patch_f32</c>.</summary>
    public static ResultMomentsF32 NavierPatch(PlateF32 plate, ReadOnlySpan<float> size, float q, ReadOnlySpan<float> patch, ReadOnlySpan<float> at, uint terms)
    {
        Detail detail = default;
        int code = Native.navier_patch_f32(in plate, in Slice(size, 2, nameof(size)), q, in Slice(patch, 4, nameof(patch)), in Slice(at, 2, nameof(at)), terms, out ResultMomentsF32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_circular_offcentre</c>; <c>at</c> is [r, theta].</summary>
    public static ResultOffcentre CircularOffcentre(Plate plate, Edge edge, double a, double p, double c, ReadOnlySpan<double> at, uint terms)
    {
        Detail detail = default;
        int code = Native.circular_offcentre(in plate, (int)edge, a, p, c, in Slice(at, 2, nameof(at)), terms, out ResultOffcentre result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_circular_offcentre_f32</c>; <c>at</c> is [r, theta].</summary>
    public static ResultOffcentreF32 CircularOffcentre(PlateF32 plate, Edge edge, float a, float p, float c, ReadOnlySpan<float> at, uint terms)
    {
        Detail detail = default;
        int code = Native.circular_offcentre_f32(in plate, (int)edge, a, p, c, in Slice(at, 2, nameof(at)), terms, out ResultOffcentreF32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_navier_point</c>.</summary>
    public static ResultMoments NavierPoint(Plate plate, ReadOnlySpan<double> size, double p, ReadOnlySpan<double> load, ReadOnlySpan<double> at, uint terms)
    {
        Detail detail = default;
        int code = Native.navier_point(in plate, in Slice(size, 2, nameof(size)), p, in Slice(load, 2, nameof(load)), in Slice(at, 2, nameof(at)), terms, out ResultMoments result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_navier_point_f32</c>.</summary>
    public static ResultMomentsF32 NavierPoint(PlateF32 plate, ReadOnlySpan<float> size, float p, ReadOnlySpan<float> load, ReadOnlySpan<float> at, uint terms)
    {
        Detail detail = default;
        int code = Native.navier_point_f32(in plate, in Slice(size, 2, nameof(size)), p, in Slice(load, 2, nameof(load)), in Slice(at, 2, nameof(at)), terms, out ResultMomentsF32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_annular_uniform_edges</c>.</summary>
    public static Result5 AnnularUniformEdges(Plate plate, ReadOnlySpan<AnnularEdge> edges, double a, double b, double q, double r)
    {
        Span<int> edgeCodes = stackalloc int[2];
        EdgeCodes(edges, edgeCodes);
        Detail detail = default;
        int code = Native.annular_uniform_edges(in plate, in edgeCodes[0], a, b, q, r, out Result5 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_annular_uniform_edges_f32</c>.</summary>
    public static Result5F32 AnnularUniformEdges(PlateF32 plate, ReadOnlySpan<AnnularEdge> edges, float a, float b, float q, float r)
    {
        Span<int> edgeCodes = stackalloc int[2];
        EdgeCodes(edges, edgeCodes);
        Detail detail = default;
        int code = Native.annular_uniform_edges_f32(in plate, in edgeCodes[0], a, b, q, r, out Result5F32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_annular_ring</c>.</summary>
    public static Result5 AnnularRing(Plate plate, ReadOnlySpan<AnnularEdge> edges, double a, double b, double p, double c, double r)
    {
        Span<int> edgeCodes = stackalloc int[2];
        EdgeCodes(edges, edgeCodes);
        Detail detail = default;
        int code = Native.annular_ring(in plate, in edgeCodes[0], a, b, p, c, r, out Result5 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_annular_ring_f32</c>.</summary>
    public static Result5F32 AnnularRing(PlateF32 plate, ReadOnlySpan<AnnularEdge> edges, float a, float b, float p, float c, float r)
    {
        Span<int> edgeCodes = stackalloc int[2];
        EdgeCodes(edges, edgeCodes);
        Detail detail = default;
        int code = Native.annular_ring_f32(in plate, in edgeCodes[0], a, b, p, c, r, out Result5F32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_levy_edges_uniform</c>.</summary>
    public static ResultMoments LevyEdgesUniform(Plate plate, ReadOnlySpan<LevyEdge> edges, ReadOnlySpan<double> size, double q, ReadOnlySpan<double> at, uint terms)
    {
        Span<int> edgeCodes = stackalloc int[2];
        EdgeCodes(edges, edgeCodes);
        Detail detail = default;
        int code = Native.levy_edges_uniform(in plate, in edgeCodes[0], in Slice(size, 2, nameof(size)), q, in Slice(at, 2, nameof(at)), terms, out ResultMoments result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_levy_edges_uniform_f32</c>.</summary>
    public static ResultMomentsF32 LevyEdgesUniform(PlateF32 plate, ReadOnlySpan<LevyEdge> edges, ReadOnlySpan<float> size, float q, ReadOnlySpan<float> at, uint terms)
    {
        Span<int> edgeCodes = stackalloc int[2];
        EdgeCodes(edges, edgeCodes);
        Detail detail = default;
        int code = Native.levy_edges_uniform_f32(in plate, in edgeCodes[0], in Slice(size, 2, nameof(size)), q, in Slice(at, 2, nameof(at)), terms, out ResultMomentsF32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_levy_edges_hydrostatic</c>.</summary>
    public static ResultMoments LevyEdgesHydrostatic(Plate plate, ReadOnlySpan<LevyEdge> edges, ReadOnlySpan<double> size, ReadOnlySpan<double> q, ReadOnlySpan<double> at, uint terms)
    {
        Span<int> edgeCodes = stackalloc int[2];
        EdgeCodes(edges, edgeCodes);
        Detail detail = default;
        int code = Native.levy_edges_hydrostatic(in plate, in edgeCodes[0], in Slice(size, 2, nameof(size)), in Slice(q, 2, nameof(q)), in Slice(at, 2, nameof(at)), terms, out ResultMoments result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_levy_edges_hydrostatic_f32</c>.</summary>
    public static ResultMomentsF32 LevyEdgesHydrostatic(PlateF32 plate, ReadOnlySpan<LevyEdge> edges, ReadOnlySpan<float> size, ReadOnlySpan<float> q, ReadOnlySpan<float> at, uint terms)
    {
        Span<int> edgeCodes = stackalloc int[2];
        EdgeCodes(edges, edgeCodes);
        Detail detail = default;
        int code = Native.levy_edges_hydrostatic_f32(in plate, in edgeCodes[0], in Slice(size, 2, nameof(size)), in Slice(q, 2, nameof(q)), in Slice(at, 2, nameof(at)), terms, out ResultMomentsF32 result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_levy_edges_point</c>.</summary>
    public static ResultMoments LevyEdgesPoint(Plate plate, ReadOnlySpan<LevyEdge> edges, ReadOnlySpan<double> size, double p, ReadOnlySpan<double> loadAt, ReadOnlySpan<double> at, uint terms)
    {
        Span<int> edgeCodes = stackalloc int[2];
        EdgeCodes(edges, edgeCodes);
        Detail detail = default;
        int code = Native.levy_edges_point(in plate, in edgeCodes[0], in Slice(size, 2, nameof(size)), p, in Slice(loadAt, 2, nameof(loadAt)), in Slice(at, 2, nameof(at)), terms, out ResultMoments result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_platesshells_levy_edges_point_f32</c>.</summary>
    public static ResultMomentsF32 LevyEdgesPoint(PlateF32 plate, ReadOnlySpan<LevyEdge> edges, ReadOnlySpan<float> size, float p, ReadOnlySpan<float> loadAt, ReadOnlySpan<float> at, uint terms)
    {
        Span<int> edgeCodes = stackalloc int[2];
        EdgeCodes(edges, edgeCodes);
        Detail detail = default;
        int code = Native.levy_edges_point_f32(in plate, in edgeCodes[0], in Slice(size, 2, nameof(size)), p, in Slice(loadAt, 2, nameof(loadAt)), in Slice(at, 2, nameof(at)), terms, out ResultMomentsF32 result, ref detail);
        Check(code, in detail);
        return result;
    }
}
