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
// Count tests and adjusted p-values: the reference rows of tests/fixtures, with the tolerances of the Rust tests.
const lines = async (name) => (await readFile(new URL(`../../tests/fixtures/${name}`, import.meta.url), "utf8"))
  .split("\n").filter((l) => l !== "" && !l.startsWith("#")).map((l) => l.split("\t"));
const nums = (s) => s.split(",").map(Number);
const gof = (s) => { const [k, o, e] = s.split(";"); return [nums(o), nums(e), Number(k)]; };
const stat = (a, b, w) => close(a, b, 1e-12, w);
const pval = (a, b, w) => assert.ok(Math.abs(a - b) <= 1e-10 * Math.abs(b) + 1e-300, `${w}: ${a} vs ${b}`);
const seen = {};
let big = 0;
for (const r of await lines("categorical.tsv")) {
  if (r[0] === "kind") continue;
  seen[r[0]] = (seen[r[0]] ?? 0) + 1;
  const w = r.slice(2).map(Number), a = r[1].includes(";") ? null : nums(r[1]);
  let t;
  try {
  if (r[0] === "indep") t = m.f64.chiSquareIndependence(a.slice(2, -1), a[0], a[1], a.at(-1));
  else if (r[0] === "gindep") t = m.f64.gTestIndependence(a.slice(2), a[0], a[1]);
  else if (r[0] === "gof") t = m.f64.chiSquareGof(...gof(r[1]));
  else if (r[0] === "ggof") t = m.f64.gTestGof(...gof(r[1]));
  else if (r[0] === "cramer") { stat(m.f64.cramersV(a.slice(2), a[0], a[1]), w[0], r[1]); continue; }
  else if (r[0] === "phi") { stat(m.f64.phiCoefficient(...a), w[0], r[1]); continue; }
  else if (r[0] === "mcnemar") { const q = m.f64.mcnemar(a[0], a[1], a[2]); stat(q.statistic, w[0], r[1]); pval(q.p_value, w[2], r[1]); continue; }
  else assert.fail(`unknown kind ${r[0]}`);
  } catch (e) {
    // The module has 32-bit sizes: a total count above 2^32 - 1 is an invalid_input error there.
    if (!(e instanceof StatsError) || e.code !== "invalid_input" || !/too large/.test(e.reason)) throw e;
    big++;
    continue;
  }
  stat(t.statistic, w[0], r[1]); assert.equal(t.df, w[1]); pval(t.p_value, w[2], r[1]); stat(t.min_expected, w[3], r[1]);
}
for (const [kind, min] of Object.entries({ indep: 40, gindep: 40, cramer: 40, phi: 7, gof: 8, ggof: 8, mcnemar: 28 })) assert.ok(seen[kind] >= min, `kind ${kind}: ${seen[kind]} rows`);
assert.ok(big > 0 && big < 30, `rows over 2^32: ${big}`);
const codes = { bonferroni: 0, sidak: 1, holm: 2, holm_sidak: 3, hochberg: 4, bh: 5, by: 6 };
const lists = [];
let checked = 0;
for (const r of await lines("p_adjust_cases.tsv")) {
  if (r[0] === "P") lists[Number(r[1])] = r[2].split(" ").map(Number);
  else if (r[0] === "R") {
    const p = lists[Number(r[1])], alpha = Number(r[3]), adj = m.f64.pAdjust(p, codes[r[2]]), z = m.f64.reject(p, alpha, codes[r[2]]);
    const want = [...r[4]].map((c) => c === "1");
    assert.deepEqual(z.rejected, want, `list ${r[1]} ${r[2]} ${alpha}`);
    assert.equal(z.count, want.filter(Boolean).length);
    assert.deepEqual(adj.map((v) => v <= alpha), want);
    checked++;
  } else if (r[0] === "H") {
    const got = m.f64.pAdjust([0.01, 0.04, 0.03, 0.005], codes[r[1]]);
    r[2].split(" ").forEach((v, i) => close(got[i], Number(v), 1e-12, `hand ${r[1]}`));
  }
}
assert.ok(checked > 1000, `checked ${checked}`);
assert.deepEqual(m.f32.pAdjust([0.2, 0.01], 0).length, 2);
assert.deepEqual(m.f64.expectedCounts([10, 20, 30, 40], 2, 2).length, 4);
assert.equal(m.f64.chiSquareGofUniform([5, 5]).statistic, 0);
assert.deepEqual(m.f64.chiSquareIndependence([10, 20, 30, 40], 2, 2, false), m.f64.call("chi_square_independence", [2, 2, 0, 10, 20, 30, 40]) && m.f64.chiSquareIndependence([10, 20, 30, 40], 2, 2, 0));
// One invalid input for each family: an error, not a crash.
for (const bad of [() => m.f64.chiSquareIndependence([1, 2, 0, 0], 2, 2, false), () => m.f64.phiCoefficient(1, 2, 3, -1), () => m.f64.mcnemar(1, 1.5, true), () => m.f64.pAdjust([0.5, 2], 2), () => m.f64.reject([0.5], 0, 2), () => m.f64.pAdjust([0.5], 9), () => m.f64.chiSquareGof([1, 2], [1, 2, 3], 0)]) {
  assert.throws(bad, (e) => e instanceof StatsError);
}
console.log("sample tests: ok");
