// Replay of tests/data/t_tests.tsv, tests/fixtures/anova.tsv and tests/fixtures/variance_tests.tsv (read in place)
// through the wasm module; usage: node inference.mjs <module.wasm>.
// Given an oracle row, when it is replayed, then every value agrees within the tolerance of the Rust test.
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { load } from "../js/stats.js";

const m = await load(await readFile(process.argv[2]));
const rows = async (path) => (await readFile(new URL(path, import.meta.url), "utf8")).split("\n").filter((l) => l !== "" && !l.startsWith("#")).map((l) => l.split("\t"));
const list = (s) => s.split(",").filter((v) => v !== "").map(Number);
const groups = (s) => s.split(";").map(list);
const near = (got, want, tol, scale, what) => assert.ok(Math.abs(got - want) <= tol * scale + 1e-300, `${what}: got ${got}, want ${want}`);

let n = 0;
for (const c of await rows("../../tests/data/t_tests.tsv")) {
  const [kind, xs, ys, mu0, vars, conf] = c;
  const rest = c.slice(6).map(Number);
  let r;
  if (kind === "cohen_d" || kind === "hedges_g") {
    const got = kind === "cohen_d" ? m.f64.cohenD(list(xs), list(ys)) : m.f64.hedgesG(list(xs), list(ys));
    near(got, rest[0], 1e-12, Math.abs(rest[0]), kind);
    n++;
    continue;
  }
  if (kind === "t_test_one_sample") r = m.f64.tTestOneSample(list(xs), Number(mu0), Number(conf));
  else if (kind === "t_test_paired") r = m.f64.tTestPaired(list(xs), list(ys), Number(conf));
  else if (kind === "t_test_two_sample") r = m.f64.tTestTwoSample(list(xs), list(ys), vars, Number(conf));
  else if (kind === "t_test_one_sample_from_summary") { const a = list(xs); r = m.f64.tTestOneSampleFromSummary(a[0], a[1], a[2], Number(mu0), Number(conf)); }
  else { const a = list(xs), b = list(ys); r = m.f64.tTestTwoSampleFromSummary(a[0], a[1], a[2], b[0], b[1], b[2], vars, Number(conf)); }
  const [t, df, p2, pl, pg, est, se, lo, hi] = rest;
  const scale = Math.abs(est) + (hi - lo) / 2;
  near(r.statistic, t, 1e-12, Math.max(Math.abs(t), 1e-3), "statistic");
  near(r.df, df, 1e-12, Math.abs(df), "df");
  near(r.p_two_sided, p2, 1e-10, Math.abs(p2), "p_two_sided");
  near(r.p_less, pl, 1e-10, Math.abs(pl), "p_less");
  near(r.p_greater, pg, 1e-10, Math.abs(pg), "p_greater");
  near(r.estimate, est, 1e-10, scale, "estimate");
  near(r.standard_error, se, 1e-10, Math.abs(se), "standard_error");
  near(r.ci_low, lo, 1e-10, scale, "ci_low");
  near(r.ci_high, hi, 1e-10, scale, "ci_high");
  n++;
}
assert.ok(n >= 200, `t test rows: ${n}`);

let a = 0, k = 0;
for (const r of await rows("../../tests/fixtures/anova.tsv")) {
  if (r[0] === "function") continue;
  if (r[0] === "anova_one_way_from_summary") {
    const p = r[1].split(";");
    const got = m.f64.anovaOneWayFromSummary(list(p[0]), list(p[1]), list(p[2]));
    near(got.ss_between, Number(r[2]), 1e-11, Math.abs(r[2]), "ssb"); near(got.f, Number(r[4]), 1e-11, Math.abs(r[4]), "f");
    near(got.p_value, Number(r[5]), 1e-9, Math.abs(r[5]), "p"); a++;
  } else if (r[0] === "anova_one_way") {
    const got = m.f64.anovaOneWay(groups(r[1]));
    near(got.ss_between, Number(r[2]), 1e-11, Math.abs(r[2]), "ssb"); near(got.ss_within, Number(r[3]), 1e-11, Math.abs(r[3]), "ssw");
    near(got.f, Number(r[4]), 1e-11, Math.abs(r[4]), "f"); near(got.p_value, Number(r[5]), 1e-9, Math.abs(r[5]), "p"); a++;
  } else {
    const got = m.f64.kruskalWallis(groups(r[1]));
    assert.ok(Math.abs(got.h - r[2]) <= 1e-11 * Math.abs(r[2]) || got.h === 0, `h ${r[1].slice(0, 40)}`);
    near(got.tie_correction, Number(r[3]), 1e-11, Math.abs(r[3]), "tie");
    assert.ok(Math.abs(got.p_value - r[4]) <= 1e-9 * Math.abs(r[4]) || Math.abs(got.p_value - r[4]) < 1e-14, "p"); k++;
  }
}
assert.ok(a >= 45 && k >= 30, `anova rows ${a}, kruskal rows ${k}`);

let v = 0;
for (const r of await rows("../../tests/fixtures/variance_tests.tsv")) {
  if (r[0] === "kind") continue;
  const g = groups(r[2]), c = r.slice(3);
  const w = (s) => Number(s);
  if (r[0] === "levene") {
    const centre = r[1] === "mean" ? ["mean", 0] : r[1] === "median" ? ["median", 0] : ["trimmed", r[1] === "trim:1/4" ? 0.25 : 0.1];
    const got = m.f64.levene(g, centre[0], centre[1]);
    near(got.statistic, w(c[0]), 1e-11, Math.abs(c[0]), "W"); near(got.p, w(c[3]), 1e-9, Math.abs(c[3]), "p");
    if (r[1] === "median") assert.deepEqual(m.f64.brownForsythe(g), got);
  } else if (r[0] === "bartlett") {
    const got = m.f64.bartlett(g);
    near(got.statistic, w(c[0]), 1e-11, Math.abs(c[0]), "T"); near(got.p, w(c[3]), 1e-9, Math.abs(c[3]), "p");
  } else {
    const got = m.f64.fTestVariances(g[0], g[1]);
    near(got.statistic, w(c[0]), 1e-11, Math.abs(c[0]), "F"); near(got.p_less, w(c[3]), 1e-9, Math.abs(c[3]), "p_less");
    near(got.p_greater, w(c[4]), 1e-9, Math.abs(c[4]), "p_greater");
  }
  v++;
}
assert.ok(v >= 70, `variance rows ${v}`);

// One invalid input per family: the call throws a StatsError, it does not return a number.
assert.throws(() => m.f64.tTestOneSample([1], 0, 0.95), { name: "StatsError" });
assert.throws(() => m.f64.anovaOneWay([[1, 2, 3]]), { name: "StatsError" });
assert.throws(() => m.f64.bartlett([[1, 2, 3], [2, 2, 2]]), { name: "StatsError" });
assert.throws(() => m.f64.levene([[1, 2, 3], [4, 6, 9]], "trimmed", 0.5), { name: "StatsError" });
console.log(`wasm inference replay: ${n} t rows, ${a + k} anova rows, ${v} variance rows agree`);
