package com.ricemath.descriptivestats;

/** Isolated process for native loader tests. */
public final class LoaderProbe {
    private LoaderProbe() { }
    /** Load the library and perform a call.
     * @param args use "missing" to request an absent platform
     */
    public static void main(String[] args) {
        if (args.length > 0 && args[0].equals("missing")) {
            // Initialize FFM on the real host before simulating the missing jar platform.
            Native.platform(System.getProperty("os.name"), System.getProperty("os.arch"));
            System.setProperty("os.name", "Plan9");
            System.setProperty("os.arch", "riscv");
        }
        if (Stats.mean(new double[] {1, 2, 3}) != 2) { throw new AssertionError("loader result"); }
        System.out.println("loader: ok");
    }
}
