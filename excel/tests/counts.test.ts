//! Count tests and adjusted p-values: reference rows of tests/fixtures, read in place.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/stats.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

async function lines(name: string): Promise<string[][]> {
  const text = await readFile(new URL(`../../tests/fixtures/${name}`, import.meta.url), "utf8");
  return text
    .split("\n")
    .filter((line: string): boolean => line !== "" && !line.startsWith("#"))
    .map((line: string): string[] => line.split("\t"));
}
const nums = (s: string): number[] => s.split(",").map(Number);
const grid = (v: number[], rows: number, cols: number): number[][] =>
  Array.from({ length: rows }, (_: unknown, i: number): number[] => v.slice(i * cols, (i + 1) * cols));
function stat(a: number, b: number, what: string): void {
  assert.ok(Math.abs(a - b) <= 1e-12 * Math.abs(b) + 1e-300, `${what}: ${String(a)} vs ${String(b)}`);
}
function pval(a: number, b: number, what: string): void {
  assert.ok(Math.abs(a - b) <= 1e-10 * Math.abs(b) + 1e-300, `${what}: ${String(a)} vs ${String(b)}`);
}
/** A total above 2^32 - 1 is an invalid_input error in the 32-bit module: the cell shows #NUM!. */
function tooLarge(error: unknown): boolean {
  return error instanceof Error && /too large/.test(error.message);
}

await test("Given the reference rows, when the Excel count functions run, then they agree with the Rust tolerance", async (): Promise<void> => {
  const path = process.env.RICEMATH_STATS_WASM;
  assert.ok(path, "RICEMATH_STATS_WASM is unset");
  setEngine(await load(await readFile(path)));
  const seen: Record<string, number> = {};
  for (const r of await lines("categorical.tsv")) {
    if (r[0] === "kind") continue;
    const kind = r[0] ?? "";
    seen[kind] = (seen[kind] ?? 0) + 1;
    const want = r.slice(2).map(Number);
    const arg = r[1] ?? "";
    try {
      let got: number[] | undefined;
      if (kind === "indep" || kind === "gindep" || kind === "cramer") {
        const a = nums(arg);
        const rows = a[0] ?? 0;
        const cols = a[1] ?? 0;
        const cells = kind === "indep" ? a.slice(2, -1) : a.slice(2);
        const table = grid(cells, rows, cols);
        if (kind === "indep") got = functions.chiSquareIndependence(table, a[a.length - 1] ?? 0)[0];
        else if (kind === "gindep") got = functions.gTestIndependence(table)[0];
        else got = [functions.cramersV(table)];
      } else if (kind === "gof" || kind === "ggof") {
        const [k = "0", o = "", e = ""] = arg.split(";");
        const f = kind === "gof" ? functions.chiSquareGof : functions.gTestGof;
        got = f([nums(o)], [nums(e)], Number(k))[0];
      } else if (kind === "phi") {
        const a = nums(arg);
        got = [functions.phiCoefficient(a[0] ?? 0, a[1] ?? 0, a[2] ?? 0, a[3] ?? 0)];
      } else {
        const a = nums(arg);
        got = functions.mcnemar(a[0] ?? 0, a[1] ?? 0, a[2] ?? 0)[0];
      }
      assert.ok(got, arg);
      stat(got[0] ?? NaN, want[0] ?? NaN, arg);
      if (kind === "mcnemar") pval(got[1] ?? NaN, want[2] ?? NaN, arg);
      else if (got.length === 4) {
        assert.equal(got[1], want[1], arg);
        pval(got[2] ?? NaN, want[2] ?? NaN, arg);
        stat(got[3] ?? NaN, want[3] ?? NaN, arg);
      }
    } catch (error: unknown) {
      if (!tooLarge(error)) throw error;
    }
  }
  for (const [kind, min] of Object.entries({ indep: 40, gindep: 40, cramer: 40, phi: 7, gof: 8, ggof: 8, mcnemar: 28 })) {
    assert.ok((seen[kind] ?? 0) >= min, kind);
  }
  assert.deepEqual(functions.expectedCounts([[10, 20], [30, 40]]), [[12, 18], [28, 42]]);
  assert.equal(functions.chiSquareGofUniform([[5, 5]])[0]?.[0], 0);
});

await test("Given the p-value reference lists, when P_ADJUST and REJECT run, then the shapes and flags agree", async (): Promise<void> => {
  const path = process.env.RICEMATH_STATS_WASM;
  assert.ok(path, "RICEMATH_STATS_WASM is unset");
  setEngine(await load(await readFile(path)));
  const methods = ["bonferroni", "sidak", "holm", "holm_sidak", "hochberg", "bh", "by"];
  const lists: number[][] = [];
  let checked = 0;
  for (const r of await lines("p_adjust_cases.tsv")) {
    if (r[0] === "P") lists[Number(r[1])] = (r[2] ?? "").split(" ").map(Number);
    else if (r[0] === "R" && checked < 1500) {
      const p = lists[Number(r[1])] ?? [];
      const method = methods.indexOf(r[2] ?? "");
      const alpha = Number(r[3]);
      const flags = [...(r[4] ?? "")].map((c: string): number => (c === "1" ? 1 : 0));
      const range = grid(p, 1, p.length);
      assert.deepEqual(functions.reject(range, alpha, method), [flags], `list ${String(r[1])}`);
      const adjusted = functions.pAdjust(range, method);
      assert.equal(adjusted.length, 1);
      assert.deepEqual((adjusted[0] ?? []).map((v: number): number => (v <= alpha ? 1 : 0)), flags);
      checked++;
    } else if (r[0] === "H") {
      const got = functions.pAdjust([[0.01, 0.04], [0.03, 0.005]], methods.indexOf(r[1] ?? ""));
      (r[2] ?? "").split(" ").forEach((v: string, i: number): void => {
        assert.ok(Math.abs((got[Math.floor(i / 2)]?.[i % 2] ?? NaN) - Number(v)) < 1e-12, r[1]);
      });
    }
  }
  assert.ok(checked >= 1500);
});

await test("Given invalid input, when the count functions run, then each gives a named error", async (): Promise<void> => {
  const path = process.env.RICEMATH_STATS_WASM;
  assert.ok(path, "RICEMATH_STATS_WASM is unset");
  setEngine(await load(await readFile(path)));
  const bad: (() => unknown)[] = [
    (): unknown => functions.chiSquareIndependence([[1, 2], [0, 0]], 0),
    (): unknown => functions.chiSquareIndependence([[1, 2], [3, 4], [5, 6]], 1),
    (): unknown => functions.pAdjust([[0.5, 2]], 2),
    (): unknown => functions.pAdjust([[0.5]], 9),
    (): unknown => functions.reject([[0.5]], 0, 2),
    (): unknown => functions.mcnemar(0, 0, 1),
    (): unknown => functions.phiCoefficient(1, 2, 3, -1),
  ];
  for (const f of bad) {
    assert.throws(f, (e: unknown): boolean => e instanceof Error && /invalid_input|bad_call/.test(e.message));
  }
});
