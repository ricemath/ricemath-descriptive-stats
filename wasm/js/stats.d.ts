/** A slice is copied into module memory; caller inputs are never mutated. */
export type Slice = readonly number[] | Float32Array | Float64Array;
export type Table = readonly [readonly [number | bigint, number | bigint], readonly [number | bigint, number | bigint]];
export type TestResult = Readonly<{ statistic: number; p_value: number }>;
export type Interval = Readonly<{ lower: number; upper: number }>;
export type KaplanMeier = Readonly<{ steps: number; below_first: number; below_first_variance: number; values: number[]; cdf: number[]; variance: number[] }>;
export type KaplanMeierMean = Readonly<{ mean: number; variance: number; restricted: boolean }>;
export type CensoredInterval = Readonly<{ low: number; high: number }>;
export type LogrankResult = Readonly<{ score: number; variance: number; statistic: number; p_value: number }>;
export type CensoredKendall = Readonly<{ tau: number; score: number; variance: number; statistic: number; p_value: number }>;
export type AdKSampleResult = Readonly<{ statistic: number; mean: number; variance: number; p_value: number }>;
export type Result = number | number[] | TestResult | Interval | KaplanMeier | KaplanMeierMean | CensoredInterval | LogrankResult | CensoredKendall | AdKSampleResult;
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
}
/** With no argument, loads the stats.wasm file packaged next to stats.js. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<{
  version: string; exports: WebAssembly.Exports; functionNames: readonly string[]; f64: Functions; f32: Functions;
}>;
