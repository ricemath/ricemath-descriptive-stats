package com.ricemath.descriptivestats;

import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.util.OptionalDouble;
import static com.ricemath.descriptivestats.Native.*;

/** Statistics with native precision and caller-owned Java arrays. */
public final class Stats {
    private Stats() { }
    /** Immutable native result.
     * @param statistic statistic component
     * @param df df component
     * @param pValue pValue component
     * @param minExpected minExpected component
     */
    public record Categorical(double statistic, double df, double pValue, double minExpected) { }
    /** Immutable native result.
     * @param statistic statistic component
     * @param df df component
     * @param pValue pValue component
     * @param minExpected minExpected component
     */
    public record CategoricalF32(float statistic, float df, float pValue, float minExpected) { }
    /** Immutable native result.
     * @param ratio ratio component
     * @param df df component
     * @param tQuantile tQuantile component
     * @param lower lower component
     * @param upper upper component
     * @param upTo upTo component
     * @param from from component
     * @param kind kind component
     */
    public record Ratio(double ratio, double df, double tQuantile, double lower, double upper, double upTo, double from, int kind) {
        /** The lower limit.
         * @return the limit, or an empty value when it does not exist
         */
        public OptionalDouble lowerLimit() {
            return Double.isNaN(lower) ? OptionalDouble.empty() : OptionalDouble.of(lower);
        }
        /** The upper limit.
         * @return the limit, or an empty value when it does not exist
         */
        public OptionalDouble upperLimit() {
            return Double.isNaN(upper) ? OptionalDouble.empty() : OptionalDouble.of(upper);
        }
        /** The end of the lower half-line.
         * @return the limit, or an empty value when it does not exist
         */
        public OptionalDouble upToLimit() {
            return Double.isNaN(upTo) ? OptionalDouble.empty() : OptionalDouble.of(upTo);
        }
        /** The start of the upper half-line.
         * @return the limit, or an empty value when it does not exist
         */
        public OptionalDouble fromLimit() {
            return Double.isNaN(from) ? OptionalDouble.empty() : OptionalDouble.of(from);
        }
    }
    /** Immutable native result.
     * @param ratio ratio component
     * @param df df component
     * @param tQuantile tQuantile component
     * @param lower lower component
     * @param upper upper component
     * @param upTo upTo component
     * @param from from component
     * @param kind kind component
     */
    public record RatioF32(float ratio, float df, float tQuantile, float lower, float upper, float upTo, float from, int kind) {
        /** The lower limit.
         * @return the limit, or an empty value when it does not exist
         */
        public OptionalDouble lowerLimit() {
            return Double.isNaN(lower) ? OptionalDouble.empty() : OptionalDouble.of(lower);
        }
        /** The upper limit.
         * @return the limit, or an empty value when it does not exist
         */
        public OptionalDouble upperLimit() {
            return Double.isNaN(upper) ? OptionalDouble.empty() : OptionalDouble.of(upper);
        }
        /** The end of the lower half-line.
         * @return the limit, or an empty value when it does not exist
         */
        public OptionalDouble upToLimit() {
            return Double.isNaN(upTo) ? OptionalDouble.empty() : OptionalDouble.of(upTo);
        }
        /** The start of the upper half-line.
         * @return the limit, or an empty value when it does not exist
         */
        public OptionalDouble fromLimit() {
            return Double.isNaN(from) ? OptionalDouble.empty() : OptionalDouble.of(from);
        }
    }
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
     * @param value value component
     * @param boundHolds boundHolds component
     */
    public record SketchQuantile(double value, int boundHolds) { }
    /** Immutable native result.
     * @param value value component
     * @param boundHolds boundHolds component
     */
    public record SketchQuantileF32(float value, int boundHolds) { }
    /** Immutable native result.
     * @param statistic statistic component
     * @param df df component
     * @param pTwoSided pTwoSided component
     * @param pLess pLess component
     * @param pGreater pGreater component
     * @param estimate estimate component
     * @param standardError standardError component
     * @param ciLow ciLow component
     * @param ciHigh ciHigh component
     */
    public record TTestResult(double statistic, double df, double pTwoSided, double pLess, double pGreater, double estimate, double standardError, double ciLow, double ciHigh) { }
    /** Immutable native result.
     * @param statistic statistic component
     * @param df df component
     * @param pTwoSided pTwoSided component
     * @param pLess pLess component
     * @param pGreater pGreater component
     * @param estimate estimate component
     * @param standardError standardError component
     * @param ciLow ciLow component
     * @param ciHigh ciHigh component
     */
    public record TTestResultF32(float statistic, float df, float pTwoSided, float pLess, float pGreater, float estimate, float standardError, float ciLow, float ciHigh) { }
    /** Immutable native result.
     * @param ssBetween ssBetween component
     * @param ssWithin ssWithin component
     * @param ssTotal ssTotal component
     * @param dfBetween dfBetween component
     * @param dfWithin dfWithin component
     * @param msBetween msBetween component
     * @param msWithin msWithin component
     * @param f f component
     * @param pValue pValue component
     * @param etaSquared etaSquared component
     * @param omegaSquared omegaSquared component
     */
    public record AnovaResult(double ssBetween, double ssWithin, double ssTotal, double dfBetween, double dfWithin, double msBetween, double msWithin, double f, double pValue, double etaSquared, double omegaSquared) { }
    /** Immutable native result.
     * @param ssBetween ssBetween component
     * @param ssWithin ssWithin component
     * @param ssTotal ssTotal component
     * @param dfBetween dfBetween component
     * @param dfWithin dfWithin component
     * @param msBetween msBetween component
     * @param msWithin msWithin component
     * @param f f component
     * @param pValue pValue component
     * @param etaSquared etaSquared component
     * @param omegaSquared omegaSquared component
     */
    public record AnovaResultF32(float ssBetween, float ssWithin, float ssTotal, float dfBetween, float dfWithin, float msBetween, float msWithin, float f, float pValue, float etaSquared, float omegaSquared) { }
    /** Immutable native result.
     * @param h h component
     * @param df df component
     * @param pValue pValue component
     * @param tieCorrection tieCorrection component
     */
    public record KruskalWallisResult(double h, double df, double pValue, double tieCorrection) { }
    /** Immutable native result.
     * @param h h component
     * @param df df component
     * @param pValue pValue component
     * @param tieCorrection tieCorrection component
     */
    public record KruskalWallisResultF32(float h, float df, float pValue, float tieCorrection) { }
    /** Immutable native result.
     * @param statistic statistic component
     * @param df1 df1 component
     * @param df2 df2 component
     * @param pLess pLess component
     * @param pGreater pGreater component
     * @param pTwoSided pTwoSided component
     */
    public record FTestResult(double statistic, double df1, double df2, double pLess, double pGreater, double pTwoSided) { }
    /** Immutable native result.
     * @param statistic statistic component
     * @param df1 df1 component
     * @param df2 df2 component
     * @param pLess pLess component
     * @param pGreater pGreater component
     * @param pTwoSided pTwoSided component
     */
    public record FTestResultF32(float statistic, float df1, float df2, float pLess, float pGreater, float pTwoSided) { }
    /** Immutable native result.
     * @param statistic statistic component
     * @param df1 df1 component
     * @param df2 df2 component
     * @param p p component
     */
    public record LeveneResult(double statistic, double df1, double df2, double p) { }
    /** Immutable native result.
     * @param statistic statistic component
     * @param df1 df1 component
     * @param df2 df2 component
     * @param p p component
     */
    public record LeveneResultF32(float statistic, float df1, float df2, float p) { }
    /** Immutable native result.
     * @param statistic statistic component
     * @param df df component
     * @param p p component
     */
    public record BartlettResult(double statistic, double df, double p) { }
    /** Immutable native result.
     * @param statistic statistic component
     * @param df df component
     * @param p p component
     */
    public record BartlettResultF32(float statistic, float df, float p) { }
    /** Immutable native result.
     * @param statistic statistic component
     * @param mean mean component
     * @param variance variance component
     * @param pValue pValue component
     */
    public record AdK(double statistic, double mean, double variance, double pValue) { }
    /** Immutable native result.
     * @param statistic statistic component
     * @param mean mean component
     * @param variance variance component
     * @param pValue pValue component
     */
    public record AdKF32(float statistic, float mean, float variance, float pValue) { }
    /** Immutable native result.
     * @param steps steps component
     * @param belowFirst belowFirst component
     * @param belowFirstVariance belowFirstVariance component
     */
    public record KaplanMeier(long steps, double belowFirst, double belowFirstVariance) { }
    /** Immutable native result.
     * @param steps steps component
     * @param belowFirst belowFirst component
     * @param belowFirstVariance belowFirstVariance component
     */
    public record KaplanMeierF32(long steps, float belowFirst, float belowFirstVariance) { }
    /** Immutable native result.
     * @param mean mean component
     * @param variance variance component
     * @param restricted restricted component
     */
    public record KaplanMeierMean(double mean, double variance, int restricted) { }
    /** Immutable native result.
     * @param mean mean component
     * @param variance variance component
     * @param restricted restricted component
     */
    public record KaplanMeierMeanF32(float mean, float variance, int restricted) { }
    /** Immutable native result.
     * @param score score component
     * @param variance variance component
     * @param statistic statistic component
     * @param pValue pValue component
     */
    public record Logrank(double score, double variance, double statistic, double pValue) { }
    /** Immutable native result.
     * @param score score component
     * @param variance variance component
     * @param statistic statistic component
     * @param pValue pValue component
     */
    public record LogrankF32(float score, float variance, float statistic, float pValue) { }
    /** Immutable native result.
     * @param tau tau component
     * @param score score component
     * @param variance variance component
     * @param statistic statistic component
     * @param pValue pValue component
     */
    public record CensoredKendall(double tau, double score, double variance, double statistic, double pValue) { }
    /** Immutable native result.
     * @param tau tau component
     * @param score score component
     * @param variance variance component
     * @param statistic statistic component
     * @param pValue pValue component
     */
    public record CensoredKendallF32(float tau, float score, float variance, float statistic, float pValue) { }
    /** Immutable native result.
     * @param count count component
     * @param mean mean component
     * @param variance variance component
     * @param stdDev stdDev component
     * @param stdError stdError component
     * @param meanLow meanLow component
     * @param meanHigh meanHigh component
     * @param smallest smallest component
     * @param q1 q1 component
     * @param median median component
     * @param q3 q3 component
     * @param largest largest component
     * @param iqr iqr component
     * @param skewness skewness component
     * @param hasSkewness hasSkewness component
     * @param kurtosis kurtosis component
     * @param hasKurtosis hasKurtosis component
     */
    public record SampleSummary(long count, double mean, double variance, double stdDev, double stdError, double meanLow, double meanHigh, double smallest, double q1, double median, double q3, double largest, double iqr, double skewness, int hasSkewness, double kurtosis, int hasKurtosis) { }
    /** Immutable native result.
     * @param count count component
     * @param mean mean component
     * @param variance variance component
     * @param stdDev stdDev component
     * @param stdError stdError component
     * @param meanLow meanLow component
     * @param meanHigh meanHigh component
     * @param smallest smallest component
     * @param q1 q1 component
     * @param median median component
     * @param q3 q3 component
     * @param largest largest component
     * @param iqr iqr component
     * @param skewness skewness component
     * @param hasSkewness hasSkewness component
     * @param kurtosis kurtosis component
     * @param hasKurtosis hasKurtosis component
     */
    public record SampleSummaryF32(long count, float mean, float variance, float stdDev, float stdError, float meanLow, float meanHigh, float smallest, float q1, float median, float q3, float largest, float iqr, float skewness, int hasSkewness, float kurtosis, int hasKurtosis) { }
    /** Immutable native result.
     * @param countX countX component
     * @param countY countY component
     * @param meanX meanX component
     * @param meanY meanY component
     * @param difference difference component
     * @param t t component
     * @param df df component
     * @param pTwoSided pTwoSided component
     * @param differenceLow differenceLow component
     * @param differenceHigh differenceHigh component
     * @param cohenD cohenD component
     * @param hedgesG hedgesG component
     * @param gLow gLow component
     * @param gHigh gHigh component
     */
    public record GroupComparison(long countX, long countY, double meanX, double meanY, double difference, double t, double df, double pTwoSided, double differenceLow, double differenceHigh, double cohenD, double hedgesG, double gLow, double gHigh) { }
    /** Immutable native result.
     * @param countX countX component
     * @param countY countY component
     * @param meanX meanX component
     * @param meanY meanY component
     * @param difference difference component
     * @param t t component
     * @param df df component
     * @param pTwoSided pTwoSided component
     * @param differenceLow differenceLow component
     * @param differenceHigh differenceHigh component
     * @param cohenD cohenD component
     * @param hedgesG hedgesG component
     * @param gLow gLow component
     * @param gHigh gHigh component
     */
    public record GroupComparisonF32(long countX, long countY, float meanX, float meanY, float difference, float t, float df, float pTwoSided, float differenceLow, float differenceHigh, float cohenD, float hedgesG, float gLow, float gHigh) { }
    /** Immutable native result.
     * @param count count component
     * @param meanDifference meanDifference component
     * @param sdDifference sdDifference component
     * @param t t component
     * @param df df component
     * @param pTwoSided pTwoSided component
     * @param differenceLow differenceLow component
     * @param differenceHigh differenceHigh component
     * @param effectDz effectDz component
     * @param dzLow dzLow component
     * @param dzHigh dzHigh component
     */
    public record PairedComparison(long count, double meanDifference, double sdDifference, double t, double df, double pTwoSided, double differenceLow, double differenceHigh, double effectDz, double dzLow, double dzHigh) { }
    /** Immutable native result.
     * @param count count component
     * @param meanDifference meanDifference component
     * @param sdDifference sdDifference component
     * @param t t component
     * @param df df component
     * @param pTwoSided pTwoSided component
     * @param differenceLow differenceLow component
     * @param differenceHigh differenceHigh component
     * @param effectDz effectDz component
     * @param dzLow dzLow component
     * @param dzHigh dzHigh component
     */
    public record PairedComparisonF32(long count, float meanDifference, float sdDifference, float t, float df, float pTwoSided, float differenceLow, float differenceHigh, float effectDz, float dzLow, float dzHigh) { }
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
    /** Chi-square goodness of fit of counts to expected counts.
     * @param observed caller array; mutable native buffers are copied back on success
     * @param expected caller array; mutable native buffers are copied back on success
     * @param estimated_parameters option code or value, as described in the user page
     * @return Chi-square goodness of fit of counts to expected counts.
     */
    public static Categorical chiSquareGof(long[] observed, double[] expected, long estimated_parameters) {
        try (Call c = new Call()) {
            MemorySegment observedBuffer = c.buffer(observed, false);
            MemorySegment expectedBuffer = c.buffer(expected, false);
            MemorySegment outBuffer = c.arena.allocate(32, 8);
            c.finish((int) Native.invoke("rm_stats_chi_square_gof", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, SIZE, P, P},
                observedBuffer, Native.size(observed.length), expectedBuffer, Native.size(expected.length), Native.size(estimated_parameters), outBuffer, c.detail));
            return new Categorical(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24));
        }
    }
    /** Chi-square goodness of fit of counts to expected counts.
     * @param observed caller array; mutable native buffers are copied back on success
     * @param expected caller array; mutable native buffers are copied back on success
     * @param estimated_parameters option code or value, as described in the user page
     * @return Chi-square goodness of fit of counts to expected counts.
     */
    public static CategoricalF32 chiSquareGof(long[] observed, float[] expected, long estimated_parameters) {
        try (Call c = new Call()) {
            MemorySegment observedBuffer = c.buffer(observed, false);
            MemorySegment expectedBuffer = c.buffer(expected, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_chi_square_gof_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, SIZE, P, P},
                observedBuffer, Native.size(observed.length), expectedBuffer, Native.size(expected.length), Native.size(estimated_parameters), outBuffer, c.detail));
            return new CategoricalF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12));
        }
    }
    /** Chi-square goodness of fit of counts to equal expected counts.
     * @param observed caller array; mutable native buffers are copied back on success
     * @return Chi-square goodness of fit of counts to equal expected counts.
     */
    public static Categorical chiSquareGofUniform(long[] observed) {
        try (Call c = new Call()) {
            MemorySegment observedBuffer = c.buffer(observed, false);
            MemorySegment outBuffer = c.arena.allocate(32, 8);
            c.finish((int) Native.invoke("rm_stats_chi_square_gof_uniform", I,
                new MemoryLayout[] {P, SIZE, P, P},
                observedBuffer, Native.size(observed.length), outBuffer, c.detail));
            return new Categorical(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24));
        }
    }
    /** Chi-square goodness of fit of counts to equal expected counts.
     * @param observed caller array; mutable native buffers are copied back on success
     * @return Chi-square goodness of fit of counts to equal expected counts.
     */
    public static CategoricalF32 chiSquareGofUniformF32(long[] observed) {
        try (Call c = new Call()) {
            MemorySegment observedBuffer = c.buffer(observed, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_chi_square_gof_uniform_f32", I,
                new MemoryLayout[] {P, SIZE, P, P},
                observedBuffer, Native.size(observed.length), outBuffer, c.detail));
            return new CategoricalF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12));
        }
    }
    /** Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1).
     * @param table caller array; mutable native buffers are copied back on success
     * @param rows option code or value, as described in the user page
     * @param cols option code or value, as described in the user page
     * @param yates option code or value, as described in the user page
     * @return Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1).
     */
    public static Categorical chiSquareIndependence(long[] table, long rows, long cols, int yates) {
        try (Call c = new Call()) {
            MemorySegment tableBuffer = c.buffer(table, false);
            MemorySegment outBuffer = c.arena.allocate(32, 8);
            c.finish((int) Native.invoke("rm_stats_chi_square_independence", I,
                new MemoryLayout[] {P, SIZE, SIZE, I, P, P},
                tableBuffer, Native.size(rows), Native.size(cols), yates, outBuffer, c.detail));
            return new Categorical(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24));
        }
    }
    /** Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1).
     * @param table caller array; mutable native buffers are copied back on success
     * @param rows option code or value, as described in the user page
     * @param cols option code or value, as described in the user page
     * @param yates option code or value, as described in the user page
     * @return Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1).
     */
    public static CategoricalF32 chiSquareIndependenceF32(long[] table, long rows, long cols, int yates) {
        try (Call c = new Call()) {
            MemorySegment tableBuffer = c.buffer(table, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_chi_square_independence_f32", I,
                new MemoryLayout[] {P, SIZE, SIZE, I, P, P},
                tableBuffer, Native.size(rows), Native.size(cols), yates, outBuffer, c.detail));
            return new CategoricalF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12));
        }
    }
    /** Expected counts of a row-major table; out holds rows times cols values.
     * @param table caller array; mutable native buffers are copied back on success
     * @param rows option code or value, as described in the user page
     * @param cols option code or value, as described in the user page
     * @param out caller array; mutable native buffers are copied back on success
     */
    public static void expectedCounts(long[] table, long rows, long cols, double[] out) {
        try (Call c = new Call()) {
            MemorySegment tableBuffer = c.buffer(table, false);
            MemorySegment outBuffer = c.buffer(out, true);
            c.finish((int) Native.invoke("rm_stats_expected_counts", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, SIZE, P},
                tableBuffer, Native.size(rows), Native.size(cols), outBuffer, Native.size(out.length), c.detail));
        }
    }
    /** Expected counts of a row-major table; out holds rows times cols values.
     * @param table caller array; mutable native buffers are copied back on success
     * @param rows option code or value, as described in the user page
     * @param cols option code or value, as described in the user page
     * @param out caller array; mutable native buffers are copied back on success
     */
    public static void expectedCounts(long[] table, long rows, long cols, float[] out) {
        try (Call c = new Call()) {
            MemorySegment tableBuffer = c.buffer(table, false);
            MemorySegment outBuffer = c.buffer(out, true);
            c.finish((int) Native.invoke("rm_stats_expected_counts_f32", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, SIZE, P},
                tableBuffer, Native.size(rows), Native.size(cols), outBuffer, Native.size(out.length), c.detail));
        }
    }
    /** G test of goodness of fit of counts to expected counts.
     * @param observed caller array; mutable native buffers are copied back on success
     * @param expected caller array; mutable native buffers are copied back on success
     * @param estimated_parameters option code or value, as described in the user page
     * @return G test of goodness of fit of counts to expected counts.
     */
    public static Categorical gTestGof(long[] observed, double[] expected, long estimated_parameters) {
        try (Call c = new Call()) {
            MemorySegment observedBuffer = c.buffer(observed, false);
            MemorySegment expectedBuffer = c.buffer(expected, false);
            MemorySegment outBuffer = c.arena.allocate(32, 8);
            c.finish((int) Native.invoke("rm_stats_g_test_gof", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, SIZE, P, P},
                observedBuffer, Native.size(observed.length), expectedBuffer, Native.size(expected.length), Native.size(estimated_parameters), outBuffer, c.detail));
            return new Categorical(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24));
        }
    }
    /** G test of goodness of fit of counts to expected counts.
     * @param observed caller array; mutable native buffers are copied back on success
     * @param expected caller array; mutable native buffers are copied back on success
     * @param estimated_parameters option code or value, as described in the user page
     * @return G test of goodness of fit of counts to expected counts.
     */
    public static CategoricalF32 gTestGof(long[] observed, float[] expected, long estimated_parameters) {
        try (Call c = new Call()) {
            MemorySegment observedBuffer = c.buffer(observed, false);
            MemorySegment expectedBuffer = c.buffer(expected, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_g_test_gof_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, SIZE, P, P},
                observedBuffer, Native.size(observed.length), expectedBuffer, Native.size(expected.length), Native.size(estimated_parameters), outBuffer, c.detail));
            return new CategoricalF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12));
        }
    }
    /** G test of independence of a row-major table.
     * @param table caller array; mutable native buffers are copied back on success
     * @param rows option code or value, as described in the user page
     * @param cols option code or value, as described in the user page
     * @return G test of independence of a row-major table.
     */
    public static Categorical gTestIndependence(long[] table, long rows, long cols) {
        try (Call c = new Call()) {
            MemorySegment tableBuffer = c.buffer(table, false);
            MemorySegment outBuffer = c.arena.allocate(32, 8);
            c.finish((int) Native.invoke("rm_stats_g_test_independence", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, P},
                tableBuffer, Native.size(rows), Native.size(cols), outBuffer, c.detail));
            return new Categorical(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24));
        }
    }
    /** G test of independence of a row-major table.
     * @param table caller array; mutable native buffers are copied back on success
     * @param rows option code or value, as described in the user page
     * @param cols option code or value, as described in the user page
     * @return G test of independence of a row-major table.
     */
    public static CategoricalF32 gTestIndependenceF32(long[] table, long rows, long cols) {
        try (Call c = new Call()) {
            MemorySegment tableBuffer = c.buffer(table, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_g_test_independence_f32", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, P},
                tableBuffer, Native.size(rows), Native.size(cols), outBuffer, c.detail));
            return new CategoricalF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12));
        }
    }
    /** Cramer's V of a row-major table, unitless.
     * @param table caller array; mutable native buffers are copied back on success
     * @param rows option code or value, as described in the user page
     * @param cols option code or value, as described in the user page
     * @return Cramer's V of a row-major table, unitless.
     */
    public static double cramersV(long[] table, long rows, long cols) {
        try (Call c = new Call()) {
            MemorySegment tableBuffer = c.buffer(table, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_cramers_v", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, P},
                tableBuffer, Native.size(rows), Native.size(cols), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Cramer's V of a row-major table, unitless.
     * @param table caller array; mutable native buffers are copied back on success
     * @param rows option code or value, as described in the user page
     * @param cols option code or value, as described in the user page
     * @return Cramer's V of a row-major table, unitless.
     */
    public static float cramersVF32(long[] table, long rows, long cols) {
        try (Call c = new Call()) {
            MemorySegment tableBuffer = c.buffer(table, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_cramers_v_f32", I,
                new MemoryLayout[] {P, SIZE, SIZE, P, P},
                tableBuffer, Native.size(rows), Native.size(cols), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless.
     * @param a option code or value, as described in the user page
     * @param b option code or value, as described in the user page
     * @param cc option code or value, as described in the user page
     * @param d option code or value, as described in the user page
     * @return Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless.
     */
    public static double phiCoefficient(long a, long b, long cc, long d) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_phi_coefficient", I,
                new MemoryLayout[] {L, L, L, L, P, P},
                a, b, cc, d, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless.
     * @param a option code or value, as described in the user page
     * @param b option code or value, as described in the user page
     * @param cc option code or value, as described in the user page
     * @param d option code or value, as described in the user page
     * @return Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless.
     */
    public static float phiCoefficientF32(long a, long b, long cc, long d) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_phi_coefficient_f32", I,
                new MemoryLayout[] {L, L, L, L, P, P},
                a, b, cc, d, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Paired-count test of the discordant counts b and c; exact is 0 or 1.
     * @param b option code or value, as described in the user page
     * @param cc option code or value, as described in the user page
     * @param exact option code or value, as described in the user page
     * @return Paired-count test of the discordant counts b and c; exact is 0 or 1.
     */
    public static TestResult mcnemar(long b, long cc, int exact) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_mcnemar", I,
                new MemoryLayout[] {L, L, I, P, P},
                b, cc, exact, outBuffer, c.detail));
            return new TestResult(outBuffer.get(D, 0), outBuffer.get(D, 8));
        }
    }
    /** Paired-count test of the discordant counts b and c; exact is 0 or 1.
     * @param b option code or value, as described in the user page
     * @param cc option code or value, as described in the user page
     * @param exact option code or value, as described in the user page
     * @return Paired-count test of the discordant counts b and c; exact is 0 or 1.
     */
    public static TestResultF32 mcnemarF32(long b, long cc, int exact) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_mcnemar_f32", I,
                new MemoryLayout[] {L, L, I, P, P},
                b, cc, exact, outBuffer, c.detail));
            return new TestResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4));
        }
    }
    /** Adjusted p-values; method is a code 0 to 6: bonferroni, sidak, holm, holm-sidak, hochberg, bh, by.
     * @param p caller array; mutable native buffers are copied back on success
     * @param method option code or value, as described in the user page
     * @param out caller array; mutable native buffers are copied back on success
     * @param work caller array; mutable native buffers are copied back on success
     */
    public static void pAdjust(double[] p, int method, double[] out, long[] work) {
        try (Call c = new Call()) {
            MemorySegment pBuffer = c.buffer(p, false);
            MemorySegment outBuffer = c.buffer(out, true);
            MemorySegment workBuffer = c.indices(work, true);
            c.finish((int) Native.invoke("rm_stats_p_adjust", I,
                new MemoryLayout[] {P, SIZE, I, P, SIZE, P, SIZE, P},
                pBuffer, Native.size(p.length), method, outBuffer, Native.size(out.length), workBuffer, Native.size(work.length), c.detail));
        }
    }
    /** Adjusted p-values; method is a code 0 to 6: bonferroni, sidak, holm, holm-sidak, hochberg, bh, by.
     * @param p caller array; mutable native buffers are copied back on success
     * @param method option code or value, as described in the user page
     * @param out caller array; mutable native buffers are copied back on success
     * @param work caller array; mutable native buffers are copied back on success
     */
    public static void pAdjust(float[] p, int method, float[] out, long[] work) {
        try (Call c = new Call()) {
            MemorySegment pBuffer = c.buffer(p, false);
            MemorySegment outBuffer = c.buffer(out, true);
            MemorySegment workBuffer = c.indices(work, true);
            c.finish((int) Native.invoke("rm_stats_p_adjust_f32", I,
                new MemoryLayout[] {P, SIZE, I, P, SIZE, P, SIZE, P},
                pBuffer, Native.size(p.length), method, outBuffer, Native.size(out.length), workBuffer, Native.size(work.length), c.detail));
        }
    }
    /** Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected.
     * @param p caller array; mutable native buffers are copied back on success
     * @param alpha option code or value, as described in the user page
     * @param method option code or value, as described in the user page
     * @param flags caller array; mutable native buffers are copied back on success
     * @param work caller array; mutable native buffers are copied back on success
     * @return Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected.
     */
    public static long reject(double[] p, double alpha, int method, byte[] flags, long[] work) {
        try (Call c = new Call()) {
            MemorySegment pBuffer = c.buffer(p, false);
            MemorySegment flagsBuffer = c.buffer(flags, true);
            MemorySegment workBuffer = c.indices(work, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_reject", I,
                new MemoryLayout[] {P, SIZE, D, I, P, SIZE, P, SIZE, P, P},
                pBuffer, Native.size(p.length), alpha, method, flagsBuffer, Native.size(flags.length), workBuffer, Native.size(work.length), outBuffer, c.detail));
            return outBuffer.get(L, 0);
        }
    }
    /** Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected.
     * @param p caller array; mutable native buffers are copied back on success
     * @param alpha option code or value, as described in the user page
     * @param method option code or value, as described in the user page
     * @param flags caller array; mutable native buffers are copied back on success
     * @param work caller array; mutable native buffers are copied back on success
     * @return Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected.
     */
    public static long reject(float[] p, float alpha, int method, byte[] flags, long[] work) {
        try (Call c = new Call()) {
            MemorySegment pBuffer = c.buffer(p, false);
            MemorySegment flagsBuffer = c.buffer(flags, true);
            MemorySegment workBuffer = c.indices(work, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_reject_f32", I,
                new MemoryLayout[] {P, SIZE, F, I, P, SIZE, P, SIZE, P, P},
                pBuffer, Native.size(p.length), alpha, method, flagsBuffer, Native.size(flags.length), workBuffer, Native.size(work.length), outBuffer, c.detail));
            return outBuffer.get(L, 0);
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
            MemorySegment orderBuffer = c.indices(order, true);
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
            MemorySegment orderBuffer = c.indices(order, true);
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
            MemorySegment outBuffer = c.arena.allocate(40, 8);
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
            MemorySegment outBuffer = c.arena.allocate(40, 8);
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
            MemorySegment outBuffer = c.arena.allocate(32, 8);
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
            MemorySegment outBuffer = c.arena.allocate(24, 8);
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
            MemorySegment outBuffer = c.arena.allocate(16, 8);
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
            MemorySegment outBuffer = c.arena.allocate(16, 8);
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
            MemorySegment outBuffer = c.arena.allocate(16, 8);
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
            MemorySegment countsBuffer = c.indices(counts, true);
            MemorySegment insideBuffer = c.indices(inside, true);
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
            MemorySegment countsBuffer = c.indices(counts, true);
            MemorySegment insideBuffer = c.indices(inside, true);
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
            MemorySegment countsBuffer = c.indices(counts, true);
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
            MemorySegment countsBuffer = c.indices(counts, true);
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
            MemorySegment countsBuffer = c.indices(counts, true);
            MemorySegment insideBuffer = c.indices(inside, true);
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
            MemorySegment countsBuffer = c.indices(counts, true);
            MemorySegment insideBuffer = c.indices(inside, true);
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
            MemorySegment countsBuffer = c.indices(counts, true);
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
            MemorySegment countsBuffer = c.indices(counts, true);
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
    /** One-sample t test of a mean against mu0; confidence is a fraction.
     * @param x caller array; mutable native buffers are copied back on success
     * @param mu0 option code or value, as described in the user page
     * @param confidence option code or value, as described in the user page
     * @return One-sample t test of a mean against mu0; confidence is a fraction.
     */
    public static TTestResult tTestOneSample(double[] x, double mu0, double confidence) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment outBuffer = c.arena.allocate(72, 8);
            c.finish((int) Native.invoke("rm_stats_t_test_one_sample", I,
                new MemoryLayout[] {P, SIZE, D, D, P, P},
                xBuffer, Native.size(x.length), mu0, confidence, outBuffer, c.detail));
            return new TTestResult(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32), outBuffer.get(D, 40), outBuffer.get(D, 48), outBuffer.get(D, 56), outBuffer.get(D, 64));
        }
    }
    /** One-sample t test of a mean against mu0; confidence is a fraction.
     * @param x caller array; mutable native buffers are copied back on success
     * @param mu0 option code or value, as described in the user page
     * @param confidence option code or value, as described in the user page
     * @return One-sample t test of a mean against mu0; confidence is a fraction.
     */
    public static TTestResultF32 tTestOneSample(float[] x, float mu0, float confidence) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment outBuffer = c.arena.allocate(40, 8);
            c.finish((int) Native.invoke("rm_stats_t_test_one_sample_f32", I,
                new MemoryLayout[] {P, SIZE, F, F, P, P},
                xBuffer, Native.size(x.length), mu0, confidence, outBuffer, c.detail));
            return new TTestResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16), outBuffer.get(F, 20), outBuffer.get(F, 24), outBuffer.get(F, 28), outBuffer.get(F, 32));
        }
    }
    /** Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param variances option code or value, as described in the user page
     * @param confidence option code or value, as described in the user page
     * @return Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction.
     */
    public static TTestResult tTestTwoSample(double[] x, double[] y, int variances, double confidence) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(72, 8);
            c.finish((int) Native.invoke("rm_stats_t_test_two_sample", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, I, D, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), variances, confidence, outBuffer, c.detail));
            return new TTestResult(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32), outBuffer.get(D, 40), outBuffer.get(D, 48), outBuffer.get(D, 56), outBuffer.get(D, 64));
        }
    }
    /** Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param variances option code or value, as described in the user page
     * @param confidence option code or value, as described in the user page
     * @return Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction.
     */
    public static TTestResultF32 tTestTwoSample(float[] x, float[] y, int variances, float confidence) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(40, 8);
            c.finish((int) Native.invoke("rm_stats_t_test_two_sample_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, I, F, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), variances, confidence, outBuffer, c.detail));
            return new TTestResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16), outBuffer.get(F, 20), outBuffer.get(F, 24), outBuffer.get(F, 28), outBuffer.get(F, 32));
        }
    }
    /** Paired t test of x minus y; confidence is a fraction.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param confidence option code or value, as described in the user page
     * @return Paired t test of x minus y; confidence is a fraction.
     */
    public static TTestResult tTestPaired(double[] x, double[] y, double confidence) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(72, 8);
            c.finish((int) Native.invoke("rm_stats_t_test_paired", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, D, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), confidence, outBuffer, c.detail));
            return new TTestResult(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32), outBuffer.get(D, 40), outBuffer.get(D, 48), outBuffer.get(D, 56), outBuffer.get(D, 64));
        }
    }
    /** Paired t test of x minus y; confidence is a fraction.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param confidence option code or value, as described in the user page
     * @return Paired t test of x minus y; confidence is a fraction.
     */
    public static TTestResultF32 tTestPaired(float[] x, float[] y, float confidence) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(40, 8);
            c.finish((int) Native.invoke("rm_stats_t_test_paired_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, F, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), confidence, outBuffer, c.detail));
            return new TTestResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16), outBuffer.get(F, 20), outBuffer.get(F, 24), outBuffer.get(F, 28), outBuffer.get(F, 32));
        }
    }
    /** One-sample t test from the mean, standard deviation and count.
     * @param mean option code or value, as described in the user page
     * @param sd option code or value, as described in the user page
     * @param n option code or value, as described in the user page
     * @param mu0 option code or value, as described in the user page
     * @param confidence option code or value, as described in the user page
     * @return One-sample t test from the mean, standard deviation and count.
     */
    public static TTestResult tTestOneSampleFromSummary(double mean, double sd, long n, double mu0, double confidence) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(72, 8);
            c.finish((int) Native.invoke("rm_stats_t_test_one_sample_from_summary", I,
                new MemoryLayout[] {D, D, SIZE, D, D, P, P},
                mean, sd, Native.size(n), mu0, confidence, outBuffer, c.detail));
            return new TTestResult(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32), outBuffer.get(D, 40), outBuffer.get(D, 48), outBuffer.get(D, 56), outBuffer.get(D, 64));
        }
    }
    /** One-sample t test from the mean, standard deviation and count.
     * @param mean option code or value, as described in the user page
     * @param sd option code or value, as described in the user page
     * @param n option code or value, as described in the user page
     * @param mu0 option code or value, as described in the user page
     * @param confidence option code or value, as described in the user page
     * @return One-sample t test from the mean, standard deviation and count.
     */
    public static TTestResultF32 tTestOneSampleFromSummary(float mean, float sd, long n, float mu0, float confidence) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(40, 8);
            c.finish((int) Native.invoke("rm_stats_t_test_one_sample_from_summary_f32", I,
                new MemoryLayout[] {F, F, SIZE, F, F, P, P},
                mean, sd, Native.size(n), mu0, confidence, outBuffer, c.detail));
            return new TTestResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16), outBuffer.get(F, 20), outBuffer.get(F, 24), outBuffer.get(F, 28), outBuffer.get(F, 32));
        }
    }
    /** Two-sample t test from the means, standard deviations and counts.
     * @param mean1 option code or value, as described in the user page
     * @param sd1 option code or value, as described in the user page
     * @param n1 option code or value, as described in the user page
     * @param mean2 option code or value, as described in the user page
     * @param sd2 option code or value, as described in the user page
     * @param n2 option code or value, as described in the user page
     * @param variances option code or value, as described in the user page
     * @param confidence option code or value, as described in the user page
     * @return Two-sample t test from the means, standard deviations and counts.
     */
    public static TTestResult tTestTwoSampleFromSummary(double mean1, double sd1, long n1, double mean2, double sd2, long n2, int variances, double confidence) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(72, 8);
            c.finish((int) Native.invoke("rm_stats_t_test_two_sample_from_summary", I,
                new MemoryLayout[] {D, D, SIZE, D, D, SIZE, I, D, P, P},
                mean1, sd1, Native.size(n1), mean2, sd2, Native.size(n2), variances, confidence, outBuffer, c.detail));
            return new TTestResult(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32), outBuffer.get(D, 40), outBuffer.get(D, 48), outBuffer.get(D, 56), outBuffer.get(D, 64));
        }
    }
    /** Two-sample t test from the means, standard deviations and counts.
     * @param mean1 option code or value, as described in the user page
     * @param sd1 option code or value, as described in the user page
     * @param n1 option code or value, as described in the user page
     * @param mean2 option code or value, as described in the user page
     * @param sd2 option code or value, as described in the user page
     * @param n2 option code or value, as described in the user page
     * @param variances option code or value, as described in the user page
     * @param confidence option code or value, as described in the user page
     * @return Two-sample t test from the means, standard deviations and counts.
     */
    public static TTestResultF32 tTestTwoSampleFromSummary(float mean1, float sd1, long n1, float mean2, float sd2, long n2, int variances, float confidence) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(40, 8);
            c.finish((int) Native.invoke("rm_stats_t_test_two_sample_from_summary_f32", I,
                new MemoryLayout[] {F, F, SIZE, F, F, SIZE, I, F, P, P},
                mean1, sd1, Native.size(n1), mean2, sd2, Native.size(n2), variances, confidence, outBuffer, c.detail));
            return new TTestResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16), outBuffer.get(F, 20), outBuffer.get(F, 24), outBuffer.get(F, 28), outBuffer.get(F, 32));
        }
    }
    /** Cohen d effect size of two samples, unitless.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @return Cohen d effect size of two samples, unitless.
     */
    public static double cohenD(double[] x, double[] y) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_cohen_d", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Cohen d effect size of two samples, unitless.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @return Cohen d effect size of two samples, unitless.
     */
    public static float cohenD(float[] x, float[] y) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_cohen_d_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Hedges g effect size of two samples, unitless.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @return Hedges g effect size of two samples, unitless.
     */
    public static double hedgesG(double[] x, double[] y) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_hedges_g", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Hedges g effect size of two samples, unitless.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @return Hedges g effect size of two samples, unitless.
     */
    public static float hedgesG(float[] x, float[] y) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_hedges_g_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** One-way analysis of variance; values are the groups end to end, sizes their lengths.
     * @param values caller array; mutable native buffers are copied back on success
     * @param sizes caller array; mutable native buffers are copied back on success
     * @param group_count option code or value, as described in the user page
     * @return One-way analysis of variance; values are the groups end to end, sizes their lengths.
     */
    public static AnovaResult anovaOneWay(double[] values, long[] sizes, long group_count) {
        try (Call c = new Call()) {
            MemorySegment valuesBuffer = c.buffer(values, false);
            MemorySegment sizesBuffer = c.indices(sizes, false);
            MemorySegment outBuffer = c.arena.allocate(88, 8);
            c.finish((int) Native.invoke("rm_stats_anova_one_way", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                valuesBuffer, Native.size(values.length), sizesBuffer, Native.size(group_count), outBuffer, c.detail));
            return new AnovaResult(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32), outBuffer.get(D, 40), outBuffer.get(D, 48), outBuffer.get(D, 56), outBuffer.get(D, 64), outBuffer.get(D, 72), outBuffer.get(D, 80));
        }
    }
    /** One-way analysis of variance; values are the groups end to end, sizes their lengths.
     * @param values caller array; mutable native buffers are copied back on success
     * @param sizes caller array; mutable native buffers are copied back on success
     * @param group_count option code or value, as described in the user page
     * @return One-way analysis of variance; values are the groups end to end, sizes their lengths.
     */
    public static AnovaResultF32 anovaOneWay(float[] values, long[] sizes, long group_count) {
        try (Call c = new Call()) {
            MemorySegment valuesBuffer = c.buffer(values, false);
            MemorySegment sizesBuffer = c.indices(sizes, false);
            MemorySegment outBuffer = c.arena.allocate(48, 8);
            c.finish((int) Native.invoke("rm_stats_anova_one_way_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                valuesBuffer, Native.size(values.length), sizesBuffer, Native.size(group_count), outBuffer, c.detail));
            return new AnovaResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16), outBuffer.get(F, 20), outBuffer.get(F, 24), outBuffer.get(F, 28), outBuffer.get(F, 32), outBuffer.get(F, 36), outBuffer.get(F, 40));
        }
    }
    /** One-way analysis of variance from counts, means and standard deviations.
     * @param n caller array; mutable native buffers are copied back on success
     * @param mean caller array; mutable native buffers are copied back on success
     * @param sd caller array; mutable native buffers are copied back on success
     * @param group_count option code or value, as described in the user page
     * @return One-way analysis of variance from counts, means and standard deviations.
     */
    public static AnovaResult anovaOneWayFromSummary(long[] n, double[] mean, double[] sd, long group_count) {
        try (Call c = new Call()) {
            MemorySegment nBuffer = c.indices(n, false);
            MemorySegment meanBuffer = c.buffer(mean, false);
            MemorySegment sdBuffer = c.buffer(sd, false);
            MemorySegment outBuffer = c.arena.allocate(88, 8);
            c.finish((int) Native.invoke("rm_stats_anova_one_way_from_summary", I,
                new MemoryLayout[] {P, P, P, SIZE, P, P},
                nBuffer, meanBuffer, sdBuffer, Native.size(group_count), outBuffer, c.detail));
            return new AnovaResult(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32), outBuffer.get(D, 40), outBuffer.get(D, 48), outBuffer.get(D, 56), outBuffer.get(D, 64), outBuffer.get(D, 72), outBuffer.get(D, 80));
        }
    }
    /** One-way analysis of variance from counts, means and standard deviations.
     * @param n caller array; mutable native buffers are copied back on success
     * @param mean caller array; mutable native buffers are copied back on success
     * @param sd caller array; mutable native buffers are copied back on success
     * @param group_count option code or value, as described in the user page
     * @return One-way analysis of variance from counts, means and standard deviations.
     */
    public static AnovaResultF32 anovaOneWayFromSummary(long[] n, float[] mean, float[] sd, long group_count) {
        try (Call c = new Call()) {
            MemorySegment nBuffer = c.indices(n, false);
            MemorySegment meanBuffer = c.buffer(mean, false);
            MemorySegment sdBuffer = c.buffer(sd, false);
            MemorySegment outBuffer = c.arena.allocate(48, 8);
            c.finish((int) Native.invoke("rm_stats_anova_one_way_from_summary_f32", I,
                new MemoryLayout[] {P, P, P, SIZE, P, P},
                nBuffer, meanBuffer, sdBuffer, Native.size(group_count), outBuffer, c.detail));
            return new AnovaResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16), outBuffer.get(F, 20), outBuffer.get(F, 24), outBuffer.get(F, 28), outBuffer.get(F, 32), outBuffer.get(F, 36), outBuffer.get(F, 40));
        }
    }
    /** Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes.
     * @param values caller array; mutable native buffers are copied back on success
     * @param sizes caller array; mutable native buffers are copied back on success
     * @param group_count option code or value, as described in the user page
     * @param scratch caller array; mutable native buffers are copied back on success
     * @param order caller array; mutable native buffers are copied back on success
     * @return Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes.
     */
    public static KruskalWallisResult kruskalWallis(double[] values, long[] sizes, long group_count, double[] scratch, long[] order) {
        try (Call c = new Call()) {
            MemorySegment valuesBuffer = c.buffer(values, false);
            MemorySegment sizesBuffer = c.indices(sizes, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment orderBuffer = c.indices(order, true);
            MemorySegment outBuffer = c.arena.allocate(32, 8);
            c.finish((int) Native.invoke("rm_stats_kruskal_wallis", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, SIZE, P, P},
                valuesBuffer, Native.size(values.length), sizesBuffer, Native.size(group_count), scratchBuffer, Native.size(scratch.length), orderBuffer, Native.size(order.length), outBuffer, c.detail));
            return new KruskalWallisResult(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24));
        }
    }
    /** Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes.
     * @param values caller array; mutable native buffers are copied back on success
     * @param sizes caller array; mutable native buffers are copied back on success
     * @param group_count option code or value, as described in the user page
     * @param scratch caller array; mutable native buffers are copied back on success
     * @param order caller array; mutable native buffers are copied back on success
     * @return Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes.
     */
    public static KruskalWallisResultF32 kruskalWallis(float[] values, long[] sizes, long group_count, float[] scratch, long[] order) {
        try (Call c = new Call()) {
            MemorySegment valuesBuffer = c.buffer(values, false);
            MemorySegment sizesBuffer = c.indices(sizes, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment orderBuffer = c.indices(order, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kruskal_wallis_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, SIZE, P, P},
                valuesBuffer, Native.size(values.length), sizesBuffer, Native.size(group_count), scratchBuffer, Native.size(scratch.length), orderBuffer, Native.size(order.length), outBuffer, c.detail));
            return new KruskalWallisResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12));
        }
    }
    /** F test of two variances.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @return F test of two variances.
     */
    public static FTestResult fTestVariances(double[] x, double[] y) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(48, 8);
            c.finish((int) Native.invoke("rm_stats_f_test_variances", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), outBuffer, c.detail));
            return new FTestResult(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32), outBuffer.get(D, 40));
        }
    }
    /** F test of two variances.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @return F test of two variances.
     */
    public static FTestResultF32 fTestVariances(float[] x, float[] y) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(24, 8);
            c.finish((int) Native.invoke("rm_stats_f_test_variances_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), outBuffer, c.detail));
            return new FTestResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16), outBuffer.get(F, 20));
        }
    }
    /** Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values.
     * @param values caller array; mutable native buffers are copied back on success
     * @param sizes caller array; mutable native buffers are copied back on success
     * @param group_count option code or value, as described in the user page
     * @param centre option code or value, as described in the user page
     * @param trim option code or value, as described in the user page
     * @param work caller array; mutable native buffers are copied back on success
     * @return Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values.
     */
    public static LeveneResult levene(double[] values, long[] sizes, long group_count, int centre, double trim, double[] work) {
        try (Call c = new Call()) {
            MemorySegment valuesBuffer = c.buffer(values, false);
            MemorySegment sizesBuffer = c.indices(sizes, false);
            MemorySegment workBuffer = c.buffer(work, true);
            MemorySegment outBuffer = c.arena.allocate(32, 8);
            c.finish((int) Native.invoke("rm_stats_levene", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, I, D, P, SIZE, P, P},
                valuesBuffer, Native.size(values.length), sizesBuffer, Native.size(group_count), centre, trim, workBuffer, Native.size(work.length), outBuffer, c.detail));
            return new LeveneResult(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24));
        }
    }
    /** Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values.
     * @param values caller array; mutable native buffers are copied back on success
     * @param sizes caller array; mutable native buffers are copied back on success
     * @param group_count option code or value, as described in the user page
     * @param centre option code or value, as described in the user page
     * @param trim option code or value, as described in the user page
     * @param work caller array; mutable native buffers are copied back on success
     * @return Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values.
     */
    public static LeveneResultF32 levene(float[] values, long[] sizes, long group_count, int centre, float trim, float[] work) {
        try (Call c = new Call()) {
            MemorySegment valuesBuffer = c.buffer(values, false);
            MemorySegment sizesBuffer = c.indices(sizes, false);
            MemorySegment workBuffer = c.buffer(work, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_levene_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, I, F, P, SIZE, P, P},
                valuesBuffer, Native.size(values.length), sizesBuffer, Native.size(group_count), centre, trim, workBuffer, Native.size(work.length), outBuffer, c.detail));
            return new LeveneResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12));
        }
    }
    /** Brown-Forsythe test (Levene about the median); work holds N values.
     * @param values caller array; mutable native buffers are copied back on success
     * @param sizes caller array; mutable native buffers are copied back on success
     * @param group_count option code or value, as described in the user page
     * @param work caller array; mutable native buffers are copied back on success
     * @return Brown-Forsythe test (Levene about the median); work holds N values.
     */
    public static LeveneResult brownForsythe(double[] values, long[] sizes, long group_count, double[] work) {
        try (Call c = new Call()) {
            MemorySegment valuesBuffer = c.buffer(values, false);
            MemorySegment sizesBuffer = c.indices(sizes, false);
            MemorySegment workBuffer = c.buffer(work, true);
            MemorySegment outBuffer = c.arena.allocate(32, 8);
            c.finish((int) Native.invoke("rm_stats_brown_forsythe", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, P},
                valuesBuffer, Native.size(values.length), sizesBuffer, Native.size(group_count), workBuffer, Native.size(work.length), outBuffer, c.detail));
            return new LeveneResult(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24));
        }
    }
    /** Brown-Forsythe test (Levene about the median); work holds N values.
     * @param values caller array; mutable native buffers are copied back on success
     * @param sizes caller array; mutable native buffers are copied back on success
     * @param group_count option code or value, as described in the user page
     * @param work caller array; mutable native buffers are copied back on success
     * @return Brown-Forsythe test (Levene about the median); work holds N values.
     */
    public static LeveneResultF32 brownForsythe(float[] values, long[] sizes, long group_count, float[] work) {
        try (Call c = new Call()) {
            MemorySegment valuesBuffer = c.buffer(values, false);
            MemorySegment sizesBuffer = c.indices(sizes, false);
            MemorySegment workBuffer = c.buffer(work, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_brown_forsythe_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, P},
                valuesBuffer, Native.size(values.length), sizesBuffer, Native.size(group_count), workBuffer, Native.size(work.length), outBuffer, c.detail));
            return new LeveneResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12));
        }
    }
    /** Bartlett test of equal variances.
     * @param values caller array; mutable native buffers are copied back on success
     * @param sizes caller array; mutable native buffers are copied back on success
     * @param group_count option code or value, as described in the user page
     * @return Bartlett test of equal variances.
     */
    public static BartlettResult bartlett(double[] values, long[] sizes, long group_count) {
        try (Call c = new Call()) {
            MemorySegment valuesBuffer = c.buffer(values, false);
            MemorySegment sizesBuffer = c.indices(sizes, false);
            MemorySegment outBuffer = c.arena.allocate(24, 8);
            c.finish((int) Native.invoke("rm_stats_bartlett", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                valuesBuffer, Native.size(values.length), sizesBuffer, Native.size(group_count), outBuffer, c.detail));
            return new BartlettResult(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16));
        }
    }
    /** Bartlett test of equal variances.
     * @param values caller array; mutable native buffers are copied back on success
     * @param sizes caller array; mutable native buffers are copied back on success
     * @param group_count option code or value, as described in the user page
     * @return Bartlett test of equal variances.
     */
    public static BartlettResultF32 bartlett(float[] values, long[] sizes, long group_count) {
        try (Call c = new Call()) {
            MemorySegment valuesBuffer = c.buffer(values, false);
            MemorySegment sizesBuffer = c.indices(sizes, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_bartlett_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, P},
                valuesBuffer, Native.size(values.length), sizesBuffer, Native.size(group_count), outBuffer, c.detail));
            return new BartlettResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8));
        }
    }
    /** Bartlett test from counts and variances.
     * @param n caller array; mutable native buffers are copied back on success
     * @param variance caller array; mutable native buffers are copied back on success
     * @param group_count option code or value, as described in the user page
     * @return Bartlett test from counts and variances.
     */
    public static BartlettResult bartlettFromSummary(long[] n, double[] variance, long group_count) {
        try (Call c = new Call()) {
            MemorySegment nBuffer = c.indices(n, false);
            MemorySegment varianceBuffer = c.buffer(variance, false);
            MemorySegment outBuffer = c.arena.allocate(24, 8);
            c.finish((int) Native.invoke("rm_stats_bartlett_from_summary", I,
                new MemoryLayout[] {P, P, SIZE, P, P},
                nBuffer, varianceBuffer, Native.size(group_count), outBuffer, c.detail));
            return new BartlettResult(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16));
        }
    }
    /** Bartlett test from counts and variances.
     * @param n caller array; mutable native buffers are copied back on success
     * @param variance caller array; mutable native buffers are copied back on success
     * @param group_count option code or value, as described in the user page
     * @return Bartlett test from counts and variances.
     */
    public static BartlettResultF32 bartlettFromSummary(long[] n, float[] variance, long group_count) {
        try (Call c = new Call()) {
            MemorySegment nBuffer = c.indices(n, false);
            MemorySegment varianceBuffer = c.buffer(variance, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_bartlett_from_summary_f32", I,
                new MemoryLayout[] {P, P, SIZE, P, P},
                nBuffer, varianceBuffer, Native.size(group_count), outBuffer, c.detail));
            return new BartlettResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8));
        }
    }
    /** Kolmogorov limit-law tail probability, unitless.
     * @param x option code or value, as described in the user page
     * @return Kolmogorov limit-law tail probability, unitless.
     */
    public static double kolmogorovSf(double x) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kolmogorov_sf", I,
                new MemoryLayout[] {D, P, P},
                x, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Kolmogorov limit-law tail probability, unitless.
     * @param x option code or value, as described in the user page
     * @return Kolmogorov limit-law tail probability, unitless.
     */
    public static float kolmogorovSf(float x) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kolmogorov_sf_f32", I,
                new MemoryLayout[] {F, P, P},
                x, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Kuiper limit-law tail probability, unitless.
     * @param x option code or value, as described in the user page
     * @return Kuiper limit-law tail probability, unitless.
     */
    public static double kuiperSf(double x) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kuiper_sf", I,
                new MemoryLayout[] {D, P, P},
                x, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Kuiper limit-law tail probability, unitless.
     * @param x option code or value, as described in the user page
     * @return Kuiper limit-law tail probability, unitless.
     */
    public static float kuiperSf(float x) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kuiper_sf_f32", I,
                new MemoryLayout[] {F, P, P},
                x, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Exact Kolmogorov tail probability of n values at distance d, unitless.
     * @param n option code or value, as described in the user page
     * @param d option code or value, as described in the user page
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Exact Kolmogorov tail probability of n values at distance d, unitless.
     */
    public static double kolmogorovExactSf(long n, double d, double[] scratch) {
        try (Call c = new Call()) {
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kolmogorov_exact_sf", I,
                new MemoryLayout[] {SIZE, D, P, SIZE, P, P},
                Native.size(n), d, scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Exact Kolmogorov tail probability of n values at distance d, unitless.
     * @param n option code or value, as described in the user page
     * @param d option code or value, as described in the user page
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Exact Kolmogorov tail probability of n values at distance d, unitless.
     */
    public static float kolmogorovExactSf(long n, float d, float[] scratch) {
        try (Call c = new Call()) {
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kolmogorov_exact_sf_f32", I,
                new MemoryLayout[] {SIZE, F, P, SIZE, P, P},
                Native.size(n), d, scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Anderson-Darling limit-law tail probability, unitless.
     * @param x option code or value, as described in the user page
     * @param copies option code or value, as described in the user page
     * @return Anderson-Darling limit-law tail probability, unitless.
     */
    public static double andersonDarlingSf(double x, long copies) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_anderson_darling_sf", I,
                new MemoryLayout[] {D, SIZE, P, P},
                x, Native.size(copies), outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Anderson-Darling limit-law tail probability, unitless.
     * @param x option code or value, as described in the user page
     * @param copies option code or value, as described in the user page
     * @return Anderson-Darling limit-law tail probability, unitless.
     */
    public static float andersonDarlingSf(float x, long copies) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_anderson_darling_sf_f32", I,
                new MemoryLayout[] {F, SIZE, P, P},
                x, Native.size(copies), outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Anderson-Darling limit-law tail probability on a chosen contour position, unitless.
     * @param x option code or value, as described in the user page
     * @param copies option code or value, as described in the user page
     * @param contour option code or value, as described in the user page
     * @return Anderson-Darling limit-law tail probability on a chosen contour position, unitless.
     */
    public static double andersonDarlingSfAt(double x, long copies, double contour) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_anderson_darling_sf_at", I,
                new MemoryLayout[] {D, SIZE, D, P, P},
                x, Native.size(copies), contour, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Anderson-Darling limit-law tail probability on a chosen contour position, unitless.
     * @param x option code or value, as described in the user page
     * @param copies option code or value, as described in the user page
     * @param contour option code or value, as described in the user page
     * @return Anderson-Darling limit-law tail probability on a chosen contour position, unitless.
     */
    public static float andersonDarlingSfAt(float x, long copies, float contour) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_anderson_darling_sf_at_f32", I,
                new MemoryLayout[] {F, SIZE, F, P, P},
                x, Native.size(copies), contour, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Kuiper one-sample test of CDF values (the input is reordered): statistic and p-value.
     * @param cdf_values caller array; mutable native buffers are copied back on success
     * @return Kuiper one-sample test of CDF values (the input is reordered): statistic and p-value.
     */
    public static TestResult kuiperOneSample(double[] cdf_values) {
        try (Call c = new Call()) {
            MemorySegment cdf_valuesBuffer = c.buffer(cdf_values, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kuiper_one_sample", I,
                new MemoryLayout[] {P, SIZE, P, P},
                cdf_valuesBuffer, Native.size(cdf_values.length), outBuffer, c.detail));
            return new TestResult(outBuffer.get(D, 0), outBuffer.get(D, 8));
        }
    }
    /** Kuiper one-sample test of CDF values (the input is reordered): statistic and p-value.
     * @param cdf_values caller array; mutable native buffers are copied back on success
     * @return Kuiper one-sample test of CDF values (the input is reordered): statistic and p-value.
     */
    public static TestResultF32 kuiperOneSample(float[] cdf_values) {
        try (Call c = new Call()) {
            MemorySegment cdf_valuesBuffer = c.buffer(cdf_values, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kuiper_one_sample_f32", I,
                new MemoryLayout[] {P, SIZE, P, P},
                cdf_valuesBuffer, Native.size(cdf_values.length), outBuffer, c.detail));
            return new TestResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4));
        }
    }
    /** Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and p-value.
     * @param cdf_values caller array; mutable native buffers are copied back on success
     * @return Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and p-value.
     */
    public static TestResult andersonDarlingOneSample(double[] cdf_values) {
        try (Call c = new Call()) {
            MemorySegment cdf_valuesBuffer = c.buffer(cdf_values, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_anderson_darling_one_sample", I,
                new MemoryLayout[] {P, SIZE, P, P},
                cdf_valuesBuffer, Native.size(cdf_values.length), outBuffer, c.detail));
            return new TestResult(outBuffer.get(D, 0), outBuffer.get(D, 8));
        }
    }
    /** Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and p-value.
     * @param cdf_values caller array; mutable native buffers are copied back on success
     * @return Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and p-value.
     */
    public static TestResultF32 andersonDarlingOneSample(float[] cdf_values) {
        try (Call c = new Call()) {
            MemorySegment cdf_valuesBuffer = c.buffer(cdf_values, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_anderson_darling_one_sample_f32", I,
                new MemoryLayout[] {P, SIZE, P, P},
                cdf_valuesBuffer, Native.size(cdf_values.length), outBuffer, c.detail));
            return new TestResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4));
        }
    }
    /** Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and p-value.
     * @param cdf_values caller array; mutable native buffers are copied back on success
     * @param method option code or value, as described in the user page
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and p-value.
     */
    public static TestResult ksOneSample(double[] cdf_values, int method, double[] scratch) {
        try (Call c = new Call()) {
            MemorySegment cdf_valuesBuffer = c.buffer(cdf_values, true);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_ks_one_sample", I,
                new MemoryLayout[] {P, SIZE, I, P, SIZE, P, P},
                cdf_valuesBuffer, Native.size(cdf_values.length), method, scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return new TestResult(outBuffer.get(D, 0), outBuffer.get(D, 8));
        }
    }
    /** Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and p-value.
     * @param cdf_values caller array; mutable native buffers are copied back on success
     * @param method option code or value, as described in the user page
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and p-value.
     */
    public static TestResultF32 ksOneSample(float[] cdf_values, int method, float[] scratch) {
        try (Call c = new Call()) {
            MemorySegment cdf_valuesBuffer = c.buffer(cdf_values, true);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_ks_one_sample_f32", I,
                new MemoryLayout[] {P, SIZE, I, P, SIZE, P, P},
                cdf_valuesBuffer, Native.size(cdf_values.length), method, scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return new TestResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4));
        }
    }
    /** Kolmogorov-Smirnov two-sample test: statistic and p-value.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param method option code or value, as described in the user page
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Kolmogorov-Smirnov two-sample test: statistic and p-value.
     */
    public static TestResult ksTwoSample(double[] x, double[] y, int method, double[] scratch) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_ks_two_sample", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, I, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), method, scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return new TestResult(outBuffer.get(D, 0), outBuffer.get(D, 8));
        }
    }
    /** Kolmogorov-Smirnov two-sample test: statistic and p-value.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param method option code or value, as described in the user page
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Kolmogorov-Smirnov two-sample test: statistic and p-value.
     */
    public static TestResultF32 ksTwoSample(float[] x, float[] y, int method, float[] scratch) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_ks_two_sample_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, I, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), method, scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return new TestResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4));
        }
    }
    /** Kuiper two-sample test: statistic and p-value.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Kuiper two-sample test: statistic and p-value.
     */
    public static TestResult kuiperTwoSample(double[] x, double[] y, double[] scratch) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kuiper_two_sample", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return new TestResult(outBuffer.get(D, 0), outBuffer.get(D, 8));
        }
    }
    /** Kuiper two-sample test: statistic and p-value.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Kuiper two-sample test: statistic and p-value.
     */
    public static TestResultF32 kuiperTwoSample(float[] x, float[] y, float[] scratch) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kuiper_two_sample_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return new TestResultF32(outBuffer.get(F, 0), outBuffer.get(F, 4));
        }
    }
    /** Anderson-Darling k-sample test of pooled data cut into samples by sizes.
     * @param data caller array; mutable native buffers are copied back on success
     * @param sizes caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Anderson-Darling k-sample test of pooled data cut into samples by sizes.
     */
    public static AdK andersonDarlingKSample(double[] data, long[] sizes, double[] scratch) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment sizesBuffer = c.indices(sizes, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(32, 8);
            c.finish((int) Native.invoke("rm_stats_anderson_darling_k_sample", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), sizesBuffer, Native.size(sizes.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return new AdK(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24));
        }
    }
    /** Anderson-Darling k-sample test of pooled data cut into samples by sizes.
     * @param data caller array; mutable native buffers are copied back on success
     * @param sizes caller array; mutable native buffers are copied back on success
     * @param scratch caller array; mutable native buffers are copied back on success
     * @return Anderson-Darling k-sample test of pooled data cut into samples by sizes.
     */
    public static AdKF32 andersonDarlingKSample(float[] data, long[] sizes, float[] scratch) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment sizesBuffer = c.indices(sizes, false);
            MemorySegment scratchBuffer = c.buffer(scratch, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_anderson_darling_k_sample_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), sizesBuffer, Native.size(sizes.length), scratchBuffer, Native.size(scratch.length), outBuffer, c.detail));
            return new AdKF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12));
        }
    }
    /** Product-limit estimate: steps written to the three output buffers and a summary.
     * @param values caller array; mutable native buffers are copied back on success
     * @param detected caller array; mutable native buffers are copied back on success
     * @param censoring option code or value, as described in the user page
     * @param order caller array; mutable native buffers are copied back on success
     * @param out_values caller array; mutable native buffers are copied back on success
     * @param out_cdf caller array; mutable native buffers are copied back on success
     * @param out_variance caller array; mutable native buffers are copied back on success
     * @return Product-limit estimate: steps written to the three output buffers and a summary.
     */
    public static KaplanMeier kaplanMeier(double[] values, byte[] detected, int censoring, long[] order, double[] out_values, double[] out_cdf, double[] out_variance) {
        try (Call c = new Call()) {
            MemorySegment valuesBuffer = c.buffer(values, false);
            MemorySegment detectedBuffer = c.buffer(detected, false);
            MemorySegment orderBuffer = c.indices(order, true);
            MemorySegment out_valuesBuffer = c.buffer(out_values, true);
            MemorySegment out_cdfBuffer = c.buffer(out_cdf, true);
            MemorySegment out_varianceBuffer = c.buffer(out_variance, true);
            MemorySegment outBuffer = c.arena.allocate(24, 8);
            c.finish((int) Native.invoke("rm_stats_kaplan_meier", I,
                new MemoryLayout[] {P, SIZE, P, I, P, SIZE, P, P, P, SIZE, P, P},
                valuesBuffer, Native.size(values.length), detectedBuffer, censoring, orderBuffer, Native.size(order.length), out_valuesBuffer, out_cdfBuffer, out_varianceBuffer, Native.size(out_values.length), outBuffer, c.detail));
            return new KaplanMeier(outBuffer.get(L, 0), outBuffer.get(D, 8), outBuffer.get(D, 16));
        }
    }
    /** Product-limit estimate: steps written to the three output buffers and a summary.
     * @param values caller array; mutable native buffers are copied back on success
     * @param detected caller array; mutable native buffers are copied back on success
     * @param censoring option code or value, as described in the user page
     * @param order caller array; mutable native buffers are copied back on success
     * @param out_values caller array; mutable native buffers are copied back on success
     * @param out_cdf caller array; mutable native buffers are copied back on success
     * @param out_variance caller array; mutable native buffers are copied back on success
     * @return Product-limit estimate: steps written to the three output buffers and a summary.
     */
    public static KaplanMeierF32 kaplanMeier(float[] values, byte[] detected, int censoring, long[] order, float[] out_values, float[] out_cdf, float[] out_variance) {
        try (Call c = new Call()) {
            MemorySegment valuesBuffer = c.buffer(values, false);
            MemorySegment detectedBuffer = c.buffer(detected, false);
            MemorySegment orderBuffer = c.indices(order, true);
            MemorySegment out_valuesBuffer = c.buffer(out_values, true);
            MemorySegment out_cdfBuffer = c.buffer(out_cdf, true);
            MemorySegment out_varianceBuffer = c.buffer(out_variance, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kaplan_meier_f32", I,
                new MemoryLayout[] {P, SIZE, P, I, P, SIZE, P, P, P, SIZE, P, P},
                valuesBuffer, Native.size(values.length), detectedBuffer, censoring, orderBuffer, Native.size(order.length), out_valuesBuffer, out_cdfBuffer, out_varianceBuffer, Native.size(out_values.length), outBuffer, c.detail));
            return new KaplanMeierF32(outBuffer.get(L, 0), outBuffer.get(F, 8), outBuffer.get(F, 12));
        }
    }
    /** Product-limit estimate of P(X &lt; t), unitless.
     * @param t option code or value, as described in the user page
     * @param steps_values caller array; mutable native buffers are copied back on success
     * @param steps_cdf caller array; mutable native buffers are copied back on success
     * @param below_first option code or value, as described in the user page
     * @return Product-limit estimate of P(X &lt; t), unitless.
     */
    public static double kaplanMeierAt(double t, double[] steps_values, double[] steps_cdf, double below_first) {
        try (Call c = new Call()) {
            MemorySegment steps_valuesBuffer = c.buffer(steps_values, false);
            MemorySegment steps_cdfBuffer = c.buffer(steps_cdf, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kaplan_meier_at", I,
                new MemoryLayout[] {D, P, P, SIZE, D, P, P},
                t, steps_valuesBuffer, steps_cdfBuffer, Native.size(steps_values.length), below_first, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Product-limit estimate of P(X &lt; t), unitless.
     * @param t option code or value, as described in the user page
     * @param steps_values caller array; mutable native buffers are copied back on success
     * @param steps_cdf caller array; mutable native buffers are copied back on success
     * @param below_first option code or value, as described in the user page
     * @return Product-limit estimate of P(X &lt; t), unitless.
     */
    public static float kaplanMeierAt(float t, float[] steps_values, float[] steps_cdf, float below_first) {
        try (Call c = new Call()) {
            MemorySegment steps_valuesBuffer = c.buffer(steps_values, false);
            MemorySegment steps_cdfBuffer = c.buffer(steps_cdf, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kaplan_meier_at_f32", I,
                new MemoryLayout[] {F, P, P, SIZE, F, P, P},
                t, steps_valuesBuffer, steps_cdfBuffer, Native.size(steps_values.length), below_first, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Quantile of the product-limit estimate, in the unit of the data.
     * @param p option code or value, as described in the user page
     * @param steps_values caller array; mutable native buffers are copied back on success
     * @param steps_cdf caller array; mutable native buffers are copied back on success
     * @param below_first option code or value, as described in the user page
     * @return Quantile of the product-limit estimate, in the unit of the data.
     */
    public static double kaplanMeierQuantile(double p, double[] steps_values, double[] steps_cdf, double below_first) {
        try (Call c = new Call()) {
            MemorySegment steps_valuesBuffer = c.buffer(steps_values, false);
            MemorySegment steps_cdfBuffer = c.buffer(steps_cdf, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kaplan_meier_quantile", I,
                new MemoryLayout[] {D, P, P, SIZE, D, P, P},
                p, steps_valuesBuffer, steps_cdfBuffer, Native.size(steps_values.length), below_first, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
    /** Quantile of the product-limit estimate, in the unit of the data.
     * @param p option code or value, as described in the user page
     * @param steps_values caller array; mutable native buffers are copied back on success
     * @param steps_cdf caller array; mutable native buffers are copied back on success
     * @param below_first option code or value, as described in the user page
     * @return Quantile of the product-limit estimate, in the unit of the data.
     */
    public static float kaplanMeierQuantile(float p, float[] steps_values, float[] steps_cdf, float below_first) {
        try (Call c = new Call()) {
            MemorySegment steps_valuesBuffer = c.buffer(steps_values, false);
            MemorySegment steps_cdfBuffer = c.buffer(steps_cdf, false);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kaplan_meier_quantile_f32", I,
                new MemoryLayout[] {F, P, P, SIZE, F, P, P},
                p, steps_valuesBuffer, steps_cdfBuffer, Native.size(steps_values.length), below_first, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
    /** Mean of the product-limit estimate and the variance of the mean.
     * @param values caller array; mutable native buffers are copied back on success
     * @param detected caller array; mutable native buffers are copied back on success
     * @param censoring option code or value, as described in the user page
     * @param order caller array; mutable native buffers are copied back on success
     * @return Mean of the product-limit estimate and the variance of the mean.
     */
    public static KaplanMeierMean kaplanMeierMean(double[] values, byte[] detected, int censoring, long[] order) {
        try (Call c = new Call()) {
            MemorySegment valuesBuffer = c.buffer(values, false);
            MemorySegment detectedBuffer = c.buffer(detected, false);
            MemorySegment orderBuffer = c.indices(order, true);
            MemorySegment outBuffer = c.arena.allocate(24, 8);
            c.finish((int) Native.invoke("rm_stats_kaplan_meier_mean", I,
                new MemoryLayout[] {P, SIZE, P, I, P, SIZE, P, P},
                valuesBuffer, Native.size(values.length), detectedBuffer, censoring, orderBuffer, Native.size(order.length), outBuffer, c.detail));
            return new KaplanMeierMean(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(I, 16));
        }
    }
    /** Mean of the product-limit estimate and the variance of the mean.
     * @param values caller array; mutable native buffers are copied back on success
     * @param detected caller array; mutable native buffers are copied back on success
     * @param censoring option code or value, as described in the user page
     * @param order caller array; mutable native buffers are copied back on success
     * @return Mean of the product-limit estimate and the variance of the mean.
     */
    public static KaplanMeierMeanF32 kaplanMeierMean(float[] values, byte[] detected, int censoring, long[] order) {
        try (Call c = new Call()) {
            MemorySegment valuesBuffer = c.buffer(values, false);
            MemorySegment detectedBuffer = c.buffer(detected, false);
            MemorySegment orderBuffer = c.indices(order, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kaplan_meier_mean_f32", I,
                new MemoryLayout[] {P, SIZE, P, I, P, SIZE, P, P},
                valuesBuffer, Native.size(values.length), detectedBuffer, censoring, orderBuffer, Native.size(order.length), outBuffer, c.detail));
            return new KaplanMeierMeanF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(I, 8));
        }
    }
    /** Confidence interval of a product-limit value, unitless.
     * @param cdf option code or value, as described in the user page
     * @param variance option code or value, as described in the user page
     * @param censoring option code or value, as described in the user page
     * @param level option code or value, as described in the user page
     * @return Confidence interval of a product-limit value, unitless.
     */
    public static Interval kaplanMeierInterval(double cdf, double variance, int censoring, double level) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kaplan_meier_interval", I,
                new MemoryLayout[] {D, D, I, D, P, P},
                cdf, variance, censoring, level, outBuffer, c.detail));
            return new Interval(outBuffer.get(D, 0), outBuffer.get(D, 8));
        }
    }
    /** Confidence interval of a product-limit value, unitless.
     * @param cdf option code or value, as described in the user page
     * @param variance option code or value, as described in the user page
     * @param censoring option code or value, as described in the user page
     * @param level option code or value, as described in the user page
     * @return Confidence interval of a product-limit value, unitless.
     */
    public static IntervalF32 kaplanMeierInterval(float cdf, float variance, int censoring, float level) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_kaplan_meier_interval_f32", I,
                new MemoryLayout[] {F, F, I, F, P, P},
                cdf, variance, censoring, level, outBuffer, c.detail));
            return new IntervalF32(outBuffer.get(F, 0), outBuffer.get(F, 4));
        }
    }
    /** Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value.
     * @param x caller array; mutable native buffers are copied back on success
     * @param x_detected caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param y_detected caller array; mutable native buffers are copied back on success
     * @param censoring option code or value, as described in the user page
     * @param weight option code or value, as described in the user page
     * @param alternative option code or value, as described in the user page
     * @param order caller array; mutable native buffers are copied back on success
     * @return Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value.
     */
    public static Logrank logrankTest(double[] x, byte[] x_detected, double[] y, byte[] y_detected, int censoring, int weight, int alternative, long[] order) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment x_detectedBuffer = c.buffer(x_detected, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment y_detectedBuffer = c.buffer(y_detected, false);
            MemorySegment orderBuffer = c.indices(order, true);
            MemorySegment outBuffer = c.arena.allocate(32, 8);
            c.finish((int) Native.invoke("rm_stats_logrank_test", I,
                new MemoryLayout[] {P, SIZE, P, P, SIZE, P, I, I, I, P, SIZE, P, P},
                xBuffer, Native.size(x.length), x_detectedBuffer, yBuffer, Native.size(y.length), y_detectedBuffer, censoring, weight, alternative, orderBuffer, Native.size(order.length), outBuffer, c.detail));
            return new Logrank(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24));
        }
    }
    /** Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value.
     * @param x caller array; mutable native buffers are copied back on success
     * @param x_detected caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param y_detected caller array; mutable native buffers are copied back on success
     * @param censoring option code or value, as described in the user page
     * @param weight option code or value, as described in the user page
     * @param alternative option code or value, as described in the user page
     * @param order caller array; mutable native buffers are copied back on success
     * @return Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value.
     */
    public static LogrankF32 logrankTest(float[] x, byte[] x_detected, float[] y, byte[] y_detected, int censoring, int weight, int alternative, long[] order) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment x_detectedBuffer = c.buffer(x_detected, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment y_detectedBuffer = c.buffer(y_detected, false);
            MemorySegment orderBuffer = c.indices(order, true);
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_logrank_test_f32", I,
                new MemoryLayout[] {P, SIZE, P, P, SIZE, P, I, I, I, P, SIZE, P, P},
                xBuffer, Native.size(x.length), x_detectedBuffer, yBuffer, Native.size(y.length), y_detectedBuffer, censoring, weight, alternative, orderBuffer, Native.size(order.length), outBuffer, c.detail));
            return new LogrankF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12));
        }
    }
    /** Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value.
     * @param x caller array; mutable native buffers are copied back on success
     * @param x_detected caller array; mutable native buffers are copied back on success
     * @param x_censoring option code or value, as described in the user page
     * @param y caller array; mutable native buffers are copied back on success
     * @param y_detected caller array; mutable native buffers are copied back on success
     * @param y_censoring option code or value, as described in the user page
     * @param alternative option code or value, as described in the user page
     * @return Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value.
     */
    public static CensoredKendall generalizedKendall(double[] x, byte[] x_detected, int x_censoring, double[] y, byte[] y_detected, int y_censoring, int alternative) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment x_detectedBuffer = c.buffer(x_detected, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment y_detectedBuffer = c.buffer(y_detected, false);
            MemorySegment outBuffer = c.arena.allocate(40, 8);
            c.finish((int) Native.invoke("rm_stats_generalized_kendall", I,
                new MemoryLayout[] {P, SIZE, P, I, P, SIZE, P, I, I, P, P},
                xBuffer, Native.size(x.length), x_detectedBuffer, x_censoring, yBuffer, Native.size(y.length), y_detectedBuffer, y_censoring, alternative, outBuffer, c.detail));
            return new CensoredKendall(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32));
        }
    }
    /** Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value.
     * @param x caller array; mutable native buffers are copied back on success
     * @param x_detected caller array; mutable native buffers are copied back on success
     * @param x_censoring option code or value, as described in the user page
     * @param y caller array; mutable native buffers are copied back on success
     * @param y_detected caller array; mutable native buffers are copied back on success
     * @param y_censoring option code or value, as described in the user page
     * @param alternative option code or value, as described in the user page
     * @return Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value.
     */
    public static CensoredKendallF32 generalizedKendall(float[] x, byte[] x_detected, int x_censoring, float[] y, byte[] y_detected, int y_censoring, int alternative) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment x_detectedBuffer = c.buffer(x_detected, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment y_detectedBuffer = c.buffer(y_detected, false);
            MemorySegment outBuffer = c.arena.allocate(24, 8);
            c.finish((int) Native.invoke("rm_stats_generalized_kendall_f32", I,
                new MemoryLayout[] {P, SIZE, P, I, P, SIZE, P, I, I, P, P},
                xBuffer, Native.size(x.length), x_detectedBuffer, x_censoring, yBuffer, Native.size(y.length), y_detectedBuffer, y_censoring, alternative, outBuffer, c.detail));
            return new CensoredKendallF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16));
        }
    }
    /** Ratio of two sample means with Fieller limits (variances 0 pooled, 1 Welch); a missing limit is NaN and kind says which.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param variances option code or value, as described in the user page
     * @param confidence option code or value, as described in the user page
     * @return Ratio of two sample means with Fieller limits (variances 0 pooled, 1 Welch); a missing limit is NaN and kind says which.
     */
    public static Ratio ratioOfMeans(double[] x, double[] y, int variances, double confidence) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(64, 8);
            c.finish((int) Native.invoke("rm_stats_ratio_of_means", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, I, D, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), variances, confidence, outBuffer, c.detail));
            return new Ratio(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32), outBuffer.get(D, 40), outBuffer.get(D, 48), outBuffer.get(I, 56));
        }
    }
    /** Ratio of two sample means with Fieller limits (variances 0 pooled, 1 Welch); a missing limit is NaN and kind says which.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param variances option code or value, as described in the user page
     * @param confidence option code or value, as described in the user page
     * @return Ratio of two sample means with Fieller limits (variances 0 pooled, 1 Welch); a missing limit is NaN and kind says which.
     */
    public static RatioF32 ratioOfMeans(float[] x, float[] y, int variances, float confidence) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(32, 8);
            c.finish((int) Native.invoke("rm_stats_ratio_of_means_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, I, F, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), variances, confidence, outBuffer, c.detail));
            return new RatioF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16), outBuffer.get(F, 20), outBuffer.get(F, 24), outBuffer.get(I, 28));
        }
    }
    /** Ratio of two sample means from means, standard deviations and counts; a missing limit is NaN and kind says which.
     * @param mean1 option code or value, as described in the user page
     * @param sd1 option code or value, as described in the user page
     * @param n1 option code or value, as described in the user page
     * @param mean2 option code or value, as described in the user page
     * @param sd2 option code or value, as described in the user page
     * @param n2 option code or value, as described in the user page
     * @param variances option code or value, as described in the user page
     * @param confidence option code or value, as described in the user page
     * @return Ratio of two sample means from means, standard deviations and counts; a missing limit is NaN and kind says which.
     */
    public static Ratio ratioOfMeansFromSummary(double mean1, double sd1, long n1, double mean2, double sd2, long n2, int variances, double confidence) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(64, 8);
            c.finish((int) Native.invoke("rm_stats_ratio_of_means_from_summary", I,
                new MemoryLayout[] {D, D, SIZE, D, D, SIZE, I, D, P, P},
                mean1, sd1, Native.size(n1), mean2, sd2, Native.size(n2), variances, confidence, outBuffer, c.detail));
            return new Ratio(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32), outBuffer.get(D, 40), outBuffer.get(D, 48), outBuffer.get(I, 56));
        }
    }
    /** Ratio of two sample means from means, standard deviations and counts; a missing limit is NaN and kind says which.
     * @param mean1 option code or value, as described in the user page
     * @param sd1 option code or value, as described in the user page
     * @param n1 option code or value, as described in the user page
     * @param mean2 option code or value, as described in the user page
     * @param sd2 option code or value, as described in the user page
     * @param n2 option code or value, as described in the user page
     * @param variances option code or value, as described in the user page
     * @param confidence option code or value, as described in the user page
     * @return Ratio of two sample means from means, standard deviations and counts; a missing limit is NaN and kind says which.
     */
    public static RatioF32 ratioOfMeansFromSummary(float mean1, float sd1, long n1, float mean2, float sd2, long n2, int variances, float confidence) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(32, 8);
            c.finish((int) Native.invoke("rm_stats_ratio_of_means_from_summary_f32", I,
                new MemoryLayout[] {F, F, SIZE, F, F, SIZE, I, F, P, P},
                mean1, sd1, Native.size(n1), mean2, sd2, Native.size(n2), variances, confidence, outBuffer, c.detail));
            return new RatioF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16), outBuffer.get(F, 20), outBuffer.get(F, 24), outBuffer.get(I, 28));
        }
    }
    /** Ratio of the means of paired samples with Fieller limits; a missing limit is NaN and kind says which.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param confidence option code or value, as described in the user page
     * @return Ratio of the means of paired samples with Fieller limits; a missing limit is NaN and kind says which.
     */
    public static Ratio ratioOfMeansPaired(double[] x, double[] y, double confidence) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(64, 8);
            c.finish((int) Native.invoke("rm_stats_ratio_of_means_paired", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, D, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), confidence, outBuffer, c.detail));
            return new Ratio(outBuffer.get(D, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32), outBuffer.get(D, 40), outBuffer.get(D, 48), outBuffer.get(I, 56));
        }
    }
    /** Ratio of the means of paired samples with Fieller limits; a missing limit is NaN and kind says which.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param confidence option code or value, as described in the user page
     * @return Ratio of the means of paired samples with Fieller limits; a missing limit is NaN and kind says which.
     */
    public static RatioF32 ratioOfMeansPaired(float[] x, float[] y, float confidence) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(32, 8);
            c.finish((int) Native.invoke("rm_stats_ratio_of_means_paired_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, F, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), confidence, outBuffer, c.detail));
            return new RatioF32(outBuffer.get(F, 0), outBuffer.get(F, 4), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16), outBuffer.get(F, 20), outBuffer.get(F, 24), outBuffer.get(I, 28));
        }
    }
    /** Describe one sample in one record; work has the length of data or more; confidence is a fraction.
     * @param data caller array; mutable native buffers are copied back on success
     * @param confidence option code or value, as described in the user page
     * @param work caller array; mutable native buffers are copied back on success
     * @return Describe one sample in one record; work has the length of data or more; confidence is a fraction.
     */
    public static SampleSummary describeSample(double[] data, double confidence, double[] work) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment workBuffer = c.buffer(work, true);
            MemorySegment outBuffer = c.arena.allocate(136, 8);
            c.finish((int) Native.invoke("rm_stats_describe_sample", I,
                new MemoryLayout[] {P, SIZE, D, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), confidence, workBuffer, Native.size(work.length), outBuffer, c.detail));
            return new SampleSummary(outBuffer.get(L, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32), outBuffer.get(D, 40), outBuffer.get(D, 48), outBuffer.get(D, 56), outBuffer.get(D, 64), outBuffer.get(D, 72), outBuffer.get(D, 80), outBuffer.get(D, 88), outBuffer.get(D, 96), outBuffer.get(D, 104), outBuffer.get(I, 112), outBuffer.get(D, 120), outBuffer.get(I, 128));
        }
    }
    /** Describe one sample in one record; work has the length of data or more; confidence is a fraction.
     * @param data caller array; mutable native buffers are copied back on success
     * @param confidence option code or value, as described in the user page
     * @param work caller array; mutable native buffers are copied back on success
     * @return Describe one sample in one record; work has the length of data or more; confidence is a fraction.
     */
    public static SampleSummaryF32 describeSample(float[] data, float confidence, float[] work) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            MemorySegment workBuffer = c.buffer(work, true);
            MemorySegment outBuffer = c.arena.allocate(72, 8);
            c.finish((int) Native.invoke("rm_stats_describe_sample_f32", I,
                new MemoryLayout[] {P, SIZE, F, P, SIZE, P, P},
                dataBuffer, Native.size(data.length), confidence, workBuffer, Native.size(work.length), outBuffer, c.detail));
            return new SampleSummaryF32(outBuffer.get(L, 0), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16), outBuffer.get(F, 20), outBuffer.get(F, 24), outBuffer.get(F, 28), outBuffer.get(F, 32), outBuffer.get(F, 36), outBuffer.get(F, 40), outBuffer.get(F, 44), outBuffer.get(F, 48), outBuffer.get(F, 52), outBuffer.get(F, 56), outBuffer.get(I, 60), outBuffer.get(F, 64), outBuffer.get(I, 68));
        }
    }
    /** Compare two independent groups in one record (Welch); confidence is a fraction.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param confidence option code or value, as described in the user page
     * @return Compare two independent groups in one record (Welch); confidence is a fraction.
     */
    public static GroupComparison compareTwoGroups(double[] x, double[] y, double confidence) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(112, 8);
            c.finish((int) Native.invoke("rm_stats_compare_two_groups", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, D, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), confidence, outBuffer, c.detail));
            return new GroupComparison(outBuffer.get(L, 0), outBuffer.get(L, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32), outBuffer.get(D, 40), outBuffer.get(D, 48), outBuffer.get(D, 56), outBuffer.get(D, 64), outBuffer.get(D, 72), outBuffer.get(D, 80), outBuffer.get(D, 88), outBuffer.get(D, 96), outBuffer.get(D, 104));
        }
    }
    /** Compare two independent groups in one record (Welch); confidence is a fraction.
     * @param x caller array; mutable native buffers are copied back on success
     * @param y caller array; mutable native buffers are copied back on success
     * @param confidence option code or value, as described in the user page
     * @return Compare two independent groups in one record (Welch); confidence is a fraction.
     */
    public static GroupComparisonF32 compareTwoGroups(float[] x, float[] y, float confidence) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            MemorySegment outBuffer = c.arena.allocate(64, 8);
            c.finish((int) Native.invoke("rm_stats_compare_two_groups_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, F, P, P},
                xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), confidence, outBuffer, c.detail));
            return new GroupComparisonF32(outBuffer.get(L, 0), outBuffer.get(L, 8), outBuffer.get(F, 16), outBuffer.get(F, 20), outBuffer.get(F, 24), outBuffer.get(F, 28), outBuffer.get(F, 32), outBuffer.get(F, 36), outBuffer.get(F, 40), outBuffer.get(F, 44), outBuffer.get(F, 48), outBuffer.get(F, 52), outBuffer.get(F, 56), outBuffer.get(F, 60));
        }
    }
    /** Compare paired values (before, after) in one record; confidence is a fraction.
     * @param before caller array; mutable native buffers are copied back on success
     * @param after caller array; mutable native buffers are copied back on success
     * @param confidence option code or value, as described in the user page
     * @return Compare paired values (before, after) in one record; confidence is a fraction.
     */
    public static PairedComparison comparePaired(double[] before, double[] after, double confidence) {
        try (Call c = new Call()) {
            MemorySegment beforeBuffer = c.buffer(before, false);
            MemorySegment afterBuffer = c.buffer(after, false);
            MemorySegment outBuffer = c.arena.allocate(88, 8);
            c.finish((int) Native.invoke("rm_stats_compare_paired", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, D, P, P},
                beforeBuffer, Native.size(before.length), afterBuffer, Native.size(after.length), confidence, outBuffer, c.detail));
            return new PairedComparison(outBuffer.get(L, 0), outBuffer.get(D, 8), outBuffer.get(D, 16), outBuffer.get(D, 24), outBuffer.get(D, 32), outBuffer.get(D, 40), outBuffer.get(D, 48), outBuffer.get(D, 56), outBuffer.get(D, 64), outBuffer.get(D, 72), outBuffer.get(D, 80));
        }
    }
    /** Compare paired values (before, after) in one record; confidence is a fraction.
     * @param before caller array; mutable native buffers are copied back on success
     * @param after caller array; mutable native buffers are copied back on success
     * @param confidence option code or value, as described in the user page
     * @return Compare paired values (before, after) in one record; confidence is a fraction.
     */
    public static PairedComparisonF32 comparePaired(float[] before, float[] after, float confidence) {
        try (Call c = new Call()) {
            MemorySegment beforeBuffer = c.buffer(before, false);
            MemorySegment afterBuffer = c.buffer(after, false);
            MemorySegment outBuffer = c.arena.allocate(48, 8);
            c.finish((int) Native.invoke("rm_stats_compare_paired_f32", I,
                new MemoryLayout[] {P, SIZE, P, SIZE, F, P, P},
                beforeBuffer, Native.size(before.length), afterBuffer, Native.size(after.length), confidence, outBuffer, c.detail));
            return new PairedComparisonF32(outBuffer.get(L, 0), outBuffer.get(F, 8), outBuffer.get(F, 12), outBuffer.get(F, 16), outBuffer.get(F, 20), outBuffer.get(F, 24), outBuffer.get(F, 28), outBuffer.get(F, 32), outBuffer.get(F, 36), outBuffer.get(F, 40), outBuffer.get(F, 44));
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
    /** Length in values of the scratch buffer of the exact one-sample KS test.
     * @param n number of values
     * @return scratch buffer length
     */
    public static long ksOneSampleWorkLen(long n) {
        return ((Number) Native.invoke("rm_stats_ks_one_sample_work_len", SIZE, new MemoryLayout[] {SIZE}, Native.size(n))).longValue();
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
