/** A slice is copied into module memory; caller inputs are never mutated. */
export type Slice = readonly number[] | Float32Array | Float64Array;
export type Table = readonly [readonly [number | bigint, number | bigint], readonly [number | bigint, number | bigint]];
export type TestResult = Readonly<{ statistic: number; p_value: number }>;
export type Interval = Readonly<{ lower: number; upper: number }>;
<<<<<<< HEAD
export type KaplanMeier = Readonly<{ steps: number; below_first: number; below_first_variance: number; values: number[]; cdf: number[]; variance: number[] }>;
export type KaplanMeierMean = Readonly<{ mean: number; variance: number; restricted: boolean }>;
export type CensoredInterval = Readonly<{ low: number; high: number }>;
export type LogrankResult = Readonly<{ score: number; variance: number; statistic: number; p_value: number }>;
export type CensoredKendall = Readonly<{ tau: number; score: number; variance: number; statistic: number; p_value: number }>;
export type AdKSampleResult = Readonly<{ statistic: number; mean: number; variance: number; p_value: number }>;
export type Result = number | number[] | TestResult | Interval | KaplanMeier | KaplanMeierMean | CensoredInterval | LogrankResult | CensoredKendall | AdKSampleResult;
=======
export type LineFit = Readonly<{ slope: number; intercept: number; slope_se: number; intercept_se: number;
  covariance: number; r_squared: number; residual_sd: number; t_slope: number; p_slope: number; df: number }>;
export type OriginFit = Readonly<{ slope: number; slope_se: number; r_squared: number; residual_sd: number;
  t_slope: number; p_slope: number; df: number }>;
export type Band = Readonly<{ estimate: number; conf_lower: number; conf_upper: number; pred_lower: number; pred_upper: number }>;
export type Fit = Readonly<{ coef: number[]; se: number[]; r_squared: number; residual_sd: number; df: number }>;
export type TheilSen = Readonly<{ slope: number; intercept: number; slope_lower: number; slope_upper: number }>;
export type Counts = Readonly<{ counts: number[]; inside: number }>;
export type Sums = Readonly<{ sums: number[]; total: number }>;
export type Result = number | number[] | TestResult | Interval | LineFit | OriginFit | Band | Fit | TheilSen | Counts | Sums;
>>>>>>> origin/dev-001
export type ErrorDetail = Readonly<{ code: number; set: number; field: string; reason: string;
  expected?: bigint; found?: bigint; index?: bigint; expected_value?: number; found_value?: number }>;
export const STATUS: Readonly<{ OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NULL_POINTER: 3;
  PANIC: 4; UNKNOWN_ERROR: 5; BAD_CALL: 100 }>;
export class StatsError extends Error {
  constructor(status: number, code: string, input: string, reason: string, detail?: ErrorDetail);
  status: number;
  code: string;
  input: string;
  reason: string;
  detail: ErrorDetail;
}
/** Options use the zero-based module codes documented in docs/wasm.md. */
export interface Functions {
  call(name: string, args: ArrayLike<number | bigint>): Result;
  pearsonTest(x: Slice, y: Slice, alternative: number): TestResult;
  spearmanTest(x: Slice, y: Slice, alternative: number): TestResult;
  pearson(x: Slice, y: Slice): number;
  spearman(x: Slice, y: Slice): number;
  kendallTauB(x: Slice, y: Slice): number;
  kendallTauBMerge(x: Slice, y: Slice): number;
  fisherExact(table: Table, alternative: number): TestResult;
  fisherConditionalOddsRatio(table: Table): number;
  fisherOddsRatioInterval(table: Table, confidence: number, alternative: number): Interval;
  mannWhitney(x: Slice, y: Slice, alternative: number, method: number, continuity: boolean | number): TestResult;
  mean(data: Slice): number;
  variance(data: Slice, bias: number): number;
  skewness(data: Slice, bias: number): number;
  kurtosis(data: Slice, bias: number): number;
  weightedMean(data: Slice, weights: Slice): number;
  weightedVariance(data: Slice, weights: Slice): number;
  weightedVarianceFrequency(data: Slice, weights: Slice): number;
  weightedVarianceReliability(data: Slice, weights: Slice): number;
  sortValues(data: Slice): number[];
  median(data: Slice): number;
  rank(data: Slice, method: number): number[];
  trimmedMean(data: Slice, proportion: number): number;
  winsorizedMean(data: Slice, proportion: number): number;
  hodgesLehmann(data: Slice): number;
  hodgesLehmannShift(x: Slice, y: Slice): number;
  quantile(data: Slice, p: number, kind: number): number;
  quantileSorted(sorted: Slice, p: number, kind: number): number;
  iqr(data: Slice, kind: number): number;
  weightedQuantile(data: Slice, weights: Slice, p: number): number;
  weightedQuantileSorted(sorted: Slice, weights: Slice, p: number): number;
  weightedMedian(data: Slice, weights: Slice): number;
  mad(data: Slice): number;
  madNormal(data: Slice): number;
  sn(data: Slice): number;
  qn(data: Slice): number;
  wilcoxon(data: Slice, zero: number, alternative: number, method: number, continuity: boolean | number): TestResult;
<<<<<<< HEAD
  kolmogorovSf(x: number): number;
  kuiperSf(x: number): number;
  kolmogorovExactSf(n: number, d: number): number;
  ksOneSample(cdfValues: Slice, method: number): TestResult;
  ksTwoSample(x: Slice, y: Slice, method: number): TestResult;
  kuiperOneSample(cdfValues: Slice): TestResult;
  kuiperTwoSample(x: Slice, y: Slice): TestResult;
  andersonDarlingSf(x: number, copies: number): number;
  andersonDarlingSfAt(x: number, copies: number, c: number): number;
  andersonDarlingOneSample(cdfValues: Slice): TestResult;
  andersonDarlingKSample(data: Slice, sizes: Slice): AdKSampleResult;
  kaplanMeier(values: Slice, detected: readonly (boolean | number)[], censoring: number): KaplanMeier;
  kaplanMeierAt(t: number, stepsValues: Slice, stepsCdf: Slice, belowFirst: number): number;
  kaplanMeierQuantile(p: number, stepsValues: Slice, stepsCdf: Slice, belowFirst: number): number;
  kaplanMeierMean(values: Slice, detected: readonly (boolean | number)[], censoring: number): KaplanMeierMean;
  kaplanMeierInterval(cdf: number, variance: number, censoring: number, level: number): CensoredInterval;
  logrankTest(x: Slice, xDetected: readonly (boolean | number)[], y: Slice, yDetected: readonly (boolean | number)[], censoring: number, weight: number, alternative: number): LogrankResult;
  generalizedKendall(x: Slice, xDetected: readonly (boolean | number)[], xCensoring: number, y: Slice, yDetected: readonly (boolean | number)[], yCensoring: number, alternative: number): CensoredKendall;
=======
  binWidthSturges(data: Slice): number;
  binWidthScott(data: Slice): number;
  binWidthFreedmanDiaconis(data: Slice): number;
  bandwidthScott(data: Slice): number;
  bandwidthSilverman(data: Slice): number;
  kdeGaussian(data: Slice, bandwidth: number, at: number): number;
  kdeGaussianCdf(data: Slice, bandwidth: number, at: number): number;
  autocovarianceBiased(data: Slice, max_lag: number): number[];
  autocovarianceUnbiased(data: Slice, max_lag: number): number[];
  autocorrelationBiased(data: Slice, max_lag: number): number[];
  autocorrelationUnbiased(data: Slice, max_lag: number): number[];
  ljungBox(data: Slice, max_lag: number): number;
  linearFit(x: Slice, y: Slice): LineFit;
  linearFitWeighted(x: Slice, y: Slice, weights: Slice): LineFit;
  linearFitOrigin(x: Slice, y: Slice): OriginFit;
  linearBand(x: Slice, y: Slice, at: number, level: number): Band;
  polyFit(x: Slice, y: Slice, degree: number, center: number): Fit;
  multiFit(design: Slice, y: Slice, columns: number): Fit;
  theilSen(x: Slice, y: Slice, level: number): TheilSen;
  histogramCounts(data: Slice, edges: Slice): Counts;
  histogramDensity(data: Slice, edges: Slice): number[];
  histogramEqualCounts(data: Slice, lo: number, hi: number, bins: number): Counts;
  histogramEqualDensity(data: Slice, lo: number, hi: number, bins: number): number[];
  histogramWeighted(data: Slice, weights: Slice, edges: Slice): Sums;
  histogramWeightedDensity(data: Slice, weights: Slice, edges: Slice): number[];
>>>>>>> origin/dev-001
}
/** With no argument, loads the stats.wasm file packaged next to stats.js. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<{
  version: string; exports: WebAssembly.Exports; functionNames: readonly string[]; f64: Functions; f32: Functions;
}>;
