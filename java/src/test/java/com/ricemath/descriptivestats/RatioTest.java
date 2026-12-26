package com.ricemath.descriptivestats;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.OptionalDouble;

/** Replay of tests/data/ratio.tsv: the kind and the limits of the ratio of two sample means. */
public final class RatioTest {
    private RatioTest() { }

    private static void require(boolean condition, String message) {
        if (!condition) { throw new AssertionError(message); }
    }

    private static double[] list(String text) {
        String[] parts = text.split(",");
        double[] out = new double[parts.length];
        for (int i = 0; i < parts.length; i++) { out[i] = Double.parseDouble(parts[i]); }
        return out;
    }

    private static void close(OptionalDouble got, double want, double scale, String what) {
        require(got.isPresent() && Math.abs(got.getAsDouble() - want) <= 1e-9 * scale, what + ": " + got + " vs " + want);
    }

    private static int kindCode(String name) {
        return switch (name) { case "bounded" -> 0; case "outside" -> 1; default -> 4; };
    }

    /** Run the replay.
     * @param args unused
     * @throws IOException when the oracle file cannot be read
     */
    public static void main(String[] args) throws IOException {
        int count = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/ratio.tsv"))) {
            if (line.isEmpty() || line.charAt(0) == '#') { continue; }
            String[] f = line.split("\t", -1);
            int variances = f[3].equals("welch") ? 1 : 0;
            double confidence = Double.parseDouble(f[4]);
            Stats.Ratio r;
            if (f[0].equals("ratio_of_means_from_summary")) {
                double[] a = list(f[1]);
                double[] b = list(f[2]);
                r = Stats.ratioOfMeansFromSummary(a[0], a[1], (long) a[2], b[0], b[1], (long) b[2], variances, confidence);
            } else if (f[0].equals("ratio_of_means_paired")) {
                r = Stats.ratioOfMeansPaired(list(f[1]), list(f[2]), confidence);
            } else {
                r = Stats.ratioOfMeans(list(f[1]), list(f[2]), variances, confidence);
            }
            require(r.kind() == kindCode(f[5]), "kind " + r.kind() + " vs " + f[5]);
            if (f[5].equals("unlimited")) {
                require(r.lowerLimit().isEmpty() && r.upperLimit().isEmpty()
                    && r.upToLimit().isEmpty() && r.fromLimit().isEmpty(), "unlimited gives no number");
                count++;
                continue;
            }
            double lo = Double.parseDouble(f[9]);
            double hi = Double.parseDouble(f[10]);
            double scale = Math.max(Math.max(Math.abs(lo), Math.abs(hi)), Math.abs(Double.parseDouble(f[6])));
            if (f[5].equals("bounded")) {
                close(r.lowerLimit(), lo, scale, "lower");
                close(r.upperLimit(), hi, scale, "upper");
                require(r.upToLimit().isEmpty() && r.fromLimit().isEmpty(), "bounded has no half-lines");
            } else {
                close(r.upToLimit(), lo, scale, "up_to");
                close(r.fromLimit(), hi, scale, "from");
                require(r.lowerLimit().isEmpty() && r.upperLimit().isEmpty(), "outside has no interval");
            }
            count++;
        }
        require(count > 100, "rows replayed");
        System.out.println("Ratio of means: " + count + " oracle rows ok");
    }
}
