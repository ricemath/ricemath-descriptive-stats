// Given worked samples, when the JavaScript members call numbers 108 to 110, then each field is a number, an absent
// shape value is null, the same values come out in f32 and f64 within rounding, and a bad input names its argument.
// Usage: node whole.mjs <module.wasm>.
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { load, StatsError } from "../js/stats.js";

const m = await load(await readFile(process.argv[2]));
const s = m.f64.describeSample([2, 4, 4, 4, 5, 5, 7, 9], 0.95);
assert.equal(s.count, 8);
assert.ok(Math.abs(s.mean - 5) < 1e-12);
assert.equal(typeof s.skewness, "number");
const two = m.f64.describeSample([1, 2], 0.95);
assert.equal(two.skewness, null);
assert.equal(two.kurtosis, null);
const g = m.f64.compareTwoGroups([5.1, 4.9, 5.6, 5.8, 6.0], [4.2, 4.4, 4.8, 4.1, 4.6, 4.5], 0.95);
assert.equal(g.count_x, 5);
assert.equal(g.count_y, 6);
const p = m.f64.comparePaired([120, 132, 128, 141, 135], [115, 128, 127, 133, 130], 0.95);
assert.equal(p.count, 5);
assert.ok(Math.abs(p.mean_difference + 4.6) < 1e-12);
assert.ok(Math.abs(m.f32.comparePaired([120, 132, 128, 141, 135], [115, 128, 127, 133, 130], 0.95).t - p.t) < 1e-3 * Math.abs(p.t));
for (const [call, input] of [
  [() => m.f64.describeSample([1, 2, 3], 1.5), "confidence"],
  [() => m.f64.describeSample([1, Infinity], 0.95), "data"],
  [() => m.f64.compareTwoGroups([1, 2, 3], [1, NaN], 0.95), "y"],
  [() => m.f64.comparePaired([1, 2, 3], [1, 2], 0.95), "after"],
]) {
  assert.throws(call, (e) => e instanceof StatsError && e.input === input, input);
}
