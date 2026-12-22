// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.platesshells;

import java.nio.file.*;
import java.lang.reflect.*;
import java.util.*;
import static com.ricemath.platesshells.PlatesShells.*;

/** Given expanded plate loads, check independent tables, both precisions and errors. */
public final class PlateCasesTest {
    private PlateCasesTest() {}
    private static void require(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }
    private static AnnularEdge annular(String s) {
        return switch (s) { case "ss" -> AnnularEdge.SIMPLY_SUPPORTED; case "clamped" -> AnnularEdge.CLAMPED; case "guided" -> AnnularEdge.GUIDED; default -> AnnularEdge.FREE; };
    }
    private static LevyEdge levy(String s) {
        return switch (s) { case "ss" -> LevyEdge.SIMPLY_SUPPORTED; case "clamped" -> LevyEdge.CLAMPED; default -> LevyEdge.FREE; };
    }
    private static Object pair(double x, double y, boolean f32) {
        if (f32) return new float[]{(float)x, (float)y};
        return new double[]{x,y};
    }
    private static Number scalar(double x, boolean f32) {
        if (f32) return Float.valueOf((float)x);
        return Double.valueOf(x);
    }
    private static Object call(String name, boolean f32, List<Object> args) throws Exception {
        Method method = Arrays.stream(PlatesShells.class.getMethods()).filter(m -> m.getName().equals(name) && m.getParameterTypes()[0] == (f32 ? PlateF32.class : Plate.class)).findFirst().orElseThrow();
        try { return method.invoke(null, args.toArray()); }
        catch (InvocationTargetException error) {
            if (error.getCause() instanceof RuntimeException cause) throw cause;
            throw error;
        }
    }
    private static double value(Object result, int index) throws Exception {
        return ((Number)result.getClass().getRecordComponents()[index].getAccessor().invoke(result)).doubleValue();
    }
    private static void references(boolean annular, boolean f32) throws Exception {
        String file = annular ? "annular_edges" + (f32 ? "_f32" : "") : "levy_edges";
        int count = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/" + file + ".tsv"))) {
            if (line.startsWith("#") || line.startsWith("function")) continue;
            String[] f = line.split("\t");
            double[] a = Arrays.stream(f[3].split(",")).mapToDouble(Double::parseDouble).toArray();
            List<Object> args = new ArrayList<>();
            args.add(f32 ? new PlateF32((float)a[0], (float)a[1], (float)a[2]) : new Plate(a[0], a[1], a[2]));
            String method;
            int index;
            double expected, bound;
            if (annular) {
                String[] e = f[1].split(",");
                args.add(new AnnularEdge[]{annular(e[0]),annular(e[1])});
                for (int i = 3; i <= 5; i++) args.add(scalar(a[i],f32));
                if (f[0].equals("annular_ring")) args.add(scalar(a[6],f32));
                args.add(scalar(a[7],f32));
                method = f[0].equals("annular_ring") ? "annularRing" : "annularUniformEdges";
                index = Integer.parseInt(f[4]); expected = Double.parseDouble(f[6]);
                bound = Double.parseDouble(f[8]) * (f32 ? Math.ulp(1.0f) : Math.ulp(1.0)) * Double.parseDouble(f[7]);
            } else {
                args.add(new LevyEdge[]{levy(f[1]),levy(f[2])});
                args.add(pair(a[3],a[4],f32));
                args.add(f[0].equals("hydrostatic") ? pair(a[5],a[6],f32) : scalar(a[5],f32));
                if (f[0].equals("point")) args.add(pair(a[6],a[7],f32));
                args.add(pair(Double.parseDouble(f[4]),Double.parseDouble(f[5]),f32));
                args.add(Integer.parseInt(f[6]));
                method = "levyEdges" + switch(f[0]) { case "uniform" -> "Uniform"; case "hydrostatic" -> "Hydrostatic"; default -> "Point"; };
                index = Integer.parseInt(f[7]); expected = Double.parseDouble(f[8]);
                bound = 1e-10 * Double.parseDouble(f[9]);
            }
            // Levy has no f32 oracle; replay its f64 table and test f32 against native f64 below.
            double got = value(call(method,f32,args),index);
            require(Double.isFinite(got) && Math.abs(got-expected) <= bound, line + " got=" + got);
            count++;
        }
        require(count > 1000, "reference coverage " + file);
        System.out.println("expanded " + file + ": " + count + " rows");
    }
    private static void invalid() {
        Plate p = new Plate(12,1,.3);
        AnnularEdge[] ae = {AnnularEdge.CLAMPED,AnnularEdge.FREE};
        LevyEdge[] le = {LevyEdge.CLAMPED,LevyEdge.FREE};
        Runnable[] calls = {
            () -> annularUniformEdges(p,ae,-1,.2,1,.5),
            () -> annularRing(p,ae,1,.2,1,2,.5),
            () -> levyEdgesUniform(p,le,new double[]{2,3},1,new double[]{1,0},0),
            () -> levyEdgesHydrostatic(p,le,new double[]{2,3},new double[]{1,Double.NaN},new double[]{1,0},1),
            () -> levyEdgesPoint(p,le,new double[]{2,3},1,new double[]{3,0},new double[]{1,0},1)
        };
        for (Runnable call : calls) {
            try { call.run(); throw new AssertionError("invalid input accepted"); }
            catch (PlatesException error) { require(error.kind() == PlatesException.Kind.INVALID_INPUT && !error.detail().field().isEmpty(), "error detail"); }
        }
        try { annularUniformEdges(p,new AnnularEdge[1],1,.2,1,.5); throw new AssertionError("edge length"); }
        catch (IllegalArgumentException expected) { /* Protect the native pair read. */ }
        PlateF32 pf = new PlateF32(12,1,.3f);
        double[] d = {levyEdgesUniform(p,le,new double[]{2,3},1,new double[]{1,0},41).w(), levyEdgesHydrostatic(p,le,new double[]{2,3},new double[]{1,2},new double[]{1,0},41).w(), levyEdgesPoint(p,le,new double[]{2,3},1,new double[]{1,.3},new double[]{1,0},41).w()};
        double[] f = {levyEdgesUniform(pf,le,new float[]{2,3},1,new float[]{1,0},41).w(), levyEdgesHydrostatic(pf,le,new float[]{2,3},new float[]{1,2},new float[]{1,0},41).w(), levyEdgesPoint(pf,le,new float[]{2,3},1,new float[]{1,.3f},new float[]{1,0},41).w()};
        for (int i=0;i<3;i++) require(Math.abs(d[i]-f[i]) <= 1e-4*Math.abs(d[i]), "f32 Levy");
    }
    /** Runs the expanded reference and rejection tests.
     * @param args unused
     * @throws Exception on a failed reference check
     */
    public static void main(String[] args) throws Exception {
        references(true,false); references(true,true); references(false,false); invalid();
        System.out.println("PLATE CASES GREEN");
    }
}
