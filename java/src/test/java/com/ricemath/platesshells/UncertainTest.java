// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.platesshells;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import static com.ricemath.platesshells.PlatesShells.*;

/** Given the reference table, check the uncertain overloads, the plain calls and the errors. */
public final class UncertainTest {
    private UncertainTest() {}
    private static void require(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }
    private static boolean close(double got, double want) {
        return Math.abs(got - want) <= 1e-9 * Math.max(Math.abs(want), 1e-12) + 1e-300;
    }
    private static double[] numbers(String text) {
        String[] parts = text.split(",");
        double[] out = new double[parts.length];
        for (int i = 0; i < out.length; i++) out[i] = Double.parseDouble(parts[i]);
        return out;
    }
    private static Measured[] measured(double[] v, double[] s) {
        Measured[] m = new Measured[v.length];
        for (int i = 0; i < m.length; i++) m[i] = new Measured(v[i], s[i]);
        return m;
    }
    private static Output[] outputs(Object result) throws Exception {
        List<Output> list = new java.util.ArrayList<>();
        for (var component : result.getClass().getRecordComponents()) {
            if (component.getType() == Output.class) list.add((Output) component.getAccessor().invoke(result));
        }
        return list.toArray(new Output[0]);
    }
    private static double[] plain(String fn, Edge edge, double[] v) {
        Plate p = v.length >= 3 ? new Plate(v[0], v[1], v[2]) : null;
        Object r = switch (fn) {
            case "circular_uniform" -> circularUniform(p, edge, v[3], v[4], v[5]);
            case "circular_point" -> circularPoint(p, edge, v[3], v[4], v[5]);
            case "circular_patch" -> circularPatch(p, edge, v[3], v[4], v[5], v[6]);
            case "annular_uniform" -> annularUniform(p, edge, v[3], v[4], v[5], v[6]);
            case "annular_inner_load" -> annularInnerLoad(p, edge, v[3], v[4], v[5], v[6]);
            case "sphere_pressure" -> spherePressure(v[0], v[1]);
            case "cylinder_pressure" -> cylinderPressure(v[0], v[1]);
            case "cone_pressure" -> conePressure(v[0], v[1], v[2]);
            case "ellipsoid_pressure" -> ellipsoidPressure(v[0], v[1], v[2], v[3]);
            case "torus_pressure" -> torusPressure(v[0], v[1], v[2], v[3]);
            case "spherical_dome_weight" -> sphericalDomeWeight(v[0], v[1], v[2]);
            case "spherical_dome_snow" -> sphericalDomeSnow(v[0], v[1], v[2]);
            case "conical_roof_weight" -> conicalRoofWeight(v[0], v[1], v[2]);
            default -> throw new AssertionError(fn);
        };
        try {
            var parts = r.getClass().getRecordComponents();
            double[] out = new double[parts.length];
            for (int i = 0; i < out.length; i++) out[i] = ((Number) parts[i].getAccessor().invoke(r)).doubleValue();
            return out;
        } catch (ReflectiveOperationException error) { throw new AssertionError(error); }
    }
    private static Object uncertain(String fn, Edge edge, Measured[] m) {
        MeasuredPlate p = m.length >= 3 ? new MeasuredPlate(m[0], m[1], m[2]) : null;
        return switch (fn) {
            case "circular_uniform" -> circularUniform(p, edge, m[3], m[4], m[5]);
            case "circular_point" -> circularPoint(p, edge, m[3], m[4], m[5]);
            case "circular_patch" -> circularPatch(p, edge, m[3], m[4], m[5], m[6]);
            case "annular_uniform" -> annularUniform(p, edge, m[3], m[4], m[5], m[6]);
            case "annular_inner_load" -> annularInnerLoad(p, edge, m[3], m[4], m[5], m[6]);
            case "sphere_pressure" -> spherePressure(m[0], m[1]);
            case "cylinder_pressure" -> cylinderPressure(m[0], m[1]);
            case "cone_pressure" -> conePressure(m[0], m[1], m[2]);
            case "ellipsoid_pressure" -> ellipsoidPressure(m[0], m[1], m[2], m[3]);
            case "torus_pressure" -> torusPressure(m[0], m[1], m[2], m[3]);
            case "spherical_dome_weight" -> sphericalDomeWeight(m[0], m[1], m[2]);
            case "spherical_dome_snow" -> sphericalDomeSnow(m[0], m[1], m[2]);
            case "conical_roof_weight" -> conicalRoofWeight(m[0], m[1], m[2]);
            default -> throw new AssertionError(fn);
        };
    }
    private static void replay(Path table) throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(table)) {
            if (line.startsWith("#") || line.startsWith("function\t")) continue;
            String[] c = line.split("\t");
            if (c[0].equals("plate")) continue;
            Edge edge = c[1].equals("clamped") ? Edge.CLAMPED : Edge.SIMPLY_SUPPORTED;
            double[] v = numbers(c[2]);
            double[] s = numbers(c[3]);
            int index = Integer.parseInt(c[4]);
            Output out = outputs(uncertain(c[0], edge, measured(v, s)))[index];
            require(Double.doubleToLongBits(out.value()) == Double.doubleToLongBits(plain(c[0], edge, v)[index]), c[0] + " value bits");
            require(close(out.value(), Double.parseDouble(c[5])), c[0] + " value");
            require(close(out.stdDev(), Double.parseDouble(c[7])), c[0] + " std_dev");
            double[] g = numbers(c[6]);
            double[] got = out.gradient();
            require(g.length == got.length, c[0] + " gradient length");
            for (int i = 0; i < g.length; i++) require(close(got[i], g[i]) || Math.abs(got[i] - g[i]) < 1e-12, c[0] + " gradient " + i);
            rows++;
        }
        require(rows > 50, "reference rows replayed: " + rows);
    }
    private static void plainCalls() {
        Plate p = new Plate(12.0, 1.0, 0.3);
        PlateF32 pf = new PlateF32(12.0f, 1.0f, 0.3f);
        // These calls compile without a cast: no overload is ambiguous.
        Result5 d = circularUniform(p, Edge.CLAMPED, 2.0, 3.0, 0.7);
        Result5 i = circularUniform(p, Edge.CLAMPED, 2, 3, 1);
        Result5F32 f = circularUniform(pf, Edge.CLAMPED, 2.0f, 3.0f, 0.7f);
        Result2 s = spherePressure(3.0, 2.0);
        Result2F32 si = spherePressure(3, 2); // int literals pick the float method, as before
        Result2F32 sf = spherePressure(3.0f, 2.0f);
        Result2 t = torusPressure(3.0, 1.0, 2.0, 0.7);
        Result2F32 tf = torusPressure(3.0f, 1.0f, 2.0f, 0.7f);
        require(d.w() != 0.0 && i.w() != 0.0 && f.w() != 0.0f, "plain plate calls");
        require(s.nHoop() != 0.0 && si.nHoop() != 0.0 && sf.nHoop() != 0.0f && t.nHoop() != 0.0 && tf.nHoop() != 0.0f, "plain shell calls");
    }
    private static void errorsAndWarnings() {
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try { new Measured(1.0, bad); throw new AssertionError("bad std_dev accepted"); }
            catch (PlatesException error) {
                require(error.kind() == PlatesException.Kind.BAD_STD_DEV && error.detail().field().equals("std_dev"), "bad std_dev names std_dev");
            }
        }
        MeasuredPlate plate = new MeasuredPlate(Measured.exact(12.0), Measured.exact(1.0), Measured.exact(0.3));
        try {
            circularUniform(plate, Edge.CLAMPED, Measured.exact(2.0), Measured.exact(3.0), Measured.exact(3.0));
            throw new AssertionError("nominal outside the range accepted");
        } catch (PlatesException error) { require(error.kind() == PlatesException.Kind.INVALID_INPUT, "outside range is invalid"); }
        Uncertain5 near = circularUniform(plate, Edge.CLAMPED, Measured.exact(2.0), Measured.exact(3.0), new Measured(1.99, 0.01));
        require(!near.warnings().isEmpty() && near.warnings().get(0).contains("r") && near.toString().contains("warnings="), "near limit warning");
        require(near.w().isAvailable() && near.w().stdDev() > 0.0, "near limit still gives the result");
        Uncertain5 exact = circularUniform(plate, Edge.CLAMPED, Measured.exact(2.0), Measured.exact(3.0), Measured.exact(0.7));
        require(exact.w().stdDev() == 0.0 && exact.warnings().isEmpty(), "exact inputs give std_dev 0");
        try {
            circularUniformPropagate(Edge.CLAMPED, new double[] {12, 1, 0.3, 2, 3, 0.7}, new double[6], new double[][] {{1.0}});
            throw new AssertionError("bad correlation accepted");
        } catch (PlatesException error) { require(error.kind() == PlatesException.Kind.BAD_CORRELATION, "bad correlation kind"); }
    }
    /** Runs the checks.
     * @param args the table path, default tests/data/uncertain_reference.tsv
     * @throws Exception on any failure
     */
    public static void main(String[] args) throws Exception {
        plainCalls();
        replay(Path.of(args.length > 0 ? args[0] : "tests/data/uncertain_reference.tsv"));
        errorsAndWarnings();
        System.out.println("UncertainTest ok");
    }
}
