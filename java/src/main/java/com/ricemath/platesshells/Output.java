// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.platesshells;

/** One output of an uncertain call: value, standard deviation and gradient over the inputs.
 * An output can be unavailable (a jump across a seam); reading it then throws.
 */
public final class Output {
    private final String name;
    private final double value;
    private final double stdDev;
    private final double[] gradient;
    private final String reason;
    private final String warning;
    Output(String name, double value, double stdDev, double[] gradient, String reason, String warning) {
        this.name = name; this.value = value; this.stdDev = stdDev; this.gradient = gradient; this.reason = reason; this.warning = warning;
    }
    java.util.List<String> warningTexts() { return warning == null ? java.util.List.of() : java.util.List.of(warning); }
    /** Tests the output.
     * @return true when value and standard deviation can be read
     */
    public boolean isAvailable() { return reason == null; }
    /** Gets the name of the output.
     * @return the output name
     */
    public String name() { return name; }
    private void need() {
        if (reason != null) throw new PlatesException(PlatesException.Kind.UNAVAILABLE, name, reason);
    }
    /** Gets the value; it has the same bits as the plain result.
     * @return value
     * @throws PlatesException if the output is unavailable
     */
    public double value() { need(); return value; }
    /** Gets the standard deviation, in the unit of the value.
     * @return standard deviation
     * @throws PlatesException if the output is unavailable
     */
    public double stdDev() { need(); return stdDev; }
    /** Gets the partial derivatives over all inputs in the plain order.
     * @return a copy of the gradient
     * @throws PlatesException if the output is unavailable
     */
    public double[] gradient() { need(); return gradient.clone(); }
    @Override public String toString() {
        return reason == null ? name + "=" + value + " +/- " + stdDev : name + "=unavailable (" + reason + ")";
    }
}
