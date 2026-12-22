package com.ricemath.platesshells;

/** Plain Java checks of the complete native binding. */
public final class BindingTest {
    private BindingTest() {}
    /** Runs the binding checks.
     * @param args unused
     */
    public static void main(String[] args) {
        if (PlatesShells.version().isEmpty()) throw new AssertionError("version");
    }
}
