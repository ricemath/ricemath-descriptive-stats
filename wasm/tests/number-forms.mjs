// Given the number-form table, every supported binding has a tested form or a documented reason.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { load, StatsError } from "../js/stats.js";
const module = await load(await readFile(process.argv[2]));
const camel = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const text = await readFile(new URL("../../docs/number-forms.tsv", import.meta.url), "utf8");
const [header, ...lines] = text.trim().split("\n").filter(line => !line.startsWith("#"));
const rows = lines.map(line => Object.fromEntries(line.split("\t").map((v, i) => [header.split("\t")[i], v])));
const page = await readFile(new URL("../js/README.md", import.meta.url), "utf8");
for (const row of rows) {
  const name = camel(row.function);
  for (const [column, suffix] of [["f32", "F32"], ["ratio", "Ratio"]]) {
    if (row[column] === "-") {
      assert.equal(module.f64[name + suffix], undefined, name + suffix);
    } else if (typeof module.f64[name] === "function") {
      assert.equal(typeof module.f64[name + suffix], "function", name + suffix);
    } else assert.ok(page.includes(`\`${row.function}\``), `missing reason: ${row.function}`);
  }
}
// Given an integer rounded in binary64, ratio calls must refuse it before transport.
assert.throws(() => module.f64.meanRatio([2n ** 53n + 1n]), StatsError);
assert.throws(() => module.f64.meanRatio([{num: 1n, den: 0n}]), StatsError);
assert.throws(() => module.f64.meanRatio([2n ** 63n]), StatsError);
assert.throws(() => module.f64.meanF32([2 ** 128]), StatsError);
assert.equal(module.f64.meanF32([1, 2, 3]), 2);
assert.equal(module.f64.meanRatio([1n, {num: 5n, den: 2n}, 4n]), 2.5);
console.log("number forms: table coverage and input boundaries passed");

// Given the table's examples (or the existing page example where its cell is empty),
// every generated form agrees with the corresponding plain precision call.
const { examples, positions } = await import("./number-form-examples.mjs");
const pageExamples = {};
const proxy = new Proxy({...module.f64}, {
  get(target, key) {
    return (...args) => { pageExamples[key] ??= args; return target[key](...args); };
  },
});
const capture = proxy;
const AsyncFunction = Object.getPrototypeOf(async () => {}).constructor;
const section = page.split("\n## Functions\n")[1].split("\n## Errors\n")[0];
for (const match of section.matchAll(/^### `(\w+)`\n[\s\S]*?^ {2}```js\n([\s\S]*?)^ {2}```$/gm)) {
  // The examples are repository code and use the existing plain API.
  await new AsyncFunction("m", "console", match[2].replace(/^ {2}/gm, ""))({f64: capture}, {log() {}});
}
function mapReal(value, convert) {
  return Array.isArray(value) || ArrayBuffer.isView(value) ? Array.from(value, v => mapReal(v, convert)) : convert(value);
}
function roundResult(value) {
  if (typeof value === "number") return Math.fround(value);
  if (Array.isArray(value)) return value.map(roundResult);
  if (value && typeof value === "object") return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, roundResult(v)]));
  return value;
}
function asRatio(value) {
  if (Number.isInteger(value)) return BigInt(value);
  // Decimal examples are small: recover their decimal spelling as an exact bigint fraction.
  const [integer, fraction = ""] = String(value).split(".");
  return {num: BigInt(integer + fraction), den: 10n ** BigInt(fraction.length)};
}
function outcome(call) {
  try { return {value: call()}; } catch (error) {
    assert.ok(error instanceof StatsError);
    return {error: error.code, input: error.input};
  }
}
let calls = 0;
for (const row of rows) {
  const member = camel(row.function);
  if (!(member in positions)) continue;
  for (const args of [examples[member], pageExamples[member]].filter(Boolean)) {
    for (const [column, suffix, convert] of [["f32", "F32", Math.fround], ["ratio", "Ratio", asRatio]]) {
      if (row[column] === "-") continue;
      const input = args.map((v, i) => positions[member].includes(i) ? mapReal(v, convert) : v);
      const expected = column === "f32" ? () => roundResult(module.f32[member](...input)) : () => module.f64[member](...args);
      assert.deepEqual(outcome(() => module.f64[member + suffix](...input)), outcome(expected), member + suffix);
      calls++;
    }
  }
  assert.ok(examples[member] || pageExamples[member], `no example for ${member}`);
}
console.log(`number forms: ${calls} example comparisons passed`);

// Given reducible and signed ratios, conversion preserves exact quotients and the i64 boundaries.
assert.equal(module.f64.meanRatio([{num: 9007199254740993n, den: 3n}]), 3002399751580331);
assert.equal(module.f64.meanRatio([-(2n ** 63n)]), -(2 ** 63));
assert.equal(module.f64.meanRatio([{num: -5n, den: -2n}]), 2.5);
assert.equal(module.f64.meanRatio(new BigInt64Array([1n, 3n])), 2);
assert.throws(() => module.f64.meanRatio([1]), StatsError);
assert.throws(() => module.f64.meanRatio([{num: 1n, den: 2n ** 63n}]), StatsError);
assert.throws(() => module.f64.meanRatio([{num: 1, den: 2n}]), StatsError);
assert.equal(module.f32.meanRatio([1n, 2n, 3n]), 2);
assert.equal(module.f32.meanF32([1, 2, 3]), 2);
