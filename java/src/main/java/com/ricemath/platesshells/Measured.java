// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.platesshells;

/** One measured number: a value and its standard deviation, in the unit of the value.
 * @param value nominal value
 * @param stdDev standard deviation; zero is an exact input
 */
public record Measured(double value, double stdDev) {
    /** Checks the standard deviation.
     * @throws PlatesException of kind BAD_STD_DEV if stdDev is negative, infinite or NaN
     */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new PlatesException(PlatesException.Kind.BAD_STD_DEV, "std_dev", "std_dev is negative, infinite or NaN");
        }
    }
    /** Makes an exact input.
     * @param x the value
     * @return the value with standard deviation zero
     */
    public static Measured exact(double x) { return new Measured(x, 0.0); }
    static Measured[] join(Measured... items) {
        for (Measured item : items) java.util.Objects.requireNonNull(item, "measured input");
        return items;
    }
    static double[] values(Measured[] items) {
        double[] out = new double[items.length];
        for (int i = 0; i < out.length; i++) out[i] = items[i].value;
        return out;
    }
    static double[] stdDevs(Measured[] items) {
        double[] out = new double[items.length];
        for (int i = 0; i < out.length; i++) out[i] = items[i].stdDev;
        return out;
    }
}
