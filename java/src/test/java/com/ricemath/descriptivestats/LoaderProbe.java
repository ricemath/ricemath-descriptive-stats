package com.ricemath.descriptivestats;

/** Isolated process for native loader tests. */
public final class LoaderProbe {
    private LoaderProbe() { }
    /** Load the library and perform a call.
     * @param args unused
     */
    public static void main(String[] args) {
        if (Stats.mean(new double[] {1, 2, 3}) != 2) { throw new AssertionError("loader result"); }
        System.out.println("loader: ok");
    }
}
