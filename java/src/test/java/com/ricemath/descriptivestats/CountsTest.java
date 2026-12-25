package com.ricemath.descriptivestats;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** Replay of tests/fixtures/categorical.tsv and p_adjust_cases.tsv with the tolerances of the Rust tests. */
public final class CountsTest {
    private CountsTest() { }

    private static void require(boolean condition, String message) {
        if (!condition) { throw new AssertionError(message); }
    }

    private static long[] counts(String text) {
        return Arrays.stream(text.split(",")).mapToLong(Long::parseLong).toArray();
    }

    private static List<String[]> rows(String file, String kind) throws IOException {
        List<String[]> out = new ArrayList<>();
        for (String line : Files.readAllLines(Path.of("tests/fixtures", file))) {
            if (!line.isEmpty() && line.charAt(0) != '#' && line.startsWith(kind + "\t")) { out.add(line.split("\t")); }
        }
        return out;
    }

    private static void stat(double got, String want, String at) {
        double w = Double.parseDouble(want);
        require(Math.abs(got - w) <= 1e-12 * Math.abs(w) + 1e-300, at + " statistic " + got + " vs " + w);
    }

    private static void pvalue(double got, String want, String at) {
        double w = Double.parseDouble(want);
        require(Math.abs(got - w) <= 1e-10 * Math.abs(w) + 1e-300, at + " p " + got + " vs " + w);
    }

    private static int method(String name) {
        return switch (name) {
            case "bonferroni" -> 0;
            case "sidak" -> 1;
            case "holm" -> 2;
            case "holm_sidak", "holm-sidak" -> 3;
            case "hochberg" -> 4;
            case "bh" -> 5;
            case "by" -> 6;
            default -> throw new IllegalArgumentException(name);
        };
    }

    private static double[] list(String text) {
        return Arrays.stream(text.trim().split(" ")).mapToDouble(Double::parseDouble).toArray();
    }

    private static void tables() throws IOException {
        for (String[] r : rows("categorical.tsv", "indep")) {
            long[] v = counts(r[1]);
            Stats.Categorical got = Stats.chiSquareIndependence(Arrays.copyOfRange(v, 2, v.length - 1), v[0], v[1], (int) v[v.length - 1]);
            stat(got.statistic(), r[2], r[1]);
            pvalue(got.pValue(), r[4], r[1]);
        }
        for (String[] r : rows("categorical.tsv", "gindep")) {
            long[] v = counts(r[1]);
            Stats.Categorical got = Stats.gTestIndependence(Arrays.copyOfRange(v, 2, v.length), v[0], v[1]);
            stat(got.statistic(), r[2], r[1]);
            pvalue(got.pValue(), r[4], r[1]);
        }
        for (String[] r : rows("categorical.tsv", "cramer")) {
            long[] v = counts(r[1]);
            stat(Stats.cramersV(Arrays.copyOfRange(v, 2, v.length), v[0], v[1]), r[2], r[1]);
        }
        for (String[] r : rows("categorical.tsv", "phi")) {
            long[] v = counts(r[1]);
            stat(Stats.phiCoefficient(v[0], v[1], v[2], v[3]), r[2], r[1]);
        }
        for (String kind : new String[] {"gof", "ggof"}) {
            for (String[] r : rows("categorical.tsv", kind)) {
                String[] parts = r[1].split(";");
                double[] expected = list(parts[2].replace(',', ' '));
                long par = Long.parseLong(parts[0]);
                Stats.Categorical got = kind.equals("gof")
                    ? Stats.chiSquareGof(counts(parts[1]), expected, par)
                    : Stats.gTestGof(counts(parts[1]), expected, par);
                stat(got.statistic(), r[2], r[1]);
                pvalue(got.pValue(), r[4], r[1]);
            }
        }
        for (String[] r : rows("categorical.tsv", "mcnemar")) {
            long[] v = counts(r[1]);
            Stats.TestResult got = Stats.mcnemar(v[0], v[1], (int) v[2]);
            stat(got.statistic(), r[2], r[1]);
            pvalue(got.pValue(), r[4], r[1]);
        }
    }

    private static int adjustments() throws IOException {
        List<double[]> lists = new ArrayList<>();
        double[] hand = {0.01, 0.04, 0.03, 0.005};
        int checked = 0;
        for (String line : Files.readAllLines(Path.of("tests/fixtures/p_adjust_cases.tsv"))) {
            String[] f = line.split("\t");
            if (f[0].equals("P")) {
                lists.add(list(f[2]));
            } else if (f[0].equals("R") && Integer.parseInt(f[1]) < 40) {
                double[] p = lists.get(Integer.parseInt(f[1]));
                double alpha = Double.parseDouble(f[3]);
                byte[] flags = new byte[p.length];
                long count = Stats.reject(p, alpha, method(f[2]), flags, new long[p.length]);
                double[] adj = new double[p.length];
                Stats.pAdjust(p, method(f[2]), adj, new long[p.length]);
                long want = 0;
                for (int i = 0; i < p.length; i++) {
                    byte w = (byte) (f[4].charAt(i) == '1' ? 1 : 0);
                    want += w;
                    require(flags[i] == w, "reject set " + f[2] + " " + f[3]);
                    require((adj[i] <= alpha ? 1 : 0) == w, "adjusted set " + f[2] + " " + f[3]);
                }
                require(count == want, "reject count");
                checked++;
            } else if (f[0].equals("H")) {
                double[] adj = new double[4];
                Stats.pAdjust(hand, method(f[1]), adj, new long[4]);
                double[] want = list(f[2]);
                for (int i = 0; i < 4; i++) { require(Math.abs(adj[i] - want[i]) <= 1e-12, "hand " + f[1]); }
            }
        }
        return checked;
    }

    private static void expectError(Runnable action, String what) {
        try {
            action.run();
        } catch (StatsException e) {
            return;
        }
        throw new AssertionError("no StatsException: " + what);
    }

    /** Run the replay.
     * @param args unused
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        tables();
        int checked = adjustments();
        require(checked > 100, "rows " + checked);
        require(Math.abs(Stats.chiSquareGofUniform(new long[] {10, 20, 30}).statistic() - 10.0) < 1e-12, "uniform");
        require(Math.abs(Stats.chiSquareGofUniformF32(new long[] {10, 20, 30}).statistic() - 10.0f) < 1e-4f, "uniform f32");
        double[] out = new double[4];
        Stats.pAdjust(new double[] {0.01, 0.04, 0.03, 0.005}, 2, out, new long[4]);
        require(Arrays.toString(out).equals("[0.03, 0.06, 0.06, 0.02]"), "README example " + Arrays.toString(out));
        require(Files.readString(Path.of("java/README.md")).contains("[0.03, 0.06, 0.06, 0.02]"), "README shows the output");
        expectError(() -> Stats.chiSquareIndependence(new long[] {5}, 1, 1, 0), "one cell");
        expectError(() -> Stats.pAdjust(new double[] {0.5, 1.5}, 2, new double[2], new long[2]), "p above 1");
        expectError(() -> Stats.reject(new double[] {0.5}, 2.0, 2, new byte[1], new long[1]), "alpha above 1");
        System.out.println("Count tests and p-value adjustments: " + checked + " rows ok");
    }
}
