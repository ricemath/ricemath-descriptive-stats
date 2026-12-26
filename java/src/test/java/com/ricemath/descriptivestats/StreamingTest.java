package com.ricemath.descriptivestats;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.List;

/** Replay of tests/data/streaming.tsv through the streaming classes, with the tolerances of the Rust test. */
public final class StreamingTest {
    private StreamingTest() { }

    private static void require(boolean condition, String message) {
        if (!condition) { throw new AssertionError(message); }
    }

    private static void near(double got, double want, double tol, double floor, String what) {
        require(Math.abs(got - want) <= tol * Math.max(Math.abs(want), floor), what + ": " + got + " vs " + want);
    }

    private static double[] list(String text) {
        return Arrays.stream(text.split(",")).mapToDouble(Double::parseDouble).toArray();
    }

    private static List<String[]> rows(String kind) throws Exception {
        return Files.readAllLines(Path.of("tests/data/streaming.tsv")).stream()
            .filter(l -> l.startsWith(kind + "\t")).map(l -> l.split("\t")).toList();
    }

    /** Run the replay and one invalid input per kind of failure.
     * @param args unused
     * @throws Exception when a check fails
     */
    public static void main(String[] args) throws Exception {
        for (String[] row : rows("moments")) {
            double[] xs = list(row[2]);
            double n = Double.parseDouble(row[3]);
            double mean = Double.parseDouble(row[4]);
            double m2 = Double.parseDouble(row[5]);
            RunningMoments one = new RunningMoments();
            for (double x : xs) { one.push(x); }
            RunningMoments left = new RunningMoments();
            RunningMoments right = new RunningMoments();
            left.pushArray(Arrays.copyOfRange(xs, 0, xs.length / 2));
            right.pushArray(Arrays.copyOfRange(xs, xs.length / 2, xs.length));
            left.merge(right);
            for (RunningMoments m : new RunningMoments[] {one, left}) {
                double tol = m == one ? 1e-12 : 1e-13;
                require(m.count() == (long) n, "count");
                near(m.mean(), mean, tol, 0, "mean");
                near(m.variancePopulation(), m2 / n, tol, 0, "variance_population");
                require(m.min() == Double.parseDouble(row[8]) && m.max() == Double.parseDouble(row[9]), "min max");
                if (n >= 2) { near(m.variance(), m2 / (n - 1), tol, 0, "variance"); }
            }
        }
        for (String[] row : rows("weighted")) {
            RunningWeighted w = new RunningWeighted();
            w.pushArray(list(row[2]), list(row[3]));
            near(w.sumOfWeights(), Double.parseDouble(row[4]), 1e-13, 0, "sum_of_weights");
            near(w.mean(), Double.parseDouble(row[5]), 1e-13, 0, "weighted mean");
            near(w.variance(), Double.parseDouble(row[6]) / Double.parseDouble(row[4]), 1e-12, 0, "weighted variance");
        }
        for (String[] row : rows("cov")) {
            RunningCovariance c = new RunningCovariance();
            c.pushArray(list(row[2]), list(row[3]));
            double sxx = Double.parseDouble(row[6]);
            double sxy = Double.parseDouble(row[8]);
            near(c.slope(), sxy / sxx, 1e-12, 1.0, "slope");
            near(c.covariance(), sxy / (c.count() - 1), 1e-12, 1.0, "covariance");
        }
        for (String[] row : rows("ewm")) {
            ExponentialMoments e = new ExponentialMoments(Double.parseDouble(row[2]));
            e.pushArray(list(row[3]));
            near(e.mean(), Double.parseDouble(row[4]), 1e-13, 1.0, "ewm mean");
        }
        RunningMomentsF32 f = new RunningMomentsF32();
        f.pushArray(new float[] {1f, 2f, 3f, 4f});
        near(f.mean(), 2.5, 1e-6, 0, "f32 mean");
        RunningMoments bad = new RunningMoments();
        boolean raised = false;
        try { bad.push(Double.NaN); } catch (StatsException e) { raised = true; }
        require(raised, "NaN must raise");
        raised = false;
        try { bad.mean(); } catch (StatsException e) { raised = true; }
        require(raised, "empty mean must raise");
        raised = false;
        try { new ExponentialMoments(0.0); } catch (StatsException e) { raised = true; }
        require(raised, "alpha 0 must raise");
        System.out.println("streaming ok");
    }
}
