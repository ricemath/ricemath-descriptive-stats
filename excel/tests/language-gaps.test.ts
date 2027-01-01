//! Worksheet summaries and technical exclusions for the C API parity list.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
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
});
