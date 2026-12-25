package com.ricemath.descriptivestats;

import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import static com.ricemath.descriptivestats.Native.*;

/** Statistics with native precision and caller-owned Java arrays. */
public final class Stats {
    private Stats() { }
    /** Immutable native result.
     * @param slope slope component
     * @param intercept intercept component
     * @param slopeSe slopeSe component
     * @param interceptSe interceptSe component
     * @param covariance covariance component
     * @param rSquared rSquared component
     * @param residualSd residualSd component
     * @param tSlope tSlope component
     * @param pSlope pSlope component
     * @param df df component
     */
    public record LineFit(double slope, double intercept, double slopeSe, double interceptSe, double covariance, double rSquared, double residualSd, double tSlope, double pSlope, double df) { }
    /** Immutable native result.
     * @param slope slope component
     * @param intercept intercept component
     * @param slopeSe slopeSe component
     * @param interceptSe interceptSe component
     * @param covariance covariance component
     * @param rSquared rSquared component
     * @param residualSd residualSd component
     * @param tSlope tSlope component
     * @param pSlope pSlope component
     * @param df df component
     */
    public record LineFitF32(float slope, float intercept, float slopeSe, float interceptSe, float covariance, float rSquared, float residualSd, float tSlope, float pSlope, float df) { }
    /** Immutable native result.
     * @param slope slope component
     * @param slopeSe slopeSe component
     * @param rSquared rSquared component
     * @param residualSd residualSd component
     * @param tSlope tSlope component
     * @param pSlope pSlope component
     * @param df df component
     */
    public record OriginFit(double slope, double slopeSe, double rSquared, double residualSd, double tSlope, double pSlope, double df) { }
    /** Immutable native result.
     * @param slope slope component
     * @param slopeSe slopeSe component
     * @param rSquared rSquared component
     * @param residualSd residualSd component
     * @param tSlope tSlope component
     * @param pSlope pSlope component
     * @param df df component
     */
    public record OriginFitF32(float slope, float slopeSe, float rSquared, float residualSd, float tSlope, float pSlope, float df) { }
    /** Immutable native result.
     * @param estimate estimate component
     * @param confLower confLower component
     * @param confUpper confUpper component
     * @param predLower predLower component
     * @param predUpper predUpper component
     */
    public record Band(double estimate, double confLower, double confUpper, double predLower, double predUpper) { }
    /** Immutable native result.
     * @param estimate estimate component
     * @param confLower confLower component
     * @param confUpper confUpper component
     * @param predLower predLower component
     * @param predUpper predUpper component
     */
    public record BandF32(float estimate, float confLower, float confUpper, float predLower, float predUpper) { }
    /** Immutable native result.
     * @param rSquared rSquared component
     * @param residualSd residualSd component
     * @param df df component
     */
    public record FitSummary(double rSquared, double residualSd, double df) { }
    /** Immutable native result.
     * @param rSquared rSquared component
     * @param residualSd residualSd component
     * @param df df component
     */
    public record FitSummaryF32(float rSquared, float residualSd, float df) { }
    /** Immutable native result.
     * @param slope slope component
     * @param intercept intercept component
     * @param slopeLower slopeLower component
     * @param slopeUpper slopeUpper component
     */
    public record TheilSen(double slope, double intercept, double slopeLower, double slopeUpper) { }
    /** Immutable native result.
     * @param slope slope component
     * @param intercept intercept component
     * @param slopeLower slopeLower component
     * @param slopeUpper slopeUpper component
     */
    public record TheilSenF32(float slope, float intercept, float slopeLower, float slopeUpper) { }
    /** Immutable native result.
     * @param statistic statistic component
     * @param pValue pValue component
     */
    public record TestResult(double statistic, double pValue) { }
    /** Immutable native result.
     * @param statistic statistic component
     * @param pValue pValue component
     */
    public record TestResultF32(float statistic, float pValue) { }
    /** Immutable native result.
     * @param lower lower component
     * @param upper upper component
     */
    public record Interval(double lower, double upper) { }
    /** Immutable native result.
     * @param lower lower component
     * @param upper upper component
     */
    public record IntervalF32(float lower, float upper) { }
    /** Pearson correlation and p-value, both unitless.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param alternative option code or value, as described in the user page
     * @return Pearson correlation and p-value, both unitless.
     */
    public static TestResult pearsonTest(double[] x, double[] y, int alternative) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_pearson_test", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, I, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), alternative, outBuffer, c.detail));
            return new TestResult(outBuffer.get(D, 0), outBuffer.get(D, 8));
        }
    }
    /** Pearson correlation and p-value, both unitless.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param alternative option code or value, as described in the user page
     * @return Pearson correlation and p-value, both unitless.
     */
    public static TestResultF32 pearsonTest(float[] x, float[] y, int alternative) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_pearson_test_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, I, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), alternative, outBuffer, c.detail));
            return new TestResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4));
        }
    }
    /** Spearman correlation and p-value, both unitless.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param alternative option code or value, as described in the user page
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Spearman correlation and p-value, both unitless.
     */
    public static TestResult spearmanTest(double[] x, double[] y, int alternative, double[] scratch) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_spearman_test", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, I, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), alternative, scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return new TestResult(outBuffer.get(D, 0), outBuffer.get(D, 8));
        }
    }
    /** Spearman correlation and p-value, both unitless.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param alternative option code or value, as described in the user page
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Spearman correlation and p-value, both unitless.
     */
    public static TestResultF32 spearmanTest(float[] x, float[] y, int alternative, float[] scratch) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_spearman_test_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, I, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), alternative, scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return new TestResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4));
        }
    }
    /** Pearson correlation, unitless.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @return Pearson correlation, unitless.
     */
    public static double pearson(double[] x, double[] y) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_pearson", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Pearson correlation, unitless.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @return Pearson correlation, unitless.
     */
    public static float pearson(float[] x, float[] y) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_pearson_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Spearman rank correlation, unitless.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Spearman rank correlation, unitless.
     */
    public static double spearman(double[] x, double[] y, double[] scratch) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_spearman", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Spearman rank correlation, unitless.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Spearman rank correlation, unitless.
     */
    public static float spearman(float[] x, float[] y, float[] scratch) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_spearman_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Kendall tau-b, unitless.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @return Kendall tau-b, unitless.
     */
    public static double kendallTauB(double[] x, double[] y) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kendall_tau_b", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Kendall tau-b, unitless.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @return Kendall tau-b, unitless.
     */
    public static float kendallTauB(float[] x, float[] y) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kendall_tau_b_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Kendall tau-b by merge counting, unitless.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Kendall tau-b by merge counting, unitless.
     */
    public static double kendallTauBMerge(double[] x, double[] y, double[] scratch) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kendall_tau_b_merge", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Kendall tau-b by merge counting, unitless.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Kendall tau-b by merge counting, unitless.
     */
    public static float kendallTauBMerge(float[] x, float[] y, float[] scratch) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kendall_tau_b_merge_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Fisher exact test of a 2 by 2 table: odds ratio and p-value.
     * @param table caller array; mutable native buffers are copied back on success
     * @param alternative option code or value, as described in the user page
     * @return Fisher exact test of a 2 by 2 table: odds ratio and p-value.
     */
    public static TestResult fisherExact(long[] table, int alternative) {
        try (Call c = new Call()) {
            if (table.length != 4) { throw new IllegalArgumentException("table must have four counts"); }
            MemorySegment tableBuffer = c.buffer(table, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_fisher_exact", I,
                new MemoryLayout[] {P, I, P, P},
                tableBuffer, alternative, outBuffer, c.detail));
            return new TestResult(outBuffer.get(D, 0), outBuffer.get(D, 8));
        }
    }
    /** Fisher exact test of a 2 by 2 table: odds ratio and p-value.
     * @param table caller array; mutable native buffers are copied back on success
     * @param alternative option code or value, as described in the user page
     * @return Fisher exact test of a 2 by 2 table: odds ratio and p-value.
     */
    public static TestResultF32 fisherExactF32(long[] table, int alternative) {
        try (Call c = new Call()) {
            if (table.length != 4) { throw new IllegalArgumentException("table must have four counts"); }
            MemorySegment tableBuffer = c.buffer(table, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_fisher_exact_f32", I,
                new MemoryLayout[] {P, I, P, P},
                tableBuffer, alternative, outBuffer, c.detail));
            return new TestResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4));
        }
    }
    /** Conditional odds ratio of a 2 by 2 table, unitless.
     * @param table caller array; mutable native buffers are copied back on success
     * @return Conditional odds ratio of a 2 by 2 table, unitless.
     */
    public static double fisherConditionalOddsRatio(long[] table) {
        try (Call c = new Call()) {
            if (table.length != 4) { throw new IllegalArgumentException("table must have four counts"); }
            MemorySegment tableBuffer = c.buffer(table, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_fisher_conditional_odds_ratio", I,
                new MemoryLayout[] {P, P, P},
                tableBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Conditional odds ratio of a 2 by 2 table, unitless.
     * @param table caller array; mutable native buffers are copied back on success
     * @return Conditional odds ratio of a 2 by 2 table, unitless.
     */
    public static float fisherConditionalOddsRatioF32(long[] table) {
        try (Call c = new Call()) {
            if (table.length != 4) { throw new IllegalArgumentException("table must have four counts"); }
            MemorySegment tableBuffer = c.buffer(table, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_fisher_conditional_odds_ratio_f32", I,
                new MemoryLayout[] {P, P, P},
                tableBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Odds ratio interval of a 2 by 2 table, unitless.
     * @param table caller array; mutable native buffers are copied back on success
     * @param confidence option code or value, as described in the user page
     * @param alternative option code or value, as described in the user page
     * @return Odds ratio interval of a 2 by 2 table, unitless.
     */
    public static Interval fisherOddsRatioInterval(long[] table, double confidence, int alternative) {
        try (Call c = new Call()) {
            if (table.length != 4) { throw new IllegalArgumentException("table must have four counts"); }
            MemorySegment tableBuffer = c.buffer(table, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_fisher_odds_ratio_interval", I,
                new MemoryLayout[] {P, D, I, P, P},
                tableBuffer, confidence, alternative, outBuffer, c.detail));
            return new Interval(outBuffer.get(D, 0), outBuffer.get(D, 8));
        }
    }
    /** Odds ratio interval of a 2 by 2 table, unitless.
     * @param table caller array; mutable native buffers are copied back on success
     * @param confidence option code or value, as described in the user page
     * @param alternative option code or value, as described in the user page
     * @return Odds ratio interval of a 2 by 2 table, unitless.
     */
    public static IntervalF32 fisherOddsRatioInterval(long[] table, float confidence, int alternative) {
        try (Call c = new Call()) {
            if (table.length != 4) { throw new IllegalArgumentException("table must have four counts"); }
            MemorySegment tableBuffer = c.buffer(table, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_fisher_odds_ratio_interval_f32", I,
                new MemoryLayout[] {P, F, I, P, P},
                tableBuffer, confidence, alternative, outBuffer, c.detail));
            return new IntervalF32(outBuffer.get(F, 0), outBuffer.get(F, 4));
        }
    }
    /** Mann-Whitney U statistic and p-value.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param alternative option code or value, as described in the user page
     * @param method option code or value, as described in the user page
     * @param continuity option code or value, as described in the user page
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Mann-Whitney U statistic and p-value.
     */
    public static TestResult mannWhitney(double[] x, double[] y, int alternative, int method, int continuity, double[] scratch) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_mann_whitney", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, I, I, I, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), alternative, method, continuity, scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return new TestResult(outBuffer.get(D, 0), outBuffer.get(D, 8));
        }
    }
    /** Mann-Whitney U statistic and p-value.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param alternative option code or value, as described in the user page
     * @param method option code or value, as described in the user page
     * @param continuity option code or value, as described in the user page
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Mann-Whitney U statistic and p-value.
     */
    public static TestResultF32 mannWhitney(float[] x, float[] y, int alternative, int method, int continuity, float[] scratch) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_mann_whitney_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, I, I, I, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), alternative, method, continuity, scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return new TestResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4));
        }
    }
    /** Arithmetic mean, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @return Arithmetic mean, in the unit of the data.
     */
    public static double mean(double[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_mean", I,
                new MemoryLayout[] {P, SIZE, P, P},
                dataBuffer, Native.size(data.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Arithmetic mean, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @return Arithmetic mean, in the unit of the data.
     */
    public static float mean(float[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_mean_f32", I,
                new MemoryLayout[] {P, SIZE, P, P},
                dataBuffer, Native.size(data.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Variance, in the squared unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param bias option code or value, as described in the user page
     * @return Variance, in the squared unit of the data.
     */
    public static double variance(double[] data, int bias) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_variance", I,
                new MemoryLayout[] {P, SIZE, I, P, P},
                dataBuffer, Native.size(data.length), bias, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Variance, in the squared unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param bias option code or value, as described in the user page
     * @return Variance, in the squared unit of the data.
     */
    public static float variance(float[] data, int bias) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_variance_f32", I,
                new MemoryLayout[] {P, SIZE, I, P, P},
                dataBuffer, Native.size(data.length), bias, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Skewness, unitless.
     * @param data caller array; mutable native buffers are copied back on success
     * @param bias option code or value, as described in the user page
     * @return Skewness, unitless.
     */
    public static double skewness(double[] data, int bias) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_skewness", I,
                new MemoryLayout[] {P, SIZE, I, P, P},
                dataBuffer, Native.size(data.length), bias, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Skewness, unitless.
     * @param data caller array; mutable native buffers are copied back on success
     * @param bias option code or value, as described in the user page
     * @return Skewness, unitless.
     */
    public static float skewness(float[] data, int bias) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_skewness_f32", I,
                new MemoryLayout[] {P, SIZE, I, P, P},
                dataBuffer, Native.size(data.length), bias, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Excess kurtosis, unitless.
     * @param data caller array; mutable native buffers are copied back on success
     * @param bias option code or value, as described in the user page
     * @return Excess kurtosis, unitless.
     */
    public static double kurtosis(double[] data, int bias) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kurtosis", I,
                new MemoryLayout[] {P, SIZE, I, P, P},
                dataBuffer, Native.size(data.length), bias, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Excess kurtosis, unitless.
     * @param data caller array; mutable native buffers are copied back on success
     * @param bias option code or value, as described in the user page
     * @return Excess kurtosis, unitless.
     */
    public static float kurtosis(float[] data, int bias) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kurtosis_f32", I,
                new MemoryLayout[] {P, SIZE, I, P, P},
                dataBuffer, Native.size(data.length), bias, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Weighted mean, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @return Weighted mean, in the unit of the data.
     */
    public static double weightedMean(double[] data, double[] weights) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment weightsBuffer = c.buffer(weights, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_weighted_mean", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), weightsBuffer, Native.size(weights.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Weighted mean, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @return Weighted mean, in the unit of the data.
     */
    public static float weightedMean(float[] data, float[] weights) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment weightsBuffer = c.buffer(weights, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_weighted_mean_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), weightsBuffer, Native.size(weights.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Weighted variance, in the squared unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @return Weighted variance, in the squared unit of the data.
     */
    public static double weightedVariance(double[] data, double[] weights) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment weightsBuffer = c.buffer(weights, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_weighted_variance", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), weightsBuffer, Native.size(weights.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Weighted variance, in the squared unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @return Weighted variance, in the squared unit of the data.
     */
    public static float weightedVariance(float[] data, float[] weights) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment weightsBuffer = c.buffer(weights, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_weighted_variance_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), weightsBuffer, Native.size(weights.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Frequency-weighted variance, in the squared unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @return Frequency-weighted variance, in the squared unit of the data.
     */
    public static double weightedVarianceFrequency(double[] data, double[] weights) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment weightsBuffer = c.buffer(weights, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_weighted_variance_frequency", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), weightsBuffer, Native.size(weights.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Frequency-weighted variance, in the squared unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @return Frequency-weighted variance, in the squared unit of the data.
     */
    public static float weightedVarianceFrequency(float[] data, float[] weights) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment weightsBuffer = c.buffer(weights, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_weighted_variance_frequency_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), weightsBuffer, Native.size(weights.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Reliability-weighted variance, in the squared unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @return Reliability-weighted variance, in the squared unit of the data.
     */
    public static double weightedVarianceReliability(double[] data, double[] weights) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment weightsBuffer = c.buffer(weights, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_weighted_variance_reliability", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), weightsBuffer, Native.size(weights.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Reliability-weighted variance, in the squared unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @return Reliability-weighted variance, in the squared unit of the data.
     */
    public static float weightedVarianceReliability(float[] data, float[] weights) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment weightsBuffer = c.buffer(weights, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_weighted_variance_reliability_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), weightsBuffer, Native.size(weights.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Sort the values in place, ascending.
     * @param data caller array; mutable native buffers are copied back on success
     */
    public static void sortValues(double[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            c.finish((int) Native.invoke("rm_stats_sort_values", I,
                new MemoryLayout[] {P, SIZE, P},
                dataBuffer, Native.size(data.length), c.detail));
        }
    }
    /** Sort the values in place, ascending.
     * @param data caller array; mutable native buffers are copied back on success
     */
    public static void sortValues(float[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            c.finish((int) Native.invoke("rm_stats_sort_values_f32", I,
                new MemoryLayout[] {P, SIZE, P},
                dataBuffer, Native.size(data.length), c.detail));
        }
    }
    /** Median, in the unit of the data; sorts the data in place.
     * @param data caller array; mutable native buffers are copied back on success
     * @return Median, in the unit of the data; sorts the data in place.
     */
    public static double median(double[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_median", I,
                new MemoryLayout[] {P, SIZE, P, P},
                dataBuffer, Native.size(data.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Median, in the unit of the data; sorts the data in place.
     * @param data caller array; mutable native buffers are copied back on success
     * @return Median, in the unit of the data; sorts the data in place.
     */
    public static float median(float[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_median_f32", I,
                new MemoryLayout[] {P, SIZE, P, P},
                dataBuffer, Native.size(data.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Ranks of the data; the order buffer and the output both hold one value per datum.
     * @param data caller array; mutable native buffers are copied back on success
     * @param method option code or value, as described in the user page
     * @param order caller array; mutable native buffers are copied back on success
     * @param out caller array; mutable native buffers are copied back on success
     */
    public static void rank(double[] data, int method, long[] order, double[] out) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment orderBuffer = c.indices(order, data.length);
            MemorySegment outBuffer = c.buffer(out, true);
            c.finish((int) Native.invoke("rm_stats_rank", I,
                new MemoryLayout[] {P, SIZE, I, P, SIZE, SIZE, P, P},
                dataBuffer, Native.size(data.length), method, orderBuffer, Native.size(order.length), Native.size(out.length), outBuffer, c.detail));
        }
    }
    /** Ranks of the data; the order buffer and the output both hold one value per datum.
     * @param data caller array; mutable native buffers are copied back on success
     * @param method option code or value, as described in the user page
     * @param order caller array; mutable native buffers are copied back on success
     * @param out caller array; mutable native buffers are copied back on success
     */
    public static void rank(float[] data, int method, long[] order, float[] out) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment orderBuffer = c.indices(order, data.length);
            MemorySegment outBuffer = c.buffer(out, true);
            c.finish((int) Native.invoke("rm_stats_rank_f32", I,
                new MemoryLayout[] {P, SIZE, I, P, SIZE, SIZE, P, P},
                dataBuffer, Native.size(data.length), method, orderBuffer, Native.size(order.length), Native.size(out.length), outBuffer, c.detail));
        }
    }
    /** Trimmed mean, in the unit of the data; sorts the data in place.
     * @param data caller array; mutable native buffers are copied back on success
     * @param proportion option code or value, as described in the user page
     * @return Trimmed mean, in the unit of the data; sorts the data in place.
     */
    public static double trimmedMean(double[] data, double proportion) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_trimmed_mean", I,
                new MemoryLayout[] {P, SIZE, D, P, P},
                dataBuffer, Native.size(data.length), proportion, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Trimmed mean, in the unit of the data; sorts the data in place.
     * @param data caller array; mutable native buffers are copied back on success
     * @param proportion option code or value, as described in the user page
     * @return Trimmed mean, in the unit of the data; sorts the data in place.
     */
    public static float trimmedMean(float[] data, float proportion) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_trimmed_mean_f32", I,
                new MemoryLayout[] {P, SIZE, F, P, P},
                dataBuffer, Native.size(data.length), proportion, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Winsorized mean, in the unit of the data; sorts the data in place.
     * @param data caller array; mutable native buffers are copied back on success
     * @param proportion option code or value, as described in the user page
     * @return Winsorized mean, in the unit of the data; sorts the data in place.
     */
    public static double winsorizedMean(double[] data, double proportion) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_winsorized_mean", I,
                new MemoryLayout[] {P, SIZE, D, P, P},
                dataBuffer, Native.size(data.length), proportion, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Winsorized mean, in the unit of the data; sorts the data in place.
     * @param data caller array; mutable native buffers are copied back on success
     * @param proportion option code or value, as described in the user page
     * @return Winsorized mean, in the unit of the data; sorts the data in place.
     */
    public static float winsorizedMean(float[] data, float proportion) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_winsorized_mean_f32", I,
                new MemoryLayout[] {P, SIZE, F, P, P},
                dataBuffer, Native.size(data.length), proportion, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Hodges-Lehmann location, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Hodges-Lehmann location, in the unit of the data.
     */
    public static double hodgesLehmann(double[] data, double[] scratch) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_hodges_lehmann", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Hodges-Lehmann location, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Hodges-Lehmann location, in the unit of the data.
     */
    public static float hodgesLehmann(float[] data, float[] scratch) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_hodges_lehmann_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Hodges-Lehmann shift of two samples, in the unit of the data.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Hodges-Lehmann shift of two samples, in the unit of the data.
     */
    public static double hodgesLehmannShift(double[] x, double[] y, double[] scratch) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_hodges_lehmann_shift", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Hodges-Lehmann shift of two samples, in the unit of the data.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Hodges-Lehmann shift of two samples, in the unit of the data.
     */
    public static float hodgesLehmannShift(float[] x, float[] y, float[] scratch) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_hodges_lehmann_shift_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Quantile, in the unit of the data; sorts the data in place.
     * @param data caller array; mutable native buffers are copied back on success
     * @param p option code or value, as described in the user page
     * @param kind option code or value, as described in the user page
     * @return Quantile, in the unit of the data; sorts the data in place.
     */
    public static double quantile(double[] data, double p, int kind) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_quantile", I,
                new MemoryLayout[] {P, SIZE, D, I, P, P},
                dataBuffer, Native.size(data.length), p, kind, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Quantile, in the unit of the data; sorts the data in place.
     * @param data caller array; mutable native buffers are copied back on success
     * @param p option code or value, as described in the user page
     * @param kind option code or value, as described in the user page
     * @return Quantile, in the unit of the data; sorts the data in place.
     */
    public static float quantile(float[] data, float p, int kind) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_quantile_f32", I,
                new MemoryLayout[] {P, SIZE, F, I, P, P},
                dataBuffer, Native.size(data.length), p, kind, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Quantile of sorted data, in the unit of the data.
     * @param sorted caller array; mutable native buffers are copied back on success
     * @param p option code or value, as described in the user page
     * @param kind option code or value, as described in the user page
     * @return Quantile of sorted data, in the unit of the data.
     */
    public static double quantileSorted(double[] sorted, double p, int kind) {
        try (Call c = new Call()) {
            MemorySegment sortedBuffer = c.buffer(sorted, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_quantile_sorted", I,
                new MemoryLayout[] {P, SIZE, D, I, P, P},
                sortedBuffer, Native.size(sorted.length), p, kind, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Quantile of sorted data, in the unit of the data.
     * @param sorted caller array; mutable native buffers are copied back on success
     * @param p option code or value, as described in the user page
     * @param kind option code or value, as described in the user page
     * @return Quantile of sorted data, in the unit of the data.
     */
    public static float quantileSorted(float[] sorted, float p, int kind) {
        try (Call c = new Call()) {
            MemorySegment sortedBuffer = c.buffer(sorted, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_quantile_sorted_f32", I,
                new MemoryLayout[] {P, SIZE, F, I, P, P},
                sortedBuffer, Native.size(sorted.length), p, kind, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Interquartile range, in the unit of the data; sorts the data in place.
     * @param data caller array; mutable native buffers are copied back on success
     * @param kind option code or value, as described in the user page
     * @return Interquartile range, in the unit of the data; sorts the data in place.
     */
    public static double iqr(double[] data, int kind) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_iqr", I,
                new MemoryLayout[] {P, SIZE, I, P, P},
                dataBuffer, Native.size(data.length), kind, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Interquartile range, in the unit of the data; sorts the data in place.
     * @param data caller array; mutable native buffers are copied back on success
     * @param kind option code or value, as described in the user page
     * @return Interquartile range, in the unit of the data; sorts the data in place.
     */
    public static float iqr(float[] data, int kind) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_iqr_f32", I,
                new MemoryLayout[] {P, SIZE, I, P, P},
                dataBuffer, Native.size(data.length), kind, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Weighted quantile, in the unit of the data; reorders both inputs.
     * @param data caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @param p option code or value, as described in the user page
     * @return Weighted quantile, in the unit of the data; reorders both inputs.
     */
    public static double weightedQuantile(double[] data, double[] weights, double p) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment weightsBuffer = c.buffer(weights, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_weighted_quantile", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, D, P, P},
                dataBuffer, Native.size(data.length), weightsBuffer, Native.size(weights.length), p, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Weighted quantile, in the unit of the data; reorders both inputs.
     * @param data caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @param p option code or value, as described in the user page
     * @return Weighted quantile, in the unit of the data; reorders both inputs.
     */
    public static float weightedQuantile(float[] data, float[] weights, float p) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment weightsBuffer = c.buffer(weights, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_weighted_quantile_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, F, P, P},
                dataBuffer, Native.size(data.length), weightsBuffer, Native.size(weights.length), p, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Weighted quantile of sorted data, in the unit of the data.
     * @param sorted caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @param p option code or value, as described in the user page
     * @return Weighted quantile of sorted data, in the unit of the data.
     */
    public static double weightedQuantileSorted(double[] sorted, double[] weights, double p) {
        try (Call c = new Call()) {
            MemorySegment sortedBuffer = c.buffer(sorted, false);
            MemorySegment weightsBuffer = c.buffer(weights, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_weighted_quantile_sorted", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, D, P, P},
                sortedBuffer, Native.size(sorted.length), weightsBuffer, Native.size(weights.length), p, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Weighted quantile of sorted data, in the unit of the data.
     * @param sorted caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @param p option code or value, as described in the user page
     * @return Weighted quantile of sorted data, in the unit of the data.
     */
    public static float weightedQuantileSorted(float[] sorted, float[] weights, float p) {
        try (Call c = new Call()) {
            MemorySegment sortedBuffer = c.buffer(sorted, false);
            MemorySegment weightsBuffer = c.buffer(weights, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_weighted_quantile_sorted_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, F, P, P},
                sortedBuffer, Native.size(sorted.length), weightsBuffer, Native.size(weights.length), p, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Weighted median, in the unit of the data; reorders both inputs.
     * @param data caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @return Weighted median, in the unit of the data; reorders both inputs.
     */
    public static double weightedMedian(double[] data, double[] weights) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment weightsBuffer = c.buffer(weights, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_weighted_median", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), weightsBuffer, Native.size(weights.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Weighted median, in the unit of the data; reorders both inputs.
     * @param data caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @return Weighted median, in the unit of the data; reorders both inputs.
     */
    public static float weightedMedian(float[] data, float[] weights) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment weightsBuffer = c.buffer(weights, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_weighted_median_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), weightsBuffer, Native.size(weights.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Median absolute deviation, in the unit of the data; sorts the data in place.
     * @param data caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Median absolute deviation, in the unit of the data; sorts the data in place.
     */
    public static double mad(double[] data, double[] scratch) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_mad", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Median absolute deviation, in the unit of the data; sorts the data in place.
     * @param data caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Median absolute deviation, in the unit of the data; sorts the data in place.
     */
    public static float mad(float[] data, float[] scratch) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_mad_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place.
     * @param data caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place.
     */
    public static double madNormal(double[] data, double[] scratch) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_mad_normal", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place.
     * @param data caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place.
     */
    public static float madNormal(float[] data, float[] scratch) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_mad_normal_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Sn scale, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Sn scale, in the unit of the data.
     */
    public static double sn(double[] data, double[] scratch) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_sn", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Sn scale, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Sn scale, in the unit of the data.
     */
    public static float sn(float[] data, float[] scratch) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_sn_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Qn scale, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Qn scale, in the unit of the data.
     */
    public static double qn(double[] data, double[] scratch) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_qn", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Qn scale, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Qn scale, in the unit of the data.
     */
    public static float qn(float[] data, float[] scratch) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_qn_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Wilcoxon signed-rank statistic and p-value.
     * @param data caller array; mutable native buffers are copied back on success
     * @param zero option code or value, as described in the user page
     * @param alternative option code or value, as described in the user page
     * @param method option code or value, as described in the user page
     * @param continuity option code or value, as described in the user page
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Wilcoxon signed-rank statistic and p-value.
     */
    public static TestResult wilcoxon(double[] data, int zero, int alternative, int method, int continuity, double[] scratch) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_wilcoxon", I,
                new MemoryLayout[] {P, SIZE, I, I, I, I, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), zero, alternative, method, continuity, scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return new TestResult(outBuffer.get(D, 0), outBuffer.get(D, 8));
        }
    }
    /** Wilcoxon signed-rank statistic and p-value.
     * @param data caller array; mutable native buffers are copied back on success
     * @param zero option code or value, as described in the user page
     * @param alternative option code or value, as described in the user page
     * @param method option code or value, as described in the user page
     * @param continuity option code or value, as described in the user page
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Wilcoxon signed-rank statistic and p-value.
     */
    public static TestResultF32 wilcoxon(float[] data, int zero, int alternative, int method, int continuity, float[] scratch) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_wilcoxon_f32", I,
                new MemoryLayout[] {P, SIZE, I, I, I, I, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), zero, alternative, method, continuity, scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return new TestResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4));
        }
    }
    /** Straight-line fit of y on x: slope, intercept, errors, r squared and slope test.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @return Straight-line fit of y on x: slope, intercept, errors, r squared and slope test.
     */
    public static LineFit linearFit(double[] x, double[] y) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(80, 8);
            c.finish((int) Native.invoke("rm_stats_linear_fit", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), outBuffer, c.detail));
            return new LineFit(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32), outBuffer.get(D, 40), outBuffer.get(D, 48), outBuffer.get(D, 56), outBuffer.get(D, 64), outBuffer.get(D, 72));
        }
    }
    /** Straight-line fit of y on x: slope, intercept, errors, r squared and slope test.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @return Straight-line fit of y on x: slope, intercept, errors, r squared and slope test.
     */
    public static LineFitF32 linearFit(float[] x, float[] y) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(80, 8);
            c.finish((int) Native.invoke("rm_stats_linear_fit_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), outBuffer, c.detail));
            return new LineFitF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16), outBuffer.get(F, 20), outBuffer.get(F, 24), outBuffer.get(F, 28), outBuffer.get(F, 32), outBuffer.get(F, 36));
        }
    }
    /** Weighted straight-line fit of y on x; the weights are not negative.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @return Weighted straight-line fit of y on x; the weights are not negative.
     */
    public static LineFit linearFitWeighted(double[] x, double[] y, double[] weights) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment weightsBuffer = c.buffer(weights, false);
            MemorySegment outBuffer = c.arena.allocate(80, 8);
            c.finish((int) Native.invoke("rm_stats_linear_fit_weighted", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), weightsBuffer, Native.size(weights.length), outBuffer, c.detail));
            return new LineFit(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32), outBuffer.get(D, 40), outBuffer.get(D, 48), outBuffer.get(D, 56), outBuffer.get(D, 64), outBuffer.get(D, 72));
        }
    }
    /** Weighted straight-line fit of y on x; the weights are not negative.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @return Weighted straight-line fit of y on x; the weights are not negative.
     */
    public static LineFitF32 linearFitWeighted(float[] x, float[] y, float[] weights) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment weightsBuffer = c.buffer(weights, false);
            MemorySegment outBuffer = c.arena.allocate(80, 8);
            c.finish((int) Native.invoke("rm_stats_linear_fit_weighted_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), weightsBuffer, Native.size(weights.length), outBuffer, c.detail));
            return new LineFitF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16), outBuffer.get(F, 20), outBuffer.get(F, 24), outBuffer.get(F, 28), outBuffer.get(F, 32), outBuffer.get(F, 36));
        }
    }
    /** Fit of a line through the origin: slope, error, r squared and slope test.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @return Fit of a line through the origin: slope, error, r squared and slope test.
     */
    public static OriginFit linearFitOrigin(double[] x, double[] y) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(56, 8);
            c.finish((int) Native.invoke("rm_stats_linear_fit_origin", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), outBuffer, c.detail));
            return new OriginFit(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32), outBuffer.get(D, 40), outBuffer.get(D, 48));
        }
    }
    /** Fit of a line through the origin: slope, error, r squared and slope test.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @return Fit of a line through the origin: slope, error, r squared and slope test.
     */
    public static OriginFitF32 linearFitOrigin(float[] x, float[] y) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(56, 8);
            c.finish((int) Native.invoke("rm_stats_linear_fit_origin_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), outBuffer, c.detail));
            return new OriginFitF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16), outBuffer.get(F, 20), outBuffer.get(F, 24));
        }
    }
    /** Fitted value at one x with confidence and prediction limits, in the unit of y.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param at option code or value, as described in the user page
     * @param level option code or value, as described in the user page
     * @return Fitted value at one x with confidence and prediction limits, in the unit of y.
     */
    public static Band linearBand(double[] x, double[] y, double at, double level) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(40, 8);
            c.finish((int) Native.invoke("rm_stats_linear_band", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, D, D, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), at, level, outBuffer, c.detail));
            return new Band(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32));
        }
    }
    /** Fitted value at one x with confidence and prediction limits, in the unit of y.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param at option code or value, as described in the user page
     * @param level option code or value, as described in the user page
     * @return Fitted value at one x with confidence and prediction limits, in the unit of y.
     */
    public static BandF32 linearBand(float[] x, float[] y, float at, float level) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(40, 8);
            c.finish((int) Native.invoke("rm_stats_linear_band_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, F, F, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), at, level, outBuffer, c.detail));
            return new BandF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16));
        }
    }
    /** Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and error buffers.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param degree option code or value, as described in the user page
     * @param center option code or value, as described in the user page
     * @param work caller array; mutable native buffers are copied back on success
     * @param coef caller array; mutable native buffers are copied back on success
     * @param se caller array; mutable native buffers are copied back on success
     * @return Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and error buffers.
     */
    public static FitSummary polyFit(double[] x, double[] y, long degree, double center, double[] work, double[] coef, double[] se) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment workBuffer = c.buffer(work, true);
            MemorySegment coefBuffer = c.buffer(coef, true);
            MemorySegment seBuffer = c.buffer(se, true);
            MemorySegment outBuffer = c.arena.allocate(24, 8);
            c.finish((int) Native.invoke("rm_stats_poly_fit", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, SIZE, D, P, SIZE, P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), Native.size(degree), center, workBuffer, Native.size(work.length), coefBuffer, Native.size(coef.length), seBuffer, Native.size(se.length), outBuffer, c.detail));
            return new FitSummary(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16));
        }
    }
    /** Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and error buffers.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param degree option code or value, as described in the user page
     * @param center option code or value, as described in the user page
     * @param work caller array; mutable native buffers are copied back on success
     * @param coef caller array; mutable native buffers are copied back on success
     * @param se caller array; mutable native buffers are copied back on success
     * @return Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and error buffers.
     */
    public static FitSummaryF32 polyFit(float[] x, float[] y, long degree, float center, float[] work, float[] coef, float[] se) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment workBuffer = c.buffer(work, true);
            MemorySegment coefBuffer = c.buffer(coef, true);
            MemorySegment seBuffer = c.buffer(se, true);
            MemorySegment outBuffer = c.arena.allocate(24, 8);
            c.finish((int) Native.invoke("rm_stats_poly_fit_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, SIZE, F, P, SIZE, P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), Native.size(degree), center, workBuffer, Native.size(work.length), coefBuffer, Native.size(coef.length), seBuffer, Native.size(se.length), outBuffer, c.detail));
            return new FitSummaryF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8));
        }
    }
    /** Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient and error buffers.
     * @param design caller array; mutable native buffers are copied back on success
     * @param columns option code or value, as described in the user page
     * @param y caller array; mutable native buffers are copied back on success
     * @param work caller array; mutable native buffers are copied back on success
     * @param coef caller array; mutable native buffers are copied back on success
     * @param se caller array; mutable native buffers are copied back on success
     * @return Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient and error buffers.
     */
    public static FitSummary multiFit(double[] design, long columns, double[] y, double[] work, double[] coef, double[] se) {
        try (Call c = new Call()) {
            MemorySegment designBuffer = c.buffer(design, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment workBuffer = c.buffer(work, true);
            MemorySegment coefBuffer = c.buffer(coef, true);
            MemorySegment seBuffer = c.buffer(se, true);
            MemorySegment outBuffer = c.arena.allocate(24, 8);
            c.finish((int) Native.invoke("rm_stats_multi_fit", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, SIZE, P, SIZE, P, SIZE, P, SIZE, P, P},
                designBuffer, Native.size(design.length), Native.size(columns), yBuffer, Native.size(y.length), workBuffer, Native.size(work.length), coefBuffer, Native.size(coef.length), seBuffer, Native.size(se.length), outBuffer, c.detail));
            return new FitSummary(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16));
        }
    }
    /** Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient and error buffers.
     * @param design caller array; mutable native buffers are copied back on success
     * @param columns option code or value, as described in the user page
     * @param y caller array; mutable native buffers are copied back on success
     * @param work caller array; mutable native buffers are copied back on success
     * @param coef caller array; mutable native buffers are copied back on success
     * @param se caller array; mutable native buffers are copied back on success
     * @return Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient and error buffers.
     */
    public static FitSummaryF32 multiFit(float[] design, long columns, float[] y, float[] work, float[] coef, float[] se) {
        try (Call c = new Call()) {
            MemorySegment designBuffer = c.buffer(design, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment workBuffer = c.buffer(work, true);
            MemorySegment coefBuffer = c.buffer(coef, true);
            MemorySegment seBuffer = c.buffer(se, true);
            MemorySegment outBuffer = c.arena.allocate(24, 8);
            c.finish((int) Native.invoke("rm_stats_multi_fit_f32", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, SIZE, P, SIZE, P, SIZE, P, SIZE, P, P},
                designBuffer, Native.size(design.length), Native.size(columns), yBuffer, Native.size(y.length), workBuffer, Native.size(work.length), coefBuffer, Native.size(coef.length), seBuffer, Native.size(se.length), outBuffer, c.detail));
            return new FitSummaryF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8));
        }
    }
    /** Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param level option code or value, as described in the user page
     * @param work caller array; mutable native buffers are copied back on success
     * @return Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten.
     */
    public static TheilSen theilSen(double[] x, double[] y, double level, double[] work) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment workBuffer = c.buffer(work, true);
            MemorySegment outBuffer = c.arena.allocate(32, 8);
            c.finish((int) Native.invoke("rm_stats_theil_sen", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, D, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), level, workBuffer, Native.size(work.length), outBuffer, c.detail));
            return new TheilSen(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24));
        }
    }
    /** Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param level option code or value, as described in the user page
     * @param work caller array; mutable native buffers are copied back on success
     * @return Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten.
     */
    public static TheilSenF32 theilSen(float[] x, float[] y, float level, float[] work) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment workBuffer = c.buffer(work, true);
            MemorySegment outBuffer = c.arena.allocate(32, 8);
            c.finish((int) Native.invoke("rm_stats_theil_sen_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, F, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), level, workBuffer, Native.size(work.length), outBuffer, c.detail));
            return new TheilSenF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12));
        }
    }
    /** Histogram counts for the bin edges; inside is the number of values inside the edges.
     * @param data caller array; mutable native buffers are copied back on success
     * @param edges caller array; mutable native buffers are copied back on success
     * @param counts caller array; mutable native buffers are copied back on success
     * @param inside caller array; mutable native buffers are copied back on success
     */
    public static void histogramCounts(double[] data, double[] edges, long[] counts, long[] inside) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment edgesBuffer = c.buffer(edges, false);
            MemorySegment countsBuffer = c.indices(counts, counts.length);
            MemorySegment insideBuffer = c.indices(inside, inside.length);
            c.finish((int) Native.invoke("rm_stats_histogram_counts", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), edgesBuffer, Native.size(edges.length), countsBuffer, Native.size(counts.length), insideBuffer, c.detail));
        }
    }
    /** Histogram counts for the bin edges; inside is the number of values inside the edges.
     * @param data caller array; mutable native buffers are copied back on success
     * @param edges caller array; mutable native buffers are copied back on success
     * @param counts caller array; mutable native buffers are copied back on success
     * @param inside caller array; mutable native buffers are copied back on success
     */
    public static void histogramCounts(float[] data, float[] edges, long[] counts, long[] inside) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment edgesBuffer = c.buffer(edges, false);
            MemorySegment countsBuffer = c.indices(counts, counts.length);
            MemorySegment insideBuffer = c.indices(inside, inside.length);
            c.finish((int) Native.invoke("rm_stats_histogram_counts_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), edgesBuffer, Native.size(edges.length), countsBuffer, Native.size(counts.length), insideBuffer, c.detail));
        }
    }
    /** Histogram density for the bin edges, in 1 per unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param edges caller array; mutable native buffers are copied back on success
     * @param counts caller array; mutable native buffers are copied back on success
     * @param density caller array; mutable native buffers are copied back on success
     */
    public static void histogramDensity(double[] data, double[] edges, long[] counts, double[] density) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment edgesBuffer = c.buffer(edges, false);
            MemorySegment countsBuffer = c.indices(counts, counts.length);
            MemorySegment densityBuffer = c.buffer(density, true);
            c.finish((int) Native.invoke("rm_stats_histogram_density", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, SIZE, P},
                dataBuffer, Native.size(data.length), edgesBuffer, Native.size(edges.length), countsBuffer, Native.size(counts.length), densityBuffer, Native.size(density.length), c.detail));
        }
    }
    /** Histogram density for the bin edges, in 1 per unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param edges caller array; mutable native buffers are copied back on success
     * @param counts caller array; mutable native buffers are copied back on success
     * @param density caller array; mutable native buffers are copied back on success
     */
    public static void histogramDensity(float[] data, float[] edges, long[] counts, float[] density) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment edgesBuffer = c.buffer(edges, false);
            MemorySegment countsBuffer = c.indices(counts, counts.length);
            MemorySegment densityBuffer = c.buffer(density, true);
            c.finish((int) Native.invoke("rm_stats_histogram_density_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, SIZE, P},
                dataBuffer, Native.size(data.length), edgesBuffer, Native.size(edges.length), countsBuffer, Native.size(counts.length), densityBuffer, Native.size(density.length), c.detail));
        }
    }
    /** Histogram counts for equal bins from lo to hi; inside is the number of values inside.
     * @param data caller array; mutable native buffers are copied back on success
     * @param lo option code or value, as described in the user page
     * @param hi option code or value, as described in the user page
     * @param bins option code or value, as described in the user page
     * @param counts caller array; mutable native buffers are copied back on success
     * @param inside caller array; mutable native buffers are copied back on success
     */
    public static void histogramEqualCounts(double[] data, double lo, double hi, long bins, long[] counts, long[] inside) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment countsBuffer = c.indices(counts, counts.length);
            MemorySegment insideBuffer = c.indices(inside, inside.length);
            c.finish((int) Native.invoke("rm_stats_histogram_equal_counts", I,
                new MemoryLayout[] {P, SIZE, D, D, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), lo, hi, Native.size(bins), countsBuffer, Native.size(counts.length), insideBuffer, c.detail));
        }
    }
    /** Histogram counts for equal bins from lo to hi; inside is the number of values inside.
     * @param data caller array; mutable native buffers are copied back on success
     * @param lo option code or value, as described in the user page
     * @param hi option code or value, as described in the user page
     * @param bins option code or value, as described in the user page
     * @param counts caller array; mutable native buffers are copied back on success
     * @param inside caller array; mutable native buffers are copied back on success
     */
    public static void histogramEqualCounts(float[] data, float lo, float hi, long bins, long[] counts, long[] inside) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment countsBuffer = c.indices(counts, counts.length);
            MemorySegment insideBuffer = c.indices(inside, inside.length);
            c.finish((int) Native.invoke("rm_stats_histogram_equal_counts_f32", I,
                new MemoryLayout[] {P, SIZE, F, F, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), lo, hi, Native.size(bins), countsBuffer, Native.size(counts.length), insideBuffer, c.detail));
        }
    }
    /** Histogram density for equal bins from lo to hi, in 1 per unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param lo option code or value, as described in the user page
     * @param hi option code or value, as described in the user page
     * @param bins option code or value, as described in the user page
     * @param counts caller array; mutable native buffers are copied back on success
     * @param density caller array; mutable native buffers are copied back on success
     */
    public static void histogramEqualDensity(double[] data, double lo, double hi, long bins, long[] counts, double[] density) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment countsBuffer = c.indices(counts, counts.length);
            MemorySegment densityBuffer = c.buffer(density, true);
            c.finish((int) Native.invoke("rm_stats_histogram_equal_density", I,
                new MemoryLayout[] {P, SIZE, D, D, SIZE, P, SIZE, P, SIZE, P},
                dataBuffer, Native.size(data.length), lo, hi, Native.size(bins), countsBuffer, Native.size(counts.length), densityBuffer, Native.size(density.length), c.detail));
        }
    }
    /** Histogram density for equal bins from lo to hi, in 1 per unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param lo option code or value, as described in the user page
     * @param hi option code or value, as described in the user page
     * @param bins option code or value, as described in the user page
     * @param counts caller array; mutable native buffers are copied back on success
     * @param density caller array; mutable native buffers are copied back on success
     */
    public static void histogramEqualDensity(float[] data, float lo, float hi, long bins, long[] counts, float[] density) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment countsBuffer = c.indices(counts, counts.length);
            MemorySegment densityBuffer = c.buffer(density, true);
            c.finish((int) Native.invoke("rm_stats_histogram_equal_density_f32", I,
                new MemoryLayout[] {P, SIZE, F, F, SIZE, P, SIZE, P, SIZE, P},
                dataBuffer, Native.size(data.length), lo, hi, Native.size(bins), countsBuffer, Native.size(counts.length), densityBuffer, Native.size(density.length), c.detail));
        }
    }
    /** Weighted histogram sums; the result is the total weight inside the edges.
     * @param data caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @param edges caller array; mutable native buffers are copied back on success
     * @param sums caller array; mutable native buffers are copied back on success
     * @return Weighted histogram sums; the result is the total weight inside the edges.
     */
    public static double histogramWeighted(double[] data, double[] weights, double[] edges, double[] sums) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment weightsBuffer = c.buffer(weights, false);
            MemorySegment edgesBuffer = c.buffer(edges, false);
            MemorySegment sumsBuffer = c.buffer(sums, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_histogram_weighted", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), weightsBuffer, Native.size(weights.length), edgesBuffer, Native.size(edges.length), sumsBuffer, Native.size(sums.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Weighted histogram sums; the result is the total weight inside the edges.
     * @param data caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @param edges caller array; mutable native buffers are copied back on success
     * @param sums caller array; mutable native buffers are copied back on success
     * @return Weighted histogram sums; the result is the total weight inside the edges.
     */
    public static float histogramWeighted(float[] data, float[] weights, float[] edges, float[] sums) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment weightsBuffer = c.buffer(weights, false);
            MemorySegment edgesBuffer = c.buffer(edges, false);
            MemorySegment sumsBuffer = c.buffer(sums, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_histogram_weighted_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), weightsBuffer, Native.size(weights.length), edgesBuffer, Native.size(edges.length), sumsBuffer, Native.size(sums.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Weighted histogram density for the bin edges, in 1 per unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @param edges caller array; mutable native buffers are copied back on success
     * @param density caller array; mutable native buffers are copied back on success
     */
    public static void histogramWeightedDensity(double[] data, double[] weights, double[] edges, double[] density) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment weightsBuffer = c.buffer(weights, false);
            MemorySegment edgesBuffer = c.buffer(edges, false);
            MemorySegment densityBuffer = c.buffer(density, true);
            c.finish((int) Native.invoke("rm_stats_histogram_weighted_density", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, SIZE, P},
                dataBuffer, Native.size(data.length), weightsBuffer, Native.size(weights.length), edgesBuffer, Native.size(edges.length), densityBuffer, Native.size(density.length), c.detail));
        }
    }
    /** Weighted histogram density for the bin edges, in 1 per unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param weights caller array; mutable native buffers are copied back on success
     * @param edges caller array; mutable native buffers are copied back on success
     * @param density caller array; mutable native buffers are copied back on success
     */
    public static void histogramWeightedDensity(float[] data, float[] weights, float[] edges, float[] density) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment weightsBuffer = c.buffer(weights, false);
            MemorySegment edgesBuffer = c.buffer(edges, false);
            MemorySegment densityBuffer = c.buffer(density, true);
            c.finish((int) Native.invoke("rm_stats_histogram_weighted_density_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, SIZE, P},
                dataBuffer, Native.size(data.length), weightsBuffer, Native.size(weights.length), edgesBuffer, Native.size(edges.length), densityBuffer, Native.size(density.length), c.detail));
        }
    }
    /** Sturges bin width, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @return Sturges bin width, in the unit of the data.
     */
    public static double binWidthSturges(double[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_bin_width_sturges", I,
                new MemoryLayout[] {P, SIZE, P, P},
                dataBuffer, Native.size(data.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Sturges bin width, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @return Sturges bin width, in the unit of the data.
     */
    public static float binWidthSturges(float[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_bin_width_sturges_f32", I,
                new MemoryLayout[] {P, SIZE, P, P},
                dataBuffer, Native.size(data.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Scott bin width, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @return Scott bin width, in the unit of the data.
     */
    public static double binWidthScott(double[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_bin_width_scott", I,
                new MemoryLayout[] {P, SIZE, P, P},
                dataBuffer, Native.size(data.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Scott bin width, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @return Scott bin width, in the unit of the data.
     */
    public static float binWidthScott(float[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_bin_width_scott_f32", I,
                new MemoryLayout[] {P, SIZE, P, P},
                dataBuffer, Native.size(data.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Freedman-Diaconis bin width, in the unit of the data; sorts the data in place.
     * @param data caller array; mutable native buffers are copied back on success
     * @return Freedman-Diaconis bin width, in the unit of the data; sorts the data in place.
     */
    public static double binWidthFreedmanDiaconis(double[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_bin_width_freedman_diaconis", I,
                new MemoryLayout[] {P, SIZE, P, P},
                dataBuffer, Native.size(data.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Freedman-Diaconis bin width, in the unit of the data; sorts the data in place.
     * @param data caller array; mutable native buffers are copied back on success
     * @return Freedman-Diaconis bin width, in the unit of the data; sorts the data in place.
     */
    public static float binWidthFreedmanDiaconis(float[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_bin_width_freedman_diaconis_f32", I,
                new MemoryLayout[] {P, SIZE, P, P},
                dataBuffer, Native.size(data.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Scott kernel bandwidth, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @return Scott kernel bandwidth, in the unit of the data.
     */
    public static double bandwidthScott(double[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_bandwidth_scott", I,
                new MemoryLayout[] {P, SIZE, P, P},
                dataBuffer, Native.size(data.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Scott kernel bandwidth, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @return Scott kernel bandwidth, in the unit of the data.
     */
    public static float bandwidthScott(float[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_bandwidth_scott_f32", I,
                new MemoryLayout[] {P, SIZE, P, P},
                dataBuffer, Native.size(data.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Silverman kernel bandwidth, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @return Silverman kernel bandwidth, in the unit of the data.
     */
    public static double bandwidthSilverman(double[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_bandwidth_silverman", I,
                new MemoryLayout[] {P, SIZE, P, P},
                dataBuffer, Native.size(data.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Silverman kernel bandwidth, in the unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @return Silverman kernel bandwidth, in the unit of the data.
     */
    public static float bandwidthSilverman(float[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_bandwidth_silverman_f32", I,
                new MemoryLayout[] {P, SIZE, P, P},
                dataBuffer, Native.size(data.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Gaussian kernel density at one point, in 1 per unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param bandwidth option code or value, as described in the user page
     * @param at option code or value, as described in the user page
     * @return Gaussian kernel density at one point, in 1 per unit of the data.
     */
    public static double kdeGaussian(double[] data, double bandwidth, double at) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kde_gaussian", I,
                new MemoryLayout[] {P, SIZE, D, D, P, P},
                dataBuffer, Native.size(data.length), bandwidth, at, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Gaussian kernel density at one point, in 1 per unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param bandwidth option code or value, as described in the user page
     * @param at option code or value, as described in the user page
     * @return Gaussian kernel density at one point, in 1 per unit of the data.
     */
    public static float kdeGaussian(float[] data, float bandwidth, float at) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kde_gaussian_f32", I,
                new MemoryLayout[] {P, SIZE, F, F, P, P},
                dataBuffer, Native.size(data.length), bandwidth, at, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Gaussian kernel cumulative distribution at one point, unitless.
     * @param data caller array; mutable native buffers are copied back on success
     * @param bandwidth option code or value, as described in the user page
     * @param at option code or value, as described in the user page
     * @return Gaussian kernel cumulative distribution at one point, unitless.
     */
    public static double kdeGaussianCdf(double[] data, double bandwidth, double at) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kde_gaussian_cdf", I,
                new MemoryLayout[] {P, SIZE, D, D, P, P},
                dataBuffer, Native.size(data.length), bandwidth, at, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Gaussian kernel cumulative distribution at one point, unitless.
     * @param data caller array; mutable native buffers are copied back on success
     * @param bandwidth option code or value, as described in the user page
     * @param at option code or value, as described in the user page
     * @return Gaussian kernel cumulative distribution at one point, unitless.
     */
    public static float kdeGaussianCdf(float[] data, float bandwidth, float at) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kde_gaussian_cdf_f32", I,
                new MemoryLayout[] {P, SIZE, F, F, P, P},
                dataBuffer, Native.size(data.length), bandwidth, at, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Biased autocovariance for lags 0 to `max_lag`, in the squared unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param max_lag option code or value, as described in the user page
     * @param out caller array; mutable native buffers are copied back on success
     */
    public static void autocovarianceBiased(double[] data, long max_lag, double[] out) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.buffer(out, true);
            c.finish((int) Native.invoke("rm_stats_autocovariance_biased", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, SIZE, P},
                dataBuffer, Native.size(data.length), Native.size(max_lag), outBuffer, Native.size(out.length), c.detail));
        }
    }
    /** Biased autocovariance for lags 0 to `max_lag`, in the squared unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param max_lag option code or value, as described in the user page
     * @param out caller array; mutable native buffers are copied back on success
     */
    public static void autocovarianceBiased(float[] data, long max_lag, float[] out) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.buffer(out, true);
            c.finish((int) Native.invoke("rm_stats_autocovariance_biased_f32", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, SIZE, P},
                dataBuffer, Native.size(data.length), Native.size(max_lag), outBuffer, Native.size(out.length), c.detail));
        }
    }
    /** Unbiased autocovariance for lags 0 to `max_lag`, in the squared unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param max_lag option code or value, as described in the user page
     * @param out caller array; mutable native buffers are copied back on success
     */
    public static void autocovarianceUnbiased(double[] data, long max_lag, double[] out) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.buffer(out, true);
            c.finish((int) Native.invoke("rm_stats_autocovariance_unbiased", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, SIZE, P},
                dataBuffer, Native.size(data.length), Native.size(max_lag), outBuffer, Native.size(out.length), c.detail));
        }
    }
    /** Unbiased autocovariance for lags 0 to `max_lag`, in the squared unit of the data.
     * @param data caller array; mutable native buffers are copied back on success
     * @param max_lag option code or value, as described in the user page
     * @param out caller array; mutable native buffers are copied back on success
     */
    public static void autocovarianceUnbiased(float[] data, long max_lag, float[] out) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.buffer(out, true);
            c.finish((int) Native.invoke("rm_stats_autocovariance_unbiased_f32", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, SIZE, P},
                dataBuffer, Native.size(data.length), Native.size(max_lag), outBuffer, Native.size(out.length), c.detail));
        }
    }
    /** Biased autocorrelation for lags 0 to `max_lag`, unitless.
     * @param data caller array; mutable native buffers are copied back on success
     * @param max_lag option code or value, as described in the user page
     * @param out caller array; mutable native buffers are copied back on success
     */
    public static void autocorrelationBiased(double[] data, long max_lag, double[] out) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.buffer(out, true);
            c.finish((int) Native.invoke("rm_stats_autocorrelation_biased", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, SIZE, P},
                dataBuffer, Native.size(data.length), Native.size(max_lag), outBuffer, Native.size(out.length), c.detail));
        }
    }
    /** Biased autocorrelation for lags 0 to `max_lag`, unitless.
     * @param data caller array; mutable native buffers are copied back on success
     * @param max_lag option code or value, as described in the user page
     * @param out caller array; mutable native buffers are copied back on success
     */
    public static void autocorrelationBiased(float[] data, long max_lag, float[] out) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.buffer(out, true);
            c.finish((int) Native.invoke("rm_stats_autocorrelation_biased_f32", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, SIZE, P},
                dataBuffer, Native.size(data.length), Native.size(max_lag), outBuffer, Native.size(out.length), c.detail));
        }
    }
    /** Unbiased autocorrelation for lags 0 to `max_lag`, unitless.
     * @param data caller array; mutable native buffers are copied back on success
     * @param max_lag option code or value, as described in the user page
     * @param out caller array; mutable native buffers are copied back on success
     */
    public static void autocorrelationUnbiased(double[] data, long max_lag, double[] out) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.buffer(out, true);
            c.finish((int) Native.invoke("rm_stats_autocorrelation_unbiased", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, SIZE, P},
                dataBuffer, Native.size(data.length), Native.size(max_lag), outBuffer, Native.size(out.length), c.detail));
        }
    }
    /** Unbiased autocorrelation for lags 0 to `max_lag`, unitless.
     * @param data caller array; mutable native buffers are copied back on success
     * @param max_lag option code or value, as described in the user page
     * @param out caller array; mutable native buffers are copied back on success
     */
    public static void autocorrelationUnbiased(float[] data, long max_lag, float[] out) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.buffer(out, true);
            c.finish((int) Native.invoke("rm_stats_autocorrelation_unbiased_f32", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, SIZE, P},
                dataBuffer, Native.size(data.length), Native.size(max_lag), outBuffer, Native.size(out.length), c.detail));
        }
    }
    /** Ljung-Box statistic for lags 1 to `max_lag`, unitless.
     * @param data caller array; mutable native buffers are copied back on success
     * @param max_lag option code or value, as described in the user page
     * @return Ljung-Box statistic for lags 1 to `max_lag`, unitless.
     */
    public static double ljungBox(double[] data, long max_lag) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_ljung_box", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, P},
                dataBuffer, Native.size(data.length), Native.size(max_lag), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Ljung-Box statistic for lags 1 to `max_lag`, unitless.
     * @param data caller array; mutable native buffers are copied back on success
     * @param max_lag option code or value, as described in the user page
     * @return Ljung-Box statistic for lags 1 to `max_lag`, unitless.
     */
    public static float ljungBox(float[] data, long max_lag) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_ljung_box_f32", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, P},
                dataBuffer, Native.size(data.length), Native.size(max_lag), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Start a running mean, variance, skewness and kurtosis. Call it before the first push.
     * @param state caller array; mutable native buffers are copied back on success
     */
    public static void runningMomentsInit(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            c.finish((int) Native.invoke("rm_stats_running_moments_init", I,
                new MemoryLayout[] {P, P},
                stateBuffer, c.detail));
        }
    }
    /** Start a running mean, variance, skewness and kurtosis. Call it before the first push.
     * @param state caller array; mutable native buffers are copied back on success
     */
    public static void runningMomentsInit(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            c.finish((int) Native.invoke("rm_stats_running_moments_init_f32", I,
                new MemoryLayout[] {P, P},
                stateBuffer, c.detail));
        }
    }
    /** Add one finite value, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @param x option code or value, as described in the user page
     */
    public static void runningMomentsPush(double[] state, double x) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            c.finish((int) Native.invoke("rm_stats_running_moments_push", I,
                new MemoryLayout[] {P, D, P},
                stateBuffer, x, c.detail));
        }
    }
    /** Add one finite value, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @param x option code or value, as described in the user page
     */
    public static void runningMomentsPush(double[] state, float x) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            c.finish((int) Native.invoke("rm_stats_running_moments_push_f32", I,
                new MemoryLayout[] {P, F, P},
                stateBuffer, x, c.detail));
        }
    }
    /** Add `data_len` finite values in order. A failing value stops the call; earlier values stay in the state.
     * @param state caller array; mutable native buffers are copied back on success
     * @param data caller array; mutable native buffers are copied back on success
     */
    public static void runningMomentsPushArray(double[] state, double[] data) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            MemorySegment dataBuffer = c.buffer(data, false);
            c.finish((int) Native.invoke("rm_stats_running_moments_push_array", I,
                new MemoryLayout[] {P, P, SIZE, P},
                stateBuffer, dataBuffer, Native.size(data.length), c.detail));
        }
    }
    /** Add `data_len` finite values in order. A failing value stops the call; earlier values stay in the state.
     * @param state caller array; mutable native buffers are copied back on success
     * @param data caller array; mutable native buffers are copied back on success
     */
    public static void runningMomentsPushArray(double[] state, float[] data) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            MemorySegment dataBuffer = c.buffer(data, false);
            c.finish((int) Native.invoke("rm_stats_running_moments_push_array_f32", I,
                new MemoryLayout[] {P, P, SIZE, P},
                stateBuffer, dataBuffer, Native.size(data.length), c.detail));
        }
    }
    /** Merge the state `other` into `state`, as if its values had been pushed.
     * @param state caller array; mutable native buffers are copied back on success
     * @param other caller array; mutable native buffers are copied back on success
     */
    public static void runningMomentsMerge(double[] state, double[] other) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            MemorySegment otherBuffer = c.buffer(other, false);
            c.finish((int) Native.invoke("rm_stats_running_moments_merge", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, otherBuffer, c.detail));
        }
    }
    /** Merge the state `other` into `state`, as if its values had been pushed.
     * @param state caller array; mutable native buffers are copied back on success
     * @param other caller array; mutable native buffers are copied back on success
     */
    public static void runningMomentsMerge(double[] state, double[] other) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            MemorySegment otherBuffer = c.buffer(other, false);
            c.finish((int) Native.invoke("rm_stats_running_moments_merge_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, otherBuffer, c.detail));
        }
    }
    /** Number of values pushed.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Number of values pushed.
     */
    public static uint64_t runningMomentsCount(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_count", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return new uint64_t(outBuffer.get(D, 0), outBuffer.get(D, 8));
        }
    }
    /** Number of values pushed.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Number of values pushed.
     */
    public static uint64_t runningMomentsCount(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_count_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return new uint64_t(outBuffer.get(F, 0), outBuffer.get(F, 4));
        }
    }
    /** Mean, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Mean, in the unit of the data.
     */
    public static double runningMomentsMean(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_mean", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Mean, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Mean, in the unit of the data.
     */
    public static float runningMomentsMean(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_mean_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Sample variance (divisor n - 1), in the squared unit.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Sample variance (divisor n - 1), in the squared unit.
     */
    public static double runningMomentsVariance(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_variance", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Sample variance (divisor n - 1), in the squared unit.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Sample variance (divisor n - 1), in the squared unit.
     */
    public static float runningMomentsVariance(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_variance_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Population variance (divisor n), in the squared unit.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Population variance (divisor n), in the squared unit.
     */
    public static double runningMomentsVariancePopulation(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_variance_population", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Population variance (divisor n), in the squared unit.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Population variance (divisor n), in the squared unit.
     */
    public static float runningMomentsVariancePopulation(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_variance_population_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Sample standard deviation, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Sample standard deviation, in the unit of the data.
     */
    public static double runningMomentsStandardDeviation(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_standard_deviation", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Sample standard deviation, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Sample standard deviation, in the unit of the data.
     */
    public static float runningMomentsStandardDeviation(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_standard_deviation_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Standard error of the mean, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Standard error of the mean, in the unit of the data.
     */
    public static double runningMomentsStandardError(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_standard_error", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Standard error of the mean, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Standard error of the mean, in the unit of the data.
     */
    public static float runningMomentsStandardError(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_standard_error_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Smallest value, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Smallest value, in the unit of the data.
     */
    public static double runningMomentsMin(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_min", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Smallest value, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Smallest value, in the unit of the data.
     */
    public static float runningMomentsMin(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_min_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Largest value, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Largest value, in the unit of the data.
     */
    public static double runningMomentsMax(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_max", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Largest value, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Largest value, in the unit of the data.
     */
    public static float runningMomentsMax(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_max_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected.
     * @param state caller array; mutable native buffers are copied back on success
     * @param bias option code or value, as described in the user page
     * @return Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected.
     */
    public static double runningMomentsSkewness(double[] state, int bias) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_skewness", I,
                new MemoryLayout[] {P, I, P, P},
                stateBuffer, bias, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected.
     * @param state caller array; mutable native buffers are copied back on success
     * @param bias option code or value, as described in the user page
     * @return Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected.
     */
    public static float runningMomentsSkewness(double[] state, int bias) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_skewness_f32", I,
                new MemoryLayout[] {P, I, P, P},
                stateBuffer, bias, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected.
     * @param state caller array; mutable native buffers are copied back on success
     * @param bias option code or value, as described in the user page
     * @return Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected.
     */
    public static double runningMomentsKurtosis(double[] state, int bias) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_kurtosis", I,
                new MemoryLayout[] {P, I, P, P},
                stateBuffer, bias, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected.
     * @param state caller array; mutable native buffers are copied back on success
     * @param bias option code or value, as described in the user page
     * @return Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected.
     */
    public static float runningMomentsKurtosis(double[] state, int bias) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_kurtosis_f32", I,
                new MemoryLayout[] {P, I, P, P},
                stateBuffer, bias, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Start a running weighted mean and variance. Call it before the first push.
     * @param state caller array; mutable native buffers are copied back on success
     */
    public static void runningWeightedInit(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            c.finish((int) Native.invoke("rm_stats_running_weighted_init", I,
                new MemoryLayout[] {P, P},
                stateBuffer, c.detail));
        }
    }
    /** Start a running weighted mean and variance. Call it before the first push.
     * @param state caller array; mutable native buffers are copied back on success
     */
    public static void runningWeightedInit(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            c.finish((int) Native.invoke("rm_stats_running_weighted_init_f32", I,
                new MemoryLayout[] {P, P},
                stateBuffer, c.detail));
        }
    }
    /** Add one finite value with a finite weight above or equal to zero.
     * @param state caller array; mutable native buffers are copied back on success
     * @param x option code or value, as described in the user page
     * @param w option code or value, as described in the user page
     */
    public static void runningWeightedPush(double[] state, double x, double w) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            c.finish((int) Native.invoke("rm_stats_running_weighted_push", I,
                new MemoryLayout[] {P, D, D, P},
                stateBuffer, x, w, c.detail));
        }
    }
    /** Add one finite value with a finite weight above or equal to zero.
     * @param state caller array; mutable native buffers are copied back on success
     * @param x option code or value, as described in the user page
     * @param w option code or value, as described in the user page
     */
    public static void runningWeightedPush(double[] state, float x, float w) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            c.finish((int) Native.invoke("rm_stats_running_weighted_push_f32", I,
                new MemoryLayout[] {P, F, F, P},
                stateBuffer, x, w, c.detail));
        }
    }
    /** Add `x_len` values with their weights; the two lengths must be equal.
     * @param state caller array; mutable native buffers are copied back on success
     * @param x caller array; mutable native buffers are copied back on success
     * @param w caller array; mutable native buffers are copied back on success
     */
    public static void runningWeightedPushArray(double[] state, double[] x, double[] w) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment wBuffer = c.buffer(w, false);
            c.finish((int) Native.invoke("rm_stats_running_weighted_push_array", I,
                new MemoryLayout[] {P, P, SIZE, P, SIZE, P},
                stateBuffer, xBuffer, Native.size(x.length), wBuffer, Native.size(w.length), c.detail));
        }
    }
    /** Add `x_len` values with their weights; the two lengths must be equal.
     * @param state caller array; mutable native buffers are copied back on success
     * @param x caller array; mutable native buffers are copied back on success
     * @param w caller array; mutable native buffers are copied back on success
     */
    public static void runningWeightedPushArray(double[] state, float[] x, float[] w) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment wBuffer = c.buffer(w, false);
            c.finish((int) Native.invoke("rm_stats_running_weighted_push_array_f32", I,
                new MemoryLayout[] {P, P, SIZE, P, SIZE, P},
                stateBuffer, xBuffer, Native.size(x.length), wBuffer, Native.size(w.length), c.detail));
        }
    }
    /** Merge the state `other` into `state`.
     * @param state caller array; mutable native buffers are copied back on success
     * @param other caller array; mutable native buffers are copied back on success
     */
    public static void runningWeightedMerge(double[] state, double[] other) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            MemorySegment otherBuffer = c.buffer(other, false);
            c.finish((int) Native.invoke("rm_stats_running_weighted_merge", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, otherBuffer, c.detail));
        }
    }
    /** Merge the state `other` into `state`.
     * @param state caller array; mutable native buffers are copied back on success
     * @param other caller array; mutable native buffers are copied back on success
     */
    public static void runningWeightedMerge(double[] state, double[] other) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            MemorySegment otherBuffer = c.buffer(other, false);
            c.finish((int) Native.invoke("rm_stats_running_weighted_merge_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, otherBuffer, c.detail));
        }
    }
    /** Number of values pushed.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Number of values pushed.
     */
    public static uint64_t runningWeightedCount(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_weighted_count", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return new uint64_t(outBuffer.get(D, 0), outBuffer.get(D, 8));
        }
    }
    /** Number of values pushed.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Number of values pushed.
     */
    public static uint64_t runningWeightedCount(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_weighted_count_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return new uint64_t(outBuffer.get(F, 0), outBuffer.get(F, 4));
        }
    }
    /** Sum of the weights.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Sum of the weights.
     */
    public static double runningWeightedSumOfWeights(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_weighted_sum_of_weights", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Sum of the weights.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Sum of the weights.
     */
    public static float runningWeightedSumOfWeights(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_weighted_sum_of_weights_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Weighted mean, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Weighted mean, in the unit of the data.
     */
    public static double runningWeightedMean(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_weighted_mean", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Weighted mean, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Weighted mean, in the unit of the data.
     */
    public static float runningWeightedMean(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_weighted_mean_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Weighted variance (weighted sum divided by the sum of weights), in the squared unit.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Weighted variance (weighted sum divided by the sum of weights), in the squared unit.
     */
    public static double runningWeightedVariance(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_weighted_variance", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Weighted variance (weighted sum divided by the sum of weights), in the squared unit.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Weighted variance (weighted sum divided by the sum of weights), in the squared unit.
     */
    public static float runningWeightedVariance(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_weighted_variance_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Start a running covariance and correlation of pairs. Call it before the first push.
     * @param state caller array; mutable native buffers are copied back on success
     */
    public static void runningCovarianceInit(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            c.finish((int) Native.invoke("rm_stats_running_covariance_init", I,
                new MemoryLayout[] {P, P},
                stateBuffer, c.detail));
        }
    }
    /** Start a running covariance and correlation of pairs. Call it before the first push.
     * @param state caller array; mutable native buffers are copied back on success
     */
    public static void runningCovarianceInit(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            c.finish((int) Native.invoke("rm_stats_running_covariance_init_f32", I,
                new MemoryLayout[] {P, P},
                stateBuffer, c.detail));
        }
    }
    /** Add one pair of finite values.
     * @param state caller array; mutable native buffers are copied back on success
     * @param x option code or value, as described in the user page
     * @param y option code or value, as described in the user page
     */
    public static void runningCovariancePush(double[] state, double x, double y) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            c.finish((int) Native.invoke("rm_stats_running_covariance_push", I,
                new MemoryLayout[] {P, D, D, P},
                stateBuffer, x, y, c.detail));
        }
    }
    /** Add one pair of finite values.
     * @param state caller array; mutable native buffers are copied back on success
     * @param x option code or value, as described in the user page
     * @param y option code or value, as described in the user page
     */
    public static void runningCovariancePush(double[] state, float x, float y) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            c.finish((int) Native.invoke("rm_stats_running_covariance_push_f32", I,
                new MemoryLayout[] {P, F, F, P},
                stateBuffer, x, y, c.detail));
        }
    }
    /** Add `x_len` pairs; the two lengths must be equal.
     * @param state caller array; mutable native buffers are copied back on success
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     */
    public static void runningCovariancePushArray(double[] state, double[] x, double[] y) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            c.finish((int) Native.invoke("rm_stats_running_covariance_push_array", I,
                new MemoryLayout[] {P, P, SIZE, P, SIZE, P},
                stateBuffer, xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), c.detail));
        }
    }
    /** Add `x_len` pairs; the two lengths must be equal.
     * @param state caller array; mutable native buffers are copied back on success
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     */
    public static void runningCovariancePushArray(double[] state, float[] x, float[] y) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            c.finish((int) Native.invoke("rm_stats_running_covariance_push_array_f32", I,
                new MemoryLayout[] {P, P, SIZE, P, SIZE, P},
                stateBuffer, xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), c.detail));
        }
    }
    /** Merge the state `other` into `state`.
     * @param state caller array; mutable native buffers are copied back on success
     * @param other caller array; mutable native buffers are copied back on success
     */
    public static void runningCovarianceMerge(double[] state, double[] other) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            MemorySegment otherBuffer = c.buffer(other, false);
            c.finish((int) Native.invoke("rm_stats_running_covariance_merge", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, otherBuffer, c.detail));
        }
    }
    /** Merge the state `other` into `state`.
     * @param state caller array; mutable native buffers are copied back on success
     * @param other caller array; mutable native buffers are copied back on success
     */
    public static void runningCovarianceMerge(double[] state, double[] other) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            MemorySegment otherBuffer = c.buffer(other, false);
            c.finish((int) Native.invoke("rm_stats_running_covariance_merge_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, otherBuffer, c.detail));
        }
    }
    /** Number of pairs pushed.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Number of pairs pushed.
     */
    public static uint64_t runningCovarianceCount(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_covariance_count", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return new uint64_t(outBuffer.get(D, 0), outBuffer.get(D, 8));
        }
    }
    /** Number of pairs pushed.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Number of pairs pushed.
     */
    public static uint64_t runningCovarianceCount(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_covariance_count_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return new uint64_t(outBuffer.get(F, 0), outBuffer.get(F, 4));
        }
    }
    /** Sample covariance, in the product of the units of x and y.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Sample covariance, in the product of the units of x and y.
     */
    public static double runningCovarianceCovariance(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_covariance_covariance", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Sample covariance, in the product of the units of x and y.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Sample covariance, in the product of the units of x and y.
     */
    public static float runningCovarianceCovariance(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_covariance_covariance_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Pearson correlation of the pairs, unitless.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Pearson correlation of the pairs, unitless.
     */
    public static double runningCovarianceCorrelation(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_covariance_correlation", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Pearson correlation of the pairs, unitless.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Pearson correlation of the pairs, unitless.
     */
    public static float runningCovarianceCorrelation(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_covariance_correlation_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Least squares slope of y on x, in the unit of y per unit of x.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Least squares slope of y on x, in the unit of y per unit of x.
     */
    public static double runningCovarianceSlope(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_covariance_slope", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Least squares slope of y on x, in the unit of y per unit of x.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Least squares slope of y on x, in the unit of y per unit of x.
     */
    public static float runningCovarianceSlope(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_covariance_slope_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Least squares intercept of y on x, in the unit of y.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Least squares intercept of y on x, in the unit of y.
     */
    public static double runningCovarianceIntercept(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_covariance_intercept", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Least squares intercept of y on x, in the unit of y.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Least squares intercept of y on x, in the unit of y.
     */
    public static float runningCovarianceIntercept(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_covariance_intercept_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Start an exponentially weighted mean and variance with the smoothing factor `alpha`, above 0 and at most 1.
     * @param state caller array; mutable native buffers are copied back on success
     * @param alpha option code or value, as described in the user page
     */
    public static void exponentialMomentsInit(double[] state, double alpha) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_init", I,
                new MemoryLayout[] {P, D, P},
                stateBuffer, alpha, c.detail));
        }
    }
    /** Start an exponentially weighted mean and variance with the smoothing factor `alpha`, above 0 and at most 1.
     * @param state caller array; mutable native buffers are copied back on success
     * @param alpha option code or value, as described in the user page
     */
    public static void exponentialMomentsInit(double[] state, float alpha) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_init_f32", I,
                new MemoryLayout[] {P, F, P},
                stateBuffer, alpha, c.detail));
        }
    }
    /** Add one finite value.
     * @param state caller array; mutable native buffers are copied back on success
     * @param x option code or value, as described in the user page
     */
    public static void exponentialMomentsPush(double[] state, double x) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_push", I,
                new MemoryLayout[] {P, D, P},
                stateBuffer, x, c.detail));
        }
    }
    /** Add one finite value.
     * @param state caller array; mutable native buffers are copied back on success
     * @param x option code or value, as described in the user page
     */
    public static void exponentialMomentsPush(double[] state, float x) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_push_f32", I,
                new MemoryLayout[] {P, F, P},
                stateBuffer, x, c.detail));
        }
    }
    /** Add `data_len` finite values in order.
     * @param state caller array; mutable native buffers are copied back on success
     * @param data caller array; mutable native buffers are copied back on success
     */
    public static void exponentialMomentsPushArray(double[] state, double[] data) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            MemorySegment dataBuffer = c.buffer(data, false);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_push_array", I,
                new MemoryLayout[] {P, P, SIZE, P},
                stateBuffer, dataBuffer, Native.size(data.length), c.detail));
        }
    }
    /** Add `data_len` finite values in order.
     * @param state caller array; mutable native buffers are copied back on success
     * @param data caller array; mutable native buffers are copied back on success
     */
    public static void exponentialMomentsPushArray(double[] state, float[] data) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, true);
            MemorySegment dataBuffer = c.buffer(data, false);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_push_array_f32", I,
                new MemoryLayout[] {P, P, SIZE, P},
                stateBuffer, dataBuffer, Native.size(data.length), c.detail));
        }
    }
    /** Number of values pushed.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Number of values pushed.
     */
    public static uint64_t exponentialMomentsCount(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_count", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return new uint64_t(outBuffer.get(D, 0), outBuffer.get(D, 8));
        }
    }
    /** Number of values pushed.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Number of values pushed.
     */
    public static uint64_t exponentialMomentsCount(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_count_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return new uint64_t(outBuffer.get(F, 0), outBuffer.get(F, 4));
        }
    }
    /** Exponentially weighted mean, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Exponentially weighted mean, in the unit of the data.
     */
    public static double exponentialMomentsMean(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_mean", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Exponentially weighted mean, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Exponentially weighted mean, in the unit of the data.
     */
    public static float exponentialMomentsMean(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_mean_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Exponentially weighted variance, in the squared unit.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Exponentially weighted variance, in the squared unit.
     */
    public static double exponentialMomentsVariance(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_variance", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Exponentially weighted variance, in the squared unit.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Exponentially weighted variance, in the squared unit.
     */
    public static float exponentialMomentsVariance(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_variance_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Exponentially weighted standard deviation, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Exponentially weighted standard deviation, in the unit of the data.
     */
    public static double exponentialMomentsStandardDeviation(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_standard_deviation", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Exponentially weighted standard deviation, in the unit of the data.
     * @param state caller array; mutable native buffers are copied back on success
     * @return Exponentially weighted standard deviation, in the unit of the data.
     */
    public static float exponentialMomentsStandardDeviation(double[] state) {
        try (Call c = new Call()) {
            MemorySegment stateBuffer = c.buffer(state, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_standard_deviation_f32", I,
                new MemoryLayout[] {P, P, P},
                stateBuffer, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Length in values of the work buffer of a polynomial or multiple fit.
     * @param n number of points
     * @param p number of columns
     * @return work buffer length
     */
    public static long fitWorkLen(long n, long p) {
        return ((Number) Native.invoke("rm_stats_fit_work_len", SIZE, new MemoryLayout[] {SIZE, SIZE}, Native.size(n), Native.size(p))).longValue();
    }
    /** Length in values of the work buffer of a Theil-Sen fit.
     * @param n number of points
     * @return work buffer length
     */
    public static long theilSenWorkLen(long n) {
        return ((Number) Native.invoke("rm_stats_theil_sen_work_len", SIZE, new MemoryLayout[] {SIZE}, Native.size(n))).longValue();
    }
    /** Classify an encoded C error.
     * @param code encoded C error
     * @return its category
     */
    public static StatsException.Kind errorKind(int code) {
        return StatsException.classify((int) Native.invoke("rm_stats_error_kind", I, new MemoryLayout[] {I}, code));
    }
    /** Name an encoded C error.
     * @param code encoded C error
     * @return native category name
     */
    public static String errorKindName(int code) {
        return Native.text("rm_stats_error_kind_name", new MemoryLayout[] {I}, code);
    }
    /** Native library version.
     * @return version string
     */
    public static String version() {
        return Native.text("rm_stats_version", new MemoryLayout[0]);
    }
}
