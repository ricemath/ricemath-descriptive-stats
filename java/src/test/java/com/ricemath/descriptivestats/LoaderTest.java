package com.ricemath.descriptivestats;

/** Checks the platform names and the error of a platform that the jar does not hold. */
public final class LoaderTest {
    private LoaderTest() { }

    private static void check(boolean ok, String what) {
        if (!ok) { throw new AssertionError(what); }
    }

    /** Run the checks.
     * @param args unused
     */
    public static void main(String[] args) {
        check(Native.platform("Linux", "amd64").equals("linux-x86_64"), "linux");
        check(Native.platform("Mac OS X", "aarch64").equals("macos-aarch64"), "macos");
        check(Native.platform("Windows 11", "amd64").equals("windows-x86_64"), "windows");
        String text = Native.missingMessage("plan9-riscv", "lib.so");
        check(text.contains("plan9-riscv"), "platform named");
        check(text.contains("ricemath.descriptive-stats.lib"), "property named");
        System.out.println("loader test: ok");
    }
}
