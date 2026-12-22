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
        String platform = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT)
            .replaceAll("[^a-z0-9]", "") + "-" + System.getProperty("os.arch");
        for (String resource : new String[] {"/native/" + platform + "/" + file, "/" + file}) {
            try (InputStream input = NativeLibrary.class.getResourceAsStream(resource)) {
                if (input != null) {
                    Path extracted = Files.createTempDirectory("platesshells-").resolve(file);
                    extracted.getParent().toFile().deleteOnExit();
                    extracted.toFile().deleteOnExit();
                    Files.copy(input, extracted, StandardCopyOption.REPLACE_EXISTING);
                    return SymbolLookup.libraryLookup(extracted, Arena.global());
                }
            } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError error) { failures.add(error); }
        }
        try {
            System.loadLibrary("ricemath_plates_shells_capi");
            return SymbolLookup.loaderLookup();
        } catch (UnsatisfiedLinkError error) { failures.add(error); }
        UnsatisfiedLinkError error = new UnsatisfiedLinkError("Cannot load " + file
            + "; set -Dricemath.plates-shells.lib=/path/to/" + file
            + " or RICEMATH_PLATES_SHELLS_LIB, or install it on java.library.path");
        failures.forEach(error::addSuppressed);
        throw error;
    }
}
