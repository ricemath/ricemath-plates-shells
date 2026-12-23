// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.platesshells;

import java.util.List;

/** Uncertain shell result with the two components of Result2.
 * @param nMeridian meridian force
 * @param nHoop hoop force
 * @param warnings near_limit warnings, each naming an input; empty when there are none
 */
public record Uncertain2(Output nMeridian, Output nHoop, List<String> warnings) {
    /** Copies the warning list. */
    public Uncertain2 { warnings = List.copyOf(warnings); }
    @Override public String toString() {
        return "Uncertain2[" + nMeridian + ", " + nHoop + (warnings.isEmpty() ? "" : "; warnings=" + warnings) + "]";
    }
}
