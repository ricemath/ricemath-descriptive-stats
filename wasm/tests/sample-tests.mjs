// Tests of the sample-test and upper-limit members: node wasm/tests/sample-tests.mjs <module.wasm>
// Compares the members with the reference rows of tests/fixtures (read in place); standard library only.
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { load, StatsError } from "../js/stats.js";

const m = await load(await readFile(process.argv[2]));
const rows = async (name, kind) => (await readFile(new URL(`../../tests/fixtures/${name}`, import.meta.url), "utf8"))
  .split("\n").filter((l) => l !== "" && !l.startsWith("#")).map((l) => l.split("\t")).filter((r) => r[0] === kind);
const frac = (s) => { const [a, b] = s.split("/"); return Number(a) / Number(b); };
const data = (s) => { const p = s.split(",").map((t) => t.split(":")); return [p.map((t) => Number(t[0])), p.map((t) => Number(t[1]))]; };
const close = (a, b, tol, what) => assert.ok(Math.abs(a - b) <= tol * (1 + Math.abs(b)), `${what}: ${a} vs ${b}`);

for (const f of [m.f64, m.f32]) {
  const [t1, t2] = f === m.f64 ? [1e-12, 1e-8] : [1e-5, 1e-5]; // f32 rounds the inputs
  for (const r of await rows("ecdf_tests.tsv", "ks_volume")) close(1 - f.kolmogorovExactSf(Number(r[1]), frac(r[2])), Number(r[3]), t1, "ks_volume");
  for (const r of await rows("ecdf_tests.tsv", "ad_sf")) close(f.andersonDarlingSf(Number(r[2]), Number(r[1])), Number(r[3]), t2, "ad_sf");
}
const cens = await rows("censored.tsv", "lr");
for (const r of cens.filter((q) => q[5] === "score")) {
  const [x, xd] = data(r[3]), [y, yd] = data(r[4]);
  const t = m.f64.logrankTest(x, xd, y, yd, r[2].startsWith("left") ? 1 : 0, r[2].endsWith("gehan") ? 1 : 0, 0);
  const want = (k) => Number(cens.find((q) => q[1] === r[1] && q[2] === r[2] && q[5] === k)[6]);
  close(t.score, want("score"), 1e-13, "score"); close(t.variance, want("variance"), 1e-13, "variance");
  close(t.statistic, want("statistic"), 1e-13, "statistic"); close(t.p_value, want("p_two"), 1e-12, "p");
}
for (const r of (await rows("censored.tsv", "km")).filter((q) => q[5] === "value[0]")) {
  const [v, d] = data(r[3]);
  const k = m.f64.kaplanMeier(v, d, r[2].startsWith("left") ? 1 : 0);
  assert.ok(k.steps >= 1 && k.values.length === k.steps && k.cdf.length === k.steps, r[1]);
}
// The named call and the numbered call give the same result.
assert.deepEqual(m.f64.ksTwoSample([1, 2, 3], [2.5, 4, 5], 1), m.f64.call("ks_two_sample", [3, 1, 2, 3, 3, 2.5, 4, 5, 1]));
// One invalid input for each family: an error, not a crash.
for (const bad of [() => m.f64.kolmogorovSf(Number.NaN), () => m.f64.kaplanMeier([1, 2], [1, 2], 0), () => m.f64.logrankTest([1], [1], [2], [1, 1], 0, 0, 0), () => m.f64.ksTwoSample([1], [2], 7)]) {
  assert.throws(bad, (e) => e instanceof StatsError);
}
console.log("sample tests: ok");
