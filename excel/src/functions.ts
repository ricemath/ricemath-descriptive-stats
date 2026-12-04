import { STATUS, StatsError } from "../../wasm/js/stats.js";
import type { Table, TestResult } from "../../wasm/js/stats.js";
import { call, engine } from "./engine.ts";

/** Names of the wrapper's alternative codes: 0 two-sided, 1 less, 2 greater. */
const ALTERNATIVES: readonly string[] = Object.freeze(["two-sided", "less", "greater"]);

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
  if (
    !Number.isFinite(value) ||
    !Number.isInteger(value) ||
    value < 0 ||
    value >= ALTERNATIVES.length
  ) {
    throw new StatsError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      "alternative",
      "must be 0 (two-sided), 1 (less) or 2 (greater)",
    );
  }
  return value;
}

/** Rust `spearman` needs `3 * x.len()` caller scratch. The wrapper allocates its own. */
function requireScratch(xCount: number, scratch: number[][]): void {
  const need = xCount * 3;
  if (!Number.isSafeInteger(need) || cellCount(scratch) < need) {
    throw new StatsError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      "scratch",
      "needs at least 3 * x.length elements",
    );
  }
}

function row(result: TestResult): number[][] {
  return [[result.statistic, result.p_value]];
}

/**
 * Pearson's coefficient and its Student-t p-value with n - 2 degrees of freedom.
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

/**
 * Spearman's coefficient and its asymptotic Student-t p-value with n - 2 degrees of freedom.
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

/**
 * Pearson's r from corrected two-pass means, clamped to [-1, 1].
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

/**
 * Spearman's rho: Pearson correlation of tie-averaged ranks.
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

function workspace(need: number, scratch: number[][]): void {
  if (!Number.isSafeInteger(need) || cellCount(scratch) < need) {
    throw new StatsError(STATUS.INVALID_INPUT, "invalid_input", "scratch", `needs ${need} cells`);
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

/**
 * Kendall's tau-b from concordant and discordant pairs.
 * @customfunction KENDALL_TAU_B
 * @param x Sample values in the data unit; at least two finite values.
 * @param y Sample values in the data unit; finite, same length as x.
 * @returns Correlation, unitless, in [-1, 1].
 */
export function kendallTauB(x: number[][], y: number[][]): number {
  return call((): number => engine().f64.kendallTauB(cells(x), cells(y)));
}

/**
 * Kendall's tau-b using merge-sort inversion counts.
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

/**
 * Fisher's exact test with the sample odds ratio.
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

/**
 * Conditional maximum likelihood odds ratio with fixed margins.
 * @customfunction FISHER_CONDITIONAL_ODDS_RATIO
 * @param table 2 by 2 nonnegative integer counts; total below 2^53.
 * @returns Odds ratio, unitless; endpoints zero or infinity, zero margin NaN.
 */
export function fisherConditionalOddsRatio(table: number[][]): number {
  return call((): number => engine().f64.fisherConditionalOddsRatio(tableCounts(table)));
}

/**
 * Exact conditional confidence interval for the odds ratio.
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

/**
 * Mann-Whitney U test for two independent samples.
 * @customfunction MANN_WHITNEY
 * @param x Sample values in the data unit; nonempty and finite.
 * @param y Sample values in the data unit; nonempty and finite.
 * @param alternative Unitless code: 0 two-sided, 1 less, 2 greater.
 * @param method Unitless code: 0 exact (no pooled ties), 1 asymptotic.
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

/**
 * Corrected two-pass arithmetic mean.
 * @customfunction MEAN
 * @param data Finite values in the data unit; nonempty.
 * @returns Mean in the data unit.
 */
export function mean(data: number[][]): number {
  return call((): number => engine().f64.mean(cells(data)));
}

/**
 * Variance with biased or corrected denominator.
 * @customfunction VARIANCE
 * @param data Finite values in the data unit; at least one value, corrected two.
 * @param bias Unitless code: 0 biased, 1 corrected.
 * @returns Variance in squared data units.
 */
export function variance(data: number[][], bias: number): number {
  return call((): number => engine().f64.variance(cells(data), option(bias, BIASES, "bias")));
}

/**
 * Skewness from scaled deviations.
 * @customfunction SKEWNESS
 * @param data Finite values in the data unit; at least one value, corrected three.
 * @param bias Unitless code: 0 biased, 1 corrected.
 * @returns Skewness, unitless.
 */
export function skewness(data: number[][], bias: number): number {
  return call((): number => engine().f64.skewness(cells(data), option(bias, BIASES, "bias")));
}

/**
 * Excess kurtosis from scaled deviations.
 * @customfunction KURTOSIS
 * @param data Finite values in the data unit; at least one value, corrected four.
 * @param bias Unitless code: 0 biased, 1 corrected.
 * @returns Excess kurtosis, unitless.
 */
export function kurtosis(data: number[][], bias: number): number {
  return call((): number => engine().f64.kurtosis(cells(data), option(bias, BIASES, "bias")));
}

/**
 * Corrected two-pass weighted mean.
 * @customfunction WEIGHTED_MEAN
 * @param data Nonempty finite values in the data unit.
 * @param weights Finite nonnegative weights, same length as data, positive sum; real weights allowed.
 * @returns Mean in the data unit.
 */
export function weightedMean(data: number[][], weights: number[][]): number {
  return call((): number => engine().f64.weightedMean(cells(data), cells(weights)));
}

/**
 * Biased weighted variance, denominator sum of weights.
 * @customfunction WEIGHTED_VARIANCE
 * @param data Nonempty finite values in the data unit.
 * @param weights Finite nonnegative weights, same length as data, positive sum; real weights allowed.
 * @returns Variance in squared data units.
 */
export function weightedVariance(data: number[][], weights: number[][]): number {
  return call((): number => engine().f64.weightedVariance(cells(data), cells(weights)));
}

/**
 * Frequency-weight corrected variance, denominator sum of weights minus one.
 * @customfunction WEIGHTED_VARIANCE_FREQUENCY
 * @param data Nonempty finite values in the data unit.
 * @param weights Finite nonnegative weights, same length as data, positive sum; real weights allowed.
 * @returns Variance in squared data units; requires weight sum above one.
 */
export function weightedVarianceFrequency(data: number[][], weights: number[][]): number {
  return call((): number => engine().f64.weightedVarianceFrequency(cells(data), cells(weights)));
}

/**
 * Reliability-weight corrected variance.
 * @customfunction WEIGHTED_VARIANCE_RELIABILITY
 * @param data Nonempty finite values in the data unit.
 * @param weights Finite nonnegative weights, same length as data, positive sum; real weights allowed.
 * @returns Variance in squared data units; requires positive corrected denominator.
 */
export function weightedVarianceReliability(data: number[][], weights: number[][]): number {
  return call((): number => engine().f64.weightedVarianceReliability(cells(data), cells(weights)));
}

/**
 * Sorts a copy ascending in IEEE total order, negative zero before positive zero.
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

/**
 * Median, using the midpoint for even lengths.
 * @customfunction MEDIAN
 * @param data Nonempty finite values in the data unit.
 * @returns Median in the data unit.
 */
export function median(data: number[][]): number {
  return call((): number => engine().f64.median(cells(data)));
}
