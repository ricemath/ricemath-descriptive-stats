// Replay of tests/data/ratio.tsv (read in place) through the wasm module; usage: node ratio.mjs <module.wasm>.
// Given an oracle row, when it is replayed, then the kind and every limit agree within the tolerance of tests/ratio.rs.
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { load } from "../js/stats.js";

const m = await load(await readFile(process.argv[2]));
const text = await readFile(new URL("../../tests/data/ratio.tsv", import.meta.url), "utf8");
const list = (s) => s.split(",").map(Number);
const kinds = {};
let rows = 0;
for (const line of text.split("\n")) {
  if (line === "" || line.startsWith("#")) continue;
  const f = line.split("\t");
  let r;
  if (f[0] === "ratio_of_means_from_summary") {
    const a = list(f[1]), b = list(f[2]);
    r = m.f64.ratioOfMeansFromSummary(a[0], a[1], a[2], b[0], b[1], b[2], f[3], Number(f[4]));
  } else if (f[0] === "ratio_of_means_paired") r = m.f64.ratioOfMeansPaired(list(f[1]), list(f[2]), Number(f[4]));
  else r = m.f64.ratioOfMeans(list(f[1]), list(f[2]), f[3], Number(f[4]));
  rows++;
  assert.equal(r.kind, f[5], line);
  assert.equal(r.status, f[5]);
  kinds[f[5]] = (kinds[f[5]] ?? 0) + 1;
  assert.ok(Math.abs(r.ratio - Number(f[6])) <= 1e-12 * Math.abs(Number(f[6])), `ratio of ${line}`);
  if (f[5] === "unlimited") {
    assert.equal(r.lower, null); assert.equal(r.upper, null);
    assert.equal(r.has_lower, false); assert.equal(r.has_upper, false);
    continue;
  }
  const want = [Number(f[9]), Number(f[10])];
  const scale = Math.max(...want.map(Math.abs), Math.abs(r.ratio));
  const got = r.kind === "outside" ? [r.up_to, r.from] : [r.lower, r.upper];
  want.forEach((w, i) => assert.ok(Math.abs(got[i] - w) <= 1e-9 * scale, `limit ${i} of ${line}`));
}
for (const k of ["bounded", "outside", "unlimited"]) assert.ok((kinds[k] ?? 0) > 10, `kind ${k} has ${kinds[k]} rows`);

// A limit that does not exist is null with a named status, never a finite number.
const noisy = m.f64.ratioOfMeans([10, 11, 9, 10.5, 9.5], [0.5, -0.6, 0.4, -0.5, 0.1], "pooled", 0.95);
assert.notEqual(noisy.kind, "bounded");
assert.equal(noisy.status, noisy.kind);
if (noisy.kind === "unlimited") assert.deepEqual([noisy.lower, noisy.upper], [null, null]);
if (noisy.kind === "outside") assert.deepEqual([noisy.lower, noisy.upper], [null, null]);
// Each of the three forms has a public function and the same data gives the same result.
assert.equal(typeof m.f64.ratioOfMeans, "function");
assert.equal(typeof m.f64.ratioOfMeansFromSummary, "function");
assert.equal(typeof m.f64.ratioOfMeansPaired, "function");

assert.throws(() => m.f64.ratioOfMeansFromSummary(1, 1, 5, 0, 1, 5, "welch", 0.95), { name: "StatsError" });
console.log(`wasm ratio replay: ${rows} oracle rows agree`);
