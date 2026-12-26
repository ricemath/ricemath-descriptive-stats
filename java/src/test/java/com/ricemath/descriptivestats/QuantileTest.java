package com.ricemath.descriptivestats;

import java.util.Arrays;

/** Running histogram and quantile sketch: the oracle is the exact quantile and the direct bin count of the same values. */
public final class QuantileTest {
    private static final double ALPHA = 0.01;
    private static final double[] PROBS = {0.01, 0.5, 0.95, 0.99};

    private QuantileTest() { }

    private static void require(boolean condition, String message) {
        if (!condition) { throw new AssertionError(message); }
    }

    private static double[] data(int n) {
        long s = 12345;
        double[] out = new double[n];
        for (int i = 0; i < n; i++) {
            s = (s * 69069L + 1L) % 4294967296L;
            out[i] = -400.0 + 999.0 * ((s + 0.5) / 4294967296.0) + 1.0;
        }
        return out;
    }

    private static double exact(double[] xs, double q) {
        double[] sorted = xs.clone();
        Arrays.sort(sorted);
        int rank = (int) Math.min(Math.max(Math.ceil(q * xs.length), 1), xs.length);
        return sorted[rank - 1];
    }

    private static double[] edges() {
        double[] e = new double[101];
        for (int i = 0; i <= 100; i++) { e[i] = -400.0 + 10.0 * i; }
        return e;
    }

    private static long[] direct(double[] xs, double[] edges) {
        long[] counts = new long[edges.length - 1];
        for (double x : xs) {
            for (int i = 0; i + 1 < edges.length; i++) {
                if (x >= edges[i] && x < edges[i + 1]) { counts[i]++; break; }
            }
        }
        return counts;
    }

    private static boolean raises(Runnable r) {
        try { r.run(); } catch (StatsException e) { return true; }
        return false;
    }

    /** Run the checks.
     * @param args unused
     */
    public static void main(String[] args) {
        double[] xs = data(5000);
        QuantileSketch sk = new QuantileSketch(ALPHA, 1e-3, 2000);
        sk.pushArray(xs);
        for (double q : PROBS) {
            SketchQuantile got = sk.quantile(q);
            double want = exact(xs, q);
            require(got.boundHolds(), "bound " + q);
            require(Math.abs(got.value() - want) <= ALPHA * Math.abs(want) * (1 + 1e-9), "sketch " + q);
        }
        RunningHistogram h = new RunningHistogram(edges());
        h.pushArray(xs);
        require(Arrays.equals(h.counts(), direct(xs, edges())), "histogram counts");
        double[] bin = h.quantileBins(0.5);
        require(bin[0] <= exact(xs, 0.5) && exact(xs, 0.5) <= bin[1], "histogram quantile bin");

        double[] left = Arrays.copyOfRange(xs, 0, 1111);
        double[] right = Arrays.copyOfRange(xs, 1111, xs.length);
        QuantileSketch a = new QuantileSketch(ALPHA, 1e-3, 2000);
        a.pushArray(left);
        QuantileSketch b = new QuantileSketch(ALPHA, 1e-3, 2000);
        b.pushArray(right);
        a.merge(b);
        for (int i = 0; i <= 20; i++) { require(a.quantile(i / 20.0).equals(sk.quantile(i / 20.0)), "sketch merge " + i); }
        RunningHistogram ha = new RunningHistogram(edges());
        ha.pushArray(left);
        RunningHistogram hb = new RunningHistogram(edges());
        hb.pushArray(right);
        ha.merge(hb);
        require(Arrays.equals(ha.counts(), h.counts()), "histogram merge");

        double[] dirty = new double[xs.length + 4];
        System.arraycopy(xs, 0, dirty, 0, 500);
        dirty[500] = Double.NaN;
        dirty[501] = Double.POSITIVE_INFINITY;
        dirty[502] = Double.NEGATIVE_INFINITY;
        dirty[503] = Double.NaN;
        System.arraycopy(xs, 500, dirty, 504, xs.length - 500);
        QuantileSketch ds = new QuantileSketch(ALPHA, 1e-3, 2000);
        require(ds.pushArraySkipping(dirty) == 4, "sketch skipped");
        for (double q : PROBS) { require(ds.quantile(q).equals(sk.quantile(q)), "sketch skip " + q); }
        RunningHistogram dh = new RunningHistogram(edges());
        require(dh.pushArraySkipping(dirty) == 4, "histogram skipped");
        require(Arrays.equals(dh.counts(), h.counts()), "histogram skip");

        RunningHistogram empty = new RunningHistogram(edges());
        empty.pushArray(new double[0]);
        require(empty.pushArraySkipping(new double[0]) == 0, "empty skipped");
        require(raises(() -> empty.pushArray(new double[] {1.0, Double.NaN})), "NaN must raise");
        require(raises(() -> empty.quantileBins(0.5)), "empty quantile must raise");
        require(raises(() -> empty.quantileBins(2.0)), "bad probability must raise");
        require(raises(() -> new RunningHistogram(new double[] {3.0, 2.0, 1.0})), "edges must increase");
        require(raises(() -> new QuantileSketch(2.0, 1e-3, 100)), "bad error must raise");
        require(raises(() -> new QuantileSketch(ALPHA, 1e-3, 0)), "zero length must raise");
        require(raises(() -> empty.merge(new RunningHistogram(new double[] {0.0, 1.0, 2.0}))), "unequal edges must raise");
        QuantileSketchF32 f = new QuantileSketchF32(ALPHA, 1e-3, 2000);
        f.pushArray(new double[] {1.0, 2.0, 3.0});
        require(Math.abs(f.quantile(0.5).value() - 2.0) <= 0.05, "f32 sketch");
        RunningHistogramF32 fh = new RunningHistogramF32(new double[] {0.0, 2.0, 4.0});
        fh.pushArray(new double[] {1.0, 3.0, 3.5});
        require(Arrays.equals(fh.counts(), new long[] {1, 2}), "f32 histogram");
        System.out.println("quantiles ok");
    }
}
