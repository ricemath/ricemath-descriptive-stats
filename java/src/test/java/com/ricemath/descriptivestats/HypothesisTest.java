package com.ricemath.descriptivestats;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.List;

/** Replays the common reference files through the t test, ANOVA and variance test methods. */
public final class HypothesisTest {
    private HypothesisTest() { }

    private static void require(boolean condition, String message) {
        if (!condition) { throw new AssertionError(message); }
    }

    private static void near(String what, double got, double want, double tol, double scale) {
        require(Math.abs(got - want) <= tol * scale, what + ": got " + got + ", want " + want);
    }

    private static void near(String what, double got, double want, double tol) {
        near(what, got, want, tol, Math.abs(want));
    }

    private static List<String[]> rows(String path, int skip) throws IOException {
        return Files.readAllLines(Path.of(path), StandardCharsets.UTF_8).stream()
            .filter(l -> !l.isEmpty() && l.charAt(0) != '#').skip(skip).map(l -> l.split("\t", -1)).toList();
    }

    private static double num(String text) {
        return text.equals("-") ? 0.0 : Double.parseDouble(text);
    }

    private static double[] list(String text) {
        return Arrays.stream(text.split(",")).mapToDouble(Double::parseDouble).toArray();
    }

    private static double[] flat(String groups) {
        return Arrays.stream(groups.split(";")).flatMapToDouble(g -> Arrays.stream(list(g))).toArray();
    }

    private static long[] sizes(String groups) {
        return Arrays.stream(groups.split(";")).mapToLong(g -> list(g).length).toArray();
    }

    private static void tTests() throws IOException {
        int count = 0;
        for (String[] r : rows("tests/data/t_tests.tsv", 0)) {
            count++;
            double mu0 = num(r[3]);
            double conf = num(r[5]);
            int variances = r[4].equals("welch") ? 1 : 0;
            if (r[0].equals("cohen_d") || r[0].equals("hedges_g")) {
                double d = r[0].equals("cohen_d") ? Stats.cohenD(list(r[1]), list(r[2]))
                    : Stats.hedgesG(list(r[1]), list(r[2]));
                near(r[0], d, num(r[6]), 1e-12);
                continue;
            }
            Stats.TTestResult got;
            switch (r[0]) {
                case "t_test_one_sample" -> got = Stats.tTestOneSample(list(r[1]), mu0, conf);
                case "t_test_paired" -> got = Stats.tTestPaired(list(r[1]), list(r[2]), conf);
                case "t_test_two_sample" -> got = Stats.tTestTwoSample(list(r[1]), list(r[2]), variances, conf);
                case "t_test_one_sample_from_summary" -> {
                    double[] s = list(r[1]);
                    got = Stats.tTestOneSampleFromSummary(s[0], s[1], (long) s[2], mu0, conf);
                }
                default -> {
                    double[] a = list(r[1]);
                    double[] b = list(r[2]);
                    got = Stats.tTestTwoSampleFromSummary(a[0], a[1], (long) a[2], b[0], b[1], (long) b[2], variances, conf);
                }
            }
            double[] w = Arrays.stream(r).skip(6).mapToDouble(HypothesisTest::num).toArray();
            double scale = Math.abs(w[5]) + (w[8] - w[7]) / 2;
            near(r[0] + " statistic", got.statistic(), w[0], 1e-12, Math.max(Math.abs(w[0]), 1e-3));
            near(r[0] + " df", got.df(), w[1], 1e-12);
            near(r[0] + " p", got.pTwoSided(), w[2], 1e-10);
            near(r[0] + " p_less", got.pLess(), w[3], 1e-10);
            near(r[0] + " p_greater", got.pGreater(), w[4], 1e-10);
            near(r[0] + " estimate", got.estimate(), w[5], 1e-10, scale);
            near(r[0] + " se", got.standardError(), w[6], 1e-10);
            near(r[0] + " ci_low", got.ciLow(), w[7], 1e-10, scale);
            near(r[0] + " ci_high", got.ciHigh(), w[8], 1e-10, scale);
        }
        require(count >= 200, "t test rows " + count);
    }

    private static void anova() throws IOException {
        for (String[] r : rows("tests/fixtures/anova.tsv", 1)) {
            double[] w = Arrays.stream(r).skip(2).mapToDouble(HypothesisTest::num).toArray();
            if (r[0].equals("anova_one_way_from_summary")) {
                String[] p = r[1].split(";");
                long[] n = Arrays.stream(list(p[0])).mapToLong(v -> (long) v).toArray();
                Stats.AnovaResult a = Stats.anovaOneWayFromSummary(n, list(p[1]), list(p[2]), n.length);
                near("summary ss", a.ssBetween(), w[0], 1e-11);
                near("summary f", a.f(), w[2], 1e-11);
                near("summary p", a.pValue(), w[3], 1e-9);
                continue;
            }
            double[] values = flat(r[1]);
            long[] sizes = sizes(r[1]);
            if (r[0].equals("kruskal_wallis")) {
                Stats.KruskalWallisResult k = Stats.kruskalWallis(values, sizes, sizes.length,
                    new double[2 * values.length], new long[values.length]);
                require(k.h() == 0.0 || Math.abs(k.h() - w[0]) <= 1e-11 * Math.abs(w[0]), "kruskal h");
                near("kruskal tie", k.tieCorrection(), w[1], 1e-11);
                require(Math.abs(k.pValue() - w[2]) <= 1e-9 * Math.abs(w[2]) + 1e-14, "kruskal p");
            } else {
                Stats.AnovaResult a = Stats.anovaOneWay(values, sizes, sizes.length);
                near("anova ss", a.ssBetween(), w[0], 1e-11);
                near("anova f", a.f(), w[2], 1e-11);
                near("anova p", a.pValue(), w[3], 1e-9);
            }
        }
    }

    private static void variances() throws IOException {
        for (String[] r : rows("tests/fixtures/variance_tests.tsv", 1)) {
            double[] w = Arrays.stream(r).skip(3).mapToDouble(HypothesisTest::num).toArray();
            double[] values = flat(r[2]);
            long[] sizes = sizes(r[2]);
            if (r[0].equals("ftest")) {
                String[] g = r[2].split(";");
                Stats.FTestResult f = Stats.fTestVariances(list(g[0]), list(g[1]));
                near("ftest statistic", f.statistic(), w[0], 1e-11);
                near("ftest p_less", f.pLess(), w[3], 1e-9);
                near("ftest p_greater", f.pGreater(), w[4], 1e-9);
            } else if (r[0].equals("bartlett")) {
                Stats.BartlettResult b = Stats.bartlett(values, sizes, sizes.length);
                near("bartlett statistic", b.statistic(), w[0], 1e-11);
                near("bartlett p", b.p(), w[3], 1e-9);
            } else {
                int centre = r[1].equals("mean") ? 0 : r[1].equals("median") ? 1 : 2;
                double trim = r[1].equals("trim:1/4") ? 0.25 : 0.1;
                Stats.LeveneResult l = Stats.levene(values, sizes, sizes.length, centre, trim, new double[values.length]);
                near("levene statistic", l.statistic(), w[0], 1e-11);
                near("levene p", l.p(), w[3], 1e-9);
                if (centre == 1) {
                    require(l.equals(Stats.brownForsythe(values, sizes, sizes.length, new double[values.length])),
                        "brown-forsythe equals median levene");
                }
            }
        }
    }

    private static void invalid() {
        boolean thrown = false;
        try {
            Stats.tTestOneSample(new double[] {1.0}, 0.0, 0.95);
        } catch (StatsException e) {
            thrown = true;
        }
        require(thrown, "t test of one value must throw");
        thrown = false;
        try {
            Stats.anovaOneWay(new double[] {1.0, 2.0}, new long[] {2}, 1);
        } catch (StatsException e) {
            thrown = true;
        }
        require(thrown, "anova of one group must throw");
    }

    /**
     * Run the replay.
     *
     * @param args unused
     * @throws IOException when a reference file cannot be read
     */
    public static void main(String[] args) throws IOException {
        tTests();
        anova();
        variances();
        invalid();
        System.out.println("Hypothesis tests: ok");
    }
}
