import { STATUS, StatsError } from "../../wasm/js/stats.js";
import type { TestResult } from "../../wasm/js/stats.js";
import { call, engine } from "./engine.ts";

/** Names of the wrapper's alternative codes: 0 two-sided, 1 less, 2 greater. */
const ALTERNATIVES: readonly string[] = ["two-sided", "less", "greater"];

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
  if (!Number.isFinite(value) || !Number.isInteger(value) || value < 0 || value >= ALTERNATIVES.length) {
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
