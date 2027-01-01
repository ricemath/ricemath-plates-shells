// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.platesshells;

import java.nio.file.*;
import java.lang.reflect.*;
import java.util.*;
import java.util.concurrent.*;
import java.util.regex.*;
import static com.ricemath.platesshells.PlatesShells.*;

/** Fixture replay, API coverage, callback, error and thread checks. */
public final class BindingTest {
    private BindingTest() {}
    private static void require(boolean value, String message) {
        if (!value) throw new AssertionError(message);
    }
    private static double number(String value) {
        return switch (value.toLowerCase(Locale.ROOT)) {
            case "nan" -> Double.NaN;
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(value);
        };
    }
    private static Object calculate(String name, boolean f32, Edge edge, double[] a) {
        Plate p = a.length >= 3 ? new Plate(a[0], a[1], a[2]) : null;
        PlateF32 pf = a.length >= 3 ? new PlateF32((float)a[0], (float)a[1], (float)a[2]) : null;
        return switch (name + (f32 ? "_f32" : "")) {
            case "circular_uniform" -> circularUniform(p, edge, a[3], a[4], a[5]);
            case "circular_uniform_f32" -> circularUniform(pf, edge, (float)a[3], (float)a[4], (float)a[5]);
            case "annular_uniform" -> annularUniform(p, edge, a[3], a[4], a[5], a[6]);
            case "annular_uniform_f32" -> annularUniform(pf, edge, (float)a[3], (float)a[4], (float)a[5], (float)a[6]);
            case "annular_inner_load" -> annularInnerLoad(p, edge, a[3], a[4], a[5], a[6]);
            case "annular_inner_load_f32" -> annularInnerLoad(pf, edge, (float)a[3], (float)a[4], (float)a[5], (float)a[6]);
            case "circular_point" -> circularPoint(p, edge, a[3], a[4], a[5]);
            case "circular_point_f32" -> circularPoint(pf, edge, (float)a[3], (float)a[4], (float)a[5]);
            case "circular_patch" -> circularPatch(p, edge, a[3], a[4], a[5], a[6]);
            case "circular_patch_f32" -> circularPatch(pf, edge, (float)a[3], (float)a[4], (float)a[5], (float)a[6]);
            case "cylinder_edge" -> cylinderEdge(p, a[3], new double[]{a[4],a[5]}, a[6]);
            case "cylinder_edge_f32" -> cylinderEdge(pf, (float)a[3], new float[]{(float)a[4],(float)a[5]}, (float)a[6]);
            case "spherical_dome_weight" -> sphericalDomeWeight(a[0], a[1], a[2]);
            case "spherical_dome_weight_f32" -> sphericalDomeWeight((float)a[0], (float)a[1], (float)a[2]);
            case "spherical_dome_snow" -> sphericalDomeSnow(a[0], a[1], a[2]);
            case "spherical_dome_snow_f32" -> sphericalDomeSnow((float)a[0], (float)a[1], (float)a[2]);
            case "conical_roof_weight" -> conicalRoofWeight(a[0], a[1], a[2]);
            case "conical_roof_weight_f32" -> conicalRoofWeight((float)a[0], (float)a[1], (float)a[2]);
            case "levy_simply_supported" -> levySimplySupported(p, new double[]{a[3],a[4]}, a[5], new double[]{a[6],a[7]}, (int)a[8]);
            case "levy_simply_supported_f32" -> levySimplySupported(pf, new float[]{(float)a[3],(float)a[4]}, (float)a[5], new float[]{(float)a[6],(float)a[7]}, (int)a[8]);
            case "levy_clamped" -> levyClamped(p, new double[]{a[3],a[4]}, a[5], new double[]{a[6],a[7]}, (int)a[8]);
            case "levy_clamped_f32" -> levyClamped(pf, new float[]{(float)a[3],(float)a[4]}, (float)a[5], new float[]{(float)a[6],(float)a[7]}, (int)a[8]);
            case "circular_offcentre" -> circularOffcentre(p, edge, a[3], a[4], a[5], new double[]{a[6],a[7]}, (int)a[8]);
            case "circular_offcentre_f32" -> circularOffcentre(pf, edge, (float)a[3], (float)a[4], (float)a[5], new float[]{(float)a[6],(float)a[7]}, (int)a[8]);
            case "sphere_pressure" -> spherePressure(a[0], a[1]);
            case "sphere_pressure_f32" -> spherePressure((float)a[0], (float)a[1]);
            case "cylinder_pressure" -> cylinderPressure(a[0], a[1]);
            case "cylinder_pressure_f32" -> cylinderPressure((float)a[0], (float)a[1]);
            case "cone_pressure" -> conePressure(a[0], a[1], a[2]);
            case "cone_pressure_f32" -> conePressure((float)a[0], (float)a[1], (float)a[2]);
            case "ellipsoid_pressure" -> ellipsoidPressure(a[0], a[1], a[2], a[3]);
            case "ellipsoid_pressure_f32" -> ellipsoidPressure((float)a[0], (float)a[1], (float)a[2], (float)a[3]);
            case "torus_pressure" -> torusPressure(a[0], a[1], a[2], a[3]);
            case "torus_pressure_f32" -> torusPressure((float)a[0], (float)a[1], (float)a[2], (float)a[3]);
            case "navier_uniform" -> navierUniform(p, new double[]{a[3],a[4]}, a[5], new double[]{a[6],a[7]}, (int)a[8]);
            case "navier_uniform_f32" -> navierUniform(pf, new float[]{(float)a[3],(float)a[4]}, (float)a[5], new float[]{(float)a[6],(float)a[7]}, (int)a[8]);
            case "navier_patch" -> navierPatch(p, new double[]{a[3],a[4]}, a[5], new double[]{a[6],a[7],a[8],a[9]}, new double[]{a[10],a[11]}, (int)a[12]);
            case "navier_patch_f32" -> navierPatch(pf, new float[]{(float)a[3],(float)a[4]}, (float)a[5], new float[]{(float)a[6],(float)a[7],(float)a[8],(float)a[9]}, new float[]{(float)a[10],(float)a[11]}, (int)a[12]);
            case "navier_point" -> navierPoint(p, new double[]{a[3],a[4]}, a[5], new double[]{a[6],a[7]}, new double[]{a[8],a[9]}, (int)a[10]);
            case "navier_point_f32" -> navierPoint(pf, new float[]{(float)a[3],(float)a[4]}, (float)a[5], new float[]{(float)a[6],(float)a[7]}, new float[]{(float)a[8],(float)a[9]}, (int)a[10]);
            default -> throw new AssertionError("Unknown fixture function " + name);
        };
    }
    private static int replay(boolean f32) throws Exception {
        int rows = 0, errors = 0, xRows = 0;
        Set<String> functions = new HashSet<>();
        Path path = Path.of("tests/fixtures/" + (f32 ? "cases_f32.tsv" : "cases.tsv"));
        for (String line : Files.readAllLines(path)) {
            if (line.startsWith("#") || line.startsWith("function")) continue;
            String[] c = line.split("\t", -1);
            // Plate rigidity has no C export. The C calculations validate material inputs.
            if (c[0].equals("plate")) continue;
            double[] inputs = Arrays.stream(c[3].split(",")).mapToDouble(BindingTest::number).toArray();
            String id = c[0] + ":" + c[1] + ":" + c[2] + ":" + c[4] + ":" + f32;
            try {
                Object result = calculate(c[0], f32, c[1].equals("clamped") ? Edge.CLAMPED : Edge.SIMPLY_SUPPORTED, inputs);
                require(c[5].equals("-"), id + " expected rejection");
                RecordComponent component = result.getClass().getRecordComponents()[Integer.parseInt(c[4])];
                double got = ((Number) component.getAccessor().invoke(result)).doubleValue();
                double expected = number(c[6]);
                double bound = number(c[8]) * (f32 ? Math.ulp(1.0f) : Math.ulp(1.0)) * number(c[7]);
                require(Double.isFinite(got) && Math.abs(got - expected) <= bound,
                    id + " got=" + got + " expected=" + expected + " bound=" + bound);
                if (!c[9].equals("-")) {
                    double x = number(c[9]);
                    require(Math.abs(got - x) <= bound + Math.abs(x - expected), id + " route X");
                    xRows++;
                }
            } catch (PlatesException error) {
                require(!c[5].equals("-"), id + " unexpected " + error);
                require(error.kind() == PlatesException.Kind.INVALID_INPUT, id + " error kind");
                require(error.detail().field().equals(c[5].split(":")[1]), id + " error field: " + error);
                require(!error.detail().reason().isEmpty(), id + " reason");
                errors++;
            }
            rows++;
            functions.add(c[0]);
        }
        require(functions.size() == 19 && rows > 5000 && errors > 0 && xRows > 0, "replay coverage");
        System.out.println("replay " + (f32 ? "f32" : "f64") + ": " + rows + " rows, " + errors + " errors, " + xRows + " route X");
        return rows;
    }
    // Given the off-centre reference data, when each row is called, then it agrees at the Rust tolerance.
    private static void offcentre() throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/circular_offcentre.tsv"))) {
            String[] c = line.split("\t", -1);
            if (line.startsWith("#") || !c[0].equals("circular_offcentre")) continue;
            double[] a = Arrays.stream(c[3].split(",")).mapToDouble(BindingTest::number).toArray();
            Edge edge = c[1].equals("clamped") ? Edge.CLAMPED : Edge.SIMPLY_SUPPORTED;
            ResultOffcentre r = circularOffcentre(new Plate(a[0], a[1], a[2]), edge, a[3], a[4], a[5], new double[]{a[6], a[7]}, (int) a[8]);
            double got = new double[]{r.w(), r.mr(), r.mt(), r.mrt()}[Integer.parseInt(c[4])];
            require(Math.abs(got - number(c[6])) <= number(c[8]) * Math.ulp(1.0) * number(c[7]), "offcentre " + line);
            rows++;
        }
        require(rows == 432, "offcentre rows " + rows);
        try {
            circularOffcentre(new Plate(12, 1, 0.3), Edge.CLAMPED, 1, 1, 0.5, new double[]{0.5, 1}, 0);
            require(false, "offcentre terms 0 accepted");
        } catch (PlatesException error) {
            require(error.detail().field().equals("terms"), "offcentre error field");
        }
    }
    private static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_platesshells.h"));
        String page = Files.readString(Path.of("java/README.md"));
        Matcher matcher = Pattern.compile("rm_platesshells_(\\w+)\\(").matcher(header);
        int count = 0;
        while (matcher.find()) {
            String symbol = matcher.group(1);
            // The forms of this language come with its own task; require the plain export.
            if ((symbol.endsWith("_ratio") || symbol.endsWith("_i64"))
                    && header.contains("rm_platesshells_" + symbol.substring(0, symbol.lastIndexOf('_')) + "(")) continue;
            boolean f32 = symbol.endsWith("_f32");
            String base = symbol.replaceFirst("_f32$", "");
            String[] parts = base.split("_");
            StringBuilder method = new StringBuilder(parts[0]);
            for (int i = 1; i < parts.length; i++) method.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
            boolean found = Arrays.stream(PlatesShells.class.getDeclaredMethods()).anyMatch(m ->
                Modifier.isPublic(m.getModifiers()) && m.getName().equals(method.toString()) &&
                (!f32 || Arrays.stream(m.getParameterTypes()).anyMatch(t -> t == float.class || t == PlateF32.class)));
            require(found || page.contains("Unsupported C export: `rm_platesshells_" + symbol + "`:"), "Missing " + symbol);
            require(page.contains("`" + method + "`"), "Missing user documentation: " + method);
            count++;
        }
        require(count == 55, "header export count " + count);
        System.out.println("coverage: " + count + " C exports");
    }
    private static void callbacksAndErrors() {
        require(!version().isEmpty(), "version");
        require(errorKind(257) == PlatesException.Kind.INVALID_INPUT && errorKindName(257).equals("invalid_input"), "error helpers");
        require(errorKind(255) == PlatesException.Kind.UNKNOWN_ERROR && errorKindName(255).equals("unknown"), "unknown kind");
        require(Math.abs(seriesSumSt(k -> Math.scalb(1.0, -(int)k), 200, 1e-12).sum() - 2) < 1e-11, "ST");
        SeriesResult accelerated = seriesSumAitken(k -> Math.scalb(1.0, -(int)k), 200, 1e-12);
        require(Math.abs(accelerated.sum() - 2) < 1e-12 && accelerated.terms() >= 3, "Aitken");
        for (boolean aitken : new boolean[]{false, true}) {
            RuntimeException sentinel = new IllegalArgumentException("callback failed");
            int[] calls = {0};
            Term term = k -> { calls[0]++; throw sentinel; };
            try {
                if (aitken) seriesSumAitken(term, 20, 1e-8); else seriesSumSt(term, 20, 1e-8);
                throw new AssertionError("callback exception lost");
            } catch (RuntimeException error) {
                require(error == sentinel && calls[0] == 1, "callback identity and immediate stop");
            }
            try {
                if (aitken) seriesSumAitken(k -> 1, 2, 1e-12); else seriesSumSt(k -> 1, 2, 1e-12);
                throw new AssertionError("expected native series error");
            } catch (PlatesException error) { require(error.kind() == PlatesException.Kind.INVALID_INPUT, "series kind"); }
        }
        try { spherePressure(1.0, -1.0); throw new AssertionError("radius"); }
        catch (PlatesException error) {
            require(error.kind() == PlatesException.Kind.INVALID_INPUT && error.detail().field().equals("radius")
                && error.getMessage().contains("INVALID_INPUT") && !error.detail().reason().isBlank(), "error detail");
        }
        for (int length : new int[]{0, 1, 3}) {
            try { navierUniform(new Plate(210e9, .01, .3), new double[length], 1, new double[]{0,0}, 1); throw new AssertionError("array length"); }
            catch (IllegalArgumentException expected) { /* Exact lengths protect native reads. */ }
        }
        require(spherePressure(2.0, 3.0).nMeridian() == 3.0, "process continues");
        System.out.println("callbacks and errors: pass");
    }
    private static void threads() throws Exception {
        ExecutorService pool = Executors.newFixedThreadPool(4);
        CountDownLatch start = new CountDownLatch(1);
        try {
            List<Future<?>> jobs = new ArrayList<>();
            for (int t = 0; t < 4; t++) {
                final int id = t;
                jobs.add(pool.submit(() -> {
                    start.await();
                    for (int i = 0; i < 100; i++) {
                        double p = id + i + 1;
                        require(spherePressure(p, 2.0).nHoop() == p, "thread result");
                        require(Math.abs(seriesSumAitken(k -> Math.scalb(p, -(int)k), 40, 1e-10).sum() - 2*p) < 1e-8, "thread callback");
                        try { spherePressure(p, -1.0); throw new AssertionError("thread error"); }
                        catch (PlatesException error) { require(error.detail().field().equals("radius"), "thread detail"); }
                    }
                    return null;
                }));
            }
            start.countDown();
            for (Future<?> job : jobs) job.get(15, TimeUnit.SECONDS);
        } finally { pool.shutdownNow(); }
        System.out.println("four threads: pass");
    }
    /** Runs every check without third-party packages.
     * @param args unused
     * @throws Exception on a failed check
     */
    public static void main(String[] args) throws Exception {
        coverage(); PlateCasesTest.main(args); replay(false); replay(true); callbacksAndErrors(); threads();
        System.out.println("JAVA GREEN");
    }
}
