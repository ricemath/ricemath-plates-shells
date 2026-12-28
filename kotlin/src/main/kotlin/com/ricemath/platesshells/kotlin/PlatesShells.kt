// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Copyright (c) 2026 Kevin J. Rice

package com.ricemath.platesshells.kotlin

import com.ricemath.platesshells.PlatesShells as JavaPlatesShells

/** Plate and shell calculations over the Java package. */
object PlatesShells {
    /**
     * Calculates annular uniform edges.
     *
     * C function: `rm_platesshells_annular_uniform_edges`
     * @param plate input; see the user page for units and edge order
     * @param edges input; see the user page for units and edge order
     * @param a input; see the user page for units and edge order
     * @param b input; see the user page for units and edge order
     * @param q input; see the user page for units and edge order
     * @param r input; see the user page for units and edge order
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun annularUniformEdges(plate: Plate, edges: Array<AnnularEdge>, a: Double, b: Double, q: Double, r: Double): Result5 =
        JavaPlatesShells.annularUniformEdges(plate.toJava(), edges, a, b, q, r).toKotlin()

    /**
     * Calculates annular uniform edges.
     *
     * C function: `rm_platesshells_annular_uniform_edges_f32`
     * @param plate input; see the user page for units and edge order
     * @param edges input; see the user page for units and edge order
     * @param a input; see the user page for units and edge order
     * @param b input; see the user page for units and edge order
     * @param q input; see the user page for units and edge order
     * @param r input; see the user page for units and edge order
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun annularUniformEdges(plate: PlateF32, edges: Array<AnnularEdge>, a: Float, b: Float, q: Float, r: Float): Result5F32 =
        JavaPlatesShells.annularUniformEdges(plate.toJava(), edges, a, b, q, r).toKotlin()

    /**
     * Calculates annular ring.
     *
     * C function: `rm_platesshells_annular_ring`
     * @param plate input; see the user page for units and edge order
     * @param edges input; see the user page for units and edge order
     * @param a input; see the user page for units and edge order
     * @param b input; see the user page for units and edge order
     * @param p input; see the user page for units and edge order
     * @param c input; see the user page for units and edge order
     * @param r input; see the user page for units and edge order
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun annularRing(plate: Plate, edges: Array<AnnularEdge>, a: Double, b: Double, p: Double, c: Double, r: Double): Result5 =
        JavaPlatesShells.annularRing(plate.toJava(), edges, a, b, p, c, r).toKotlin()

    /**
     * Calculates annular ring.
     *
     * C function: `rm_platesshells_annular_ring_f32`
     * @param plate input; see the user page for units and edge order
     * @param edges input; see the user page for units and edge order
     * @param a input; see the user page for units and edge order
     * @param b input; see the user page for units and edge order
     * @param p input; see the user page for units and edge order
     * @param c input; see the user page for units and edge order
     * @param r input; see the user page for units and edge order
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun annularRing(plate: PlateF32, edges: Array<AnnularEdge>, a: Float, b: Float, p: Float, c: Float, r: Float): Result5F32 =
        JavaPlatesShells.annularRing(plate.toJava(), edges, a, b, p, c, r).toKotlin()

    /**
     * Calculates levy edges uniform.
     *
     * C function: `rm_platesshells_levy_edges_uniform`
     * @param plate input; see the user page for units and edge order
     * @param edges input; see the user page for units and edge order
     * @param size input; see the user page for units and edge order
     * @param q input; see the user page for units and edge order
     * @param at input; see the user page for units and edge order
     * @param terms input; see the user page for units and edge order
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun levyEdgesUniform(plate: Plate, edges: Array<LevyEdge>, size: DoubleArray, q: Double, at: DoubleArray, terms: Int = 41): ResultMoments =
        JavaPlatesShells.levyEdgesUniform(plate.toJava(), edges, size, q, at, terms).toKotlin()

    /**
     * Calculates levy edges uniform.
     *
     * C function: `rm_platesshells_levy_edges_uniform_f32`
     * @param plate input; see the user page for units and edge order
     * @param edges input; see the user page for units and edge order
     * @param size input; see the user page for units and edge order
     * @param q input; see the user page for units and edge order
     * @param at input; see the user page for units and edge order
     * @param terms input; see the user page for units and edge order
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun levyEdgesUniform(plate: PlateF32, edges: Array<LevyEdge>, size: FloatArray, q: Float, at: FloatArray, terms: Int = 41): ResultMomentsF32 =
        JavaPlatesShells.levyEdgesUniform(plate.toJava(), edges, size, q, at, terms).toKotlin()

    /**
     * Calculates levy edges hydrostatic.
     *
     * C function: `rm_platesshells_levy_edges_hydrostatic`
     * @param plate input; see the user page for units and edge order
     * @param edges input; see the user page for units and edge order
     * @param size input; see the user page for units and edge order
     * @param q input; see the user page for units and edge order
     * @param at input; see the user page for units and edge order
     * @param terms input; see the user page for units and edge order
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun levyEdgesHydrostatic(plate: Plate, edges: Array<LevyEdge>, size: DoubleArray, q: DoubleArray, at: DoubleArray, terms: Int = 41): ResultMoments =
        JavaPlatesShells.levyEdgesHydrostatic(plate.toJava(), edges, size, q, at, terms).toKotlin()

    /**
     * Calculates levy edges hydrostatic.
     *
     * C function: `rm_platesshells_levy_edges_hydrostatic_f32`
     * @param plate input; see the user page for units and edge order
     * @param edges input; see the user page for units and edge order
     * @param size input; see the user page for units and edge order
     * @param q input; see the user page for units and edge order
     * @param at input; see the user page for units and edge order
     * @param terms input; see the user page for units and edge order
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun levyEdgesHydrostatic(plate: PlateF32, edges: Array<LevyEdge>, size: FloatArray, q: FloatArray, at: FloatArray, terms: Int = 41): ResultMomentsF32 =
        JavaPlatesShells.levyEdgesHydrostatic(plate.toJava(), edges, size, q, at, terms).toKotlin()

    /**
     * Calculates levy edges point.
     *
     * C function: `rm_platesshells_levy_edges_point`
     * @param plate input; see the user page for units and edge order
     * @param edges input; see the user page for units and edge order
     * @param size input; see the user page for units and edge order
     * @param p input; see the user page for units and edge order
     * @param loadAt input; see the user page for units and edge order
     * @param at input; see the user page for units and edge order
     * @param terms input; see the user page for units and edge order
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun levyEdgesPoint(plate: Plate, edges: Array<LevyEdge>, size: DoubleArray, p: Double, loadAt: DoubleArray, at: DoubleArray, terms: Int = 41): ResultMoments =
        JavaPlatesShells.levyEdgesPoint(plate.toJava(), edges, size, p, loadAt, at, terms).toKotlin()

    /**
     * Calculates levy edges point.
     *
     * C function: `rm_platesshells_levy_edges_point_f32`
     * @param plate input; see the user page for units and edge order
     * @param edges input; see the user page for units and edge order
     * @param size input; see the user page for units and edge order
     * @param p input; see the user page for units and edge order
     * @param loadAt input; see the user page for units and edge order
     * @param at input; see the user page for units and edge order
     * @param terms input; see the user page for units and edge order
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun levyEdgesPoint(plate: PlateF32, edges: Array<LevyEdge>, size: FloatArray, p: Float, loadAt: FloatArray, at: FloatArray, terms: Int = 41): ResultMomentsF32 =
        JavaPlatesShells.levyEdgesPoint(plate.toJava(), edges, size, p, loadAt, at, terms).toKotlin()

    /**
     * Calculates circular uniform.
     *
     * C function: `rm_platesshells_circular_uniform`
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param q q input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun circularUniform(plate: Plate, edge: Edge, a: Double, q: Double, r: Double): Result5 =
        JavaPlatesShells.circularUniform(plate.toJava(), edge, a, q, r).toKotlin()

    /**
     * Calculates circular uniform.
     *
     * C function: `rm_platesshells_circular_uniform_f32`
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param q q input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun circularUniform(plate: PlateF32, edge: Edge, a: Float, q: Float, r: Float): Result5F32 =
        JavaPlatesShells.circularUniform(plate.toJava(), edge, a, q, r).toKotlin()

    /**
     * Calculates annular uniform.
     *
     * C function: `rm_platesshells_annular_uniform`
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param b b input; see the user page for units
     * @param q q input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun annularUniform(plate: Plate, edge: Edge, a: Double, b: Double, q: Double, r: Double): Result5 =
        JavaPlatesShells.annularUniform(plate.toJava(), edge, a, b, q, r).toKotlin()

    /**
     * Calculates annular uniform.
     *
     * C function: `rm_platesshells_annular_uniform_f32`
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param b b input; see the user page for units
     * @param q q input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun annularUniform(plate: PlateF32, edge: Edge, a: Float, b: Float, q: Float, r: Float): Result5F32 =
        JavaPlatesShells.annularUniform(plate.toJava(), edge, a, b, q, r).toKotlin()

    /**
     * Calculates annular inner load.
     *
     * C function: `rm_platesshells_annular_inner_load`
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param b b input; see the user page for units
     * @param p p input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun annularInnerLoad(plate: Plate, edge: Edge, a: Double, b: Double, p: Double, r: Double): Result5 =
        JavaPlatesShells.annularInnerLoad(plate.toJava(), edge, a, b, p, r).toKotlin()

    /**
     * Calculates annular inner load.
     *
     * C function: `rm_platesshells_annular_inner_load_f32`
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param b b input; see the user page for units
     * @param p p input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun annularInnerLoad(plate: PlateF32, edge: Edge, a: Float, b: Float, p: Float, r: Float): Result5F32 =
        JavaPlatesShells.annularInnerLoad(plate.toJava(), edge, a, b, p, r).toKotlin()

    /**
     * Calculates circular point.
     *
     * C function: `rm_platesshells_circular_point`
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param p p input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun circularPoint(plate: Plate, edge: Edge, a: Double, p: Double, r: Double): Result5 =
        JavaPlatesShells.circularPoint(plate.toJava(), edge, a, p, r).toKotlin()

    /**
     * Calculates circular point.
     *
     * C function: `rm_platesshells_circular_point_f32`
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param p p input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun circularPoint(plate: PlateF32, edge: Edge, a: Float, p: Float, r: Float): Result5F32 =
        JavaPlatesShells.circularPoint(plate.toJava(), edge, a, p, r).toKotlin()

    /**
     * Calculates circular patch.
     *
     * C function: `rm_platesshells_circular_patch`
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param q q input; see the user page for units
     * @param c c input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun circularPatch(plate: Plate, edge: Edge, a: Double, q: Double, c: Double, r: Double): Result5 =
        JavaPlatesShells.circularPatch(plate.toJava(), edge, a, q, c, r).toKotlin()

    /**
     * Calculates circular patch.
     *
     * C function: `rm_platesshells_circular_patch_f32`
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param q q input; see the user page for units
     * @param c c input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun circularPatch(plate: PlateF32, edge: Edge, a: Float, q: Float, c: Float, r: Float): Result5F32 =
        JavaPlatesShells.circularPatch(plate.toJava(), edge, a, q, c, r).toKotlin()

    /**
     * Calculates cylinder edge.
     *
     * C function: `rm_platesshells_cylinder_edge`
     * @param plate plate input; see the user page for units
     * @param radius radius input; see the user page for units
     * @param loads loads input; see the user page for units
     * @param x x input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun cylinderEdge(plate: Plate, radius: Double, loads: DoubleArray, x: Double): Result4 =
        JavaPlatesShells.cylinderEdge(plate.toJava(), radius, loads, x).toKotlin()

    /**
     * Calculates cylinder edge.
     *
     * C function: `rm_platesshells_cylinder_edge_f32`
     * @param plate plate input; see the user page for units
     * @param radius radius input; see the user page for units
     * @param loads loads input; see the user page for units
     * @param x x input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun cylinderEdge(plate: PlateF32, radius: Float, loads: FloatArray, x: Float): Result4F32 =
        JavaPlatesShells.cylinderEdge(plate.toJava(), radius, loads, x).toKotlin()

    /**
     * Calculates spherical dome weight.
     *
     * C function: `rm_platesshells_spherical_dome_weight`
     * @param g g input; see the user page for units
     * @param radius radius input; see the user page for units
     * @param phi phi input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun sphericalDomeWeight(g: Double, radius: Double, phi: Double): Result2 =
        JavaPlatesShells.sphericalDomeWeight(g, radius, phi).toKotlin()

    /**
     * Calculates spherical dome weight.
     *
     * C function: `rm_platesshells_spherical_dome_weight_f32`
     * @param g g input; see the user page for units
     * @param radius radius input; see the user page for units
     * @param phi phi input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun sphericalDomeWeight(g: Float, radius: Float, phi: Float): Result2F32 =
        JavaPlatesShells.sphericalDomeWeight(g, radius, phi).toKotlin()

    /**
     * Calculates spherical dome snow.
     *
     * C function: `rm_platesshells_spherical_dome_snow`
     * @param s s input; see the user page for units
     * @param radius radius input; see the user page for units
     * @param phi phi input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun sphericalDomeSnow(s: Double, radius: Double, phi: Double): Result2 =
        JavaPlatesShells.sphericalDomeSnow(s, radius, phi).toKotlin()

    /**
     * Calculates spherical dome snow.
     *
     * C function: `rm_platesshells_spherical_dome_snow_f32`
     * @param s s input; see the user page for units
     * @param radius radius input; see the user page for units
     * @param phi phi input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun sphericalDomeSnow(s: Float, radius: Float, phi: Float): Result2F32 =
        JavaPlatesShells.sphericalDomeSnow(s, radius, phi).toKotlin()

    /**
     * Calculates conical roof weight.
     *
     * C function: `rm_platesshells_conical_roof_weight`
     * @param g g input; see the user page for units
     * @param alpha alpha input; see the user page for units
     * @param s s input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun conicalRoofWeight(g: Double, alpha: Double, s: Double): Result2 =
        JavaPlatesShells.conicalRoofWeight(g, alpha, s).toKotlin()

    /**
     * Calculates conical roof weight.
     *
     * C function: `rm_platesshells_conical_roof_weight_f32`
     * @param g g input; see the user page for units
     * @param alpha alpha input; see the user page for units
     * @param s s input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun conicalRoofWeight(g: Float, alpha: Float, s: Float): Result2F32 =
        JavaPlatesShells.conicalRoofWeight(g, alpha, s).toKotlin()

    /**
     * Calculates levy simply supported.
     *
     * C function: `rm_platesshells_levy_simply_supported`
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param q q input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun levySimplySupported(plate: Plate, size: DoubleArray, q: Double, at: DoubleArray, terms: Int = 41): ResultMoments =
        JavaPlatesShells.levySimplySupported(plate.toJava(), size, q, at, terms).toKotlin()

    /**
     * Calculates levy simply supported.
     *
     * C function: `rm_platesshells_levy_simply_supported_f32`
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param q q input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun levySimplySupported(plate: PlateF32, size: FloatArray, q: Float, at: FloatArray, terms: Int = 41): ResultMomentsF32 =
        JavaPlatesShells.levySimplySupported(plate.toJava(), size, q, at, terms).toKotlin()

    /**
     * Calculates levy clamped.
     *
     * C function: `rm_platesshells_levy_clamped`
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param q q input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun levyClamped(plate: Plate, size: DoubleArray, q: Double, at: DoubleArray, terms: Int = 41): ResultMoments =
        JavaPlatesShells.levyClamped(plate.toJava(), size, q, at, terms).toKotlin()

    /**
     * Calculates levy clamped.
     *
     * C function: `rm_platesshells_levy_clamped_f32`
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param q q input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun levyClamped(plate: PlateF32, size: FloatArray, q: Float, at: FloatArray, terms: Int = 41): ResultMomentsF32 =
        JavaPlatesShells.levyClamped(plate.toJava(), size, q, at, terms).toKotlin()

    /**
     * Calculates the circular plate under one off-centre force; at is [r, theta].
     *
     * C function: `rm_platesshells_circular_offcentre`
     * @param plate plate input; see the user page for units
     * @param edge edge condition
     * @param a plate radius
     * @param p force
     * @param c radius of the force
     * @param at point [r, theta]
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components w, mr, mt, mrt
     * @throws PlatesException if the C library rejects an input
     */
    fun circularOffcentre(plate: Plate, edge: Edge, a: Double, p: Double, c: Double, at: DoubleArray, terms: Int = 41): ResultOffcentre =
        JavaPlatesShells.circularOffcentre(plate.toJava(), edge, a, p, c, at, terms).toKotlin()

    /**
     * Calculates the circular plate under one off-centre force; at is [r, theta].
     *
     * C function: `rm_platesshells_circular_offcentre_f32`
     * @param plate plate input; see the user page for units
     * @param edge edge condition
     * @param a plate radius
     * @param p force
     * @param c radius of the force
     * @param at point [r, theta]
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components w, mr, mt, mrt
     * @throws PlatesException if the C library rejects an input
     */
    fun circularOffcentre(plate: PlateF32, edge: Edge, a: Float, p: Float, c: Float, at: FloatArray, terms: Int = 41): ResultOffcentreF32 =
        JavaPlatesShells.circularOffcentre(plate.toJava(), edge, a, p, c, at, terms).toKotlin()

    /**
     * Calculates sphere pressure.
     *
     * C function: `rm_platesshells_sphere_pressure`
     * @param p p input; see the user page for units
     * @param radius radius input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun spherePressure(p: Double, radius: Double): Result2 =
        JavaPlatesShells.spherePressure(p, radius).toKotlin()

    /**
     * Calculates sphere pressure.
     *
     * C function: `rm_platesshells_sphere_pressure_f32`
     * @param p p input; see the user page for units
     * @param radius radius input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun spherePressure(p: Float, radius: Float): Result2F32 =
        JavaPlatesShells.spherePressure(p, radius).toKotlin()

    /**
     * Calculates cylinder pressure.
     *
     * C function: `rm_platesshells_cylinder_pressure`
     * @param p p input; see the user page for units
     * @param radius radius input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun cylinderPressure(p: Double, radius: Double): Result2 =
        JavaPlatesShells.cylinderPressure(p, radius).toKotlin()

    /**
     * Calculates cylinder pressure.
     *
     * C function: `rm_platesshells_cylinder_pressure_f32`
     * @param p p input; see the user page for units
     * @param radius radius input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun cylinderPressure(p: Float, radius: Float): Result2F32 =
        JavaPlatesShells.cylinderPressure(p, radius).toKotlin()

    /**
     * Calculates cone pressure.
     *
     * C function: `rm_platesshells_cone_pressure`
     * @param p p input; see the user page for units
     * @param alpha alpha input; see the user page for units
     * @param r0 r0 input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun conePressure(p: Double, alpha: Double, r0: Double): Result2 =
        JavaPlatesShells.conePressure(p, alpha, r0).toKotlin()

    /**
     * Calculates cone pressure.
     *
     * C function: `rm_platesshells_cone_pressure_f32`
     * @param p p input; see the user page for units
     * @param alpha alpha input; see the user page for units
     * @param r0 r0 input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun conePressure(p: Float, alpha: Float, r0: Float): Result2F32 =
        JavaPlatesShells.conePressure(p, alpha, r0).toKotlin()

    /**
     * Calculates ellipsoid pressure.
     *
     * C function: `rm_platesshells_ellipsoid_pressure`
     * @param p p input; see the user page for units
     * @param a a input; see the user page for units
     * @param b b input; see the user page for units
     * @param phi phi input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun ellipsoidPressure(p: Double, a: Double, b: Double, phi: Double): Result2 =
        JavaPlatesShells.ellipsoidPressure(p, a, b, phi).toKotlin()

    /**
     * Calculates ellipsoid pressure.
     *
     * C function: `rm_platesshells_ellipsoid_pressure_f32`
     * @param p p input; see the user page for units
     * @param a a input; see the user page for units
     * @param b b input; see the user page for units
     * @param phi phi input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun ellipsoidPressure(p: Float, a: Float, b: Float, phi: Float): Result2F32 =
        JavaPlatesShells.ellipsoidPressure(p, a, b, phi).toKotlin()

    /**
     * Calculates torus pressure.
     *
     * C function: `rm_platesshells_torus_pressure`
     * @param p p input; see the user page for units
     * @param a a input; see the user page for units
     * @param r0 r0 input; see the user page for units
     * @param phi phi input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun torusPressure(p: Double, a: Double, r0: Double, phi: Double): Result2 =
        JavaPlatesShells.torusPressure(p, a, r0, phi).toKotlin()

    /**
     * Calculates torus pressure.
     *
     * C function: `rm_platesshells_torus_pressure_f32`
     * @param p p input; see the user page for units
     * @param a a input; see the user page for units
     * @param r0 r0 input; see the user page for units
     * @param phi phi input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun torusPressure(p: Float, a: Float, r0: Float, phi: Float): Result2F32 =
        JavaPlatesShells.torusPressure(p, a, r0, phi).toKotlin()

    /**
     * Calculates navier uniform.
     *
     * C function: `rm_platesshells_navier_uniform`
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param q q input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun navierUniform(plate: Plate, size: DoubleArray, q: Double, at: DoubleArray, terms: Int = 41): ResultMoments =
        JavaPlatesShells.navierUniform(plate.toJava(), size, q, at, terms).toKotlin()

    /**
     * Calculates navier uniform.
     *
     * C function: `rm_platesshells_navier_uniform_f32`
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param q q input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun navierUniform(plate: PlateF32, size: FloatArray, q: Float, at: FloatArray, terms: Int = 41): ResultMomentsF32 =
        JavaPlatesShells.navierUniform(plate.toJava(), size, q, at, terms).toKotlin()

    /**
     * Calculates navier patch.
     *
     * C function: `rm_platesshells_navier_patch`
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param q q input; see the user page for units
     * @param patch patch input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun navierPatch(plate: Plate, size: DoubleArray, q: Double, patch: DoubleArray, at: DoubleArray, terms: Int = 41): ResultMoments =
        JavaPlatesShells.navierPatch(plate.toJava(), size, q, patch, at, terms).toKotlin()

    /**
     * Calculates navier patch.
     *
     * C function: `rm_platesshells_navier_patch_f32`
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param q q input; see the user page for units
     * @param patch patch input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun navierPatch(plate: PlateF32, size: FloatArray, q: Float, patch: FloatArray, at: FloatArray, terms: Int = 41): ResultMomentsF32 =
        JavaPlatesShells.navierPatch(plate.toJava(), size, q, patch, at, terms).toKotlin()

    /**
     * Calculates navier point.
     *
     * C function: `rm_platesshells_navier_point`
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param p p input; see the user page for units
     * @param load load input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun navierPoint(plate: Plate, size: DoubleArray, p: Double, load: DoubleArray, at: DoubleArray, terms: Int = 41): ResultMoments =
        JavaPlatesShells.navierPoint(plate.toJava(), size, p, load, at, terms).toKotlin()

    /**
     * Calculates navier point.
     *
     * C function: `rm_platesshells_navier_point_f32`
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param p p input; see the user page for units
     * @param load load input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    fun navierPoint(plate: PlateF32, size: FloatArray, p: Float, load: FloatArray, at: FloatArray, terms: Int = 41): ResultMomentsF32 =
        JavaPlatesShells.navierPoint(plate.toJava(), size, p, load, at, terms).toKotlin()

    /**
     * Returns the native library version.
     *
     * C function: `rm_platesshells_version`
     * @return version string
     */
    fun version(): String =
        JavaPlatesShells.version()

    /**
     * Decodes a C error code without exposing a numeric status.
     *
     * C function: `rm_platesshells_error_kind`
     * @param code encoded C error
     * @return error kind
     */
    fun errorKind(code: Int): ErrorKind =
        JavaPlatesShells.errorKind(code)

    /**
     * Returns the native name of an error kind.
     *
     * C function: `rm_platesshells_error_kind_name`
     * @param code encoded C error
     * @return native kind name
     */
    fun errorKindName(code: Int): String =
        JavaPlatesShells.errorKindName(code)

    /**
     * Sums terms with the small-term stop rule. This is not a divergence test.
     *
     * C function: `rm_platesshells_series_sum_st`
     * @param term term callback
     * @param maxTerms unsigned 32-bit maximum number of terms
     * @param relTol positive relative tolerance
     * @return sum and count
     * @throws PlatesException if no stop rule holds or an input is invalid
     */
    fun seriesSumSt(term: (Long) -> Double, maxTerms: Int, relTol: Double): SeriesResult =
        JavaPlatesShells.seriesSumSt(JavaPlatesShells.Term { index -> term(index) }, maxTerms, relTol).toKotlin()

    /**
     * Extrapolates partial sums with Aitken delta-squared.
     *
     * C function: `rm_platesshells_series_sum_aitken`
     * @param term term callback
     * @param maxTerms unsigned 32-bit maximum number of terms, at least three
     * @param relTol positive relative tolerance
     * @return estimate and count
     * @throws PlatesException if no stop rule holds or an input is invalid
     */
    fun seriesSumAitken(term: (Long) -> Double, maxTerms: Int, relTol: Double): SeriesResult =
        JavaPlatesShells.seriesSumAitken(JavaPlatesShells.Term { index -> term(index) }, maxTerms, relTol).toKotlin()

    /**
     * Calculates circular uniform with uncertainty from arrays and a correlation matrix.
     *
     * C function: `rm_platesshells_circular_uniform_propagate`
     * @param edge edge input; see the user page for units
     * @param value all inputs in the order of the plain method; the plate gives e, h, nu first
     * @param stdDev standard deviation of each input, in the same order
     * @param corr correlation matrix, or null for independent inputs
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, a standard deviation or the matrix, or no output is available
     */
    fun circularUniformPropagate(edge: Edge, value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Uncertain5 =
        JavaPlatesShells.circularUniformPropagate(edge, value, stdDev, corr).toKotlin()

    /**
     * Calculates circular uniform for numbers with an uncertainty. The value of each output equals the plain result.
     *
     * C function: `rm_platesshells_circular_uniform_u`
     * @param plate measured plate: modulus, thickness and Poisson ratio
     * @param edge edge input; see the user page for units
     * @param a measured input, value and standard deviation
     * @param q measured input, value and standard deviation
     * @param r measured input, value and standard deviation
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, or no output is available
     */
    fun circularUniform(plate: MeasuredPlate, edge: Edge, a: Measured, q: Measured, r: Measured): Uncertain5 =
        JavaPlatesShells.circularUniform(plate.toJava(), edge, a.toJava(), q.toJava(), r.toJava()).toKotlin()

    /**
     * Calculates annular uniform with uncertainty from arrays and a correlation matrix.
     *
     * C function: `rm_platesshells_annular_uniform_propagate`
     * @param edge edge input; see the user page for units
     * @param value all inputs in the order of the plain method; the plate gives e, h, nu first
     * @param stdDev standard deviation of each input, in the same order
     * @param corr correlation matrix, or null for independent inputs
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, a standard deviation or the matrix, or no output is available
     */
    fun annularUniformPropagate(edge: Edge, value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Uncertain5 =
        JavaPlatesShells.annularUniformPropagate(edge, value, stdDev, corr).toKotlin()

    /**
     * Calculates annular uniform for numbers with an uncertainty. The value of each output equals the plain result.
     *
     * C function: `rm_platesshells_annular_uniform_u`
     * @param plate measured plate: modulus, thickness and Poisson ratio
     * @param edge edge input; see the user page for units
     * @param a measured input, value and standard deviation
     * @param b measured input, value and standard deviation
     * @param q measured input, value and standard deviation
     * @param r measured input, value and standard deviation
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, or no output is available
     */
    fun annularUniform(plate: MeasuredPlate, edge: Edge, a: Measured, b: Measured, q: Measured, r: Measured): Uncertain5 =
        JavaPlatesShells.annularUniform(plate.toJava(), edge, a.toJava(), b.toJava(), q.toJava(), r.toJava()).toKotlin()

    /**
     * Calculates annular inner load with uncertainty from arrays and a correlation matrix.
     *
     * C function: `rm_platesshells_annular_inner_load_propagate`
     * @param edge edge input; see the user page for units
     * @param value all inputs in the order of the plain method; the plate gives e, h, nu first
     * @param stdDev standard deviation of each input, in the same order
     * @param corr correlation matrix, or null for independent inputs
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, a standard deviation or the matrix, or no output is available
     */
    fun annularInnerLoadPropagate(edge: Edge, value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Uncertain5 =
        JavaPlatesShells.annularInnerLoadPropagate(edge, value, stdDev, corr).toKotlin()

    /**
     * Calculates annular inner load for numbers with an uncertainty. The value of each output equals the plain result.
     *
     * C function: `rm_platesshells_annular_inner_load_u`
     * @param plate measured plate: modulus, thickness and Poisson ratio
     * @param edge edge input; see the user page for units
     * @param a measured input, value and standard deviation
     * @param b measured input, value and standard deviation
     * @param p measured input, value and standard deviation
     * @param r measured input, value and standard deviation
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, or no output is available
     */
    fun annularInnerLoad(plate: MeasuredPlate, edge: Edge, a: Measured, b: Measured, p: Measured, r: Measured): Uncertain5 =
        JavaPlatesShells.annularInnerLoad(plate.toJava(), edge, a.toJava(), b.toJava(), p.toJava(), r.toJava()).toKotlin()

    /**
     * Calculates circular point with uncertainty from arrays and a correlation matrix.
     *
     * C function: `rm_platesshells_circular_point_propagate`
     * @param edge edge input; see the user page for units
     * @param value all inputs in the order of the plain method; the plate gives e, h, nu first
     * @param stdDev standard deviation of each input, in the same order
     * @param corr correlation matrix, or null for independent inputs
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, a standard deviation or the matrix, or no output is available
     */
    fun circularPointPropagate(edge: Edge, value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Uncertain5 =
        JavaPlatesShells.circularPointPropagate(edge, value, stdDev, corr).toKotlin()

    /**
     * Calculates circular point for numbers with an uncertainty. The value of each output equals the plain result.
     *
     * C function: `rm_platesshells_circular_point_u`
     * @param plate measured plate: modulus, thickness and Poisson ratio
     * @param edge edge input; see the user page for units
     * @param a measured input, value and standard deviation
     * @param p measured input, value and standard deviation
     * @param r measured input, value and standard deviation
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, or no output is available
     */
    fun circularPoint(plate: MeasuredPlate, edge: Edge, a: Measured, p: Measured, r: Measured): Uncertain5 =
        JavaPlatesShells.circularPoint(plate.toJava(), edge, a.toJava(), p.toJava(), r.toJava()).toKotlin()

    /**
     * Calculates circular patch with uncertainty from arrays and a correlation matrix.
     *
     * C function: `rm_platesshells_circular_patch_propagate`
     * @param edge edge input; see the user page for units
     * @param value all inputs in the order of the plain method; the plate gives e, h, nu first
     * @param stdDev standard deviation of each input, in the same order
     * @param corr correlation matrix, or null for independent inputs
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, a standard deviation or the matrix, or no output is available
     */
    fun circularPatchPropagate(edge: Edge, value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Uncertain5 =
        JavaPlatesShells.circularPatchPropagate(edge, value, stdDev, corr).toKotlin()

    /**
     * Calculates circular patch for numbers with an uncertainty. The value of each output equals the plain result.
     *
     * C function: `rm_platesshells_circular_patch_u`
     * @param plate measured plate: modulus, thickness and Poisson ratio
     * @param edge edge input; see the user page for units
     * @param a measured input, value and standard deviation
     * @param q measured input, value and standard deviation
     * @param c measured input, value and standard deviation
     * @param r measured input, value and standard deviation
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, or no output is available
     */
    fun circularPatch(plate: MeasuredPlate, edge: Edge, a: Measured, q: Measured, c: Measured, r: Measured): Uncertain5 =
        JavaPlatesShells.circularPatch(plate.toJava(), edge, a.toJava(), q.toJava(), c.toJava(), r.toJava()).toKotlin()

    /**
     * Calculates spherical dome weight with uncertainty from arrays and a correlation matrix.
     *
     * C function: `rm_platesshells_spherical_dome_weight_propagate`
     * @param value all inputs in the order of the plain method
     * @param stdDev standard deviation of each input, in the same order
     * @param corr correlation matrix, or null for independent inputs
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, a standard deviation or the matrix, or no output is available
     */
    fun sphericalDomeWeightPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Uncertain2 =
        JavaPlatesShells.sphericalDomeWeightPropagate(value, stdDev, corr).toKotlin()

    /**
     * Calculates spherical dome weight for numbers with an uncertainty. The value of each output equals the plain result.
     *
     * C function: `rm_platesshells_spherical_dome_weight_u`
     * @param g measured input, value and standard deviation
     * @param radius measured input, value and standard deviation
     * @param phi measured input, value and standard deviation
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, or no output is available
     */
    fun sphericalDomeWeight(g: Measured, radius: Measured, phi: Measured): Uncertain2 =
        JavaPlatesShells.sphericalDomeWeight(g.toJava(), radius.toJava(), phi.toJava()).toKotlin()

    /**
     * Calculates spherical dome snow with uncertainty from arrays and a correlation matrix.
     *
     * C function: `rm_platesshells_spherical_dome_snow_propagate`
     * @param value all inputs in the order of the plain method
     * @param stdDev standard deviation of each input, in the same order
     * @param corr correlation matrix, or null for independent inputs
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, a standard deviation or the matrix, or no output is available
     */
    fun sphericalDomeSnowPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Uncertain2 =
        JavaPlatesShells.sphericalDomeSnowPropagate(value, stdDev, corr).toKotlin()

    /**
     * Calculates spherical dome snow for numbers with an uncertainty. The value of each output equals the plain result.
     *
     * C function: `rm_platesshells_spherical_dome_snow_u`
     * @param s measured input, value and standard deviation
     * @param radius measured input, value and standard deviation
     * @param phi measured input, value and standard deviation
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, or no output is available
     */
    fun sphericalDomeSnow(s: Measured, radius: Measured, phi: Measured): Uncertain2 =
        JavaPlatesShells.sphericalDomeSnow(s.toJava(), radius.toJava(), phi.toJava()).toKotlin()

    /**
     * Calculates conical roof weight with uncertainty from arrays and a correlation matrix.
     *
     * C function: `rm_platesshells_conical_roof_weight_propagate`
     * @param value all inputs in the order of the plain method
     * @param stdDev standard deviation of each input, in the same order
     * @param corr correlation matrix, or null for independent inputs
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, a standard deviation or the matrix, or no output is available
     */
    fun conicalRoofWeightPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Uncertain2 =
        JavaPlatesShells.conicalRoofWeightPropagate(value, stdDev, corr).toKotlin()

    /**
     * Calculates conical roof weight for numbers with an uncertainty. The value of each output equals the plain result.
     *
     * C function: `rm_platesshells_conical_roof_weight_u`
     * @param g measured input, value and standard deviation
     * @param alpha measured input, value and standard deviation
     * @param s measured input, value and standard deviation
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, or no output is available
     */
    fun conicalRoofWeight(g: Measured, alpha: Measured, s: Measured): Uncertain2 =
        JavaPlatesShells.conicalRoofWeight(g.toJava(), alpha.toJava(), s.toJava()).toKotlin()

    /**
     * Calculates sphere pressure with uncertainty from arrays and a correlation matrix.
     *
     * C function: `rm_platesshells_sphere_pressure_propagate`
     * @param value all inputs in the order of the plain method
     * @param stdDev standard deviation of each input, in the same order
     * @param corr correlation matrix, or null for independent inputs
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, a standard deviation or the matrix, or no output is available
     */
    fun spherePressurePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Uncertain2 =
        JavaPlatesShells.spherePressurePropagate(value, stdDev, corr).toKotlin()

    /**
     * Calculates sphere pressure for numbers with an uncertainty. The value of each output equals the plain result.
     *
     * C function: `rm_platesshells_sphere_pressure_u`
     * @param p measured input, value and standard deviation
     * @param radius measured input, value and standard deviation
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, or no output is available
     */
    fun spherePressure(p: Measured, radius: Measured): Uncertain2 =
        JavaPlatesShells.spherePressure(p.toJava(), radius.toJava()).toKotlin()

    /**
     * Calculates cylinder pressure with uncertainty from arrays and a correlation matrix.
     *
     * C function: `rm_platesshells_cylinder_pressure_propagate`
     * @param value all inputs in the order of the plain method
     * @param stdDev standard deviation of each input, in the same order
     * @param corr correlation matrix, or null for independent inputs
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, a standard deviation or the matrix, or no output is available
     */
    fun cylinderPressurePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Uncertain2 =
        JavaPlatesShells.cylinderPressurePropagate(value, stdDev, corr).toKotlin()

    /**
     * Calculates cylinder pressure for numbers with an uncertainty. The value of each output equals the plain result.
     *
     * C function: `rm_platesshells_cylinder_pressure_u`
     * @param p measured input, value and standard deviation
     * @param radius measured input, value and standard deviation
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, or no output is available
     */
    fun cylinderPressure(p: Measured, radius: Measured): Uncertain2 =
        JavaPlatesShells.cylinderPressure(p.toJava(), radius.toJava()).toKotlin()

    /**
     * Calculates cone pressure with uncertainty from arrays and a correlation matrix.
     *
     * C function: `rm_platesshells_cone_pressure_propagate`
     * @param value all inputs in the order of the plain method
     * @param stdDev standard deviation of each input, in the same order
     * @param corr correlation matrix, or null for independent inputs
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, a standard deviation or the matrix, or no output is available
     */
    fun conePressurePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Uncertain2 =
        JavaPlatesShells.conePressurePropagate(value, stdDev, corr).toKotlin()

    /**
     * Calculates cone pressure for numbers with an uncertainty. The value of each output equals the plain result.
     *
     * C function: `rm_platesshells_cone_pressure_u`
     * @param p measured input, value and standard deviation
     * @param alpha measured input, value and standard deviation
     * @param r0 measured input, value and standard deviation
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, or no output is available
     */
    fun conePressure(p: Measured, alpha: Measured, r0: Measured): Uncertain2 =
        JavaPlatesShells.conePressure(p.toJava(), alpha.toJava(), r0.toJava()).toKotlin()

    /**
     * Calculates ellipsoid pressure with uncertainty from arrays and a correlation matrix.
     *
     * C function: `rm_platesshells_ellipsoid_pressure_propagate`
     * @param value all inputs in the order of the plain method
     * @param stdDev standard deviation of each input, in the same order
     * @param corr correlation matrix, or null for independent inputs
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, a standard deviation or the matrix, or no output is available
     */
    fun ellipsoidPressurePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Uncertain2 =
        JavaPlatesShells.ellipsoidPressurePropagate(value, stdDev, corr).toKotlin()

    /**
     * Calculates ellipsoid pressure for numbers with an uncertainty. The value of each output equals the plain result.
     *
     * C function: `rm_platesshells_ellipsoid_pressure_u`
     * @param p measured input, value and standard deviation
     * @param a measured input, value and standard deviation
     * @param b measured input, value and standard deviation
     * @param phi measured input, value and standard deviation
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, or no output is available
     */
    fun ellipsoidPressure(p: Measured, a: Measured, b: Measured, phi: Measured): Uncertain2 =
        JavaPlatesShells.ellipsoidPressure(p.toJava(), a.toJava(), b.toJava(), phi.toJava()).toKotlin()

    /**
     * Calculates torus pressure with uncertainty from arrays and a correlation matrix.
     *
     * C function: `rm_platesshells_torus_pressure_propagate`
     * @param value all inputs in the order of the plain method
     * @param stdDev standard deviation of each input, in the same order
     * @param corr correlation matrix, or null for independent inputs
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, a standard deviation or the matrix, or no output is available
     */
    fun torusPressurePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Uncertain2 =
        JavaPlatesShells.torusPressurePropagate(value, stdDev, corr).toKotlin()

    /**
     * Calculates torus pressure for numbers with an uncertainty. The value of each output equals the plain result.
     *
     * C function: `rm_platesshells_torus_pressure_u`
     * @param p measured input, value and standard deviation
     * @param a measured input, value and standard deviation
     * @param r0 measured input, value and standard deviation
     * @param phi measured input, value and standard deviation
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws PlatesException if the C library rejects an input, or no output is available
     */
    fun torusPressure(p: Measured, a: Measured, r0: Measured, phi: Measured): Uncertain2 =
        JavaPlatesShells.torusPressure(p.toJava(), a.toJava(), r0.toJava(), phi.toJava()).toKotlin()
}
