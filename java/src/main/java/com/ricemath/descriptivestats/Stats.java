package com.ricemath.descriptivestats;

import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import static com.ricemath.descriptivestats.Native.*;

/** Statistics with native precision and caller-owned Java arrays. */
public final class Stats {
    private Stats() { }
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
     * @throws StatsException if the native library rejects the call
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
