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
