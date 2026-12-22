// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.platesshells;

import java.nio.file.*;
import java.util.*;
import java.util.concurrent.TimeUnit;
import java.util.jar.*;

/** Fresh-process loader precedence and packaged-resource checks. */
public final class LoaderTest {
    private LoaderTest() {}
    private static String run(String classpath, String property, String environment, String search, boolean success) throws Exception {
        List<String> command = new ArrayList<>(List.of(
            Path.of(System.getProperty("java.home"), "bin", "java").toString(),
            "--enable-native-access=ALL-UNNAMED", "-Djava.library.path=" + search));
        if (property != null) command.add("-Dricemath.plates-shells.lib=" + property);
        command.addAll(List.of("-cp", classpath, LoaderTest.class.getName(), "probe"));
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_PLATES_SHELLS_LIB");
        if (environment != null) builder.environment().put("RICEMATH_PLATES_SHELLS_LIB", environment);
        Process process = builder.start();
        if (!process.waitFor(10, TimeUnit.SECONDS)) { process.destroyForcibly(); throw new AssertionError("loader timeout"); }
        String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if ((process.exitValue() == 0) != success || (success && !output.contains("LOADED"))) throw new AssertionError(output);
        return output;
    }
    /** Runs loader checks, or acts as a child-process probe.
     * @param args native shared library path, or probe
     * @throws Exception on a failed check
     */
    public static void main(String[] args) throws Exception {
        if (args[0].equals("probe")) {
            if (PlatesShells.spherePressure(2.0, 3.0).nHoop() != 3) throw new AssertionError("native result");
            System.out.println("LOADED"); return;
        }
        Path library = Path.of(args[0]).toAbsolutePath();
        String classes = System.getProperty("java.class.path");
        String invalid = library.resolveSibling("missing-native-file").toString();
        run(classes, library.toString(), invalid, "", true);
        run(classes, invalid, library.toString(), "", true);
        run(classes, null, library.toString(), "", true);
        run(classes, null, null, library.getParent().toString(), true);
        String failure = run(classes, invalid, null, "", false);
        if (!failure.contains("ricemath.plates-shells.lib") || !failure.contains(library.getFileName().toString())) throw new AssertionError(failure);
        Path jar = Files.createTempFile(Path.of("target/java"), "loader-", ".jar");
        try (JarOutputStream output = new JarOutputStream(Files.newOutputStream(jar));
             var files = Files.walk(Path.of(classes))) {
            for (Path path : files.filter(Files::isRegularFile).toList()) {
                output.putNextEntry(new JarEntry(Path.of(classes).relativize(path).toString().replace('\\', '/')));
                Files.copy(path, output); output.closeEntry();
            }
            output.putNextEntry(new JarEntry(library.getFileName().toString()));
            Files.copy(library, output); output.closeEntry();
        }
        run(jar.toString(), null, null, "", true);
        System.out.println("loader: property, environment, jar, system, failure: pass");
    }
}
