//! Worksheet summaries and technical exclusions for the C API parity list.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/stats.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("Given the worksheet API, when summaries are requested, then all three bindings exist", (): void => {
  for (const name of ["describeSample", "compareTwoGroups", "comparePaired"]) {
    assert.equal(typeof Reflect.get(functions, name), "function", name);
  }
});

await test("Given stateful C operations, when coverage is read, then each has a worksheet limitation", async (): Promise<void> => {
  const coverage = await readFile(new URL("../../docs/language-coverage.md", import.meta.url), "utf8");
  const groups: Record<string, string[]> = {
    exponential_moments: ["count", "init", "mean", "push", "push_array", "standard_deviation", "variance"],
    running_covariance: ["correlation", "count", "covariance", "init", "intercept", "merge", "push", "push_array", "slope"],
    running_histogram: ["init", "merge", "push_array", "push_array_skipping", "quantile_bins"],
    running_moments: ["count"],
  };
  for (const [prefix, operations] of Object.entries(groups)) {
    for (const operation of operations) {
      const name = `${prefix}_${operation}`;
      assert.ok(coverage.includes(`| excel | ${name} |`), name);
    }
  }
  for (const name of ["fit_work_len", "ks_one_sample_work_len"]) {
    assert.ok(coverage.includes(`| excel | ${name} |`), name);
  }
  const gaps = await readFile(new URL("../../tools/language_gaps/excel.txt", import.meta.url), "utf8");
  const targets = [...Object.entries(groups).flatMap(([prefix, operations]): string[] => operations.map((operation): string => `${prefix}_${operation}`)), "fit_work_len", "ks_one_sample_work_len", "describe_sample", "compare_two_groups", "compare_paired"];
  assert.equal(targets.length, 27);
  for (const name of targets) assert.ok(!gaps.split("\n").includes(name), name);
});

async function boot(): Promise<void> {
  const path = process.env.RICEMATH_STATS_WASM;
  assert.ok(path, "RICEMATH_STATS_WASM is unset");
  setEngine(await load(await readFile(path)));
}

await test("Given the reference records, when worksheet summaries run, then each field replays in order", async (): Promise<void> => {
  await boot();
  const data = await readFile(new URL("../../tests/data/plain_api.tsv", import.meta.url), "utf8");
  let checked = 0;
  for (const line of data.split("\n")) {
    const [input = "", expected = ""] = line.split("\t");
    const match = /^(describe_sample|compare_two_groups|compare_paired)\(/.exec(input);
    if (!match) continue;
    const samples = [...input.matchAll(/&\[([^\]]+)\]/g)].map((m): number[] => (m[1] ?? "").split(",").map(Number));
    const confidence = Number(/, (0\.\d+)(?:,|\))/.exec(input)?.[1]);
    const xs = samples[0] ?? [];
    const first = [xs.slice(0, 2), xs.slice(2)];
    const second = (samples[1] ?? []).map((value): number[] => [value]);
    const original = structuredClone([first, second]);
    const result = match[1] === "describe_sample"
      ? functions.describeSample(first, confidence)
      : match[1] === "compare_two_groups"
        ? functions.compareTwoGroups(first, second, confidence)
        : functions.comparePaired(first, second, confidence);
    const fields = [...expected.matchAll(/(\w+): (?:Some\()?(-?[\d.eE+-]+)/g)];
    assert.equal(result.length, 1);
    assert.equal(result[0]?.length, fields.length);
    fields.forEach((field, index): void => {
      const want = Number(field[2]);
      const got = result[0]?.[index] ?? NaN;
      assert.ok(Math.abs(got - want) <= 1e-12 * Math.max(1, Math.abs(want)), `${String(match[1])} ${String(field[1])}: ${String(got)} vs ${String(want)}`);
    });
    assert.deepEqual([first, second], original);
    checked++;
  }
  assert.equal(checked, 3);
});

await test("Given short or invalid samples, when summaries run, then undefined moments and input errors stay visible", async (): Promise<void> => {
  await boot();
  const summary = functions.describeSample([[1, 2]], 0.95)[0];
  assert.ok(summary);
  for (const index of [13, 14]) {
    const cell: unknown = summary[index];
    assert.ok(cell instanceof Error);
    assert.equal(Reflect.get(cell, "code"), "#N/A");
  }
  const three = functions.describeSample([[1, 2, 4]], 0.95)[0];
  assert.ok(three);
  assert.equal(typeof three[13], "number");
  const undefinedKurtosis: unknown = three[14];
  assert.ok(undefinedKurtosis instanceof Error);
  for (const fn of [
    (): unknown => functions.describeSample([[1, Infinity]], 0.95),
    (): unknown => functions.describeSample([[1, 2]], 1),
    (): unknown => functions.compareTwoGroups([[1, 2]], [[1, NaN]], 0.95),
    (): unknown => functions.comparePaired([[1, 2]], [[1]], 0.95),
    (): unknown => functions.comparePaired([[1, 1]], [[2, 2]], 0.95),
  ]) {
    assert.throws(fn, (error: unknown): boolean => error instanceof Error && error.message.startsWith("#NUM!"));
  }
});
