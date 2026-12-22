// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.platesshells;

import java.nio.file.*;
import java.util.*;
import java.util.concurrent.TimeUnit;
import java.util.regex.*;

/** Compiles and runs the exact complete example printed in the user page. */
public final class PageTest {
    private PageTest() {}
    private static String run(List<String> command) throws Exception {
        Process process = new ProcessBuilder(command).redirectErrorStream(true).start();
        if (!process.waitFor(10, TimeUnit.SECONDS)) { process.destroyForcibly(); throw new AssertionError("example timeout"); }
        String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if (process.exitValue() != 0) throw new AssertionError(output);
        return output.replace("\r\n", "\n");
    }
    /** Checks the complete example and error output.
     * @param args native library path
     * @throws Exception on a failed check
     */
    public static void main(String[] args) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        Matcher source = Pattern.compile("```java\\n(.*?)```", Pattern.DOTALL).matcher(page);
        Matcher expected = Pattern.compile("Output:\\n\\n```text\\n(.*?)```", Pattern.DOTALL).matcher(page);
        int examples = 0;
        while (source.find()) {
        if (!expected.find()) throw new AssertionError("example output missing");
        examples++;
        Path folder = Files.createTempDirectory(Path.of("target/java"), "example-");
        Path file = folder.resolve("Example.java");
        Files.writeString(file, source.group(1));
        String home = System.getProperty("java.home");
        String classes = System.getProperty("java.class.path");
        run(List.of(Path.of(home, "bin", "javac").toString(), "--release", "22", "-Xlint:all", "-Werror", "-cp", classes, "-d", folder.toString(), file.toString()));
        String output = run(List.of(Path.of(home, "bin", "java").toString(), "-XX:-UsePerfData", "--enable-native-access=ALL-UNNAMED",
            "-Dricemath.plates-shells.lib=" + Path.of(args[0]).toAbsolutePath(), "-cp", classes + java.io.File.pathSeparator + folder, "Example"));
        if (!output.equals(expected.group(1))) throw new AssertionError("example output: " + output);
        }
        if (examples != 2) throw new AssertionError("example count " + examples);
        System.out.println("user page examples and error output: pass");
    }
}
