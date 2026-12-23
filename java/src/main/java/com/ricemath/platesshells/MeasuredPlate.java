// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.platesshells;

import java.util.Objects;

/** Measured material inputs: modulus, thickness and Poisson ratio.
 * @param e modulus
 * @param h thickness
 * @param nu Poisson ratio
 */
public record MeasuredPlate(Measured e, Measured h, Measured nu) {
    /** Checks that no part is null. */
    public MeasuredPlate {
        Objects.requireNonNull(e, "e");
        Objects.requireNonNull(h, "h");
        Objects.requireNonNull(nu, "nu");
    }
    static Measured[] join(MeasuredPlate plate, Measured... rest) {
        Objects.requireNonNull(plate, "plate");
        Measured[] out = new Measured[3 + rest.length];
        out[0] = plate.e; out[1] = plate.h; out[2] = plate.nu;
        for (int i = 0; i < rest.length; i++) out[3 + i] = Objects.requireNonNull(rest[i], "measured input");
        return out;
    }
}
