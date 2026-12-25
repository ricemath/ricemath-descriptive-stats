//! Sample tests and statistics for data with limits: reference rows of tests/fixtures, read in place.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/stats.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

async function rows(name: string, kind: string): Promise<string[][]> {
  const text = await readFile(new URL(`../../tests/fixtures/${name}`, import.meta.url), "utf8");
  return text
    .split("\n")
    .filter((line: string): boolean => line !== "" && !line.startsWith("#"))
    .map((line: string): string[] => line.split("\t"))
    .filter((row: string[]): boolean => row[0] === kind);
}
function fraction(text: string): number {
  const [a = "0", b = "1"] = text.split("/");
  return Number(a) / Number(b);
}
function data(text: string): [number[][], number[][]] {
  const parts = text.split(",").map((t: string): string[] => t.split(":"));
  return [parts.map((p: string[]): number[] => [Number(p[0])]), parts.map((p: string[]): number[] => [Number(p[1])])];
}
function close(a: number, b: number, tolerance: number, what: string): void {
  assert.ok(Math.abs(a - b) <= tolerance * (1 + Math.abs(b)), `${what}: ${String(a)} vs ${String(b)}`);
}

await test("Given the reference rows, when the Excel functions run, then they agree with the Rust tolerance", async (): Promise<void> => {
  const path = process.env.RICEMATH_STATS_WASM;
  assert.ok(path, "RICEMATH_STATS_WASM is unset");
  setEngine(await load(await readFile(path)));
  for (const r of await rows("ecdf_tests.tsv", "ks_volume")) {
    close(1 - functions.kolmogorovExactSf(Number(r[1]), fraction(r[2] ?? "")), Number(r[3]), 1e-12, "ks_volume");
  }
  for (const r of await rows("ecdf_tests.tsv", "ad_sf")) {
    close(functions.andersonDarlingSf(Number(r[2]), Number(r[1])), Number(r[3]), 1e-8, "ad_sf");
  }
  const lr = await rows("censored.tsv", "lr");
  for (const r of lr.filter((q: string[]): boolean => q[5] === "score")) {
    const [x, xd] = data(r[3] ?? "");
    const [y, yd] = data(r[4] ?? "");
    const left = (r[2] ?? "").startsWith("left") ? 1 : 0;
    const gehan = (r[2] ?? "").endsWith("gehan") ? 1 : 0;
    const got = functions.logrankTest(x, xd, y, yd, left, gehan, 0)[0] ?? [];
    const want = (field: string): number =>
      Number(lr.find((q: string[]): boolean => q[1] === r[1] && q[2] === r[2] && q[5] === field)?.[6]);
    close(got[0] ?? NaN, want("score"), 1e-13, "score");
    close(got[1] ?? NaN, want("variance"), 1e-13, "variance");
    close(got[2] ?? NaN, want("statistic"), 1e-13, "statistic");
    close(got[3] ?? NaN, want("p_two"), 1e-12, "p");
  }
  for (const r of (await rows("censored.tsv", "km")).filter((q: string[]): boolean => q[5] === "value[0]")) {
    const [v, d] = data(r[3] ?? "");
    const table = functions.kaplanMeier(v, d, (r[2] ?? "").startsWith("left") ? 1 : 0);
    assert.equal(table.length, (table[0]?.[0] ?? -1) + 1, r[1]);
    close(table[1]?.[0] ?? NaN, Number(r[6]), 1e-13, "first step");
  }
});

await test("Given invalid input, when an Excel function runs, then it gives #NUM! with the input name", (): void => {
  const bad: [string, () => unknown, string][] = [
    ["kolmogorovSf", (): unknown => functions.kolmogorovSf(Number.NaN), "x"],
    ["ksTwoSample", (): unknown => functions.ksTwoSample([[1]], [[2]], 7), "method"],
    ["kaplanMeier", (): unknown => functions.kaplanMeier([[1, Number.NaN]], [[1, 1]], 0), "values|data"],
    ["logrankTest", (): unknown => functions.logrankTest([[1]], [[1]], [[2]], [[1]], 3, 0, 0), "censoring"],
    ["generalizedKendall", (): unknown => functions.generalizedKendall([[1, 2]], [[1, 1]], 0, [[1, 2]], [[1, 1]], 0, 9), "alternative"],
  ];
  for (const [name, invoke, field] of bad) {
    assert.throws(invoke, { code: "#NUM!", message: new RegExp(field) }, name);
  }
});
