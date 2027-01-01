//! Coverage of running state and internal work buffers in worksheet formulas.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const groups: Record<string, string[]> = {
  running_moments: ["init", "kurtosis", "max", "mean", "merge", "min", "push", "push_array", "skewness", "standard_deviation", "standard_error", "variance", "variance_population"],
  running_sketch: ["init", "merge", "push_array", "push_array_skipping", "quantile"],
  running_weighted: ["count", "init", "mean", "merge", "push", "push_array", "sum_of_weights", "variance"],
};
const stateful = Object.entries(groups).flatMap(([prefix, operations]): string[] =>
  operations.map((operation): string => `${prefix}_${operation}`));
const targets = [...stateful, "theil_sen_work_len"];

await test("Given running C operations, when worksheet coverage is read, then all 27 names have technical reasons", async (): Promise<void> => {
  const coverage = await readFile(new URL("../../docs/language-coverage.md", import.meta.url), "utf8");
  const rows = coverage.split("\n").filter((line): boolean => line.startsWith("| excel |"));
  assert.equal(targets.length, 27);
  for (const name of targets) {
    const matches = rows.filter((line): boolean => line.startsWith(`| excel | ${name} |`));
    assert.equal(matches.length, 1, name);
    const row = matches[0] ?? "";
    assert.doesNotMatch(row, /later|not yet|to do/i);
    if (name === "theil_sen_work_len") {
      assert.match(row, /WebAssembly.*internally/);
      assert.match(row, /no caller-owned.*buffer/);
    } else {
      assert.match(row, /persistent mutable accumulator/);
      assert.match(row, /cannot retain or pass/);
    }
  }
  const names = rows.map((row): string => row.split("|")[2]?.trim() ?? "");
  assert.deepEqual(names, [...names].sort());
});

await test("Given the generated Excel gaps, when part two is accounted for, then its names disappear and single precision gaps remain", async (): Promise<void> => {
  const text = await readFile(new URL("../../tools/language_gaps/excel.txt", import.meta.url), "utf8");
  const gaps = new Set(text.split("\n"));
  for (const name of targets) assert.ok(!gaps.has(name), name);
  for (const name of stateful) assert.ok(gaps.has(`${name}_f32`), `${name}_f32`);
});
