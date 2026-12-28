// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Copyright (c) 2026 Kevin J. Rice

import CRiceMathPlatesShells

extension PlatesShells {
    /// The deflection, slope, moments and shear of a solid round plate under a uniform pressure.
    ///
    /// C function: `rm_platesshells_circular_uniform`.
    public static func circularUniform(plate: Plate, edge: Edge, a: Double, q: Double, r: Double) throws -> Result5 {
        var c_plate = plate.c
        var out = RmPlatesshellsResult5()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_circular_uniform(&c_plate, edge.rawValue, a, q, r, &out, &detail)
        try check(code, detail)
        return Result5(out)
    }

    /// The deflection, slope, moments and shear of a solid round plate under a uniform pressure.
    ///
    /// C function: `rm_platesshells_circular_uniform_f32`.
    public static func circularUniform(plate: PlateF32, edge: Edge, a: Float, q: Float, r: Float) throws -> Result5F32 {
        var c_plate = plate.c
        var out = RmPlatesshellsResult5_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_circular_uniform_f32(&c_plate, edge.rawValue, a, q, r, &out, &detail)
        try check(code, detail)
        return Result5F32(out)
    }

    /// Annular plate under uniform pressure.
    ///
    /// C function: `rm_platesshells_annular_uniform`.
    public static func annularUniform(plate: Plate, edge: Edge, a: Double, b: Double, q: Double, r: Double) throws -> Result5 {
        var c_plate = plate.c
        var out = RmPlatesshellsResult5()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_annular_uniform(&c_plate, edge.rawValue, a, b, q, r, &out, &detail)
        try check(code, detail)
        return Result5(out)
    }

    /// Annular plate under uniform pressure.
    ///
    /// C function: `rm_platesshells_annular_uniform_f32`.
    public static func annularUniform(plate: PlateF32, edge: Edge, a: Float, b: Float, q: Float, r: Float) throws -> Result5F32 {
        var c_plate = plate.c
        var out = RmPlatesshellsResult5_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_annular_uniform_f32(&c_plate, edge.rawValue, a, b, q, r, &out, &detail)
        try check(code, detail)
        return Result5F32(out)
    }

    /// Annular plate under a total force along the inner edge.
    ///
    /// C function: `rm_platesshells_annular_inner_load`.
    public static func annularInnerLoad(plate: Plate, edge: Edge, a: Double, b: Double, p: Double, r: Double) throws -> Result5 {
        var c_plate = plate.c
        var out = RmPlatesshellsResult5()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_annular_inner_load(&c_plate, edge.rawValue, a, b, p, r, &out, &detail)
        try check(code, detail)
        return Result5(out)
    }

    /// Annular plate under a total force along the inner edge.
    ///
    /// C function: `rm_platesshells_annular_inner_load_f32`.
    public static func annularInnerLoad(plate: PlateF32, edge: Edge, a: Float, b: Float, p: Float, r: Float) throws -> Result5F32 {
        var c_plate = plate.c
        var out = RmPlatesshellsResult5_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_annular_inner_load_f32(&c_plate, edge.rawValue, a, b, p, r, &out, &detail)
        try check(code, detail)
        return Result5F32(out)
    }

    /// Circular plate under a central point force.
    ///
    /// C function: `rm_platesshells_circular_point`.
    public static func circularPoint(plate: Plate, edge: Edge, a: Double, p: Double, r: Double) throws -> Result5 {
        var c_plate = plate.c
        var out = RmPlatesshellsResult5()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_circular_point(&c_plate, edge.rawValue, a, p, r, &out, &detail)
        try check(code, detail)
        return Result5(out)
    }

    /// Circular plate under a central point force.
    ///
    /// C function: `rm_platesshells_circular_point_f32`.
    public static func circularPoint(plate: PlateF32, edge: Edge, a: Float, p: Float, r: Float) throws -> Result5F32 {
        var c_plate = plate.c
        var out = RmPlatesshellsResult5_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_circular_point_f32(&c_plate, edge.rawValue, a, p, r, &out, &detail)
        try check(code, detail)
        return Result5F32(out)
    }

    /// Circular plate under pressure on a central disk.
    ///
    /// C function: `rm_platesshells_circular_patch`.
    public static func circularPatch(plate: Plate, edge: Edge, a: Double, q: Double, c: Double, r: Double) throws -> Result5 {
        var c_plate = plate.c
        var out = RmPlatesshellsResult5()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_circular_patch(&c_plate, edge.rawValue, a, q, c, r, &out, &detail)
        try check(code, detail)
        return Result5(out)
    }

    /// Circular plate under pressure on a central disk.
    ///
    /// C function: `rm_platesshells_circular_patch_f32`.
    public static func circularPatch(plate: PlateF32, edge: Edge, a: Float, q: Float, c: Float, r: Float) throws -> Result5F32 {
        var c_plate = plate.c
        var out = RmPlatesshellsResult5_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_circular_patch_f32(&c_plate, edge.rawValue, a, q, c, r, &out, &detail)
        try check(code, detail)
        return Result5F32(out)
    }

    /// Cylinder edge bending; loads points to [m0, q0].
    ///
    /// C function: `rm_platesshells_cylinder_edge`.
    public static func cylinderEdge(plate: Plate, radius: Double, loads: [Double], x: Double) throws -> Result4 {
        var c_plate = plate.c
        try need(loads.count, 2, "loads")
        var out = RmPlatesshellsResult4()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_cylinder_edge(&c_plate, radius, loads, x, &out, &detail)
        try check(code, detail)
        return Result4(out)
    }

    /// Cylinder edge bending; loads points to [m0, q0].
    ///
    /// C function: `rm_platesshells_cylinder_edge_f32`.
    public static func cylinderEdge(plate: PlateF32, radius: Float, loads: [Float], x: Float) throws -> Result4F32 {
        var c_plate = plate.c
        try need(loads.count, 2, "loads")
        var out = RmPlatesshellsResult4_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_cylinder_edge_f32(&c_plate, radius, loads, x, &out, &detail)
        try check(code, detail)
        return Result4F32(out)
    }

    /// Spherical dome membrane forces under weight per shell area.
    ///
    /// C function: `rm_platesshells_spherical_dome_weight`.
    public static func sphericalDomeWeight(g: Double, radius: Double, phi: Double) throws -> Result2 {
        var out = RmPlatesshellsResult2()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_spherical_dome_weight(g, radius, phi, &out, &detail)
        try check(code, detail)
        return Result2(out)
    }

    /// Spherical dome membrane forces under weight per shell area.
    ///
    /// C function: `rm_platesshells_spherical_dome_weight_f32`.
    public static func sphericalDomeWeight(g: Float, radius: Float, phi: Float) throws -> Result2F32 {
        var out = RmPlatesshellsResult2_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_spherical_dome_weight_f32(g, radius, phi, &out, &detail)
        try check(code, detail)
        return Result2F32(out)
    }

    /// Spherical dome membrane forces under snow per horizontal area.
    ///
    /// C function: `rm_platesshells_spherical_dome_snow`.
    public static func sphericalDomeSnow(s: Double, radius: Double, phi: Double) throws -> Result2 {
        var out = RmPlatesshellsResult2()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_spherical_dome_snow(s, radius, phi, &out, &detail)
        try check(code, detail)
        return Result2(out)
    }

    /// Spherical dome membrane forces under snow per horizontal area.
    ///
    /// C function: `rm_platesshells_spherical_dome_snow_f32`.
    public static func sphericalDomeSnow(s: Float, radius: Float, phi: Float) throws -> Result2F32 {
        var out = RmPlatesshellsResult2_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_spherical_dome_snow_f32(s, radius, phi, &out, &detail)
        try check(code, detail)
        return Result2F32(out)
    }

    /// Conical roof membrane forces under weight per shell area.
    ///
    /// C function: `rm_platesshells_conical_roof_weight`.
    public static func conicalRoofWeight(g: Double, alpha: Double, s: Double) throws -> Result2 {
        var out = RmPlatesshellsResult2()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_conical_roof_weight(g, alpha, s, &out, &detail)
        try check(code, detail)
        return Result2(out)
    }

    /// Conical roof membrane forces under weight per shell area.
    ///
    /// C function: `rm_platesshells_conical_roof_weight_f32`.
    public static func conicalRoofWeight(g: Float, alpha: Float, s: Float) throws -> Result2F32 {
        var out = RmPlatesshellsResult2_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_conical_roof_weight_f32(g, alpha, s, &out, &detail)
        try check(code, detail)
        return Result2F32(out)
    }

    /// Rectangular plate, two opposite edges simply supported, uniform pressure (Levy series).
    ///
    /// C function: `rm_platesshells_levy_simply_supported`.
    public static func levySimplySupported(plate: Plate, size: [Double], q: Double, at: [Double], terms: Int = 41) throws -> ResultMoments {
        var c_plate = plate.c
        try need(size.count, 2, "size")
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultMoments()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_levy_simply_supported(&c_plate, size, q, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultMoments(out)
    }

    /// Rectangular plate, two opposite edges simply supported, uniform pressure (Levy series).
    ///
    /// C function: `rm_platesshells_levy_simply_supported_f32`.
    public static func levySimplySupported(plate: PlateF32, size: [Float], q: Float, at: [Float], terms: Int = 41) throws -> ResultMomentsF32 {
        var c_plate = plate.c
        try need(size.count, 2, "size")
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultMoments_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_levy_simply_supported_f32(&c_plate, size, q, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultMomentsF32(out)
    }

    /// Rectangular plate, two opposite edges simply supported and two clamped, uniform pressure.
    ///
    /// C function: `rm_platesshells_levy_clamped`.
    public static func levyClamped(plate: Plate, size: [Double], q: Double, at: [Double], terms: Int = 41) throws -> ResultMoments {
        var c_plate = plate.c
        try need(size.count, 2, "size")
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultMoments()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_levy_clamped(&c_plate, size, q, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultMoments(out)
    }

    /// Rectangular plate, two opposite edges simply supported and two clamped, uniform pressure.
    ///
    /// C function: `rm_platesshells_levy_clamped_f32`.
    public static func levyClamped(plate: PlateF32, size: [Float], q: Float, at: [Float], terms: Int = 41) throws -> ResultMomentsF32 {
        var c_plate = plate.c
        try need(size.count, 2, "size")
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultMoments_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_levy_clamped_f32(&c_plate, size, q, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultMomentsF32(out)
    }

    /// Membrane forces of a sphere under pressure.
    ///
    /// C function: `rm_platesshells_sphere_pressure`.
    public static func spherePressure(p: Double, radius: Double) throws -> Result2 {
        var out = RmPlatesshellsResult2()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_sphere_pressure(p, radius, &out, &detail)
        try check(code, detail)
        return Result2(out)
    }

    /// Membrane forces of a sphere under pressure.
    ///
    /// C function: `rm_platesshells_sphere_pressure_f32`.
    public static func spherePressure(p: Float, radius: Float) throws -> Result2F32 {
        var out = RmPlatesshellsResult2_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_sphere_pressure_f32(p, radius, &out, &detail)
        try check(code, detail)
        return Result2F32(out)
    }

    /// Membrane forces of a cylinder under pressure.
    ///
    /// C function: `rm_platesshells_cylinder_pressure`.
    public static func cylinderPressure(p: Double, radius: Double) throws -> Result2 {
        var out = RmPlatesshellsResult2()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_cylinder_pressure(p, radius, &out, &detail)
        try check(code, detail)
        return Result2(out)
    }

    /// Membrane forces of a cylinder under pressure.
    ///
    /// C function: `rm_platesshells_cylinder_pressure_f32`.
    public static func cylinderPressure(p: Float, radius: Float) throws -> Result2F32 {
        var out = RmPlatesshellsResult2_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_cylinder_pressure_f32(p, radius, &out, &detail)
        try check(code, detail)
        return Result2F32(out)
    }

    /// Membrane forces of a cone under pressure.
    ///
    /// C function: `rm_platesshells_cone_pressure`.
    public static func conePressure(p: Double, alpha: Double, r0: Double) throws -> Result2 {
        var out = RmPlatesshellsResult2()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_cone_pressure(p, alpha, r0, &out, &detail)
        try check(code, detail)
        return Result2(out)
    }

    /// Membrane forces of a cone under pressure.
    ///
    /// C function: `rm_platesshells_cone_pressure_f32`.
    public static func conePressure(p: Float, alpha: Float, r0: Float) throws -> Result2F32 {
        var out = RmPlatesshellsResult2_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_cone_pressure_f32(p, alpha, r0, &out, &detail)
        try check(code, detail)
        return Result2F32(out)
    }

    /// Membrane forces of an ellipsoid of revolution under pressure.
    ///
    /// C function: `rm_platesshells_ellipsoid_pressure`.
    public static func ellipsoidPressure(p: Double, a: Double, b: Double, phi: Double) throws -> Result2 {
        var out = RmPlatesshellsResult2()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_ellipsoid_pressure(p, a, b, phi, &out, &detail)
        try check(code, detail)
        return Result2(out)
    }

    /// Membrane forces of an ellipsoid of revolution under pressure.
    ///
    /// C function: `rm_platesshells_ellipsoid_pressure_f32`.
    public static func ellipsoidPressure(p: Float, a: Float, b: Float, phi: Float) throws -> Result2F32 {
        var out = RmPlatesshellsResult2_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_ellipsoid_pressure_f32(p, a, b, phi, &out, &detail)
        try check(code, detail)
        return Result2F32(out)
    }

    /// Membrane forces of a torus under pressure.
    ///
    /// C function: `rm_platesshells_torus_pressure`.
    public static func torusPressure(p: Double, a: Double, r0: Double, phi: Double) throws -> Result2 {
        var out = RmPlatesshellsResult2()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_torus_pressure(p, a, r0, phi, &out, &detail)
        try check(code, detail)
        return Result2(out)
    }

    /// Membrane forces of a torus under pressure.
    ///
    /// C function: `rm_platesshells_torus_pressure_f32`.
    public static func torusPressure(p: Float, a: Float, r0: Float, phi: Float) throws -> Result2F32 {
        var out = RmPlatesshellsResult2_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_torus_pressure_f32(p, a, r0, phi, &out, &detail)
        try check(code, detail)
        return Result2F32(out)
    }

    /// Simply supported rectangular plate under uniform pressure (Navier series).
    ///
    /// C function: `rm_platesshells_navier_uniform`.
    public static func navierUniform(plate: Plate, size: [Double], q: Double, at: [Double], terms: Int = 41) throws -> ResultMoments {
        var c_plate = plate.c
        try need(size.count, 2, "size")
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultMoments()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_navier_uniform(&c_plate, size, q, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultMoments(out)
    }

    /// Simply supported rectangular plate under uniform pressure (Navier series).
    ///
    /// C function: `rm_platesshells_navier_uniform_f32`.
    public static func navierUniform(plate: PlateF32, size: [Float], q: Float, at: [Float], terms: Int = 41) throws -> ResultMomentsF32 {
        var c_plate = plate.c
        try need(size.count, 2, "size")
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultMoments_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_navier_uniform_f32(&c_plate, size, q, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultMomentsF32(out)
    }

    /// Simply supported rectangular plate under pressure on a patch [xi, eta, u, v].
    ///
    /// C function: `rm_platesshells_navier_patch`.
    public static func navierPatch(plate: Plate, size: [Double], q: Double, patch: [Double], at: [Double], terms: Int = 41) throws -> ResultMoments {
        var c_plate = plate.c
        try need(size.count, 2, "size")
        try need(patch.count, 4, "patch")
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultMoments()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_navier_patch(&c_plate, size, q, patch, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultMoments(out)
    }

    /// Simply supported rectangular plate under pressure on a patch [xi, eta, u, v].
    ///
    /// C function: `rm_platesshells_navier_patch_f32`.
    public static func navierPatch(plate: PlateF32, size: [Float], q: Float, patch: [Float], at: [Float], terms: Int = 41) throws -> ResultMomentsF32 {
        var c_plate = plate.c
        try need(size.count, 2, "size")
        try need(patch.count, 4, "patch")
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultMoments_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_navier_patch_f32(&c_plate, size, q, patch, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultMomentsF32(out)
    }

    /// Simply supported rectangular plate under a point force at load.
    ///
    /// C function: `rm_platesshells_navier_point`.
    public static func navierPoint(plate: Plate, size: [Double], p: Double, load: [Double], at: [Double], terms: Int = 41) throws -> ResultMoments {
        var c_plate = plate.c
        try need(size.count, 2, "size")
        try need(load.count, 2, "load")
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultMoments()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_navier_point(&c_plate, size, p, load, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultMoments(out)
    }

    /// Simply supported rectangular plate under a point force at load.
    ///
    /// C function: `rm_platesshells_navier_point_f32`.
    public static func navierPoint(plate: PlateF32, size: [Float], p: Float, load: [Float], at: [Float], terms: Int = 41) throws -> ResultMomentsF32 {
        var c_plate = plate.c
        try need(size.count, 2, "size")
        try need(load.count, 2, "load")
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultMoments_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_navier_point_f32(&c_plate, size, p, load, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultMomentsF32(out)
    }

    /// `annular_uniform_edges`: edges points to two codes; inner/outer: 0 supported, 1 clamped, 2 guided, 3 free.
    ///
    /// C function: `rm_platesshells_annular_uniform_edges`.
    public static func annularUniformEdges(plate: Plate, edges: [AnnularEdge], a: Double, b: Double, q: Double, r: Double) throws -> Result5 {
        var c_plate = plate.c
        try need(edges.count, 2, "edges")
        let c_edges = edges.map(\.rawValue)
        var out = RmPlatesshellsResult5()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_annular_uniform_edges(&c_plate, c_edges, a, b, q, r, &out, &detail)
        try check(code, detail)
        return Result5(out)
    }

    /// `annular_uniform_edges`: edges points to two codes; inner/outer: 0 supported, 1 clamped, 2 guided, 3 free.
    ///
    /// C function: `rm_platesshells_annular_uniform_edges_f32`.
    public static func annularUniformEdges(plate: PlateF32, edges: [AnnularEdge], a: Float, b: Float, q: Float, r: Float) throws -> Result5F32 {
        var c_plate = plate.c
        try need(edges.count, 2, "edges")
        let c_edges = edges.map(\.rawValue)
        var out = RmPlatesshellsResult5_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_annular_uniform_edges_f32(&c_plate, c_edges, a, b, q, r, &out, &detail)
        try check(code, detail)
        return Result5F32(out)
    }

    /// `annular_ring`: edges points to two codes; inner/outer: 0 supported, 1 clamped, 2 guided, 3 free.
    ///
    /// C function: `rm_platesshells_annular_ring`.
    public static func annularRing(plate: Plate, edges: [AnnularEdge], a: Double, b: Double, p: Double, c: Double, r: Double) throws -> Result5 {
        var c_plate = plate.c
        try need(edges.count, 2, "edges")
        let c_edges = edges.map(\.rawValue)
        var out = RmPlatesshellsResult5()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_annular_ring(&c_plate, c_edges, a, b, p, c, r, &out, &detail)
        try check(code, detail)
        return Result5(out)
    }

    /// `annular_ring`: edges points to two codes; inner/outer: 0 supported, 1 clamped, 2 guided, 3 free.
    ///
    /// C function: `rm_platesshells_annular_ring_f32`.
    public static func annularRing(plate: PlateF32, edges: [AnnularEdge], a: Float, b: Float, p: Float, c: Float, r: Float) throws -> Result5F32 {
        var c_plate = plate.c
        try need(edges.count, 2, "edges")
        let c_edges = edges.map(\.rawValue)
        var out = RmPlatesshellsResult5_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_annular_ring_f32(&c_plate, c_edges, a, b, p, c, r, &out, &detail)
        try check(code, detail)
        return Result5F32(out)
    }

    /// `levy_edges_uniform`: edges points to two codes; lower/upper: 0 supported, 1 clamped, 2 free.
    ///
    /// C function: `rm_platesshells_levy_edges_uniform`.
    public static func levyEdgesUniform(plate: Plate, edges: [LevyEdge], size: [Double], q: Double, at: [Double], terms: Int = 41) throws -> ResultMoments {
        var c_plate = plate.c
        try need(edges.count, 2, "edges")
        let c_edges = edges.map(\.rawValue)
        try need(size.count, 2, "size")
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultMoments()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_levy_edges_uniform(&c_plate, c_edges, size, q, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultMoments(out)
    }

    /// `levy_edges_uniform`: edges points to two codes; lower/upper: 0 supported, 1 clamped, 2 free.
    ///
    /// C function: `rm_platesshells_levy_edges_uniform_f32`.
    public static func levyEdgesUniform(plate: PlateF32, edges: [LevyEdge], size: [Float], q: Float, at: [Float], terms: Int = 41) throws -> ResultMomentsF32 {
        var c_plate = plate.c
        try need(edges.count, 2, "edges")
        let c_edges = edges.map(\.rawValue)
        try need(size.count, 2, "size")
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultMoments_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_levy_edges_uniform_f32(&c_plate, c_edges, size, q, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultMomentsF32(out)
    }

    /// `levy_edges_hydrostatic`: edges points to two codes; lower/upper: 0 supported, 1 clamped, 2 free.
    ///
    /// C function: `rm_platesshells_levy_edges_hydrostatic`.
    public static func levyEdgesHydrostatic(plate: Plate, edges: [LevyEdge], size: [Double], q: [Double], at: [Double], terms: Int = 41) throws -> ResultMoments {
        var c_plate = plate.c
        try need(edges.count, 2, "edges")
        let c_edges = edges.map(\.rawValue)
        try need(size.count, 2, "size")
        try need(q.count, 2, "q")
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultMoments()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_levy_edges_hydrostatic(&c_plate, c_edges, size, q, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultMoments(out)
    }

    /// `levy_edges_hydrostatic`: edges points to two codes; lower/upper: 0 supported, 1 clamped, 2 free.
    ///
    /// C function: `rm_platesshells_levy_edges_hydrostatic_f32`.
    public static func levyEdgesHydrostatic(plate: PlateF32, edges: [LevyEdge], size: [Float], q: [Float], at: [Float], terms: Int = 41) throws -> ResultMomentsF32 {
        var c_plate = plate.c
        try need(edges.count, 2, "edges")
        let c_edges = edges.map(\.rawValue)
        try need(size.count, 2, "size")
        try need(q.count, 2, "q")
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultMoments_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_levy_edges_hydrostatic_f32(&c_plate, c_edges, size, q, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultMomentsF32(out)
    }

    /// `levy_edges_point`: edges points to two codes; lower/upper: 0 supported, 1 clamped, 2 free.
    ///
    /// C function: `rm_platesshells_levy_edges_point`.
    public static func levyEdgesPoint(plate: Plate, edges: [LevyEdge], size: [Double], p: Double, loadAt: [Double], at: [Double], terms: Int = 41) throws -> ResultMoments {
        var c_plate = plate.c
        try need(edges.count, 2, "edges")
        let c_edges = edges.map(\.rawValue)
        try need(size.count, 2, "size")
        try need(loadAt.count, 2, "load_at")
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultMoments()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_levy_edges_point(&c_plate, c_edges, size, p, loadAt, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultMoments(out)
    }

    /// `levy_edges_point`: edges points to two codes; lower/upper: 0 supported, 1 clamped, 2 free.
    ///
    /// C function: `rm_platesshells_levy_edges_point_f32`.
    public static func levyEdgesPoint(plate: PlateF32, edges: [LevyEdge], size: [Float], p: Float, loadAt: [Float], at: [Float], terms: Int = 41) throws -> ResultMomentsF32 {
        var c_plate = plate.c
        try need(edges.count, 2, "edges")
        let c_edges = edges.map(\.rawValue)
        try need(size.count, 2, "size")
        try need(loadAt.count, 2, "load_at")
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultMoments_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_levy_edges_point_f32(&c_plate, c_edges, size, p, loadAt, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultMomentsF32(out)
    }

    /// Circular plate under one off-centre force; at is [r, theta]; returns w, mr, mt, mrt.
    ///
    /// C function: `rm_platesshells_circular_offcentre`.
    public static func circularOffcentre(plate: Plate, edge: Edge, a: Double, p: Double, c: Double, at: [Double], terms: Int = 41) throws -> ResultOffcentre {
        var c_plate = plate.c
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultOffcentre()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_circular_offcentre(&c_plate, edge.rawValue, a, p, c, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultOffcentre(out)
    }

    /// Circular plate under one off-centre force; at is [r, theta]; returns w, mr, mt, mrt.
    ///
    /// C function: `rm_platesshells_circular_offcentre_f32`.
    public static func circularOffcentre(plate: PlateF32, edge: Edge, a: Float, p: Float, c: Float, at: [Float], terms: Int = 41) throws -> ResultOffcentreF32 {
        var c_plate = plate.c
        try need(at.count, 2, "at")
        var out = RmPlatesshellsResultOffcentre_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_circular_offcentre_f32(&c_plate, edge.rawValue, a, p, c, at, UInt32(clamping: terms), &out, &detail)
        try check(code, detail)
        return ResultOffcentreF32(out)
    }

    /// Uncertain `circular_uniform`: measured plate and inputs.
    ///
    /// C function: `rm_platesshells_circular_uniform_u`.
    public static func circularUniform(plate: MeasuredPlate, edge: Edge, a: Measured, q: Measured, r: Measured) throws -> Uncertain5 {
        var c_plate = plate.c
        var out = RmPlatesshellsUncertain5()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_circular_uniform_u(&c_plate, edge.rawValue, a.c, q.c, r.c, &out, &detail)
        try check(code, detail)
        return Uncertain5(out)
    }

    /// Uncertain `circular_uniform`: measured plate and inputs.
    ///
    /// C function: `rm_platesshells_circular_uniform_f32_u`.
    public static func circularUniform(plate: MeasuredPlateF32, edge: Edge, a: MeasuredF32, q: MeasuredF32, r: MeasuredF32) throws -> Uncertain5F32 {
        var c_plate = plate.c
        var out = RmPlatesshellsUncertain5_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_circular_uniform_f32_u(&c_plate, edge.rawValue, a.c, q.c, r.c, &out, &detail)
        try check(code, detail)
        return Uncertain5F32(out)
    }

    /// Uncertain `annular_uniform`.
    ///
    /// C function: `rm_platesshells_annular_uniform_u`.
    public static func annularUniform(plate: MeasuredPlate, edge: Edge, a: Measured, b: Measured, q: Measured, r: Measured) throws -> Uncertain5 {
        var c_plate = plate.c
        var out = RmPlatesshellsUncertain5()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_annular_uniform_u(&c_plate, edge.rawValue, a.c, b.c, q.c, r.c, &out, &detail)
        try check(code, detail)
        return Uncertain5(out)
    }

    /// Uncertain `annular_uniform`.
    ///
    /// C function: `rm_platesshells_annular_uniform_f32_u`.
    public static func annularUniform(plate: MeasuredPlateF32, edge: Edge, a: MeasuredF32, b: MeasuredF32, q: MeasuredF32, r: MeasuredF32) throws -> Uncertain5F32 {
        var c_plate = plate.c
        var out = RmPlatesshellsUncertain5_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_annular_uniform_f32_u(&c_plate, edge.rawValue, a.c, b.c, q.c, r.c, &out, &detail)
        try check(code, detail)
        return Uncertain5F32(out)
    }

    /// Uncertain `annular_inner_load`.
    ///
    /// C function: `rm_platesshells_annular_inner_load_u`.
    public static func annularInnerLoad(plate: MeasuredPlate, edge: Edge, a: Measured, b: Measured, p: Measured, r: Measured) throws -> Uncertain5 {
        var c_plate = plate.c
        var out = RmPlatesshellsUncertain5()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_annular_inner_load_u(&c_plate, edge.rawValue, a.c, b.c, p.c, r.c, &out, &detail)
        try check(code, detail)
        return Uncertain5(out)
    }

    /// Uncertain `annular_inner_load`.
    ///
    /// C function: `rm_platesshells_annular_inner_load_f32_u`.
    public static func annularInnerLoad(plate: MeasuredPlateF32, edge: Edge, a: MeasuredF32, b: MeasuredF32, p: MeasuredF32, r: MeasuredF32) throws -> Uncertain5F32 {
        var c_plate = plate.c
        var out = RmPlatesshellsUncertain5_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_annular_inner_load_f32_u(&c_plate, edge.rawValue, a.c, b.c, p.c, r.c, &out, &detail)
        try check(code, detail)
        return Uncertain5F32(out)
    }

    /// Uncertain `circular_point`.
    ///
    /// C function: `rm_platesshells_circular_point_u`.
    public static func circularPoint(plate: MeasuredPlate, edge: Edge, a: Measured, p: Measured, r: Measured) throws -> Uncertain5 {
        var c_plate = plate.c
        var out = RmPlatesshellsUncertain5()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_circular_point_u(&c_plate, edge.rawValue, a.c, p.c, r.c, &out, &detail)
        try check(code, detail)
        return Uncertain5(out)
    }

    /// Uncertain `circular_point`.
    ///
    /// C function: `rm_platesshells_circular_point_f32_u`.
    public static func circularPoint(plate: MeasuredPlateF32, edge: Edge, a: MeasuredF32, p: MeasuredF32, r: MeasuredF32) throws -> Uncertain5F32 {
        var c_plate = plate.c
        var out = RmPlatesshellsUncertain5_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_circular_point_f32_u(&c_plate, edge.rawValue, a.c, p.c, r.c, &out, &detail)
        try check(code, detail)
        return Uncertain5F32(out)
    }

    /// Uncertain `circular_patch`.
    ///
    /// C function: `rm_platesshells_circular_patch_u`.
    public static func circularPatch(plate: MeasuredPlate, edge: Edge, a: Measured, q: Measured, c: Measured, r: Measured) throws -> Uncertain5 {
        var c_plate = plate.c
        var out = RmPlatesshellsUncertain5()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_circular_patch_u(&c_plate, edge.rawValue, a.c, q.c, c.c, r.c, &out, &detail)
        try check(code, detail)
        return Uncertain5(out)
    }

    /// Uncertain `circular_patch`.
    ///
    /// C function: `rm_platesshells_circular_patch_f32_u`.
    public static func circularPatch(plate: MeasuredPlateF32, edge: Edge, a: MeasuredF32, q: MeasuredF32, c: MeasuredF32, r: MeasuredF32) throws -> Uncertain5F32 {
        var c_plate = plate.c
        var out = RmPlatesshellsUncertain5_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_circular_patch_f32_u(&c_plate, edge.rawValue, a.c, q.c, c.c, r.c, &out, &detail)
        try check(code, detail)
        return Uncertain5F32(out)
    }

    /// Uncertain `spherical_dome_weight`.
    ///
    /// C function: `rm_platesshells_spherical_dome_weight_u`.
    public static func sphericalDomeWeight(g: Measured, radius: Measured, phi: Measured) throws -> Uncertain2 {
        var out = RmPlatesshellsUncertain2()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_spherical_dome_weight_u(g.c, radius.c, phi.c, &out, &detail)
        try check(code, detail)
        return Uncertain2(out)
    }

    /// Uncertain `spherical_dome_weight`.
    ///
    /// C function: `rm_platesshells_spherical_dome_weight_f32_u`.
    public static func sphericalDomeWeight(g: MeasuredF32, radius: MeasuredF32, phi: MeasuredF32) throws -> Uncertain2F32 {
        var out = RmPlatesshellsUncertain2_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_spherical_dome_weight_f32_u(g.c, radius.c, phi.c, &out, &detail)
        try check(code, detail)
        return Uncertain2F32(out)
    }

    /// Uncertain `spherical_dome_snow`.
    ///
    /// C function: `rm_platesshells_spherical_dome_snow_u`.
    public static func sphericalDomeSnow(s: Measured, radius: Measured, phi: Measured) throws -> Uncertain2 {
        var out = RmPlatesshellsUncertain2()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_spherical_dome_snow_u(s.c, radius.c, phi.c, &out, &detail)
        try check(code, detail)
        return Uncertain2(out)
    }

    /// Uncertain `spherical_dome_snow`.
    ///
    /// C function: `rm_platesshells_spherical_dome_snow_f32_u`.
    public static func sphericalDomeSnow(s: MeasuredF32, radius: MeasuredF32, phi: MeasuredF32) throws -> Uncertain2F32 {
        var out = RmPlatesshellsUncertain2_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_spherical_dome_snow_f32_u(s.c, radius.c, phi.c, &out, &detail)
        try check(code, detail)
        return Uncertain2F32(out)
    }

    /// Uncertain `conical_roof_weight`.
    ///
    /// C function: `rm_platesshells_conical_roof_weight_u`.
    public static func conicalRoofWeight(g: Measured, alpha: Measured, s: Measured) throws -> Uncertain2 {
        var out = RmPlatesshellsUncertain2()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_conical_roof_weight_u(g.c, alpha.c, s.c, &out, &detail)
        try check(code, detail)
        return Uncertain2(out)
    }

    /// Uncertain `conical_roof_weight`.
    ///
    /// C function: `rm_platesshells_conical_roof_weight_f32_u`.
    public static func conicalRoofWeight(g: MeasuredF32, alpha: MeasuredF32, s: MeasuredF32) throws -> Uncertain2F32 {
        var out = RmPlatesshellsUncertain2_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_conical_roof_weight_f32_u(g.c, alpha.c, s.c, &out, &detail)
        try check(code, detail)
        return Uncertain2F32(out)
    }

    /// Uncertain `sphere_pressure`.
    ///
    /// C function: `rm_platesshells_sphere_pressure_u`.
    public static func spherePressure(p: Measured, radius: Measured) throws -> Uncertain2 {
        var out = RmPlatesshellsUncertain2()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_sphere_pressure_u(p.c, radius.c, &out, &detail)
        try check(code, detail)
        return Uncertain2(out)
    }

    /// Uncertain `sphere_pressure`.
    ///
    /// C function: `rm_platesshells_sphere_pressure_f32_u`.
    public static func spherePressure(p: MeasuredF32, radius: MeasuredF32) throws -> Uncertain2F32 {
        var out = RmPlatesshellsUncertain2_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_sphere_pressure_f32_u(p.c, radius.c, &out, &detail)
        try check(code, detail)
        return Uncertain2F32(out)
    }

    /// Uncertain `cylinder_pressure`.
    ///
    /// C function: `rm_platesshells_cylinder_pressure_u`.
    public static func cylinderPressure(p: Measured, radius: Measured) throws -> Uncertain2 {
        var out = RmPlatesshellsUncertain2()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_cylinder_pressure_u(p.c, radius.c, &out, &detail)
        try check(code, detail)
        return Uncertain2(out)
    }

    /// Uncertain `cylinder_pressure`.
    ///
    /// C function: `rm_platesshells_cylinder_pressure_f32_u`.
    public static func cylinderPressure(p: MeasuredF32, radius: MeasuredF32) throws -> Uncertain2F32 {
        var out = RmPlatesshellsUncertain2_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_cylinder_pressure_f32_u(p.c, radius.c, &out, &detail)
        try check(code, detail)
        return Uncertain2F32(out)
    }

    /// Uncertain `cone_pressure`.
    ///
    /// C function: `rm_platesshells_cone_pressure_u`.
    public static func conePressure(p: Measured, alpha: Measured, r0: Measured) throws -> Uncertain2 {
        var out = RmPlatesshellsUncertain2()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_cone_pressure_u(p.c, alpha.c, r0.c, &out, &detail)
        try check(code, detail)
        return Uncertain2(out)
    }

    /// Uncertain `cone_pressure`.
    ///
    /// C function: `rm_platesshells_cone_pressure_f32_u`.
    public static func conePressure(p: MeasuredF32, alpha: MeasuredF32, r0: MeasuredF32) throws -> Uncertain2F32 {
        var out = RmPlatesshellsUncertain2_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_cone_pressure_f32_u(p.c, alpha.c, r0.c, &out, &detail)
        try check(code, detail)
        return Uncertain2F32(out)
    }

    /// Uncertain `ellipsoid_pressure`.
    ///
    /// C function: `rm_platesshells_ellipsoid_pressure_u`.
    public static func ellipsoidPressure(p: Measured, a: Measured, b: Measured, phi: Measured) throws -> Uncertain2 {
        var out = RmPlatesshellsUncertain2()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_ellipsoid_pressure_u(p.c, a.c, b.c, phi.c, &out, &detail)
        try check(code, detail)
        return Uncertain2(out)
    }

    /// Uncertain `ellipsoid_pressure`.
    ///
    /// C function: `rm_platesshells_ellipsoid_pressure_f32_u`.
    public static func ellipsoidPressure(p: MeasuredF32, a: MeasuredF32, b: MeasuredF32, phi: MeasuredF32) throws -> Uncertain2F32 {
        var out = RmPlatesshellsUncertain2_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_ellipsoid_pressure_f32_u(p.c, a.c, b.c, phi.c, &out, &detail)
        try check(code, detail)
        return Uncertain2F32(out)
    }

    /// Uncertain `torus_pressure`.
    ///
    /// C function: `rm_platesshells_torus_pressure_u`.
    public static func torusPressure(p: Measured, a: Measured, r0: Measured, phi: Measured) throws -> Uncertain2 {
        var out = RmPlatesshellsUncertain2()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_torus_pressure_u(p.c, a.c, r0.c, phi.c, &out, &detail)
        try check(code, detail)
        return Uncertain2(out)
    }

    /// Uncertain `torus_pressure`.
    ///
    /// C function: `rm_platesshells_torus_pressure_f32_u`.
    public static func torusPressure(p: MeasuredF32, a: MeasuredF32, r0: MeasuredF32, phi: MeasuredF32) throws -> Uncertain2F32 {
        var out = RmPlatesshellsUncertain2_f32()
        var detail = RmPlatesshellsErrorDetail()
        let code = rm_platesshells_torus_pressure_f32_u(p.c, a.c, r0.c, phi.c, &out, &detail)
        try check(code, detail)
        return Uncertain2F32(out)
    }

    /// Propagation form of `circular_uniform`. 6 inputs, 5 outputs.
    ///
    /// C function: `rm_platesshells_circular_uniform_propagate`.
    public static func circularUniformPropagate(edge: Edge, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> Propagation {
        try propagate(inputs: 6, outputs: 5, value: value, stdDev: stdDev, corr: corr) { v, s, c, ov, os, on, og, d in
            rm_platesshells_circular_uniform_propagate(edge.rawValue, v, s, c, ov, os, on, og, d)
        }
    }

    /// Propagation form of `annular_uniform`. 7 inputs, 5 outputs.
    ///
    /// C function: `rm_platesshells_annular_uniform_propagate`.
    public static func annularUniformPropagate(edge: Edge, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> Propagation {
        try propagate(inputs: 7, outputs: 5, value: value, stdDev: stdDev, corr: corr) { v, s, c, ov, os, on, og, d in
            rm_platesshells_annular_uniform_propagate(edge.rawValue, v, s, c, ov, os, on, og, d)
        }
    }

    /// Propagation form of `annular_inner_load`. 7 inputs, 5 outputs.
    ///
    /// C function: `rm_platesshells_annular_inner_load_propagate`.
    public static func annularInnerLoadPropagate(edge: Edge, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> Propagation {
        try propagate(inputs: 7, outputs: 5, value: value, stdDev: stdDev, corr: corr) { v, s, c, ov, os, on, og, d in
            rm_platesshells_annular_inner_load_propagate(edge.rawValue, v, s, c, ov, os, on, og, d)
        }
    }

    /// Propagation form of `circular_point`. 6 inputs, 5 outputs.
    ///
    /// C function: `rm_platesshells_circular_point_propagate`.
    public static func circularPointPropagate(edge: Edge, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> Propagation {
        try propagate(inputs: 6, outputs: 5, value: value, stdDev: stdDev, corr: corr) { v, s, c, ov, os, on, og, d in
            rm_platesshells_circular_point_propagate(edge.rawValue, v, s, c, ov, os, on, og, d)
        }
    }

    /// Propagation form of `circular_patch`. 7 inputs, 5 outputs.
    ///
    /// C function: `rm_platesshells_circular_patch_propagate`.
    public static func circularPatchPropagate(edge: Edge, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> Propagation {
        try propagate(inputs: 7, outputs: 5, value: value, stdDev: stdDev, corr: corr) { v, s, c, ov, os, on, og, d in
            rm_platesshells_circular_patch_propagate(edge.rawValue, v, s, c, ov, os, on, og, d)
        }
    }

    /// Propagation form of `spherical_dome_weight`. 3 inputs, 2 outputs.
    ///
    /// C function: `rm_platesshells_spherical_dome_weight_propagate`.
    public static func sphericalDomeWeightPropagate(value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> Propagation {
        try propagate(inputs: 3, outputs: 2, value: value, stdDev: stdDev, corr: corr) { v, s, c, ov, os, on, og, d in
            rm_platesshells_spherical_dome_weight_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Propagation form of `spherical_dome_snow`. 3 inputs, 2 outputs.
    ///
    /// C function: `rm_platesshells_spherical_dome_snow_propagate`.
    public static func sphericalDomeSnowPropagate(value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> Propagation {
        try propagate(inputs: 3, outputs: 2, value: value, stdDev: stdDev, corr: corr) { v, s, c, ov, os, on, og, d in
            rm_platesshells_spherical_dome_snow_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Propagation form of `conical_roof_weight`. 3 inputs, 2 outputs.
    ///
    /// C function: `rm_platesshells_conical_roof_weight_propagate`.
    public static func conicalRoofWeightPropagate(value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> Propagation {
        try propagate(inputs: 3, outputs: 2, value: value, stdDev: stdDev, corr: corr) { v, s, c, ov, os, on, og, d in
            rm_platesshells_conical_roof_weight_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Propagation form of `sphere_pressure`. 2 inputs, 2 outputs.
    ///
    /// C function: `rm_platesshells_sphere_pressure_propagate`.
    public static func spherePressurePropagate(value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> Propagation {
        try propagate(inputs: 2, outputs: 2, value: value, stdDev: stdDev, corr: corr) { v, s, c, ov, os, on, og, d in
            rm_platesshells_sphere_pressure_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Propagation form of `cylinder_pressure`. 2 inputs, 2 outputs.
    ///
    /// C function: `rm_platesshells_cylinder_pressure_propagate`.
    public static func cylinderPressurePropagate(value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> Propagation {
        try propagate(inputs: 2, outputs: 2, value: value, stdDev: stdDev, corr: corr) { v, s, c, ov, os, on, og, d in
            rm_platesshells_cylinder_pressure_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Propagation form of `cone_pressure`. 3 inputs, 2 outputs.
    ///
    /// C function: `rm_platesshells_cone_pressure_propagate`.
    public static func conePressurePropagate(value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> Propagation {
        try propagate(inputs: 3, outputs: 2, value: value, stdDev: stdDev, corr: corr) { v, s, c, ov, os, on, og, d in
            rm_platesshells_cone_pressure_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Propagation form of `ellipsoid_pressure`. 4 inputs, 2 outputs.
    ///
    /// C function: `rm_platesshells_ellipsoid_pressure_propagate`.
    public static func ellipsoidPressurePropagate(value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> Propagation {
        try propagate(inputs: 4, outputs: 2, value: value, stdDev: stdDev, corr: corr) { v, s, c, ov, os, on, og, d in
            rm_platesshells_ellipsoid_pressure_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Propagation form of `torus_pressure`. 4 inputs, 2 outputs.
    ///
    /// C function: `rm_platesshells_torus_pressure_propagate`.
    public static func torusPressurePropagate(value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> Propagation {
        try propagate(inputs: 4, outputs: 2, value: value, stdDev: stdDev, corr: corr) { v, s, c, ov, os, on, og, d in
            rm_platesshells_torus_pressure_propagate(v, s, c, ov, os, on, og, d)
        }
    }
}
