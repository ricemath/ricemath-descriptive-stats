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
    public static void main(String[] args) throws Exception {
        check(Native.platform("Linux", "amd64").equals("linux-x86_64"), "linux");
        check(Native.platform("Mac OS X", "aarch64").equals("macos-aarch64"), "macos");
        check(Native.platform("Windows 11", "amd64").equals("windows-x86_64"), "windows");
        String text = Native.missingMessage("plan9-riscv", "lib.so");
        check(text.contains("plan9-riscv"), "platform named");
        check(text.contains("ricemath.descriptive-stats.lib"), "property named");
        ProcessBuilder builder = new ProcessBuilder(
            java.nio.file.Path.of(System.getProperty("java.home"), "bin", "java").toString(),
            "--enable-native-access=ALL-UNNAMED", "-Djava.library.path=",
            "-cp", System.getProperty("java.class.path"), LoaderProbe.class.getName(), "missing");
        builder.environment().remove("RICEMATH_DESCRIPTIVE_STATS_LIB");
        Process process = builder.redirectErrorStream(true).start();
        if (!process.waitFor(10, java.util.concurrent.TimeUnit.SECONDS)) {
            process.destroyForcibly();
            throw new AssertionError("missing platform probe timed out");
        }
        String output = new String(process.getInputStream().readAllBytes(),
            java.nio.charset.StandardCharsets.UTF_8);
        check(process.exitValue() != 0, "missing platform fails");
        check(output.contains("platform plan9-riscv"), output);
        check(output.contains("ricemath.descriptive-stats.lib"), output);
        System.out.println("loader test: ok");
    }
}
