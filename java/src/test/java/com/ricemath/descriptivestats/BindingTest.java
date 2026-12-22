package com.ricemath.descriptivestats;

/** Plain Java entry point for the binding contract. */
public final class BindingTest {
    private BindingTest() { }
    /** Run contract tests.
     * @param args unused
     */
    public static void main(String[] args) {
        if (Stats.mean(new double[] {1, 2, 3}) != 2) {
            throw new AssertionError("mean");
        }
        System.out.println("Java binding contract: ok");
    }
}
