// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.platesshells;

import java.lang.foreign.*;
import java.lang.invoke.*;
import java.util.Objects;
import static java.lang.foreign.ValueLayout.*;

/** Stateless plate and shell calculations over the C library. All units must be consistent. */
public final class PlatesShells {
    private PlatesShells() {}
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LIBRARY = NativeLibrary.load();
    private static final MemoryLayout DETAIL = MemoryLayout.structLayout(
        JAVA_INT, JAVA_INT, JAVA_LONG, JAVA_LONG, JAVA_LONG, JAVA_DOUBLE, JAVA_DOUBLE,
        MemoryLayout.sequenceLayout(32, JAVA_BYTE), MemoryLayout.sequenceLayout(128, JAVA_BYTE));

    /** Boundary condition at the outer edge. */
    public enum Edge {
        /** Edge may rotate. */ SIMPLY_SUPPORTED,
        /** Edge cannot rotate. */ CLAMPED
    }
    /** Material inputs: modulus, thickness and Poisson ratio.
     * @param e e component
     * @param h h component
     * @param nu nu component
     */
    public record Plate(double e, double h, double nu) {}
    /** Material inputs: modulus, thickness and Poisson ratio.
     * @param e e component
     * @param h h component
     * @param nu nu component
     */
    public record PlateF32(float e, float h, float nu) {}
    /** Calculated components in the input unit system.
     * @param w w component
     * @param slope slope component
     * @param mr mr component
     * @param mt mt component
     * @param shear shear component
     */
    public record Result5(double w, double slope, double mr, double mt, double shear) {}
    /** Calculated components in the input unit system.
     * @param w w component
     * @param slope slope component
     * @param mx mx component
     * @param qx qx component
     */
    public record Result4(double w, double slope, double mx, double qx) {}
    /** Calculated components in the input unit system.
     * @param nMeridian nMeridian component
     * @param nHoop nHoop component
     */
    public record Result2(double nMeridian, double nHoop) {}
    /** Calculated components in the input unit system.
     * @param w w component
     * @param mx mx component
     * @param my my component
     * @param mxy mxy component
     */
    public record ResultMoments(double w, double mx, double my, double mxy) {}
    /** Calculated components in the input unit system.
     * @param w w component
     * @param slope slope component
     * @param mr mr component
     * @param mt mt component
     * @param shear shear component
     */
    public record Result5F32(float w, float slope, float mr, float mt, float shear) {}
    /** Calculated components in the input unit system.
     * @param w w component
     * @param slope slope component
     * @param mx mx component
     * @param qx qx component
     */
    public record Result4F32(float w, float slope, float mx, float qx) {}
    /** Calculated components in the input unit system.
     * @param nMeridian nMeridian component
     * @param nHoop nHoop component
     */
    public record Result2F32(float nMeridian, float nHoop) {}
    /** Calculated components in the input unit system.
     * @param w w component
     * @param mx mx component
     * @param my my component
     * @param mxy mxy component
     */
    public record ResultMomentsF32(float w, float mx, float my, float mxy) {}

    /** Annular edge codes, ordered as in the C ABI. */
    public enum AnnularEdge { /** Zero displacement and radial moment. */ SIMPLY_SUPPORTED, /** Zero displacement and slope. */ CLAMPED, /** Zero slope and shear. */ GUIDED, /** Zero radial moment and shear. */ FREE }
    /** Levy edge codes, ordered as in the C ABI. */
    public enum LevyEdge { /** Zero displacement and normal moment. */ SIMPLY_SUPPORTED, /** Zero displacement and slope. */ CLAMPED, /** Zero normal moment and effective shear. */ FREE }
    private static MemorySegment edges(Arena arena, Enum<?>[] values) {
        Objects.requireNonNull(values, "edges");
        if (values.length != 2) throw new IllegalArgumentException("edges must have length 2");
        return arena.allocateFrom(JAVA_INT, Objects.requireNonNull(values[0], "lower edge").ordinal(), Objects.requireNonNull(values[1], "upper edge").ordinal());
    }
    private static final MethodHandle FN_ANNULAR_UNIFORM_EDGES = function("annular_uniform_edges", JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);
    /** Calculates annular uniform edges.
     * @param plate input; see the user page for units and edge order
     * @param edges input; see the user page for units and edge order
     * @param a input; see the user page for units and edge order
     * @param b input; see the user page for units and edge order
     * @param q input; see the user page for units and edge order
     * @param r input; see the user page for units and edge order
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result5 annularUniformEdges(Plate plate, AnnularEdge[] edges, double a, double b, double q, double r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(40, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_ANNULAR_UNIFORM_EDGES, plate(arena, plate), edges(arena, edges), a, b, q, r, out, detail), detail);
            return new Result5(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24), out.get(JAVA_DOUBLE, 32));
        }
    }
    private static final MethodHandle FN_ANNULAR_UNIFORM_EDGES_F32 = function("annular_uniform_edges_f32", JAVA_INT, ADDRESS, ADDRESS, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);
    /** Calculates annular uniform edges.
     * @param plate input; see the user page for units and edge order
     * @param edges input; see the user page for units and edge order
     * @param a input; see the user page for units and edge order
     * @param b input; see the user page for units and edge order
     * @param q input; see the user page for units and edge order
     * @param r input; see the user page for units and edge order
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result5F32 annularUniformEdges(PlateF32 plate, AnnularEdge[] edges, float a, float b, float q, float r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(20, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_ANNULAR_UNIFORM_EDGES_F32, plate(arena, plate), edges(arena, edges), a, b, q, r, out, detail), detail);
            return new Result5F32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12), out.get(JAVA_FLOAT, 16));
        }
    }
    private static final MethodHandle FN_ANNULAR_RING = function("annular_ring", JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);
    /** Calculates annular ring.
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
    public static Result5 annularRing(Plate plate, AnnularEdge[] edges, double a, double b, double p, double c, double r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(40, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_ANNULAR_RING, plate(arena, plate), edges(arena, edges), a, b, p, c, r, out, detail), detail);
            return new Result5(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24), out.get(JAVA_DOUBLE, 32));
        }
    }
    private static final MethodHandle FN_ANNULAR_RING_F32 = function("annular_ring_f32", JAVA_INT, ADDRESS, ADDRESS, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);
    /** Calculates annular ring.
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
    public static Result5F32 annularRing(PlateF32 plate, AnnularEdge[] edges, float a, float b, float p, float c, float r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(20, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_ANNULAR_RING_F32, plate(arena, plate), edges(arena, edges), a, b, p, c, r, out, detail), detail);
            return new Result5F32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12), out.get(JAVA_FLOAT, 16));
        }
    }
    private static final MethodHandle FN_LEVY_EDGES_UNIFORM = function("levy_edges_uniform", JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS, JAVA_INT, ADDRESS, ADDRESS);
    /** Calculates levy edges uniform.
     * @param plate input; see the user page for units and edge order
     * @param edges input; see the user page for units and edge order
     * @param size input; see the user page for units and edge order
     * @param q input; see the user page for units and edge order
     * @param at input; see the user page for units and edge order
     * @param terms input; see the user page for units and edge order
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static ResultMoments levyEdgesUniform(Plate plate, LevyEdge[] edges, double[] size, double q, double[] at, int terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_LEVY_EDGES_UNIFORM, plate(arena, plate), edges(arena, edges), array(arena, size, 2), q, array(arena, at, 2), terms, out, detail), detail);
            return new ResultMoments(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24));
        }
    }
    private static final MethodHandle FN_LEVY_EDGES_UNIFORM_F32 = function("levy_edges_uniform_f32", JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_FLOAT, ADDRESS, JAVA_INT, ADDRESS, ADDRESS);
    /** Calculates levy edges uniform.
     * @param plate input; see the user page for units and edge order
     * @param edges input; see the user page for units and edge order
     * @param size input; see the user page for units and edge order
     * @param q input; see the user page for units and edge order
     * @param at input; see the user page for units and edge order
     * @param terms input; see the user page for units and edge order
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static ResultMomentsF32 levyEdgesUniform(PlateF32 plate, LevyEdge[] edges, float[] size, float q, float[] at, int terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_LEVY_EDGES_UNIFORM_F32, plate(arena, plate), edges(arena, edges), array(arena, size, 2), q, array(arena, at, 2), terms, out, detail), detail);
            return new ResultMomentsF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12));
        }
    }
    private static final MethodHandle FN_LEVY_EDGES_HYDROSTATIC = function("levy_edges_hydrostatic", JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_INT, ADDRESS, ADDRESS);
    /** Calculates levy edges hydrostatic.
     * @param plate input; see the user page for units and edge order
     * @param edges input; see the user page for units and edge order
     * @param size input; see the user page for units and edge order
     * @param q input; see the user page for units and edge order
     * @param at input; see the user page for units and edge order
     * @param terms input; see the user page for units and edge order
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static ResultMoments levyEdgesHydrostatic(Plate plate, LevyEdge[] edges, double[] size, double[] q, double[] at, int terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_LEVY_EDGES_HYDROSTATIC, plate(arena, plate), edges(arena, edges), array(arena, size, 2), array(arena, q, 2), array(arena, at, 2), terms, out, detail), detail);
            return new ResultMoments(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24));
        }
    }
    private static final MethodHandle FN_LEVY_EDGES_HYDROSTATIC_F32 = function("levy_edges_hydrostatic_f32", JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_INT, ADDRESS, ADDRESS);
    /** Calculates levy edges hydrostatic.
     * @param plate input; see the user page for units and edge order
     * @param edges input; see the user page for units and edge order
     * @param size input; see the user page for units and edge order
     * @param q input; see the user page for units and edge order
     * @param at input; see the user page for units and edge order
     * @param terms input; see the user page for units and edge order
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static ResultMomentsF32 levyEdgesHydrostatic(PlateF32 plate, LevyEdge[] edges, float[] size, float[] q, float[] at, int terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_LEVY_EDGES_HYDROSTATIC_F32, plate(arena, plate), edges(arena, edges), array(arena, size, 2), array(arena, q, 2), array(arena, at, 2), terms, out, detail), detail);
            return new ResultMomentsF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12));
        }
    }
    private static final MethodHandle FN_LEVY_EDGES_POINT = function("levy_edges_point", JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_INT, ADDRESS, ADDRESS);
    /** Calculates levy edges point.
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
    public static ResultMoments levyEdgesPoint(Plate plate, LevyEdge[] edges, double[] size, double p, double[] loadAt, double[] at, int terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_LEVY_EDGES_POINT, plate(arena, plate), edges(arena, edges), array(arena, size, 2), p, array(arena, loadAt, 2), array(arena, at, 2), terms, out, detail), detail);
            return new ResultMoments(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24));
        }
    }
    private static final MethodHandle FN_LEVY_EDGES_POINT_F32 = function("levy_edges_point_f32", JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS, JAVA_INT, ADDRESS, ADDRESS);
    /** Calculates levy edges point.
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
    public static ResultMomentsF32 levyEdgesPoint(PlateF32 plate, LevyEdge[] edges, float[] size, float p, float[] loadAt, float[] at, int terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_LEVY_EDGES_POINT_F32, plate(arena, plate), edges(arena, edges), array(arena, size, 2), p, array(arena, loadAt, 2), array(arena, at, 2), terms, out, detail), detail);
            return new ResultMomentsF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12));
        }
    }
    // FFM requires this restricted operation at the checked C ABI boundary.
    @SuppressWarnings("restricted")
    private static MethodHandle function(String name, MemoryLayout result, MemoryLayout... args) {
        return LINKER.downcallHandle(LIBRARY.find("rm_platesshells_" + name)
            .orElseThrow(() -> new UnsatisfiedLinkError(name)), FunctionDescriptor.of(result, args));
    }
    private static Object invoke(MethodHandle handle, Object... args) {
        try { return handle.invokeWithArguments(args); }
        catch (RuntimeException | Error error) { throw error; }
        catch (Throwable error) { throw new IllegalStateException("Native invocation failed", error); }
    }
    private static void check(int code, MemorySegment detail) {
        if (code != 0) throw new PlatesException(code, detail);
    }
    private static MemorySegment plate(Arena arena, Plate p) {
        Objects.requireNonNull(p, "plate");
        return arena.allocateFrom(JAVA_DOUBLE, p.e(), p.h(), p.nu());
    }
    private static MemorySegment plate(Arena arena, PlateF32 p) {
        Objects.requireNonNull(p, "plate");
        return arena.allocateFrom(JAVA_FLOAT, p.e(), p.h(), p.nu());
    }
    private static MemorySegment array(Arena arena, double[] values, int length) {
        Objects.requireNonNull(values, "array");
        if (values.length != length) throw new IllegalArgumentException("Expected array length " + length);
        return arena.allocateFrom(JAVA_DOUBLE, values);
    }
    private static MemorySegment array(Arena arena, float[] values, int length) {
        Objects.requireNonNull(values, "array");
        if (values.length != length) throw new IllegalArgumentException("Expected array length " + length);
        return arena.allocateFrom(JAVA_FLOAT, values);
    }
    private static final MethodHandle FN_CIRCULAR_UNIFORM = function("circular_uniform", JAVA_INT, ADDRESS, JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);
    /** Calculates circular uniform.
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param q q input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result5 circularUniform(Plate plate, Edge edge, double a, double q, double r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(40, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_CIRCULAR_UNIFORM, plate(arena, plate), Objects.requireNonNull(edge, "edge").ordinal(), a, q, r, out, detail), detail);
            return new Result5(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24), out.get(JAVA_DOUBLE, 32));
        }
    }
    private static final MethodHandle FN_CIRCULAR_UNIFORM_F32 = function("circular_uniform_f32", JAVA_INT, ADDRESS, JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);
    /** Calculates circular uniform.
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param q q input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result5F32 circularUniform(PlateF32 plate, Edge edge, float a, float q, float r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(20, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_CIRCULAR_UNIFORM_F32, plate(arena, plate), Objects.requireNonNull(edge, "edge").ordinal(), a, q, r, out, detail), detail);
            return new Result5F32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12), out.get(JAVA_FLOAT, 16));
        }
    }
    private static final MethodHandle FN_ANNULAR_UNIFORM = function("annular_uniform", JAVA_INT, ADDRESS, JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);
    /** Calculates annular uniform.
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param b b input; see the user page for units
     * @param q q input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result5 annularUniform(Plate plate, Edge edge, double a, double b, double q, double r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(40, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_ANNULAR_UNIFORM, plate(arena, plate), Objects.requireNonNull(edge, "edge").ordinal(), a, b, q, r, out, detail), detail);
            return new Result5(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24), out.get(JAVA_DOUBLE, 32));
        }
    }
    private static final MethodHandle FN_ANNULAR_UNIFORM_F32 = function("annular_uniform_f32", JAVA_INT, ADDRESS, JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);
    /** Calculates annular uniform.
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param b b input; see the user page for units
     * @param q q input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result5F32 annularUniform(PlateF32 plate, Edge edge, float a, float b, float q, float r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(20, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_ANNULAR_UNIFORM_F32, plate(arena, plate), Objects.requireNonNull(edge, "edge").ordinal(), a, b, q, r, out, detail), detail);
            return new Result5F32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12), out.get(JAVA_FLOAT, 16));
        }
    }
    private static final MethodHandle FN_ANNULAR_INNER_LOAD = function("annular_inner_load", JAVA_INT, ADDRESS, JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);
    /** Calculates annular inner load.
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param b b input; see the user page for units
     * @param p p input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result5 annularInnerLoad(Plate plate, Edge edge, double a, double b, double p, double r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(40, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_ANNULAR_INNER_LOAD, plate(arena, plate), Objects.requireNonNull(edge, "edge").ordinal(), a, b, p, r, out, detail), detail);
            return new Result5(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24), out.get(JAVA_DOUBLE, 32));
        }
    }
    private static final MethodHandle FN_ANNULAR_INNER_LOAD_F32 = function("annular_inner_load_f32", JAVA_INT, ADDRESS, JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);
    /** Calculates annular inner load.
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param b b input; see the user page for units
     * @param p p input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result5F32 annularInnerLoad(PlateF32 plate, Edge edge, float a, float b, float p, float r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(20, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_ANNULAR_INNER_LOAD_F32, plate(arena, plate), Objects.requireNonNull(edge, "edge").ordinal(), a, b, p, r, out, detail), detail);
            return new Result5F32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12), out.get(JAVA_FLOAT, 16));
        }
    }
    private static final MethodHandle FN_CIRCULAR_POINT = function("circular_point", JAVA_INT, ADDRESS, JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);
    /** Calculates circular point.
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param p p input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result5 circularPoint(Plate plate, Edge edge, double a, double p, double r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(40, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_CIRCULAR_POINT, plate(arena, plate), Objects.requireNonNull(edge, "edge").ordinal(), a, p, r, out, detail), detail);
            return new Result5(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24), out.get(JAVA_DOUBLE, 32));
        }
    }
    private static final MethodHandle FN_CIRCULAR_POINT_F32 = function("circular_point_f32", JAVA_INT, ADDRESS, JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);
    /** Calculates circular point.
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param p p input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result5F32 circularPoint(PlateF32 plate, Edge edge, float a, float p, float r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(20, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_CIRCULAR_POINT_F32, plate(arena, plate), Objects.requireNonNull(edge, "edge").ordinal(), a, p, r, out, detail), detail);
            return new Result5F32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12), out.get(JAVA_FLOAT, 16));
        }
    }
    private static final MethodHandle FN_CIRCULAR_PATCH = function("circular_patch", JAVA_INT, ADDRESS, JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);
    /** Calculates circular patch.
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param q q input; see the user page for units
     * @param c c input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result5 circularPatch(Plate plate, Edge edge, double a, double q, double c, double r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(40, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_CIRCULAR_PATCH, plate(arena, plate), Objects.requireNonNull(edge, "edge").ordinal(), a, q, c, r, out, detail), detail);
            return new Result5(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24), out.get(JAVA_DOUBLE, 32));
        }
    }
    private static final MethodHandle FN_CIRCULAR_PATCH_F32 = function("circular_patch_f32", JAVA_INT, ADDRESS, JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);
    /** Calculates circular patch.
     * @param plate plate input; see the user page for units
     * @param edge edge input; see the user page for units
     * @param a a input; see the user page for units
     * @param q q input; see the user page for units
     * @param c c input; see the user page for units
     * @param r r input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result5F32 circularPatch(PlateF32 plate, Edge edge, float a, float q, float c, float r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(20, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_CIRCULAR_PATCH_F32, plate(arena, plate), Objects.requireNonNull(edge, "edge").ordinal(), a, q, c, r, out, detail), detail);
            return new Result5F32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12), out.get(JAVA_FLOAT, 16));
        }
    }
    private static final MethodHandle FN_CYLINDER_EDGE = function("cylinder_edge", JAVA_INT, ADDRESS, JAVA_DOUBLE, ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS);
    /** Calculates cylinder edge.
     * @param plate plate input; see the user page for units
     * @param radius radius input; see the user page for units
     * @param loads loads input; see the user page for units
     * @param x x input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result4 cylinderEdge(Plate plate, double radius, double[] loads, double x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_CYLINDER_EDGE, plate(arena, plate), radius, array(arena, loads, 2), x, out, detail), detail);
            return new Result4(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24));
        }
    }
    private static final MethodHandle FN_CYLINDER_EDGE_F32 = function("cylinder_edge_f32", JAVA_INT, ADDRESS, JAVA_FLOAT, ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS);
    /** Calculates cylinder edge.
     * @param plate plate input; see the user page for units
     * @param radius radius input; see the user page for units
     * @param loads loads input; see the user page for units
     * @param x x input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result4F32 cylinderEdge(PlateF32 plate, float radius, float[] loads, float x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_CYLINDER_EDGE_F32, plate(arena, plate), radius, array(arena, loads, 2), x, out, detail), detail);
            return new Result4F32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12));
        }
    }
    private static final MethodHandle FN_SPHERICAL_DOME_WEIGHT = function("spherical_dome_weight", JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);
    /** Calculates spherical dome weight.
     * @param g g input; see the user page for units
     * @param radius radius input; see the user page for units
     * @param phi phi input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result2 sphericalDomeWeight(double g, double radius, double phi) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_SPHERICAL_DOME_WEIGHT, g, radius, phi, out, detail), detail);
            return new Result2(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8));
        }
    }
    private static final MethodHandle FN_SPHERICAL_DOME_WEIGHT_F32 = function("spherical_dome_weight_f32", JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);
    /** Calculates spherical dome weight.
     * @param g g input; see the user page for units
     * @param radius radius input; see the user page for units
     * @param phi phi input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result2F32 sphericalDomeWeight(float g, float radius, float phi) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_SPHERICAL_DOME_WEIGHT_F32, g, radius, phi, out, detail), detail);
            return new Result2F32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4));
        }
    }
    private static final MethodHandle FN_SPHERICAL_DOME_SNOW = function("spherical_dome_snow", JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);
    /** Calculates spherical dome snow.
     * @param s s input; see the user page for units
     * @param radius radius input; see the user page for units
     * @param phi phi input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result2 sphericalDomeSnow(double s, double radius, double phi) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_SPHERICAL_DOME_SNOW, s, radius, phi, out, detail), detail);
            return new Result2(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8));
        }
    }
    private static final MethodHandle FN_SPHERICAL_DOME_SNOW_F32 = function("spherical_dome_snow_f32", JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);
    /** Calculates spherical dome snow.
     * @param s s input; see the user page for units
     * @param radius radius input; see the user page for units
     * @param phi phi input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result2F32 sphericalDomeSnow(float s, float radius, float phi) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_SPHERICAL_DOME_SNOW_F32, s, radius, phi, out, detail), detail);
            return new Result2F32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4));
        }
    }
    private static final MethodHandle FN_CONICAL_ROOF_WEIGHT = function("conical_roof_weight", JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);
    /** Calculates conical roof weight.
     * @param g g input; see the user page for units
     * @param alpha alpha input; see the user page for units
     * @param s s input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result2 conicalRoofWeight(double g, double alpha, double s) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_CONICAL_ROOF_WEIGHT, g, alpha, s, out, detail), detail);
            return new Result2(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8));
        }
    }
    private static final MethodHandle FN_CONICAL_ROOF_WEIGHT_F32 = function("conical_roof_weight_f32", JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);
    /** Calculates conical roof weight.
     * @param g g input; see the user page for units
     * @param alpha alpha input; see the user page for units
     * @param s s input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result2F32 conicalRoofWeight(float g, float alpha, float s) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_CONICAL_ROOF_WEIGHT_F32, g, alpha, s, out, detail), detail);
            return new Result2F32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4));
        }
    }
    private static final MethodHandle FN_LEVY_SIMPLY_SUPPORTED = function("levy_simply_supported", JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS, JAVA_INT, ADDRESS, ADDRESS);
    /** Calculates levy simply supported.
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param q q input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static ResultMoments levySimplySupported(Plate plate, double[] size, double q, double[] at, int terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_LEVY_SIMPLY_SUPPORTED, plate(arena, plate), array(arena, size, 2), q, array(arena, at, 2), terms, out, detail), detail);
            return new ResultMoments(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24));
        }
    }
    private static final MethodHandle FN_LEVY_SIMPLY_SUPPORTED_F32 = function("levy_simply_supported_f32", JAVA_INT, ADDRESS, ADDRESS, JAVA_FLOAT, ADDRESS, JAVA_INT, ADDRESS, ADDRESS);
    /** Calculates levy simply supported.
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param q q input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static ResultMomentsF32 levySimplySupported(PlateF32 plate, float[] size, float q, float[] at, int terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_LEVY_SIMPLY_SUPPORTED_F32, plate(arena, plate), array(arena, size, 2), q, array(arena, at, 2), terms, out, detail), detail);
            return new ResultMomentsF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12));
        }
    }
    private static final MethodHandle FN_LEVY_CLAMPED = function("levy_clamped", JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS, JAVA_INT, ADDRESS, ADDRESS);
    /** Calculates levy clamped.
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param q q input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static ResultMoments levyClamped(Plate plate, double[] size, double q, double[] at, int terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_LEVY_CLAMPED, plate(arena, plate), array(arena, size, 2), q, array(arena, at, 2), terms, out, detail), detail);
            return new ResultMoments(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24));
        }
    }
    private static final MethodHandle FN_LEVY_CLAMPED_F32 = function("levy_clamped_f32", JAVA_INT, ADDRESS, ADDRESS, JAVA_FLOAT, ADDRESS, JAVA_INT, ADDRESS, ADDRESS);
    /** Calculates levy clamped.
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param q q input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static ResultMomentsF32 levyClamped(PlateF32 plate, float[] size, float q, float[] at, int terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_LEVY_CLAMPED_F32, plate(arena, plate), array(arena, size, 2), q, array(arena, at, 2), terms, out, detail), detail);
            return new ResultMomentsF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12));
        }
    }
    private static final MethodHandle FN_SPHERE_PRESSURE = function("sphere_pressure", JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);
    /** Calculates sphere pressure.
     * @param p p input; see the user page for units
     * @param radius radius input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result2 spherePressure(double p, double radius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_SPHERE_PRESSURE, p, radius, out, detail), detail);
            return new Result2(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8));
        }
    }
    private static final MethodHandle FN_SPHERE_PRESSURE_F32 = function("sphere_pressure_f32", JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);
    /** Calculates sphere pressure.
     * @param p p input; see the user page for units
     * @param radius radius input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result2F32 spherePressure(float p, float radius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_SPHERE_PRESSURE_F32, p, radius, out, detail), detail);
            return new Result2F32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4));
        }
    }
    private static final MethodHandle FN_CYLINDER_PRESSURE = function("cylinder_pressure", JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);
    /** Calculates cylinder pressure.
     * @param p p input; see the user page for units
     * @param radius radius input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result2 cylinderPressure(double p, double radius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_CYLINDER_PRESSURE, p, radius, out, detail), detail);
            return new Result2(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8));
        }
    }
    private static final MethodHandle FN_CYLINDER_PRESSURE_F32 = function("cylinder_pressure_f32", JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);
    /** Calculates cylinder pressure.
     * @param p p input; see the user page for units
     * @param radius radius input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result2F32 cylinderPressure(float p, float radius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_CYLINDER_PRESSURE_F32, p, radius, out, detail), detail);
            return new Result2F32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4));
        }
    }
    private static final MethodHandle FN_CONE_PRESSURE = function("cone_pressure", JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);
    /** Calculates cone pressure.
     * @param p p input; see the user page for units
     * @param alpha alpha input; see the user page for units
     * @param r0 r0 input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result2 conePressure(double p, double alpha, double r0) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_CONE_PRESSURE, p, alpha, r0, out, detail), detail);
            return new Result2(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8));
        }
    }
    private static final MethodHandle FN_CONE_PRESSURE_F32 = function("cone_pressure_f32", JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);
    /** Calculates cone pressure.
     * @param p p input; see the user page for units
     * @param alpha alpha input; see the user page for units
     * @param r0 r0 input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result2F32 conePressure(float p, float alpha, float r0) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_CONE_PRESSURE_F32, p, alpha, r0, out, detail), detail);
            return new Result2F32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4));
        }
    }
    private static final MethodHandle FN_ELLIPSOID_PRESSURE = function("ellipsoid_pressure", JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);
    /** Calculates ellipsoid pressure.
     * @param p p input; see the user page for units
     * @param a a input; see the user page for units
     * @param b b input; see the user page for units
     * @param phi phi input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result2 ellipsoidPressure(double p, double a, double b, double phi) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_ELLIPSOID_PRESSURE, p, a, b, phi, out, detail), detail);
            return new Result2(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8));
        }
    }
    private static final MethodHandle FN_ELLIPSOID_PRESSURE_F32 = function("ellipsoid_pressure_f32", JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);
    /** Calculates ellipsoid pressure.
     * @param p p input; see the user page for units
     * @param a a input; see the user page for units
     * @param b b input; see the user page for units
     * @param phi phi input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result2F32 ellipsoidPressure(float p, float a, float b, float phi) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_ELLIPSOID_PRESSURE_F32, p, a, b, phi, out, detail), detail);
            return new Result2F32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4));
        }
    }
    private static final MethodHandle FN_TORUS_PRESSURE = function("torus_pressure", JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);
    /** Calculates torus pressure.
     * @param p p input; see the user page for units
     * @param a a input; see the user page for units
     * @param r0 r0 input; see the user page for units
     * @param phi phi input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result2 torusPressure(double p, double a, double r0, double phi) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_TORUS_PRESSURE, p, a, r0, phi, out, detail), detail);
            return new Result2(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8));
        }
    }
    private static final MethodHandle FN_TORUS_PRESSURE_F32 = function("torus_pressure_f32", JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);
    /** Calculates torus pressure.
     * @param p p input; see the user page for units
     * @param a a input; see the user page for units
     * @param r0 r0 input; see the user page for units
     * @param phi phi input; see the user page for units
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static Result2F32 torusPressure(float p, float a, float r0, float phi) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_TORUS_PRESSURE_F32, p, a, r0, phi, out, detail), detail);
            return new Result2F32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4));
        }
    }
    private static final MethodHandle FN_NAVIER_UNIFORM = function("navier_uniform", JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS, JAVA_INT, ADDRESS, ADDRESS);
    /** Calculates navier uniform.
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param q q input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static ResultMoments navierUniform(Plate plate, double[] size, double q, double[] at, int terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_NAVIER_UNIFORM, plate(arena, plate), array(arena, size, 2), q, array(arena, at, 2), terms, out, detail), detail);
            return new ResultMoments(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24));
        }
    }
    private static final MethodHandle FN_NAVIER_UNIFORM_F32 = function("navier_uniform_f32", JAVA_INT, ADDRESS, ADDRESS, JAVA_FLOAT, ADDRESS, JAVA_INT, ADDRESS, ADDRESS);
    /** Calculates navier uniform.
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param q q input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static ResultMomentsF32 navierUniform(PlateF32 plate, float[] size, float q, float[] at, int terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_NAVIER_UNIFORM_F32, plate(arena, plate), array(arena, size, 2), q, array(arena, at, 2), terms, out, detail), detail);
            return new ResultMomentsF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12));
        }
    }
    private static final MethodHandle FN_NAVIER_PATCH = function("navier_patch", JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_INT, ADDRESS, ADDRESS);
    /** Calculates navier patch.
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param q q input; see the user page for units
     * @param patch patch input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static ResultMoments navierPatch(Plate plate, double[] size, double q, double[] patch, double[] at, int terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_NAVIER_PATCH, plate(arena, plate), array(arena, size, 2), q, array(arena, patch, 4), array(arena, at, 2), terms, out, detail), detail);
            return new ResultMoments(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24));
        }
    }
    private static final MethodHandle FN_NAVIER_PATCH_F32 = function("navier_patch_f32", JAVA_INT, ADDRESS, ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS, JAVA_INT, ADDRESS, ADDRESS);
    /** Calculates navier patch.
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param q q input; see the user page for units
     * @param patch patch input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static ResultMomentsF32 navierPatch(PlateF32 plate, float[] size, float q, float[] patch, float[] at, int terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_NAVIER_PATCH_F32, plate(arena, plate), array(arena, size, 2), q, array(arena, patch, 4), array(arena, at, 2), terms, out, detail), detail);
            return new ResultMomentsF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12));
        }
    }
    private static final MethodHandle FN_NAVIER_POINT = function("navier_point", JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_INT, ADDRESS, ADDRESS);
    /** Calculates navier point.
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param p p input; see the user page for units
     * @param load load input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static ResultMoments navierPoint(Plate plate, double[] size, double p, double[] load, double[] at, int terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_NAVIER_POINT, plate(arena, plate), array(arena, size, 2), p, array(arena, load, 2), array(arena, at, 2), terms, out, detail), detail);
            return new ResultMoments(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24));
        }
    }
    private static final MethodHandle FN_NAVIER_POINT_F32 = function("navier_point_f32", JAVA_INT, ADDRESS, ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS, JAVA_INT, ADDRESS, ADDRESS);
    /** Calculates navier point.
     * @param plate plate input; see the user page for units
     * @param size size input; see the user page for units
     * @param p p input; see the user page for units
     * @param load load input; see the user page for units
     * @param at at input; see the user page for units
     * @param terms unsigned 32-bit term count (int bits)
     * @return calculated components
     * @throws PlatesException if the C library rejects an input
     */
    public static ResultMomentsF32 navierPoint(PlateF32 plate, float[] size, float p, float[] load, float[] at, int terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 4);
            MemorySegment detail = arena.allocate(DETAIL);
            check((int) invoke(FN_NAVIER_POINT_F32, plate(arena, plate), array(arena, size, 2), p, array(arena, load, 2), array(arena, at, 2), terms, out, detail), detail);
            return new ResultMomentsF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12));
        }
    }

    private static final MethodHandle VERSION = function("version", ADDRESS);
    private static final MethodHandle ERROR_KIND = function("error_kind", JAVA_INT, JAVA_INT);
    private static final MethodHandle ERROR_NAME = function("error_kind_name", ADDRESS, JAVA_INT);
    /** Returns the native library version.
     * @return version string
     */
    public static String version() { return text((MemorySegment) invoke(VERSION)); }
    /** Decodes a C error code without exposing a numeric status.
     * @param code encoded C error
     * @return error kind
     */
    public static PlatesException.Kind errorKind(int code) {
        return PlatesException.Kind.fromCode((int) invoke(ERROR_KIND, code));
    }
    /** Returns the native name of an error kind.
     * @param code encoded C error
     * @return native kind name
     */
    public static String errorKindName(int code) { return text((MemorySegment) invoke(ERROR_NAME, code)); }
    // FFM requires this restricted operation at the checked C ABI boundary.
    @SuppressWarnings("restricted")
    private static String text(MemorySegment address) { return address.reinterpret(1024).getString(0); }

    /** A term of a series, with a zero-based unsigned 32-bit index. */
    @FunctionalInterface
    public interface Term {
        /** Calculates one term.
         * @param index zero-based term index
         * @return term value
         */
        double value(long index);
    }
    /** Series sum and number of evaluated terms.
     * @param sum estimated sum
     * @param terms unsigned number of terms used
     */
    public record SeriesResult(double sum, long terms) {}
    private static final FunctionDescriptor TERM_DESCRIPTOR = FunctionDescriptor.of(JAVA_DOUBLE, JAVA_INT, ADDRESS);
    private static final class Callback {
        private final Term term;
        private Throwable failure;
        Callback(Term term) { this.term = Objects.requireNonNull(term, "term"); }
        double evaluate(int index, MemorySegment context) {
            try { return term.value(Integer.toUnsignedLong(index)); }
            catch (Throwable error) { failure = error; return Double.NaN; }
        }
    }
    // FFM requires this restricted operation at the checked C ABI boundary.
    @SuppressWarnings("restricted")
    private static SeriesResult series(MethodHandle handle, Term term, int maxTerms, double relTol) {
        Callback callback = new Callback(term);
        try (Arena arena = Arena.ofConfined()) {
            MethodHandle target;
            try { target = MethodHandles.lookup().findVirtual(Callback.class, "evaluate",
                MethodType.methodType(double.class, int.class, MemorySegment.class)).bindTo(callback); }
            catch (ReflectiveOperationException error) { throw new IllegalStateException(error); }
            MemorySegment stub = LINKER.upcallStub(target, TERM_DESCRIPTOR, arena);
            MemorySegment sum = arena.allocate(JAVA_DOUBLE);
            MemorySegment count = arena.allocate(JAVA_INT);
            MemorySegment detail = arena.allocate(DETAIL);
            int code = (int) invoke(handle, stub, MemorySegment.NULL, maxTerms, relTol, sum, count, detail);
            if (callback.failure != null) {
                if (callback.failure instanceof RuntimeException error) throw error;
                if (callback.failure instanceof Error error) throw error;
                throw new IllegalStateException("Series callback failed", callback.failure);
            }
            check(code, detail);
            return new SeriesResult(sum.get(JAVA_DOUBLE, 0), Integer.toUnsignedLong(count.get(JAVA_INT, 0)));
        }
    }
    private static final MethodHandle SERIES_ST = function("series_sum_st", JAVA_INT, ADDRESS, ADDRESS, JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS);
    private static final MethodHandle SERIES_AITKEN = function("series_sum_aitken", JAVA_INT, ADDRESS, ADDRESS, JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS);
    /** Sums terms with the small-term stop rule. This is not a divergence test.
     * @param term term callback
     * @param maxTerms unsigned 32-bit maximum number of terms
     * @param relTol positive relative tolerance
     * @return sum and count
     * @throws PlatesException if no stop rule holds or an input is invalid
     */
    public static SeriesResult seriesSumSt(Term term, int maxTerms, double relTol) {
        return series(SERIES_ST, term, maxTerms, relTol);
    }
    /** Extrapolates partial sums with Aitken delta-squared.
     * @param term term callback
     * @param maxTerms unsigned 32-bit maximum number of terms, at least three
     * @param relTol positive relative tolerance
     * @return estimate and count
     * @throws PlatesException if no stop rule holds or an input is invalid
     */
    public static SeriesResult seriesSumAitken(Term term, int maxTerms, double relTol) {
        return series(SERIES_AITKEN, term, maxTerms, relTol);
    }
}
