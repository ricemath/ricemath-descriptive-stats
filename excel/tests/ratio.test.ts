//! Replay the oracle rows of tests/data/ratio.tsv through the Excel functions of the ratio of means.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/stats.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

function numbers(text: string): number[] {
  return text.split(",").map(Number);
}

function row(fields: string[]): (number | string | Error)[] {
  const [name = "", a = "", b = "", variances = "", confidence = ""] = fields;
  const code = variances === "welch" ? 1 : 0;
  const level = Number(confidence);
  if (name === "ratio_of_means_from_summary") {
    const [m1 = 0, s1 = 0, n1 = 0] = numbers(a);
    const [m2 = 0, s2 = 0, n2 = 0] = numbers(b);
    return functions.ratioOfMeansFromSummary(m1, s1, n1, m2, s2, n2, code, level)[0] ?? [];
  }
  if (name === "ratio_of_means_paired") {
    return functions.ratioOfMeansPaired([numbers(a)], [numbers(b)], level)[0] ?? [];
  }
  return functions.ratioOfMeans([numbers(a)], [numbers(b)], code, level)[0] ?? [];
}

await test("Given each oracle row of the ratio of means, when replayed in Excel, then every limit agrees within the tolerance", async (): Promise<void> => {
  const modulePath = process.env.RICEMATH_STATS_WASM;
  assert.ok(modulePath, "RICEMATH_STATS_WASM is unset");
  setEngine(await load(await readFile(modulePath)));
  const text = await readFile(new URL("../../tests/data/ratio.tsv", import.meta.url), "utf8");
  const seen: Record<string, number> = {};
  for (const line of text.split("\n")) {
    if (line === "" || line.startsWith("#")) continue;
    const f = line.split("\t");
    const cells = row(f);
    const kind = f[5] ?? "";
    seen[kind] = (seen[kind] ?? 0) + 1;
    assert.equal(cells[7], kind, line);
    const ratio = Number(f[6]);
    assert.ok(Math.abs(Number(cells[0]) - ratio) <= 1e-12 * Math.abs(ratio), line);
    if (kind === "unlimited") {
      for (const i of [3, 4, 5, 6]) assert.ok(cells[i] instanceof Error, `${line}: cell ${String(i)} is #N/A`);
      continue;
    }
    const want = [Number(f[9]), Number(f[10])];
    const got = kind === "outside" ? [cells[5], cells[6]] : [cells[3], cells[4]];
    const absentCells = kind === "outside" ? [3, 4] : [5, 6];
    for (const i of absentCells) assert.ok(cells[i] instanceof Error, `${line}: cell ${String(i)} is #N/A`);
    const scale = Math.max(Math.abs(want[0] ?? 0), Math.abs(want[1] ?? 0), Math.abs(ratio));
    want.forEach((w: number, i: number): void => {
      assert.ok(Math.abs(Number(got[i]) - w) <= 1e-9 * scale, `${line}: limit ${String(i)}`);
    });
  }
  for (const kind of ["bounded", "outside", "unlimited"]) {
    assert.ok((seen[kind] ?? 0) > 10, `kind ${kind} has ${String(seen[kind])} rows`);
  }
});

await test("Given a case with a limit that does not exist, when the Excel function returns, then the cell is #N/A and the status names it", (): void => {
  const cells = functions.ratioOfMeans([[10, 11, 9, 10.5, 9.5]], [[0.5, -0.6, 0.4, -0.5, 0.1]], 0, 0.95)[0] ?? [];
  assert.equal(cells[7], "outside");
  assert.ok(cells[3] instanceof Error && cells[4] instanceof Error);
  assert.equal((cells[3] as unknown as { code: string }).code, "#N/A");
  assert.equal(typeof cells[5], "number");
});

await test("Given invalid variances or a zero mean, when called, then Excel gives a named error", (): void => {
  assert.throws((): unknown => functions.ratioOfMeans([[1, 2]], [[1, 2]], 5, 0.95), { code: "#NUM!", message: /variances/ });
  assert.throws((): unknown => functions.ratioOfMeansFromSummary(1, 1, 5, 0, 1, 5, 0, 0.95), { code: "#NUM!" });
});
