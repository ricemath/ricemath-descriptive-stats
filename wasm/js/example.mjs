// Example for docs/wasm.md: node wasm/js/example.mjs <path to the .wasm file>
import { readFile } from "node:fs/promises";
import { load, StatsError } from "./stats.js";

const m = await load(await readFile(process.argv[2]));
const x = [1.25, 2.5, 4.75, 8.125, 9];
const y = [1, 3, 6, 7, 10];
const show = (label, value) => console.log(`${label}: ${JSON.stringify(value)}`);

show("version", m.version);
show("mean", m.f64.mean(x));
show("median f32", m.f32.median(x));
show("pearson", m.f64.pearson(x, y));
show("mannWhitney", m.f64.mannWhitney(x, y, 2, 1, 1));
show("fisherExact", m.f64.fisherExact([[1n, 2n], [3n, 4n]], 2));
show("ksTwoSample", m.f64.ksTwoSample(x, y, 0));
show("logrankTest", m.f64.logrankTest(x, [1, 1, 0, 1, 1], y, [1, 0, 1, 1, 1], 0, 0, 0));
try {
  m.f64.mean([1, Number.NaN]);
} catch (e) {
  if (!(e instanceof StatsError)) throw e;
  console.log(`error: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
