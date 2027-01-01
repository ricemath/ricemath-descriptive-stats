import { STATUS, StatsError } from "../../wasm/js/stats.js";
import type { Table, TestResult } from "../../wasm/js/stats.js";
import { absent, call, engine } from "./engine.ts";
import type { RatioOfMeansResult } from "../../wasm/js/stats.js";

/** Names of the wrapper's alternative codes: 0 two-sided, 1 less, 2 greater. */
const ALTERNATIVES: readonly string[] = Object.freeze(["two-sided", "less", "greater"]);
/** Names of the censoring codes: 0 right, 1 left. */
const CENSORING: readonly string[] = Object.freeze(["right", "left"]);

function cells(range: number[][]): number[] {
  const values: number[] = [];
  for (const row of range) {
    for (const value of row) {
      values.push(value);
    }
  }
  return values;
}

function cellCount(range: number[][]): number {
  let count = 0;
  for (const row of range) {
    count += row.length;
  }
  return count;
}

/** Finite, whole, and inside the wrapper's alternative table, before the module call. */
function requireAlternative(value: number): number {
  return option(value, ALTERNATIVES, "alternative");
}

/** The wrapper allocates scratch; Excel still checks the Rust caller's required size. */
function requireScratch(xCount: number, scratch: number[][]): void {
  workspace(xCount * 3, scratch);
}

function row(result: TestResult): number[][] {
  return [[result.statistic, result.p_value]];
}

/** Pearson's coefficient and its Student-t p-value with n - 2 degrees of freedom.
 * @customfunction PEARSON_TEST
 * @param x Sample values in the data unit. At least three finite values.
 * @param y Sample values in the data unit. Equal length to x. At least three finite values.
 * @param alternative Alternative, unitless: 0 two-sided, 1 less, 2 greater.
 * @returns One row: statistic (unitless correlation), p_value (unitless).
 */
export function pearsonTest(x: number[][], y: number[][], alternative: number): number[][] {
  const xs = cells(x);
  const ys = cells(y);
  const code = requireAlternative(alternative);
  return call((): number[][] => row(engine().f64.pearsonTest(xs, ys, code)));
}

/** Spearman's coefficient and its asymptotic Student-t p-value with n - 2 degrees of freedom.
 * @customfunction SPEARMAN_TEST
 * @param x Sample values in the data unit. At least three finite values.
 * @param y Sample values in the data unit. Equal length to x. At least three finite values.
 * @param alternative Alternative, unitless: 0 two-sided, 1 less, 2 greater.
 * @param scratch Workspace, unitless, at least 3 * x.length cells. Inputs stay unchanged.
 * @returns One row: statistic (unitless rank correlation), p_value (unitless).
 */
export function spearmanTest(
  x: number[][],
  y: number[][],
  alternative: number,
  scratch: number[][],
): number[][] {
  const xs = cells(x);
  const ys = cells(y);
  const code = requireAlternative(alternative);
  requireScratch(xs.length, scratch);
  return call((): number[][] => row(engine().f64.spearmanTest(xs, ys, code)));
}

/** Pearson's r from corrected two-pass means, clamped to [-1, 1].
 * @customfunction PEARSON
 * @param x Sample values in the data unit. At least two finite values.
 * @param y Sample values in the data unit. Equal length to x. At least two finite values.
 * @returns Correlation, unitless, in [-1, 1].
 */
export function pearson(x: number[][], y: number[][]): number {
  const xs = cells(x);
  const ys = cells(y);
  return call((): number => engine().f64.pearson(xs, ys));
}

/** Spearman's rho: Pearson correlation of tie-averaged ranks.
 * @customfunction SPEARMAN
 * @param x Sample values in the data unit. At least two finite values.
 * @param y Sample values in the data unit. Equal length to x. At least two finite values.
 * @param scratch Workspace, unitless, at least 3 * x.length cells. Inputs stay unchanged.
 * @returns Rank correlation, unitless, in [-1, 1].
 */
export function spearman(x: number[][], y: number[][], scratch: number[][]): number {
  const xs = cells(x);
  const ys = cells(y);
  requireScratch(xs.length, scratch);
  return call((): number => engine().f64.spearman(xs, ys));
}

const BIASES = Object.freeze(["biased", "corrected"]);
const METHODS = Object.freeze(["exact", "asymptotic"]);
const FLAGS = Object.freeze(["false", "true"]);
function option(value: number, names: readonly string[], name: string): number {
  if (!Number.isInteger(value) || value < 0 || value >= names.length) {
    throw new StatsError(STATUS.INVALID_INPUT, "invalid_input", name, `codes: ${names.join(", ")}`);
  }
  return value;
}
function workspace(need: number, scratch: number[][], name = "scratch"): void {
  if (!Number.isSafeInteger(need) || cellCount(scratch) < need) {
    throw new StatsError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      name,
      `needs ${String(need)} cells`,
    );
  }
}
function tableCounts(table: number[][]): Table {
  const values = cells(table);
  if (
    table.length !== 2 ||
    table.some((r: number[]): boolean => r.length !== 2) ||
    values.some((v: number): boolean => !Number.isSafeInteger(v) || v < 0)
  ) {
    throw new StatsError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      "table",
      "needs 2 by 2 nonnegative safe integer counts",
    );
  }
  return [
    [values[0] ?? 0, values[1] ?? 0],
    [values[2] ?? 0, values[3] ?? 0],
  ];
}
/** Kendall's tau-b from concordant and discordant pairs.
 * @customfunction KENDALL_TAU_B
 * @param x Sample values in the data unit; at least two finite values.
 * @param y Sample values in the data unit; finite, same length as x.
 * @returns Correlation, unitless, in [-1, 1].
 */
export function kendallTauB(x: number[][], y: number[][]): number {
  return call((): number => engine().f64.kendallTauB(cells(x), cells(y)));
}
/** Kendall's tau-b using merge-sort inversion counts.
 * @customfunction KENDALL_TAU_B_MERGE
 * @param x Sample values in the data unit; at least two finite values.
 * @param y Sample values in the data unit; finite, same length as x.
 * @param scratch Workspace, unitless; at least 3 * x.length cells.
 * @returns Correlation, unitless, in [-1, 1].
 */
export function kendallTauBMerge(x: number[][], y: number[][], scratch: number[][]): number {
  return call((): number => {
    requireScratch(cellCount(x), scratch);
    return engine().f64.kendallTauBMerge(cells(x), cells(y));
  });
}
/** Fisher's exact test with the sample odds ratio.
 * @customfunction FISHER_EXACT
 * @param table 2 by 2 nonnegative integer counts; total below 2^53.
 * @param alternative Unitless code: 0 two-sided, 1 less, 2 greater.
 * @returns One row: statistic (unitless odds ratio), p_value (unitless).
 */
export function fisherExact(table: number[][], alternative: number): number[][] {
  return call((): number[][] =>
    row(engine().f64.fisherExact(tableCounts(table), requireAlternative(alternative))),
  );
}
/** Conditional maximum likelihood odds ratio with fixed margins.
 * @customfunction FISHER_CONDITIONAL_ODDS_RATIO
 * @param table 2 by 2 nonnegative integer counts; total below 2^53.
 * @returns Odds ratio, unitless; endpoints zero or infinity, zero margin NaN.
 */
export function fisherConditionalOddsRatio(table: number[][]): number {
  return call((): number => engine().f64.fisherConditionalOddsRatio(tableCounts(table)));
}
/** Exact conditional confidence interval for the odds ratio.
 * @customfunction FISHER_ODDS_RATIO_INTERVAL
 * @param table 2 by 2 nonnegative integer counts; total below 2^53.
 * @param confidence Unitless confidence, finite and strictly between zero and one.
 * @param alternative Unitless code: 0 two-sided, 1 less, 2 greater.
 * @returns One row: lower, upper (unitless odds ratios).
 */
export function fisherOddsRatioInterval(
  table: number[][],
  confidence: number,
  alternative: number,
): number[][] {
  return call((): number[][] => {
    const r = engine().f64.fisherOddsRatioInterval(
      tableCounts(table),
      confidence,
      requireAlternative(alternative),
    );
    return [[r.lower, r.upper]];
  });
}
/** Mann-Whitney U test for two independent samples.
 * @customfunction MANN_WHITNEY
 * @param x Sample values in the data unit; nonempty and finite.
 * @param y Sample values in the data unit; nonempty and finite.
 * @param alternative Unitless code: 0 two-sided, 1 less, 2 greater.
 * @param method Unitless code: 0 exact (no pooled ties, C(m+n,m) <= 2^51), 1 asymptotic.
 * @param continuity Unitless flag: 0 false, 1 true; ignored for exact probabilities.
 * @param scratch Workspace, unitless; at least m+n cells, exact also floor(m*n/2)+1.
 * @returns One row: statistic (unitless U of x), p_value (unitless).
 */
export function mannWhitney(
  x: number[][],
  y: number[][],
  alternative: number,
  method: number,
  continuity: number,
  scratch: number[][],
): number[][] {
  return call((): number[][] => {
    const m = cellCount(x),
      n = cellCount(y);
    const code = option(method, METHODS, "method");
    workspace(code === 0 ? Math.max(m + n, Math.floor((m * n) / 2) + 1) : m + n, scratch);
    return row(
      engine().f64.mannWhitney(
        cells(x),
        cells(y),
        requireAlternative(alternative),
        code,
        option(continuity, FLAGS, "continuity"),
      ),
    );
  });
}
/** Corrected two-pass arithmetic mean.
 * @customfunction MEAN
 * @param data Finite values in the data unit; nonempty.
 * @returns Mean in the data unit.
 */
export function mean(data: number[][]): number {
  return call((): number => engine().f64.mean(cells(data)));
}
/** Variance with biased or corrected denominator.
 * @customfunction VARIANCE
 * @param data Finite values in the data unit; at least one value, corrected two.
 * @param bias Unitless code: 0 biased, 1 corrected.
 * @returns Variance in squared data units.
 */
export function variance(data: number[][], bias: number): number {
  return call((): number => engine().f64.variance(cells(data), option(bias, BIASES, "bias")));
}
/** Skewness from scaled deviations.
 * @customfunction SKEWNESS
 * @param data Finite values in the data unit; at least one value, corrected three.
 * @param bias Unitless code: 0 biased, 1 corrected.
 * @returns Skewness, unitless.
 */
export function skewness(data: number[][], bias: number): number {
  return call((): number => engine().f64.skewness(cells(data), option(bias, BIASES, "bias")));
}
/** Excess kurtosis from scaled deviations.
 * @customfunction KURTOSIS
 * @param data Finite values in the data unit; at least one value, corrected four.
 * @param bias Unitless code: 0 biased, 1 corrected.
 * @returns Excess kurtosis, unitless.
 */
export function kurtosis(data: number[][], bias: number): number {
  return call((): number => engine().f64.kurtosis(cells(data), option(bias, BIASES, "bias")));
}
/** Corrected two-pass weighted mean.
 * @customfunction WEIGHTED_MEAN
 * @param data Nonempty finite values in the data unit.
 * @param weights Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed.
 * @returns Mean in the data unit.
 */
export function weightedMean(data: number[][], weights: number[][]): number {
  return call((): number => engine().f64.weightedMean(cells(data), cells(weights)));
}
/** Biased weighted variance, denominator sum of weights.
 * @customfunction WEIGHTED_VARIANCE
 * @param data Nonempty finite values in the data unit.
 * @param weights Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed.
 * @returns Variance in squared data units.
 */
export function weightedVariance(data: number[][], weights: number[][]): number {
  return call((): number => engine().f64.weightedVariance(cells(data), cells(weights)));
}
/** Frequency-weight corrected variance, denominator sum of weights minus one.
 * @customfunction WEIGHTED_VARIANCE_FREQUENCY
 * @param data Nonempty finite values in the data unit.
 * @param weights Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed.
 * @returns Variance in squared data units; requires weight sum above one.
 */
export function weightedVarianceFrequency(data: number[][], weights: number[][]): number {
  return call((): number => engine().f64.weightedVarianceFrequency(cells(data), cells(weights)));
}
/** Reliability-weight corrected variance.
 * @customfunction WEIGHTED_VARIANCE_RELIABILITY
 * @param data Nonempty finite values in the data unit.
 * @param weights Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed.
 * @returns Variance in squared data units; requires positive corrected denominator.
 */
export function weightedVarianceReliability(data: number[][], weights: number[][]): number {
  return call((): number => engine().f64.weightedVarianceReliability(cells(data), cells(weights)));
}
/** Sorts a copy ascending in IEEE total order, negative zero before positive zero.
 * @customfunction SORT_VALUES
 * @param data Finite values in the data unit; empty is allowed.
 * @returns Sorted values as a column in the data unit.
 */
export function sortValues(data: number[][]): number[][] {
  return call((): number[][] =>
    engine()
      .f64.sortValues(cells(data))
      .map((v: number): number[] => [v]),
  );
}
/** Median, using the midpoint for even lengths.
 * @customfunction MEDIAN
 * @param data Nonempty finite values in the data unit.
 * @returns Median in the data unit.
 */
export function median(data: number[][]): number {
  return call((): number => engine().f64.median(cells(data)));
}

const TIES = Object.freeze(["average", "min", "max", "dense", "ordinal"]);
const QUANTILES = Object.freeze(
  (
    "inverted_cdf averaged_inverted_cdf closest_observation interpolated_inverted_cdf " +
    "hazen weibull linear median_unbiased normal_unbiased"
  ).split(" "),
);
const ZEROS = Object.freeze(["wilcox", "pratt", "zsplit"]);
/** Ranks with the selected tie rule, in input order.
 * @customfunction RANK
 * @param data Nonempty finite values in the data unit.
 * @param method Unitless code: 0 average, 1 min, 2 max, 3 dense, 4 ordinal.
 * @param order Workspace, unitless; at least data.length cells.
 * @param out Output workspace, unitless; at least data.length cells.
 * @returns Ranks as a column, unitless, starting at one.
 */
export function rank(
  data: number[][],
  method: number,
  order: number[][],
  out: number[][],
): number[][] {
  return call((): number[][] => {
    workspace(cellCount(data), order, "order");
    workspace(cellCount(data), out, "out");
    return engine()
      .f64.rank(cells(data), option(method, TIES, "method"))
      .map((v: number): number[] => [v]);
  });
}
/** Mean after removing the exact floor of n * proportion from each end.
 * @customfunction TRIMMED_MEAN
 * @param data Nonempty finite values in the data unit.
 * @param proportion Unitless finite cut proportion in [0, 0.5).
 * @returns Mean in the data unit.
 */
export function trimmedMean(data: number[][], proportion: number): number {
  return call((): number => engine().f64.trimmedMean(cells(data), proportion));
}
/** Mean with each tail replaced by its nearest retained value.
 * @customfunction WINSORIZED_MEAN
 * @param data Nonempty finite values in the data unit.
 * @param proportion Unitless finite cut proportion in [0, 0.5).
 * @returns Mean in the data unit.
 */
export function winsorizedMean(data: number[][], proportion: number): number {
  return call((): number => engine().f64.winsorizedMean(cells(data), proportion));
}
/** Median of the Walsh averages, including each value paired with itself.
 * @customfunction HODGES_LEHMANN
 * @param data Nonempty finite values in the data unit.
 * @param scratch Workspace, unitless; at least n * (n + 1) / 2 cells, n = data.length.
 * @returns Location in the data unit.
 */
export function hodgesLehmann(data: number[][], scratch: number[][]): number {
  return call((): number => {
    const n = cellCount(data);
    workspace((n * (n + 1)) / 2, scratch);
    return engine().f64.hodgesLehmann(cells(data));
  });
}
/** Median of all pairwise differences x minus y.
 * @customfunction HODGES_LEHMANN_SHIFT
 * @param x Nonempty finite values in the data unit.
 * @param y Nonempty finite values in the data unit.
 * @param scratch Workspace, unitless; at least x.length * y.length cells.
 * @returns Shift in the data unit, positive when x lies above y.
 */
export function hodgesLehmannShift(x: number[][], y: number[][], scratch: number[][]): number {
  return call((): number => {
    workspace(cellCount(x) * cellCount(y), scratch);
    return engine().f64.hodgesLehmannShift(cells(x), cells(y));
  });
}
/** Sample quantile using the selected type.
 * @customfunction QUANTILE
 * @param data Nonempty finite values in the data unit.
 * @param p Unitless finite probability in [0, 1].
 * @param kind Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9).
 * @returns Quantile in the data unit.
 */
export function quantile(data: number[][], p: number, kind: number): number {
  return call((): number => engine().f64.quantile(cells(data), p, option(kind, QUANTILES, "kind")));
}
/** Sample quantile of ascending data using the selected type.
 * @customfunction QUANTILE_SORTED
 * @param sorted Nonempty finite values in ascending order, in the data unit.
 * @param p Unitless finite probability in [0, 1].
 * @param kind Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9).
 * @returns Quantile in the data unit.
 */
export function quantileSorted(sorted: number[][], p: number, kind: number): number {
  return call((): number =>
    engine().f64.quantileSorted(cells(sorted), p, option(kind, QUANTILES, "kind")),
  );
}
/** Difference between the three-quarter and one-quarter quantiles.
 * @customfunction IQR
 * @param data Nonempty finite values in the data unit.
 * @param kind Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9).
 * @returns Interquartile range in the data unit.
 */
export function iqr(data: number[][], kind: number): number {
  return call((): number => engine().f64.iqr(cells(data), option(kind, QUANTILES, "kind")));
}
/** Inverted weighted CDF quantile.
 * @customfunction WEIGHTED_QUANTILE
 * @param data Nonempty finite values in the data unit.
 * @param weights Unitless finite nonnegative weights, matching data length; positive finite sum.
 * @param p Unitless finite probability in [0, 1].
 * @returns Quantile in the data unit.
 */
export function weightedQuantile(data: number[][], weights: number[][], p: number): number {
  return call((): number => engine().f64.weightedQuantile(cells(data), cells(weights), p));
}
/** Inverted weighted CDF quantile of ascending data.
 * @customfunction WEIGHTED_QUANTILE_SORTED
 * @param sorted Nonempty finite values in ascending order, in the data unit.
 * @param weights Unitless finite nonnegative weights, matching sorted length; positive finite sum.
 * @param p Unitless finite probability in [0, 1].
 * @returns Quantile in the data unit.
 */
export function weightedQuantileSorted(sorted: number[][], weights: number[][], p: number): number {
  return call((): number => engine().f64.weightedQuantileSorted(cells(sorted), cells(weights), p));
}
/** Weighted median by the inverted CDF at probability one-half.
 * @customfunction WEIGHTED_MEDIAN
 * @param data Nonempty finite values in the data unit.
 * @param weights Unitless finite nonnegative weights, matching data length; positive finite sum.
 * @returns Median in the data unit.
 */
export function weightedMedian(data: number[][], weights: number[][]): number {
  return call((): number => engine().f64.weightedMedian(cells(data), cells(weights)));
}
/** Median absolute deviation from the median.
 * @customfunction MAD
 * @param data Nonempty finite values in the data unit.
 * @param scratch Workspace, unitless; at least data.length cells.
 * @returns Deviation in the data unit.
 */
export function mad(data: number[][], scratch: number[][]): number {
  return call((): number => {
    workspace(cellCount(data), scratch);
    return engine().f64.mad(cells(data));
  });
}
/** Normal-consistent median absolute deviation.
 * @customfunction MAD_NORMAL
 * @param data Nonempty finite values in the data unit.
 * @param scratch Workspace, unitless; at least data.length cells.
 * @returns Scale in the data unit.
 */
export function madNormal(data: number[][], scratch: number[][]): number {
  return call((): number => {
    workspace(cellCount(data), scratch);
    return engine().f64.madNormal(cells(data));
  });
}
/** Sn scale with the asymptotic normal constant and no small-sample correction.
 * @customfunction SN
 * @param data At least two finite values in the data unit.
 * @param scratch Workspace, unitless; at least 2 * data.length cells.
 * @returns Scale in the data unit.
 */
export function sn(data: number[][], scratch: number[][]): number {
  return call((): number => {
    workspace(2 * cellCount(data), scratch);
    return engine().f64.sn(cells(data));
  });
}
/** Qn scale with the asymptotic normal constant and no small-sample correction.
 * @customfunction QN
 * @param data At least two finite values in the data unit.
 * @param scratch Workspace, unitless; at least n * (n - 1) / 2 cells, n = data.length.
 * @returns Scale in the data unit.
 */
export function qn(data: number[][], scratch: number[][]): number {
  return call((): number => {
    const n = cellCount(data);
    workspace((n * (n - 1)) / 2, scratch);
    return engine().f64.qn(cells(data));
  });
}
/** Wilcoxon signed-rank test, reporting the positive rank sum for every alternative.
 * @customfunction WILCOXON
 * @param data Nonempty finite paired differences in the data unit.
 * @param zero Unitless code: 0 wilcox, 1 pratt, 2 zsplit.
 * @param alternative Unitless code: 0 two-sided, 1 less, 2 greater.
 * @param method Unitless code: 0 exact (no ranked zeros or tied magnitudes, r < 53), 1 asymptotic.
 * @param continuity Unitless code: 0 false, 1 true; applies to the approximation.
 * @param scratch Workspace, unitless; at least n cells, exact also floor(r * (r + 1) / 4) + 1; r excludes zeros only for wilcox.
 * @returns One row: statistic (unitless positive rank sum), p_value (unitless).
 */
export function wilcoxon(
  data: number[][],
  zero: number,
  alternative: number,
  method: number,
  continuity: number,
  scratch: number[][],
): number[][] {
  return call((): number[][] => {
    const xs = cells(data);
    const z = option(zero, ZEROS, "zero");
    const m = option(method, METHODS, "method");
    const r = z === 0 ? xs.filter((v: number): boolean => v !== 0).length : xs.length;
    workspace(
      m === 0 ? Math.max(xs.length, Math.floor((r * (r + 1)) / 4) + 1) : xs.length,
      scratch,
    );
    return row(
      engine().f64.wilcoxon(
        xs,
        z,
        requireAlternative(alternative),
        m,
        option(continuity, FLAGS, "continuity"),
      ),
    );
  });
}

/** Tail probability of the Kolmogorov limit law.
 * @customfunction KOLMOGOROV_SF
 * @param x Scaled distance, unitless. Zero or more and finite.
 * @returns The unitless tail probability, 0 to 1.
 */
export function kolmogorovSf(
  x: number,
): number {
  return call((): number => engine().f64.kolmogorovSf(x));
}

/** Tail probability of the Kuiper limit law.
 * @customfunction KUIPER_SF
 * @param x Scaled distance, unitless. Zero or more and finite.
 * @returns The unitless tail probability, 0 to 1.
 */
export function kuiperSf(
  x: number,
): number {
  return call((): number => engine().f64.kuiperSf(x));
}

/** Exact tail probability of the one-sample Kolmogorov distance for a sample of n values.
 * @customfunction KOLMOGOROV_EXACT_SF
 * @param n Sample size, unitless. A whole number, 1 or more.
 * @param d Largest gap, unitless, 0 to 1.
 * @returns The unitless tail probability, 0 to 1.
 */
export function kolmogorovExactSf(
  n: number,
  d: number,
): number {
  return call((): number => engine().f64.kolmogorovExactSf(n, d));
}

/** Kolmogorov-Smirnov test of one sample against a fixed model.
 * @customfunction KS_ONE_SAMPLE
 * @param cdf_values Model distribution function values, unitless, 0 to 1. At least one value.
 * @param method Method, unitless: 0 exact, 1 asymptotic.
 * @returns One row: statistic (unitless D), p_value (unitless).
 */
export function ksOneSample(
  cdf_values: number[][],
  method: number,
): number[][] {
  call((): void => {
    option(method, ["exact", "asymptotic"], "method");
  });
  return call((): number[][] => row(engine().f64.ksOneSample(cells(cdf_values), method)));
}

/** Kolmogorov-Smirnov test of two independent samples.
 * @customfunction KS_TWO_SAMPLE
 * @param x Sample values in the data unit. Nonempty and finite.
 * @param y Sample values in the data unit. Nonempty and finite.
 * @param method Method, unitless: 0 exact, 1 asymptotic.
 * @returns One row: statistic (unitless D), p_value (unitless).
 */
export function ksTwoSample(
  x: number[][],
  y: number[][],
  method: number,
): number[][] {
  call((): void => {
    option(method, ["exact", "asymptotic"], "method");
  });
  return call((): number[][] => row(engine().f64.ksTwoSample(cells(x), cells(y), method)));
}

/** Kuiper test of one sample against a fixed model.
 * @customfunction KUIPER_ONE_SAMPLE
 * @param cdf_values Model distribution function values, unitless, 0 to 1. At least one value.
 * @returns One row: statistic (unitless V), p_value (unitless).
 */
export function kuiperOneSample(
  cdf_values: number[][],
): number[][] {
  return call((): number[][] => row(engine().f64.kuiperOneSample(cells(cdf_values))));
}

/** Kuiper test of two independent samples.
 * @customfunction KUIPER_TWO_SAMPLE
 * @param x Sample values in the data unit. Nonempty and finite.
 * @param y Sample values in the data unit. Nonempty and finite.
 * @returns One row: statistic (unitless V), p_value (unitless).
 */
export function kuiperTwoSample(
  x: number[][],
  y: number[][],
): number[][] {
  return call((): number[][] => row(engine().f64.kuiperTwoSample(cells(x), cells(y))));
}

/** Tail probability of the Anderson-Darling limit law.
 * @customfunction ANDERSON_DARLING_SF
 * @param x Statistic value, unitless. Finite.
 * @param copies Number of copies of the limit law, unitless. A whole number, 1 to 1000.
 * @returns The unitless tail probability, 0 to 1.
 */
export function andersonDarlingSf(
  x: number,
  copies: number,
): number {
  return call((): number => engine().f64.andersonDarlingSf(x, copies));
}

/** Tail probability of the Anderson-Darling limit law with a chosen contour position.
 * @customfunction ANDERSON_DARLING_SF_AT
 * @param x Statistic value, unitless. Finite.
 * @param copies Number of copies of the limit law, unitless. A whole number, 1 to 1000.
 * @param c Position of the integration contour, unitless, between 0 and 1.
 * @returns The unitless tail probability, 0 to 1.
 */
export function andersonDarlingSfAt(
  x: number,
  copies: number,
  c: number,
): number {
  return call((): number => engine().f64.andersonDarlingSfAt(x, copies, c));
}

/** Anderson-Darling test of one sample against a fixed model.
 * @customfunction ANDERSON_DARLING_ONE_SAMPLE
 * @param cdf_values Model distribution function values, unitless, strictly between 0 and 1. At least one value.
 * @returns One row: statistic (unitless A2), p_value (unitless).
 */
export function andersonDarlingOneSample(
  cdf_values: number[][],
): number[][] {
  return call((): number[][] => row(engine().f64.andersonDarlingOneSample(cells(cdf_values))));
}

/** Anderson-Darling test of k samples.
 * @customfunction ANDERSON_DARLING_K_SAMPLE
 * @param data All samples one after the other, in the data unit. Finite.
 * @param sizes Size of each sample, unitless whole numbers; at least two samples; the sizes add up to the count of data.
 * @returns One row: statistic, mean, variance, p_value (all unitless).
 */
export function andersonDarlingKSample(
  data: number[][],
  sizes: number[][],
): number[][] {
  return call((): number[][] => {
    const r = engine().f64.andersonDarlingKSample(cells(data), cells(sizes));
    return [[r.statistic, r.mean, r.variance, r.p_value]];
  });
}

/** Kaplan-Meier estimate of the distribution function for data with limits.
 * @customfunction KAPLAN_MEIER
 * @param values Measured values in the data unit. Finite.
 * @param detected One flag for each value: 1 if the value was measured, 0 if it is a limit.
 * @param censoring Side of the limits, unitless: 0 right, 1 left.
 * @returns First row: steps, below_first, below_first_variance. Then one row for each step: value, cdf, variance.
 */
export function kaplanMeier(
  values: number[][],
  detected: number[][],
  censoring: number,
): number[][] {
  call((): void => {
    option(censoring, CENSORING, "censoring");
  });
  return call((): number[][] => {
    const r = engine().f64.kaplanMeier(cells(values), cells(detected), censoring);
    const rows = [[r.steps, r.below_first, r.below_first_variance]];
    for (let i = 0; i < r.steps; i++) rows.push([r.values[i] ?? 0, r.cdf[i] ?? 0, r.variance[i] ?? 0]);
    return rows;
  });
}

/** Estimate of the distribution function at a point, from the steps of KAPLAN_MEIER.
 * @customfunction KAPLAN_MEIER_AT
 * @param t Point in the data unit.
 * @param steps_values Step values from KAPLAN_MEIER, in the data unit, increasing.
 * @param steps_cdf Step estimates from KAPLAN_MEIER, unitless. One for each step value.
 * @param below_first Estimate below the first step, unitless.
 * @returns The unitless estimate, 0 to 1.
 */
export function kaplanMeierAt(
  t: number,
  steps_values: number[][],
  steps_cdf: number[][],
  below_first: number,
): number {
  return call((): number => engine().f64.kaplanMeierAt(t, cells(steps_values), cells(steps_cdf), below_first));
}

/** Quantile of the Kaplan-Meier estimate, from the steps of KAPLAN_MEIER.
 * @customfunction KAPLAN_MEIER_QUANTILE
 * @param p Probability, unitless, 0 to 1.
 * @param steps_values Step values from KAPLAN_MEIER, in the data unit, increasing.
 * @param steps_cdf Step estimates from KAPLAN_MEIER, unitless. One for each step value.
 * @param below_first Estimate below the first step, unitless.
 * @returns The quantile in the data unit.
 */
export function kaplanMeierQuantile(
  p: number,
  steps_values: number[][],
  steps_cdf: number[][],
  below_first: number,
): number {
  return call((): number => engine().f64.kaplanMeierQuantile(p, cells(steps_values), cells(steps_cdf), below_first));
}

/** Mean of the Kaplan-Meier estimate for data with limits, with its variance.
 * @customfunction KAPLAN_MEIER_MEAN
 * @param values Measured values in the data unit. Finite.
 * @param detected One flag for each value: 1 if the value was measured, 0 if it is a limit.
 * @param censoring Side of the limits, unitless: 0 right, 1 left.
 * @returns One row: mean (data unit), variance (data unit squared), restricted (1 if the mean is restricted to the largest value, else 0).
 */
export function kaplanMeierMean(
  values: number[][],
  detected: number[][],
  censoring: number,
): number[][] {
  call((): void => {
    option(censoring, CENSORING, "censoring");
  });
  return call((): number[][] => {
    const r = engine().f64.kaplanMeierMean(cells(values), cells(detected), censoring);
    return [[r.mean, r.variance, r.restricted ? 1 : 0]];
  });
}

/** Confidence interval of a Kaplan-Meier estimate.
 * @customfunction KAPLAN_MEIER_INTERVAL
 * @param cdf Estimate, unitless, 0 to 1.
 * @param variance Variance of the estimate, unitless, 0 or more.
 * @param censoring Side of the limits, unitless: 0 right, 1 left.
 * @param level Confidence level, unitless, between 0 and 1.
 * @returns One row: low, high (unitless).
 */
export function kaplanMeierInterval(
  cdf: number,
  variance: number,
  censoring: number,
  level: number,
): number[][] {
  call((): void => {
    option(censoring, CENSORING, "censoring");
  });
  return call((): number[][] => {
    const r = engine().f64.kaplanMeierInterval(cdf, variance, censoring, level);
    return [[r.low, r.high]];
  });
}

/** Log-rank or Gehan test of two samples with limits.
 * @customfunction LOGRANK_TEST
 * @param x First sample in the data unit. Finite.
 * @param x_detected One flag for each value of x: 1 measured, 0 limit.
 * @param y Second sample in the data unit. Finite.
 * @param y_detected One flag for each value of y: 1 measured, 0 limit.
 * @param censoring Side of the limits, unitless: 0 right, 1 left.
 * @param weight Weight, unitless: 0 log-rank, 1 Gehan.
 * @param alternative Alternative, unitless: 0 two-sided, 1 less, 2 greater.
 * @returns One row: score, variance, statistic, p_value (all unitless).
 */
export function logrankTest(
  x: number[][],
  x_detected: number[][],
  y: number[][],
  y_detected: number[][],
  censoring: number,
  weight: number,
  alternative: number,
): number[][] {
  call((): void => {
    option(censoring, CENSORING, "censoring");
    option(weight, ["logrank", "gehan"], "weight");
    option(alternative, ALTERNATIVES, "alternative");
  });
  return call((): number[][] => {
    const r = engine().f64.logrankTest(cells(x), cells(x_detected), cells(y), cells(y_detected), censoring, weight, alternative);
    return [[r.score, r.variance, r.statistic, r.p_value]];
  });
}

/** Association of two variables with limits (generalized Kendall).
 * @customfunction GENERALIZED_KENDALL
 * @param x First variable in the data unit. Finite.
 * @param x_detected One flag for each value of x: 1 measured, 0 limit.
 * @param x_censoring Side of the limits of x, unitless: 0 right, 1 left.
 * @param y Second variable in the data unit. Finite. Same length as x.
 * @param y_detected One flag for each value of y: 1 measured, 0 limit.
 * @param y_censoring Side of the limits of y, unitless: 0 right, 1 left.
 * @param alternative Alternative, unitless: 0 two-sided, 1 less, 2 greater.
 * @returns One row: tau, score, variance, statistic, p_value (all unitless).
 */
export function generalizedKendall(
  x: number[][],
  x_detected: number[][],
  x_censoring: number,
  y: number[][],
  y_detected: number[][],
  y_censoring: number,
  alternative: number,
): number[][] {
  call((): void => {
    option(x_censoring, CENSORING, "x_censoring");
    option(y_censoring, CENSORING, "y_censoring");
    option(alternative, ALTERNATIVES, "alternative");
  });
  return call((): number[][] => {
    const r = engine().f64.generalizedKendall(cells(x), cells(x_detected), x_censoring, cells(y), cells(y_detected), y_censoring, alternative);
    return [[r.tau, r.score, r.variance, r.statistic, r.p_value]];
  });
}

// Names of the variances codes: 0 pooled, 1 welch.
const VARIANCES: readonly string[] = Object.freeze(["pooled", "welch"]);

// One row: ratio, df, t_quantile, lower, upper, up_to, from, status. A limit that does not exist is
// the #N/A error in its cell, and the last cell names the status.
function ratioRow(r: RatioOfMeansResult): number[][] {
  const cell = (value: number | null): number => value ?? (absent() as unknown as number);
  return [[r.ratio, r.df, r.t_quantile, cell(r.lower), cell(r.upper), cell(r.up_to), cell(r.from), r.status as unknown as number]];
}

/** Limits of the ratio of two sample means, from raw samples (Fieller set).
 * @customfunction RATIO_OF_MEANS
 * @param x First sample in the data unit U. At least two finite values.
 * @param y Second sample in the data unit V. At least two finite values.
 * @param variances Variances, unitless: 0 pooled, 1 welch.
 * @param confidence Confidence level, unitless, between 0 and 1.
 * @returns One row: ratio, df, t_quantile, lower, upper, up_to, from, status. A limit that does not exist is #N/A; status is bounded, outside, at_most, at_least or unlimited.
 */
export function ratioOfMeans(x: number[][], y: number[][], variances: number, confidence: number): number[][] {
  call((): void => {
    option(variances, VARIANCES, "variances");
  });
  return call((): number[][] => ratioRow(engine().f64.ratioOfMeans(cells(x), cells(y), variances, confidence)));
}

/** Limits of the ratio of two means, from means, standard deviations and counts (Fieller set).
 * @customfunction RATIO_OF_MEANS_FROM_SUMMARY
 * @param mean1 Mean of the first sample, in the data unit U.
 * @param sd1 Standard deviation of the first sample, in U, 0 or more.
 * @param n1 Count of the first sample, at least 2.
 * @param mean2 Mean of the second sample, in the data unit V. Not zero.
 * @param sd2 Standard deviation of the second sample, in V, 0 or more.
 * @param n2 Count of the second sample, at least 2.
 * @param variances Variances, unitless: 0 pooled, 1 welch.
 * @param confidence Confidence level, unitless, between 0 and 1.
 * @returns One row: ratio, df, t_quantile, lower, upper, up_to, from, status. A limit that does not exist is #N/A; status is bounded, outside, at_most, at_least or unlimited.
 */
export function ratioOfMeansFromSummary(
  mean1: number,
  sd1: number,
  n1: number,
  mean2: number,
  sd2: number,
  n2: number,
  variances: number,
  confidence: number,
): number[][] {
  call((): void => {
    option(variances, VARIANCES, "variances");
  });
  return call((): number[][] =>
    ratioRow(engine().f64.ratioOfMeansFromSummary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)),
  );
}

/** Limits of the ratio of two means of paired samples (Fieller set).
 * @customfunction RATIO_OF_MEANS_PAIRED
 * @param x First sample in the data unit U. At least two finite values.
 * @param y Second sample in the data unit V. Same length as x.
 * @param confidence Confidence level, unitless, between 0 and 1.
 * @returns One row: ratio, df, t_quantile, lower, upper, up_to, from, status. A limit that does not exist is #N/A; status is bounded, outside, at_most, at_least or unlimited.
 */
export function ratioOfMeansPaired(x: number[][], y: number[][], confidence: number): number[][] {
  return call((): number[][] => ratioRow(engine().f64.ratioOfMeansPaired(cells(x), cells(y), confidence)));
}

function fitRow(fit: { coef: number[]; se: number[]; r_squared: number; residual_sd: number; df: number }): number[] {
  return [...fit.coef, ...fit.se, fit.r_squared, fit.residual_sd, fit.df];
}

/** Sturges bin width in data units.
 * @customfunction BIN_WIDTH_STURGES
 * @param data Data values in the data unit.
 * @returns Value, in the unit named above.
 */
export function binWidthSturges(data: number[][]): number {
  return call((): number => engine().f64.binWidthSturges(cells(data)));
}

/** Scott bin width in data units.
 * @customfunction BIN_WIDTH_SCOTT
 * @param data Data values in the data unit.
 * @returns Value, in the unit named above.
 */
export function binWidthScott(data: number[][]): number {
  return call((): number => engine().f64.binWidthScott(cells(data)));
}

/** Freedman-Diaconis bin width in data units.
 * @customfunction BIN_WIDTH_FREEDMAN_DIACONIS
 * @param data Data values in the data unit.
 * @returns Value, in the unit named above.
 */
export function binWidthFreedmanDiaconis(data: number[][]): number {
  return call((): number => engine().f64.binWidthFreedmanDiaconis(cells(data)));
}

/** Scott kernel bandwidth in data units.
 * @customfunction BANDWIDTH_SCOTT
 * @param data Data values in the data unit.
 * @returns Value, in the unit named above.
 */
export function bandwidthScott(data: number[][]): number {
  return call((): number => engine().f64.bandwidthScott(cells(data)));
}

/** Silverman kernel bandwidth in data units.
 * @customfunction BANDWIDTH_SILVERMAN
 * @param data Data values in the data unit.
 * @returns Value, in the unit named above.
 */
export function bandwidthSilverman(data: number[][]): number {
  return call((): number => engine().f64.bandwidthSilverman(cells(data)));
}

/** Gaussian kernel density at one point, in 1 per data unit.
 * @customfunction KDE_GAUSSIAN
 * @param data Data values in the data unit.
 * @param bandwidth Kernel bandwidth in the data unit.
 * @param at Point in the data unit.
 * @returns Value, in the unit named above.
 */
export function kdeGaussian(data: number[][], bandwidth: number, at: number): number {
  return call((): number => engine().f64.kdeGaussian(cells(data), bandwidth, at));
}

/** Gaussian kernel cumulative distribution at one point, unitless.
 * @customfunction KDE_GAUSSIAN_CDF
 * @param data Data values in the data unit.
 * @param bandwidth Kernel bandwidth in the data unit.
 * @param at Point in the data unit.
 * @returns Value, in the unit named above.
 */
export function kdeGaussianCdf(data: number[][], bandwidth: number, at: number): number {
  return call((): number => engine().f64.kdeGaussianCdf(cells(data), bandwidth, at));
}

/** Biased autocovariance for lags 0 to max_lag. One row of max_lag + 1 values in squared data units.
 * @customfunction AUTOCOVARIANCE_BIASED
 * @param data Data values in the data unit.
 * @param maxLag Largest lag, unitless whole number.
 * @returns One row of numbers, in the order named above.
 */
export function autocovarianceBiased(data: number[][], maxLag: number): number[][] {
  return call((): number[][] => [engine().f64.autocovarianceBiased(cells(data), maxLag)]);
}

/** Unbiased autocovariance for lags 0 to max_lag. One row of max_lag + 1 values in squared data units.
 * @customfunction AUTOCOVARIANCE_UNBIASED
 * @param data Data values in the data unit.
 * @param maxLag Largest lag, unitless whole number.
 * @returns One row of numbers, in the order named above.
 */
export function autocovarianceUnbiased(data: number[][], maxLag: number): number[][] {
  return call((): number[][] => [engine().f64.autocovarianceUnbiased(cells(data), maxLag)]);
}

/** Biased autocorrelation for lags 0 to max_lag. One row of max_lag + 1 values, unitless.
 * @customfunction AUTOCORRELATION_BIASED
 * @param data Data values in the data unit.
 * @param maxLag Largest lag, unitless whole number.
 * @returns One row of numbers, in the order named above.
 */
export function autocorrelationBiased(data: number[][], maxLag: number): number[][] {
  return call((): number[][] => [engine().f64.autocorrelationBiased(cells(data), maxLag)]);
}

/** Unbiased autocorrelation for lags 0 to max_lag. One row of max_lag + 1 values, unitless.
 * @customfunction AUTOCORRELATION_UNBIASED
 * @param data Data values in the data unit.
 * @param maxLag Largest lag, unitless whole number.
 * @returns One row of numbers, in the order named above.
 */
export function autocorrelationUnbiased(data: number[][], maxLag: number): number[][] {
  return call((): number[][] => [engine().f64.autocorrelationUnbiased(cells(data), maxLag)]);
}

/** Ljung-Box statistic for lags 1 to max_lag. Unitless.
 * @customfunction LJUNG_BOX
 * @param data Data values in the data unit.
 * @param maxLag Largest lag, unitless whole number.
 * @returns Value, in the unit named above.
 */
export function ljungBox(data: number[][], maxLag: number): number {
  return call((): number => engine().f64.ljungBox(cells(data), maxLag));
}

/** Line fit of y on x. One row: slope, intercept, slope_se, intercept_se, covariance, r_squared, residual_sd, t_slope, p_slope, df.
 * @customfunction LINEAR_FIT
 * @param x Sample values in the data unit.
 * @param y Response values in the data unit. Equal length to x.
 * @returns One row of numbers, in the order named above.
 */
export function linearFit(x: number[][], y: number[][]): number[][] {
  return call((): number[][] => [Object.values(engine().f64.linearFit(cells(x), cells(y)))]);
}

/** Weighted line fit of y on x. One row: slope, intercept, slope_se, intercept_se, covariance, r_squared, residual_sd, t_slope, p_slope, df.
 * @customfunction LINEAR_FIT_WEIGHTED
 * @param x Sample values in the data unit.
 * @param y Response values in the data unit. Equal length to x.
 * @param weights Weights in weight units, one per value.
 * @returns One row of numbers, in the order named above.
 */
export function linearFitWeighted(x: number[][], y: number[][], weights: number[][]): number[][] {
  return call((): number[][] => [Object.values(engine().f64.linearFitWeighted(cells(x), cells(y), cells(weights)))]);
}

/** Line fit through the origin. One row: slope, slope_se, r_squared, residual_sd, t_slope, p_slope, df.
 * @customfunction LINEAR_FIT_ORIGIN
 * @param x Sample values in the data unit.
 * @param y Response values in the data unit. Equal length to x.
 * @returns One row of numbers, in the order named above.
 */
export function linearFitOrigin(x: number[][], y: number[][]): number[][] {
  return call((): number[][] => [Object.values(engine().f64.linearFitOrigin(cells(x), cells(y)))]);
}

/** Fit at one x with limits in y units. One row: estimate, conf_lower, conf_upper, pred_lower, pred_upper.
 * @customfunction LINEAR_BAND
 * @param x Sample values in the data unit.
 * @param y Response values in the data unit. Equal length to x.
 * @param at Point in the data unit.
 * @param level Confidence level, unitless, in (0,1).
 * @returns One row of numbers, in the order named above.
 */
export function linearBand(x: number[][], y: number[][], at: number, level: number): number[][] {
  return call((): number[][] => [Object.values(engine().f64.linearBand(cells(x), cells(y), at, level))]);
}

/** Polynomial fit in powers of x minus center. One row: degree + 1 coefficients, degree + 1 standard errors, r_squared, residual_sd, df.
 * @customfunction POLY_FIT
 * @param x Sample values in the data unit.
 * @param y Response values in the data unit. Equal length to x.
 * @param degree Polynomial degree, unitless whole number.
 * @param center Centre subtracted from x, in the x unit.
 * @returns One row of numbers, in the order named above.
 */
export function polyFit(x: number[][], y: number[][], degree: number, center: number): number[][] {
  return call((): number[][] => [fitRow(engine().f64.polyFit(cells(x), cells(y), degree, center))]);
}

/** Multiple linear fit; design has one column per term and one row per y. One row: coefficients, standard errors, r_squared, residual_sd, df.
 * @customfunction MULTI_FIT
 * @param design Design matrix: one column per term, one row per y value.
 * @param y Response values in the data unit. Equal length to x.
 * @returns One row of numbers, in the order named above.
 */
export function multiFit(design: number[][], y: number[][]): number[][] {
  return call((): number[][] => [fitRow(engine().f64.multiFit(cells(design), cells(y), design[0]?.length ?? 0))]);
}

/** Theil-Sen line. One row: slope, intercept, slope_lower, slope_upper.
 * @customfunction THEIL_SEN
 * @param x Sample values in the data unit.
 * @param y Response values in the data unit. Equal length to x.
 * @param level Confidence level, unitless, in (0,1).
 * @returns One row of numbers, in the order named above.
 */
export function theilSen(x: number[][], y: number[][], level: number): number[][] {
  return call((): number[][] => [Object.values(engine().f64.theilSen(cells(x), cells(y), level))]);
}

/** Counts per bin for the edges. One row of edges - 1 whole numbers.
 * @customfunction HISTOGRAM_COUNTS
 * @param data Data values in the data unit.
 * @param edges Increasing bin edges in the data unit.
 * @returns One row of numbers, in the order named above.
 */
export function histogramCounts(data: number[][], edges: number[][]): number[][] {
  return call((): number[][] => [engine().f64.histogramCounts(cells(data), cells(edges)).counts]);
}

/** Density per bin for the edges, in 1 per data unit. One row of edges - 1 values.
 * @customfunction HISTOGRAM_DENSITY
 * @param data Data values in the data unit.
 * @param edges Increasing bin edges in the data unit.
 * @returns One row of numbers, in the order named above.
 */
export function histogramDensity(data: number[][], edges: number[][]): number[][] {
  return call((): number[][] => [engine().f64.histogramDensity(cells(data), cells(edges))]);
}

/** Counts for bins equal bins from lo to hi. One row of bins whole numbers.
 * @customfunction HISTOGRAM_EQUAL_COUNTS
 * @param data Data values in the data unit.
 * @param lo Lower limit in the data unit.
 * @param hi Upper limit in the data unit.
 * @param bins Number of equal bins, unitless whole number.
 * @returns One row of numbers, in the order named above.
 */
export function histogramEqualCounts(data: number[][], lo: number, hi: number, bins: number): number[][] {
  return call((): number[][] => [engine().f64.histogramEqualCounts(cells(data), lo, hi, bins).counts]);
}

/** Density for bins equal bins from lo to hi, in 1 per data unit. One row of bins values.
 * @customfunction HISTOGRAM_EQUAL_DENSITY
 * @param data Data values in the data unit.
 * @param lo Lower limit in the data unit.
 * @param hi Upper limit in the data unit.
 * @param bins Number of equal bins, unitless whole number.
 * @returns One row of numbers, in the order named above.
 */
export function histogramEqualDensity(data: number[][], lo: number, hi: number, bins: number): number[][] {
  return call((): number[][] => [engine().f64.histogramEqualDensity(cells(data), lo, hi, bins)]);
}

/** Weight sum per bin for the edges, in weight units. One row of edges - 1 values.
 * @customfunction HISTOGRAM_WEIGHTED
 * @param data Data values in the data unit.
 * @param weights Weights in weight units, one per value.
 * @param edges Increasing bin edges in the data unit.
 * @returns One row of numbers, in the order named above.
 */
export function histogramWeighted(data: number[][], weights: number[][], edges: number[][]): number[][] {
  return call((): number[][] => [engine().f64.histogramWeighted(cells(data), cells(weights), cells(edges)).sums]);
}

/** Weighted density per bin for the edges, in 1 per data unit. One row of edges - 1 values.
 * @customfunction HISTOGRAM_WEIGHTED_DENSITY
 * @param data Data values in the data unit.
 * @param weights Weights in weight units, one per value.
 * @param edges Increasing bin edges in the data unit.
 * @returns One row of numbers, in the order named above.
 */
export function histogramWeightedDensity(data: number[][], weights: number[][], edges: number[][]): number[][] {
  return call((): number[][] => [engine().f64.histogramWeightedDensity(cells(data), cells(weights), cells(edges))]);
}

/** Names of the p-value adjustment codes: 0 to 6. */
const ADJUST_METHODS: readonly string[] = Object.freeze([
  "bonferroni",
  "sidak",
  "holm",
  "holm_sidak",
  "hochberg",
  "benjamini_hochberg",
  "benjamini_yekutieli",
]);

/** The shape of a table range as rows and columns; every row must have the same length. */
function tableShape(table: number[][]): { rows: number; cols: number } {
  const cols = table[0]?.length ?? 0;
  if (table.some((r: number[]): boolean => r.length !== cols)) {
    throw new StatsError(STATUS.INVALID_INPUT, "invalid_input", "table", "rows have different lengths");
  }
  return { rows: table.length, cols };
}

/** Cut a flat list into rows of the shape of a range. */
function reshape(values: readonly number[], rows: number, cols: number): number[][] {
  const out: number[][] = [];
  for (let i = 0; i < rows; i++) out.push(values.slice(i * cols, (i + 1) * cols));
  return out;
}

function categorical(r: { statistic: number; df: number; p_value: number; min_expected: number }): number[][] {
  return [[r.statistic, r.df, r.p_value, r.min_expected]];
}

/** Chi-square test of independence of the rows and columns of a table of counts.
 * @customfunction CHI_SQUARE_INDEPENDENCE
 * @param table Counts, one range with a row for each group and a column for each class. Whole numbers, each row and column sum above 0.
 * @param yates Continuity correction, unitless: 1 applies it (2 by 2 table only), 0 does not.
 * @returns One row: statistic, df, p_value, min_expected (all unitless).
 */
export function chiSquareIndependence(table: number[][], yates: number): number[][] {
  const { rows, cols } = tableShape(table);
  return call((): number[][] => categorical(engine().f64.chiSquareIndependence(cells(table), rows, cols, yates)));
}

/** Counts that a table would hold if its rows and columns were independent.
 * @customfunction EXPECTED_COUNTS
 * @param table Counts, one range with a row for each group and a column for each class. Whole numbers.
 * @returns An array of the same shape as table, in the unit of the counts.
 */
export function expectedCounts(table: number[][]): number[][] {
  const { rows, cols } = tableShape(table);
  return call((): number[][] => reshape(engine().f64.expectedCounts(cells(table), rows, cols), rows, cols));
}

/** Chi-square test of counts in classes against expected counts.
 * @customfunction CHI_SQUARE_GOF
 * @param observed Counts in the classes, whole numbers.
 * @param expected Expected counts, in the unit of the counts, above 0. Same number of cells as observed.
 * @param estimated_parameters Parameters fitted from the data, unitless whole number, 0 or more.
 * @returns One row: statistic, df, p_value, min_expected (all unitless).
 */
export function chiSquareGof(observed: number[][], expected: number[][], estimated_parameters: number): number[][] {
  return call((): number[][] => categorical(engine().f64.chiSquareGof(cells(observed), cells(expected), estimated_parameters)));
}

/** Chi-square test that counts in classes are spread evenly.
 * @customfunction CHI_SQUARE_GOF_UNIFORM
 * @param observed Counts in at least two classes, whole numbers.
 * @returns One row: statistic, df, p_value, min_expected (all unitless).
 */
export function chiSquareGofUniform(observed: number[][]): number[][] {
  return call((): number[][] => categorical(engine().f64.chiSquareGofUniform(cells(observed))));
}

/** G test of counts in classes against expected counts.
 * @customfunction G_TEST_GOF
 * @param observed Counts in the classes, whole numbers.
 * @param expected Expected counts, in the unit of the counts, above 0. Same number of cells as observed.
 * @param estimated_parameters Parameters fitted from the data, unitless whole number, 0 or more.
 * @returns One row: statistic, df, p_value, min_expected (all unitless).
 */
export function gTestGof(observed: number[][], expected: number[][], estimated_parameters: number): number[][] {
  return call((): number[][] => categorical(engine().f64.gTestGof(cells(observed), cells(expected), estimated_parameters)));
}

/** G test of independence of the rows and columns of a table of counts.
 * @customfunction G_TEST_INDEPENDENCE
 * @param table Counts, one range with a row for each group and a column for each class. Whole numbers, each row and column sum above 0.
 * @returns One row: statistic, df, p_value, min_expected (all unitless).
 */
export function gTestIndependence(table: number[][]): number[][] {
  const { rows, cols } = tableShape(table);
  return call((): number[][] => categorical(engine().f64.gTestIndependence(cells(table), rows, cols)));
}

/** Cramer's V, the strength of the association in a table of counts.
 * @customfunction CRAMERS_V
 * @param table Counts, one range with a row for each group and a column for each class. Whole numbers, each row and column sum above 0.
 * @returns The unitless value, 0 to 1.
 */
export function cramersV(table: number[][]): number {
  const { rows, cols } = tableShape(table);
  return call((): number => engine().f64.cramersV(cells(table), rows, cols));
}

/** Phi coefficient of a 2 by 2 table of counts.
 * @customfunction PHI_COEFFICIENT
 * @param a Count in the first row and first column, whole number.
 * @param b Count in the first row and second column, whole number.
 * @param c Count in the second row and first column, whole number.
 * @param d Count in the second row and second column, whole number.
 * @returns The unitless value, -1 to 1.
 */
export function phiCoefficient(a: number, b: number, c: number, d: number): number {
  return call((): number => engine().f64.phiCoefficient(a, b, c, d));
}

/** McNemar test of paired yes/no results.
 * @customfunction MCNEMAR
 * @param b Count of pairs that changed in one direction, whole number.
 * @param c Count of pairs that changed in the other direction, whole number. b + c is above 0.
 * @param exact Form of the test, unitless: 1 exact binomial p-value, 0 chi-square form.
 * @returns One row: statistic, p_value (both unitless).
 */
export function mcnemar(b: number, c: number, exact: number): number[][] {
  return call((): number[][] => row(engine().f64.mcnemar(b, c, exact)));
}

/** Adjusted p-values for many tests at once.
 * @customfunction P_ADJUST
 * @param p P-values, unitless, each 0 to 1. One range.
 * @param method Method, unitless: 0 Bonferroni, 1 Sidak, 2 Holm, 3 Holm-Sidak, 4 Hochberg, 5 Benjamini-Hochberg, 6 Benjamini-Yekutieli.
 * @returns An array of the same shape as p with the adjusted p-values, unitless.
 */
export function pAdjust(p: number[][], method: number): number[][] {
  const { rows, cols } = tableShape(p);
  return call((): number[][] => {
    option(method, ADJUST_METHODS, "method");
    return reshape(engine().f64.pAdjust(cells(p), method), rows, cols);
  });
}

/** Decide which tests stay significant after the correction for many tests.
 * @customfunction REJECT
 * @param p P-values, unitless, each 0 to 1. One range.
 * @param alpha Level, unitless, above 0 and below 1.
 * @param method Method, unitless: 0 Bonferroni, 1 Sidak, 2 Holm, 3 Holm-Sidak, 4 Hochberg, 5 Benjamini-Hochberg, 6 Benjamini-Yekutieli.
 * @returns An array of the same shape as p: 1 for a rejected test, 0 otherwise. The sum is the count of rejections.
 */
export function reject(p: number[][], alpha: number, method: number): number[][] {
  const { rows, cols } = tableShape(p);
  return call((): number[][] => {
    option(method, ADJUST_METHODS, "method");
    const r = engine().f64.reject(cells(p), alpha, method);
    return reshape(r.rejected.map((f: boolean): number => (f ? 1 : 0)), rows, cols);
  });
}

const TT_KEYS = ["statistic", "df", "p_two_sided", "p_less", "p_greater", "estimate", "standard_error", "ci_low", "ci_high"] as const;
const AN_KEYS = ["ss_between", "ss_within", "ss_total", "df_between", "df_within", "ms_between", "ms_within", "f", "p_value", "eta_squared", "omega_squared"] as const;

function tRow(r: Record<(typeof TT_KEYS)[number], number>): number[][] {
  return [TT_KEYS.map((k): number => r[k])];
}

/** The groups given as ranges, in order; a range left out by Excel is skipped. */
function groupList(ranges: (number[][] | null | undefined)[]): number[][] {
  const out: number[][] = [];
  for (const r of ranges) {
    if (Array.isArray(r)) out.push(cells(r));
  }
  return out;
}

const CENTRES: readonly string[] = Object.freeze(["mean", "median", "trimmed"]);

/** One-sample Student t test of the mean against mu0, with a confidence interval.
 * @customfunction T_TEST_ONE_SAMPLE
 * @param x Sample values in the data unit. At least two finite values.
 * @param mu0 Mean under the null hypothesis, in the data unit.
 * @param confidence Confidence level, unitless, between 0 and 1.
 * @returns One row: statistic, df, p_two_sided, p_less, p_greater, estimate, standard_error, ci_low, ci_high. Statistic and df are unitless; p-values are 0 to 1; estimate, standard_error, ci_low and ci_high are in the data unit.
 */
export function tTestOneSample(x: number[][], mu0: number, confidence: number): number[][] {
  return call((): number[][] => tRow(engine().f64.tTestOneSample(cells(x), mu0, confidence)));
}

/** Two-sample t test of the difference of means, pooled or Welch.
 * @customfunction T_TEST_TWO_SAMPLE
 * @param x First sample in the data unit. At least two finite values.
 * @param y Second sample in the data unit. At least two finite values.
 * @param variances Variances, unitless: 0 pooled, 1 welch.
 * @param confidence Confidence level, unitless, between 0 and 1.
 * @returns One row: statistic, df, p_two_sided, p_less, p_greater, estimate, standard_error, ci_low, ci_high. Statistic and df are unitless; p-values are 0 to 1; estimate, standard_error, ci_low and ci_high are in the data unit.
 */
export function tTestTwoSample(x: number[][], y: number[][], variances: number, confidence: number): number[][] {
  return call((): number[][] => {
    const code = option(variances, VARIANCES, "variances");
    return tRow(engine().f64.tTestTwoSample(cells(x), cells(y), code, confidence));
  });
}

/** Paired t test of the mean of the differences x minus y.
 * @customfunction T_TEST_PAIRED
 * @param x First sample in the data unit. At least two finite values.
 * @param y Second sample in the data unit. Same length as x.
 * @param confidence Confidence level, unitless, between 0 and 1.
 * @returns One row: statistic, df, p_two_sided, p_less, p_greater, estimate, standard_error, ci_low, ci_high. Statistic and df are unitless; p-values are 0 to 1; estimate, standard_error, ci_low and ci_high are in the data unit.
 */
export function tTestPaired(x: number[][], y: number[][], confidence: number): number[][] {
  return call((): number[][] => tRow(engine().f64.tTestPaired(cells(x), cells(y), confidence)));
}

/** One-sample t test from the mean, standard deviation and count.
 * @customfunction T_TEST_ONE_SAMPLE_FROM_SUMMARY
 * @param mean Sample mean, in the data unit.
 * @param sd Sample standard deviation, in the data unit, 0 or more.
 * @param n Count of values, at least 2.
 * @param mu0 Mean under the null hypothesis, in the data unit.
 * @param confidence Confidence level, unitless, between 0 and 1.
 * @returns One row: statistic, df, p_two_sided, p_less, p_greater, estimate, standard_error, ci_low, ci_high. Statistic and df are unitless; p-values are 0 to 1; estimate, standard_error, ci_low and ci_high are in the data unit.
 */
export function tTestOneSampleFromSummary(mean: number, sd: number, n: number, mu0: number, confidence: number): number[][] {
  return call((): number[][] => tRow(engine().f64.tTestOneSampleFromSummary(mean, sd, n, mu0, confidence)));
}

/** Two-sample t test from the means, standard deviations and counts.
 * @customfunction T_TEST_TWO_SAMPLE_FROM_SUMMARY
 * @param mean1 Mean of the first sample, in the data unit.
 * @param sd1 Standard deviation of the first sample, 0 or more.
 * @param n1 Count of the first sample, at least 2.
 * @param mean2 Mean of the second sample, in the data unit.
 * @param sd2 Standard deviation of the second sample, 0 or more.
 * @param n2 Count of the second sample, at least 2.
 * @param variances Variances, unitless: 0 pooled, 1 welch.
 * @param confidence Confidence level, unitless, between 0 and 1.
 * @returns One row: statistic, df, p_two_sided, p_less, p_greater, estimate, standard_error, ci_low, ci_high. Statistic and df are unitless; p-values are 0 to 1; estimate, standard_error, ci_low and ci_high are in the data unit.
 */
export function tTestTwoSampleFromSummary(
  mean1: number,
  sd1: number,
  n1: number,
  mean2: number,
  sd2: number,
  n2: number,
  variances: number,
  confidence: number,
): number[][] {
  return call((): number[][] => {
    const code = option(variances, VARIANCES, "variances");
    return tRow(engine().f64.tTestTwoSampleFromSummary(mean1, sd1, n1, mean2, sd2, n2, code, confidence));
  });
}

/** Cohen's d: difference of means over the pooled standard deviation.
 * @customfunction COHEN_D
 * @param x First sample in the data unit. At least two finite values.
 * @param y Second sample in the data unit. At least two finite values.
 * @returns The effect size, unitless.
 */
export function cohenD(x: number[][], y: number[][]): number {
  return call((): number => engine().f64.cohenD(cells(x), cells(y)));
}

/** Hedges' g: Cohen's d with the small-sample correction.
 * @customfunction HEDGES_G
 * @param x First sample in the data unit. At least two finite values.
 * @param y Second sample in the data unit. At least two finite values.
 * @returns The effect size, unitless.
 */
export function hedgesG(x: number[][], y: number[][]): number {
  return call((): number => engine().f64.hedgesG(cells(x), cells(y)));
}

/** One-way analysis of variance of two to six groups; each group is one range.
 * @customfunction ANOVA_ONE_WAY
 * @param g1 Group of finite values in the data unit, one range.
 * @param g2 Group of finite values in the data unit, one range.
 * @param g3 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @param g4 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @param g5 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @param g6 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @returns One row: ss_between, ss_within, ss_total, df_between, df_within, ms_between, ms_within, f, p_value, eta_squared, omega_squared. Sums and mean squares are in the squared data unit; the rest are unitless.
 */
export function anovaOneWay(g1: number[][], g2: number[][], g3?: number[][], g4?: number[][], g5?: number[][], g6?: number[][]): number[][] {
  return call((): number[][] => {
    const r = engine().f64.anovaOneWay(groupList([g1, g2, g3, g4, g5, g6]));
    return [AN_KEYS.map((k): number => r[k])];
  });
}

/** One-way analysis of variance from the count, mean and standard deviation of each group.
 * @customfunction ANOVA_ONE_WAY_FROM_SUMMARY
 * @param n Counts of the groups, one range, each at least 1; at least two groups.
 * @param mean Means of the groups, one range, same length as n.
 * @param sd Standard deviations of the groups, one range, same length as n, 0 or more.
 * @returns One row: ss_between, ss_within, ss_total, df_between, df_within, ms_between, ms_within, f, p_value, eta_squared, omega_squared. Sums and mean squares are in the squared data unit; the rest are unitless.
 */
export function anovaOneWayFromSummary(n: number[][], mean: number[][], sd: number[][]): number[][] {
  return call((): number[][] => {
    const r = engine().f64.anovaOneWayFromSummary(cells(n), cells(mean), cells(sd));
    return [AN_KEYS.map((k): number => r[k])];
  });
}

/** Kruskal-Wallis rank test of two to six groups; each group is one range.
 * @customfunction KRUSKAL_WALLIS
 * @param g1 Group of finite values in the data unit, one range.
 * @param g2 Group of finite values in the data unit, one range.
 * @param g3 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @param g4 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @param g5 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @param g6 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @returns One row: h, df, p_value, tie_correction, all unitless.
 */
export function kruskalWallis(g1: number[][], g2: number[][], g3?: number[][], g4?: number[][], g5?: number[][], g6?: number[][]): number[][] {
  return call((): number[][] => {
    const r = engine().f64.kruskalWallis(groupList([g1, g2, g3, g4, g5, g6]));
    return [[r.h, r.df, r.p_value, r.tie_correction]];
  });
}

/** F test of the ratio of the variances of two samples.
 * @customfunction F_TEST_VARIANCES
 * @param x First sample in the data unit. At least two finite values.
 * @param y Second sample in the data unit. At least two finite values.
 * @returns One row: statistic, df1, df2, p_less, p_greater, p_two_sided, all unitless.
 */
export function fTestVariances(x: number[][], y: number[][]): number[][] {
  return call((): number[][] => {
    const r = engine().f64.fTestVariances(cells(x), cells(y));
    return [[r.statistic, r.df1, r.df2, r.p_less, r.p_greater, r.p_two_sided]];
  });
}

/** Levene test of equal variances of two to six groups; each group is one range.
 * @customfunction LEVENE
 * @param centre Centre, unitless: 0 mean, 1 median, 2 trimmed.
 * @param trim Trimmed fraction in [0, 0.5), unitless; used for centre 2 only.
 * @param g1 Group of finite values in the data unit, one range.
 * @param g2 Group of finite values in the data unit, one range.
 * @param g3 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @param g4 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @param g5 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @param g6 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @returns One row: statistic, df1, df2, p, all unitless.
 */
export function levene(centre: number, trim: number, g1: number[][], g2: number[][], g3?: number[][], g4?: number[][], g5?: number[][], g6?: number[][]): number[][] {
  return call((): number[][] => {
    const c = option(centre, CENTRES, "centre");
    const r = engine().f64.levene(groupList([g1, g2, g3, g4, g5, g6]), c, trim);
    return [[r.statistic, r.df1, r.df2, r.p]];
  });
}

/** Brown-Forsythe test of equal variances (Levene about the median) of two to six groups.
 * @customfunction BROWN_FORSYTHE
 * @param g1 Group of finite values in the data unit, one range.
 * @param g2 Group of finite values in the data unit, one range.
 * @param g3 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @param g4 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @param g5 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @param g6 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @returns One row: statistic, df1, df2, p, all unitless.
 */
export function brownForsythe(g1: number[][], g2: number[][], g3?: number[][], g4?: number[][], g5?: number[][], g6?: number[][]): number[][] {
  return call((): number[][] => {
    const r = engine().f64.brownForsythe(groupList([g1, g2, g3, g4, g5, g6]));
    return [[r.statistic, r.df1, r.df2, r.p]];
  });
}

/** Bartlett test of equal variances of two to six groups; each group is one range.
 * @customfunction BARTLETT
 * @param g1 Group of finite values in the data unit, one range.
 * @param g2 Group of finite values in the data unit, one range.
 * @param g3 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @param g4 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @param g5 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @param g6 Group of finite values in the data unit, one range. Leave out when there is no such group.
 * @returns One row: statistic, df, p, all unitless.
 */
export function bartlett(g1: number[][], g2: number[][], g3?: number[][], g4?: number[][], g5?: number[][], g6?: number[][]): number[][] {
  return call((): number[][] => {
    const r = engine().f64.bartlett(groupList([g1, g2, g3, g4, g5, g6]));
    return [[r.statistic, r.df, r.p]];
  });
}

/** Bartlett test of equal variances from the count and variance of each group.
 * @customfunction BARTLETT_FROM_SUMMARY
 * @param n Counts of the groups, one range, each at least 2; at least two groups.
 * @param variance Variances of the groups, one range, same length as n, in the squared data unit.
 * @returns One row: statistic, df, p, all unitless.
 */
export function bartlettFromSummary(n: number[][], variance: number[][]): number[][] {
  return call((): number[][] => {
    const r = engine().f64.bartlettFromSummary(cells(n), cells(variance));
    return [[r.statistic, r.df, r.p]];
  });
}

/** Describe one sample with location, spread, quartiles and a mean interval.
 * @customfunction DESCRIBE_SAMPLE
 * @param data Finite sample values in the data unit; at least two values.
 * @param confidence Confidence fraction, finite and strictly between zero and one.
 * @returns One row: count, mean, variance, std_dev, std_error, mean_low, mean_high, smallest, q1, median, q3, largest, iqr, skewness, kurtosis. Undefined moments give #N/A cells.
 */
export function describeSample(data: number[][], confidence: number): number[][] {
  return call((): number[][] => {
    const r = engine().f64.describeSample(cells(data), confidence);
    return [
      [
        r.count,
        r.mean,
        r.variance,
        r.std_dev,
        r.std_error,
        r.mean_low,
        r.mean_high,
        r.smallest,
        r.q1,
        r.median,
        r.q3,
        r.largest,
        r.iqr,
        optionalCell(r.skewness),
        optionalCell(r.kurtosis),
      ],
    ];
  });
}

/** Compare two independent groups with a Welch interval and effect sizes.
 * @customfunction COMPARE_TWO_GROUPS
 * @param x Finite sample values in the data unit; at least two values.
 * @param y Finite sample values in the data unit; at least two values.
 * @param confidence Confidence fraction, finite and strictly between zero and one.
 * @returns One row: count_x, count_y, mean_x, mean_y, difference, t, df, p_two_sided, difference_low, difference_high, cohen_d, hedges_g, g_low, g_high.
 */
export function compareTwoGroups(x: number[][], y: number[][], confidence: number): number[][] {
  return call((): number[][] => {
    const r = engine().f64.compareTwoGroups(cells(x), cells(y), confidence);
    return [
      [
        r.count_x,
        r.count_y,
        r.mean_x,
        r.mean_y,
        r.difference,
        r.t,
        r.df,
        r.p_two_sided,
        r.difference_low,
        r.difference_high,
        r.cohen_d,
        r.hedges_g,
        r.g_low,
        r.g_high,
      ],
    ];
  });
}

/** Compare paired measurements using differences after minus before.
 * @customfunction COMPARE_PAIRED
 * @param before Finite sample values in the data unit; at least two values.
 * @param after Finite sample values in the data unit; at least two values.
 * @param confidence Confidence fraction, finite and strictly between zero and one.
 * @returns One row: count, mean_difference, sd_difference, t, df, p_two_sided, difference_low, difference_high, effect_dz, dz_low, dz_high.
 */
export function comparePaired(
  before: number[][],
  after: number[][],
  confidence: number,
): number[][] {
  return call((): number[][] => {
    const r = engine().f64.comparePaired(cells(before), cells(after), confidence);
    return [
      [
        r.count,
        r.mean_difference,
        r.sd_difference,
        r.t,
        r.df,
        r.p_two_sided,
        r.difference_low,
        r.difference_high,
        r.effect_dz,
        r.dz_low,
        r.dz_high,
      ],
    ];
  });
}

/** Preserve an undefined moment as an Excel error cell. */
function optionalCell(value: number | null): number {
  return value ?? (absent() as unknown as number);
}
