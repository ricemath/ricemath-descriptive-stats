// Tests of the running-statistics classes: node wasm/tests/streaming.mjs
// Replays tests/data/streaming.tsv (read in place) with the tolerances of tests/streaming.rs.
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { RunningMoments, RunningWeighted, RunningCovariance, ExponentialMoments } from "../js/streaming.js";
import { StatsError } from "../js/stats.js";

const text = await readFile(new URL("../../tests/data/streaming.tsv", import.meta.url), "utf8");
const all = text.split("\n").filter((l) => l !== "" && !l.startsWith("#")).map((l) => l.split("\t"));
const rows = (kind) => all.filter((r) => r[0] === kind);
const list = (s) => s.split(",").map(Number);
const close = (a, b, tol, floor, what) => assert.ok(Math.abs(a - b) <= tol * Math.max(Math.abs(b), floor), `${what}: ${a} vs ${b}`);
const half = (xs) => Math.floor(xs.length / 2);

assert.equal(rows("moments").length, 60);
for (const r of rows("moments")) {
  const xs = list(r[2]);
  const [n, mean, m2, m3, m4] = [3, 4, 5, 6, 7].map((i) => Number(r[i]));
  const big = Math.abs(xs[0]) > 1e8;
  const whole = new RunningMoments(), a = new RunningMoments(), b = new RunningMoments();
  xs.forEach((x, i) => { whole.push(x); (i < half(xs) ? a : b).push(x); });
  a.merge(b);
  for (const [m, tag, tolR] of [[whole, "push", big ? 1e-9 : 1e-12], [a, "merge", big ? 1e-9 : 1e-12]]) {
    const w = `${tag} ${r[1]}`;
    assert.equal(m.count(), n, w);
    close(m.mean(), mean, 1e-12, 0, `${w} mean`);
    close(m.variancePopulation(), m2 / n, 1e-12, 0, `${w} varp`);
    if (n >= 2) close(m.variance(), m2 / (n - 1), 1e-12, 0, `${w} var`);
    if (m2 > 0) {
      const p2 = m2 / n;
      close(m.skewness(), (m3 / n) / (p2 * Math.sqrt(p2)), tolR, 1, `${w} skew`);
      close(m.kurtosis(), (m4 / n) / p2 / p2 - 3, tolR, 1, `${w} kurt`);
    }
    assert.equal(m.min(), Number(r[8]), w);
    assert.equal(m.max(), Number(r[9]), w);
  }
}

assert.equal(rows("weighted").length, 8);
for (const r of rows("weighted")) {
  const [xs, ws] = [list(r[2]), list(r[3])];
  const [sw, mean, m2] = [4, 5, 6].map((i) => Number(r[i]));
  const whole = new RunningWeighted(), a = new RunningWeighted(), b = new RunningWeighted();
  xs.forEach((x, i) => { whole.push(x, ws[i]); (i < half(xs) ? a : b).push(x, ws[i]); });
  a.merge(b);
  close(whole.sumOfWeights(), sw, 1e-13, 0, "sw");
  for (const m of [whole, a]) { close(m.mean(), mean, 1e-13, 0, "mean"); close(m.variance(), m2 / sw, 1e-12, 0, "var"); }
}

assert.equal(rows("cov").length, 8);
for (const r of rows("cov")) {
  const [xs, ys] = [list(r[2]), list(r[3])];
  const [mx, my, sxx, syy, sxy] = [4, 5, 6, 7, 8].map((i) => Number(r[i]));
  const whole = new RunningCovariance(), a = new RunningCovariance(), b = new RunningCovariance();
  xs.forEach((x, i) => { whole.push(x, ys[i]); (i < half(xs) ? a : b).push(x, ys[i]); });
  a.merge(b);
  for (const c of [whole, a]) {
    close(c.covariance(), sxy / (xs.length - 1), 1e-12, 0, "cov");
    close(c.correlation(), sxy / (Math.sqrt(sxx) * Math.sqrt(syy)), 1e-12, 0, "corr");
    close(c.slope(), sxy / sxx, 1e-12, 0, "slope");
    close(c.intercept(), my - (sxy / sxx) * mx, 1e-10, 1, "intercept");
  }
}

assert.equal(rows("ewm").length, 5);
for (const r of rows("ewm")) {
  const e = new ExponentialMoments(Number(r[2]));
  for (const x of list(r[3])) e.push(x);
  close(e.mean(), Number(r[4]), 1e-13, 1, "ewm mean");
  close(e.variance(), Number(r[5]), 1e-12, 1e-3, "ewm var");
}

// Invalid inputs raise StatsError and leave the state as it was.
const kind = (name) => (e) => e instanceof StatsError && e.code === name;
const m = new RunningMoments();
m.push(1);
for (const bad of [NaN, Infinity]) {
  assert.throws(() => m.push(bad), (e) => kind("InvalidInput")(e) && e.input === "x");
  assert.throws(() => m.pushSlice([2, bad]), kind("InvalidInput"));
}
assert.equal(m.count(), 1);
assert.throws(() => new RunningMoments().mean(), kind("InvalidInput"));
const flat = new RunningMoments();
flat.pushSlice([5, 5, 5, 5]);
assert.throws(() => flat.skewness(), kind("NoValue"));
const w = new RunningWeighted();
for (const bad of [0, -1, NaN, Infinity]) assert.throws(() => w.push(1, bad), (e) => e.input === "w");
const c = new RunningCovariance();
assert.throws(() => c.push(1, NaN), (e) => e.input === "y");
c.push(1, 2); c.push(1, 3);
assert.throws(() => c.slope(), kind("NoValue"));
for (const bad of [0, -0.5, 1.5, NaN, Infinity]) assert.throws(() => new ExponentialMoments(bad), (e) => e.input === "alpha");
console.log("JavaScript streaming tests passed");
const doc = await readFile(new URL("../../docs/wasm.md", import.meta.url), "utf8");
const ex = new RunningMoments();
ex.pushSlice([1, 2, 4]);
const line = `${ex.count()} ${ex.mean().toFixed(4)} ${ex.variance().toFixed(4)}`;
assert.equal(line, "3 2.3333 2.3333");
assert.ok(doc.includes("```text\n3 2.3333 2.3333\n```"), "docs/wasm.md holds the example output");
