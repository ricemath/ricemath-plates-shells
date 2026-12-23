// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.platesshells;

import java.util.List;

/** Uncertain plate result with the five components of Result5.
 * @param w deflection
 * @param slope slope
 * @param mr radial moment
 * @param mt tangential moment
 * @param shear shear
 * @param warnings near_limit warnings, each naming an input; empty when there are none
 */
public record Uncertain5(Output w, Output slope, Output mr, Output mt, Output shear, List<String> warnings) {
    /** Copies the warning list. */
    public Uncertain5 { warnings = List.copyOf(warnings); }
    @Override public String toString() {
        return "Uncertain5[" + w + ", " + slope + ", " + mr + ", " + mt + ", " + shear + (warnings.isEmpty() ? "" : "; warnings=" + warnings) + "]";
    }
}
