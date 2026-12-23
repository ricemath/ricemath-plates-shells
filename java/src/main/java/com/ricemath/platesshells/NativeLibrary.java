// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.platesshells;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.SymbolLookup;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.List;

final class NativeLibrary {
    private NativeLibrary() {}
    static String platform(String osName, String architecture) {
        String os = osName.toLowerCase(java.util.Locale.ROOT);
        os = os.startsWith("windows") ? "windows"
            : os.equals("mac os x") || os.equals("darwin") ? "macos"
            : os.equals("linux") ? "linux" : os.replaceAll("[^a-z0-9]", "");
        String arch = architecture.toLowerCase(java.util.Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch.replaceAll("[^a-z0-9_]", "");
        };
        return os + "-" + arch;
    }
    // Native library loading is the required FFM boundary.
    @SuppressWarnings("restricted")
    static SymbolLookup load() {
        String file = System.mapLibraryName("ricemath_plates_shells_capi");
        List<Throwable> failures = new ArrayList<>();
        String[] paths = {System.getProperty("ricemath.plates-shells.lib"),
            System.getenv("RICEMATH_PLATES_SHELLS_LIB")};
        for (String path : paths) {
            if (path != null && !path.isBlank()) {
                try { return SymbolLookup.libraryLookup(Path.of(path).toAbsolutePath(), Arena.global()); }
                catch (IllegalArgumentException | UnsatisfiedLinkError error) { failures.add(error); }
            }
        }
        String platform = platform(System.getProperty("os.name"), System.getProperty("os.arch"));
        for (String resource : new String[] {"/native/" + platform + "/" + file, "/" + file}) {
            try (InputStream input = NativeLibrary.class.getResourceAsStream(resource)) {
                if (input != null) {
                    Path folder = Files.createTempDirectory("platesshells-");
                    Path extracted = folder.resolve(file);
                    Arena arena = Arena.ofShared();
                    try {
                        Files.copy(input, extracted, StandardCopyOption.REPLACE_EXISTING);
                        SymbolLookup lookup = SymbolLookup.libraryLookup(extracted, arena);
                        Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                            arena.close();
                            try {
                                Files.deleteIfExists(extracted);
                                Files.deleteIfExists(folder);
                            } catch (IOException error) {
                                folder.toFile().deleteOnExit();
                                extracted.toFile().deleteOnExit();
                            }
                        }, "platesshells-native-cleanup"));
                        return lookup;
                    } catch (IOException | RuntimeException | UnsatisfiedLinkError error) {
                        arena.close();
                        Files.deleteIfExists(extracted);
                        Files.deleteIfExists(folder);
                        throw error;
                    }
                }
            } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError error) { failures.add(error); }
        }
        try {
            System.loadLibrary("ricemath_plates_shells_capi");
            return SymbolLookup.loaderLookup();
        } catch (UnsatisfiedLinkError error) { failures.add(error); }
        UnsatisfiedLinkError error = new UnsatisfiedLinkError("Cannot load " + file + " for platform " + platform
            + "; set -Dricemath.plates-shells.lib=/path/to/" + file
            + " or RICEMATH_PLATES_SHELLS_LIB, or install it on java.library.path");
        failures.forEach(error::addSuppressed);
        throw error;
    }
}
