package com.ricemath.descriptivestats;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/** Replay of tests/fixtures/ecdf_tests.tsv and censored.tsv with the tolerances of the Rust tests. */
public final class SampleTest {
    private SampleTest() { }

    private static void require(boolean condition, String message) {
        if (!condition) { throw new AssertionError(message); }
    }

    private static void close(double got, double want, double tol, String what) {
        require(Math.abs(got - want) <= tol * (1.0 + Math.abs(want)), what + ": " + got + " vs " + want);
    }

    private static double num(String s) {
        String[] p = s.split("/");
        return p.length == 2 ? Double.parseDouble(p[0]) / Double.parseDouble(p[1]) : Double.parseDouble(s);
    }

    private static List<String[]> lines(String file, String kind) throws IOException {
        List<String[]> rows = new ArrayList<>();
        for (String line : Files.readAllLines(Path.of("tests/fixtures/" + file))) {
            if (line.isEmpty() || line.charAt(0) == '#') { continue; }
            String[] f = line.split("\t", -1);
            if (f[0].equals(kind)) { rows.add(f); }
        }
        return rows;
    }

    private static double[] values(String text) {
        String[] parts = text.split(",");
        double[] out = new double[parts.length];
        for (int i = 0; i < parts.length; i++) { out[i] = Double.parseDouble(parts[i].split(":")[0]); }
        return out;
    }

    private static byte[] flags(String text) {
        String[] parts = text.split(",");
        byte[] out = new byte[parts.length];
        for (int i = 0; i < parts.length; i++) { out[i] = (byte) (parts[i].split(":")[1].equals("1") ? 1 : 0); }
        return out;
    }

    private static int side(String name) { return name.startsWith("left") ? 1 : 0; }

    private static Map<String, Map<String, Double>> group(List<String[]> rows) {
        Map<String, Map<String, Double>> out = new LinkedHashMap<>();
        for (String[] r : rows) {
            out.computeIfAbsent(r[1] + "|" + r[2], k -> new LinkedHashMap<>()).put(r[5], num(r[6]));
        }
        return out;
    }

    private static void invalid(Runnable call, String what) {
        try { call.run(); } catch (StatsException e) { return; }
        throw new AssertionError(what + ": no error");
    }

    private static int replay() throws IOException {
        int count = 0;
        for (String[] r : lines("ecdf_tests.tsv", "ks_volume")) {
            int n = Integer.parseInt(r[1]);
            double[] scratch = new double[(int) Stats.ksOneSampleWorkLen(n)];
            close(1.0 - Stats.kolmogorovExactSf(n, num(r[2]), scratch), num(r[3]), 1e-12, "ks_volume");
            count++;
        }
        for (String[] r : lines("ecdf_tests.tsv", "ad_sf")) {
            long copies = Long.parseLong(r[1]);
            close(Stats.andersonDarlingSf(num(r[2]), copies), num(r[3]), 1e-8, "ad_sf");
            close(Stats.andersonDarlingSfAt(num(r[2]), copies, 0.5), num(r[3]), 1e-8, "ad_sf_at");
            count++;
        }
        for (String[] r : lines("censored.tsv", "iv")) {
            String[] co = r[2].split("\\|");
            Stats.Interval i = Stats.kaplanMeierInterval(num(r[3]), num(r[4]), side(co[0]), num(co[1]));
            close(r[5].equals("low") ? i.lower() : i.upper(), num(r[6]), 1e-12, "iv");
            count++;
        }
        for (Map.Entry<String, Map<String, Double>> g : group(lines("censored.tsv", "km")).entrySet()) {
            String[] first = lines("censored.tsv", "km").stream()
                .filter(r -> (r[1] + "|" + r[2]).equals(g.getKey())).findFirst().orElseThrow();
            double[] v = values(first[3]);
            byte[] f = flags(first[3]);
            int n = v.length;
            long[] order = new long[n];
            double[] ov = new double[n];
            double[] oc = new double[n];
            double[] ovar = new double[n];
            Stats.KaplanMeier s = Stats.kaplanMeier(v, f, side(first[2]), order, ov, oc, ovar);
            Map<String, Double> want = g.getValue();
            for (int k = 0; k < (int) s.steps(); k++) {
                close(ov[k], want.get("value[" + k + "]"), 1e-13, "km value");
                close(oc[k], want.get("cdf[" + k + "]"), 1e-13, "km cdf");
                close(ovar[k], want.get("var[" + k + "]"), 1e-13, "km var");
            }
            close(s.belowFirst(), want.get("below"), 1e-13, "km below");
            Stats.KaplanMeierMean m = Stats.kaplanMeierMean(v, f, side(first[2]), order);
            close(m.mean(), want.get("mean"), 1e-13, "km mean");
            close(m.variance(), want.get("mean_var"), 1e-13, "km mean_var");
            count++;
        }
        List<String[]> lr = lines("censored.tsv", "lr");
        for (String[] r : lr) {
            if (!r[5].equals("score")) { continue; }
            Map<String, Double> w = new LinkedHashMap<>();
            for (String[] q : lr) { if (q[1].equals(r[1]) && q[2].equals(r[2])) { w.put(q[5], num(q[6])); } }
            double[] x = values(r[3]);
            double[] y = values(r[4]);
            long[] order = new long[x.length + y.length];
            Stats.Logrank t = Stats.logrankTest(x, flags(r[3]), y, flags(r[4]), side(r[2]),
                r[2].endsWith("gehan") ? 1 : 0, 0, order);
            close(t.score(), w.get("score"), 1e-13, "lr score");
            close(t.variance(), w.get("variance"), 1e-13, "lr variance");
            close(t.statistic(), w.get("statistic"), 1e-13, "lr statistic");
            close(t.pValue(), w.get("p_two"), 1e-12, "lr p");
            byte[] bad = flags(r[3]);
            bad[0] = 2;
            invalid(() -> Stats.logrankTest(x, bad, y, flags(r[4]), 0, 0, 0, order), "lr flag");
            count++;
        }
        List<String[]> gk = lines("censored.tsv", "gk");
        for (String[] r : gk) {
            if (!r[5].equals("score")) { continue; }
            Map<String, Double> w = new LinkedHashMap<>();
            for (String[] q : gk) { if (q[1].equals(r[1])) { w.put(q[5], num(q[6])); } }
            String[] c = r[2].split("\\|");
            Stats.CensoredKendall t = Stats.generalizedKendall(values(r[3]), flags(r[3]), side(c[0]),
                values(r[4]), flags(r[4]), side(c[1]), 0);
            close(t.score(), w.get("score"), 1e-13, "gk score");
            close(t.variance(), w.get("variance"), 1e-13, "gk variance");
            close(t.tau(), w.get("tau"), 1e-13, "gk tau");
            close(t.pValue(), w.get("p_two"), 1e-12, "gk p");
            count++;
        }
        return count;
    }

    private static void direct() {
        double[] a = {1.0, 2.0, 2.5};
        double[] b = {3.0, 4.0, 0.5, 2.2};
        double[] sc = new double[16];
        Stats.TestResult ks = Stats.ksTwoSample(a, b, 1, sc);
        require(ks.pValue() > 0 && ks.pValue() <= 1, "ks_two_sample p-value");
        require(Stats.kuiperTwoSample(a, b, sc).statistic() > 0, "kuiper_two_sample");
        require(Stats.andersonDarlingOneSample(new double[] {0.1, 0.4, 0.8, 0.95}).pValue() > 0, "ad one sample");
        require(Stats.kuiperOneSample(new double[] {0.1, 0.4, 0.8, 0.95}).statistic() > 0, "kuiper one sample");
        require(Stats.ksOneSample(new double[] {0.1, 0.4, 0.8, 0.95}, 1, sc).statistic() > 0, "ks one sample");
        Stats.AdK ad = Stats.andersonDarlingKSample(new double[] {1.0, 2.0, 3.5, 4.0, 5.0, 0.2, 6.0},
            new long[] {3, 4}, new double[14]);
        require(ad.variance() > 0, "ad k sample");
        require(Stats.kolmogorovSf(1.0) > 0 && Stats.kuiperSf(1.0) > 0, "limit laws");
        float[] fa = {1f, 2f, 2.5f};
        float[] fb = {3f, 4f, 0.5f, 2.2f};
        require(Stats.ksTwoSample(fa, fb, 1, new float[16]).pValue() > 0, "ks_two_sample f32");
        double[] stepV = {1.0, 2.0};
        double[] stepC = {0.2, 0.5};
        require(Stats.kaplanMeierAt(1.5, stepV, stepC, 0.0) == 0.2, "km at");
        require(Stats.kaplanMeierQuantile(0.3, stepV, stepC, 0.0) > 0, "km quantile");
        invalid(() -> Stats.kolmogorovSf(-1.0), "kolmogorov_sf");
        invalid(() -> Stats.ksTwoSample(a, b, 9, sc), "ks method");
        invalid(() -> Stats.kaplanMeierInterval(0.4, 0.02, 7, 0.5), "km interval");
    }

    /**
     * Run the replay.
     * @param args unused
     * @throws Exception on a failed check
     */
    public static void main(String[] args) throws Exception {
        int count = replay();
        direct();
        WholeTaskTest.replay();
        System.out.println("Sample tests and limits: " + count + " reference groups ok");
    }
}
