// Tests of RunningHistogram and QuantileSketch: node wasm/tests/streaming_quantiles.mjs
// Same generator and checks as tests/streaming_quantiles.rs (exact order statistics are the oracle).
import assert from "node:assert/strict";
import { RunningHistogram, QuantileSketch } from "../js/streaming.js";
import { StatsError } from "../js/stats.js";

const ALPHA = 0.01;
const PROBS = [0.01, 0.5, 0.95, 0.99];
const MASK = (1n << 64n) - 1n;
const gen = (kind, n) => {
  let s = 12345n;
  const unit = () => {
    s = (s * 6364136223846793005n + 1442695040888963407n) & MASK;
    return (Number(s >> 32n) + 0.5) / 4294967296;
  };
  const normal = () => { const a = unit(), b = unit(); return Math.sqrt(-2 * Math.log(a)) * Math.cos(2 * Math.PI * b); };
  return Float64Array.from({ length: n }, (_, i) => {
    if (kind === "uniform") return 1 + 999 * unit();
    if (kind === "normal") return 50 * normal();
    if (kind === "long-tail") return Math.exp(2 * normal());
    if (kind === "constant") return 7.25;
    return i % 2 === 0 ? 100 + normal() : -10000 + 5 * normal();
  });
};
const exact = (sorted, q) => {
  const n = sorted.length;
  let r = 1;
  while (r < n && r < q * n) r++;
  return sorted[r - 1];
};
const KINDS = ["uniform", "normal", "long-tail", "constant", "two-group"];
const kind = (name) => (e) => e instanceof StatsError && e.code === name;
const mk = () => new QuantileSketch(ALPHA, 1e-3, 2000);

// Oracle replay: the sketch is within the stated relative error of the exact quantile.
for (const k of KINDS) {
  const xs = gen(k, 20000);
  const s = mk();
  s.pushSlice(xs);
  const sorted = Float64Array.from(xs).sort();
  for (const q of PROBS) {
    const got = s.quantile(q), want = exact(sorted, q);
    assert.ok(got.boundHolds, `${k} ${q}`);
    assert.ok(Math.abs(got.value - want) <= ALPHA * Math.abs(want) * (1 + 1e-9), `${k} q=${q}: ${got.value} vs ${want}`);
  }
}

// Histogram: counts, density and quantile bins against a direct count.
{
  const xs = gen("uniform", 5000);
  const edges = Array.from({ length: 11 }, (_, i) => 1 + 100 * i);
  const h = new RunningHistogram(edges);
  h.pushSlice(xs);
  const want = new Array(10).fill(0);
  let above = 0;
  for (const x of xs) { if (x > 1001) above++; else want[Math.min(Math.floor((x - 1) / 100), 9)]++; }
  assert.deepEqual(h.counts(), want);
  assert.equal(h.above(), above);
  assert.equal(h.count(), 5000);
  const d = h.density();
  d.forEach((v, i) => assert.ok(Math.abs(v - want[i] / (5000 * 100)) < 1e-15));
  const sorted = Float64Array.from(xs).sort();
  for (const q of PROBS) {
    const [a, b] = h.quantileBins(q), v = exact(sorted, q);
    assert.ok(a <= v && v <= b, `bins ${q}`);
  }
}

// Merge of two parts equals one pass, with an empty part and a part with one value.
const samePair = (a, b) => assert.deepEqual(a, b);
for (const split of [0, 1, 2500, 4999, 5000]) {
  const xs = gen("two-group", 5000);
  const whole = mk(), a = mk(), b = mk();
  whole.pushSlice(xs); a.pushSlice(xs.subarray(0, split)); b.pushSlice(xs.subarray(split)); a.merge(b);
  samePair(a.pos, whole.pos); samePair(a.neg, whole.neg);
  assert.equal(a.count(), whole.count());
  for (const q of PROBS) assert.deepEqual(a.quantile(q), whole.quantile(q));
  const edges = [-20000, -10000, 0, 100, 200];
  const hw = new RunningHistogram(edges), ha = new RunningHistogram(edges), hb = new RunningHistogram(edges);
  hw.pushSlice(xs); ha.pushSlice(xs.subarray(0, split)); hb.pushSlice(xs.subarray(split)); ha.merge(hb);
  assert.deepEqual(ha.counts(), hw.counts());
  assert.equal(ha.below(), hw.below()); assert.equal(ha.above(), hw.above());
}

// Skip forms equal the same array without the skipped values and return how many were skipped.
{
  const clean = gen("normal", 1000);
  const dirty = [NaN, ...clean.subarray(0, 500), Infinity, ...clean.subarray(500), -Infinity];
  const s1 = mk(), s2 = mk();
  s1.pushSlice(clean);
  assert.equal(s2.pushSliceSkipping(dirty), 3);
  assert.deepEqual(s2.pos, s1.pos); assert.deepEqual(s2.neg, s1.neg);
  assert.equal(s2.count(), 1000);
  const h1 = new RunningHistogram([-100, 0, 100]), h2 = new RunningHistogram([-100, 0, 100]);
  h1.pushSlice(clean);
  assert.equal(h2.pushSliceSkipping(dirty), 3);
  assert.deepEqual(h2.counts(), h1.counts());
  assert.equal(h2.count(), h1.count());
  assert.equal(new RunningHistogram([0, 1]).pushSliceSkipping([NaN, NaN]), 2);
}

// One call takes a typed array: pushSlice and pushSliceSkipping have no per-row call from the caller.
{
  const xs = gen("uniform", 100000);
  const t = Date.now();
  const s = mk();
  s.pushSlice(xs);
  assert.equal(s.count(), 100000);
  assert.ok(Date.now() - t < 20000);
  const bad = Float64Array.from([1, NaN]);
  assert.throws(() => s.pushSlice(bad), kind("InvalidInput"));
  assert.equal(s.count(), 100000, "a failed pushSlice leaves the state");
}

// Invalid parameters and arguments raise StatsError InvalidInput with the input name of the Rust type.
const arg = (name) => (e) => kind("InvalidInput")(e) && e.input === name;
for (const bad of [0, 1, -0.1, NaN, 2]) assert.throws(() => new QuantileSketch(bad, 1, 10), arg("relative_error"));
for (const bad of [0, -1, NaN, Infinity]) assert.throws(() => new QuantileSketch(0.01, bad, 10), arg("min_abs"));
for (const bad of [0, -1, 1.5]) assert.throws(() => new QuantileSketch(0.01, 1, bad), arg("bins"));
assert.throws(() => new QuantileSketch(0.01, 1, 1e9), kind("InvalidInput"));
for (const bad of [[], [1], [1, 1], [2, 1], [0, NaN], [0, Infinity]]) assert.throws(() => new RunningHistogram(bad), arg("edges"));
assert.throws(() => mk().push(NaN), arg("x"));
assert.throws(() => new RunningHistogram([0, 1]).push(Infinity), arg("x"));
assert.throws(() => mk().quantile(0.5), arg("data"));
assert.throws(() => new RunningHistogram([0, 1]).density(), arg("data"));
{
  const s = mk(); s.push(1);
  for (const q of [-0.1, 1.1, NaN]) assert.throws(() => s.quantile(q), arg("q"));
  assert.throws(() => s.merge(new QuantileSketch(0.02, 1e-3, 2000)), arg("other"));
  assert.throws(() => new RunningHistogram([0, 1]).merge(new RunningHistogram([0, 2])), arg("other"));
  const h = new RunningHistogram([0, 1, 2]);
  h.push(-5);
  assert.throws(() => h.quantileBins(0.5), kind("NoValue"));
  assert.throws(() => h.quantileBins(2), arg("q"));
  // outside the covered range: the bound is marked as not holding
  const o = new QuantileSketch(0.01, 1, 10);
  o.pushSlice([1e9, 1e9, 1e-9]);
  assert.equal(o.outsideCount(), 3);
  assert.equal(o.quantile(0.5).boundHolds, false);
  const z = new QuantileSketch(0.01, 1, 10);
  z.pushSlice([0, 0, 0]);
  assert.deepEqual(z.quantile(0.5), { value: 0, boundHolds: true });
  z.reset();
  assert.equal(z.count(), 0);
}
console.log("JavaScript quantile and histogram tests passed");
