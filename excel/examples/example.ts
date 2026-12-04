import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/stats.js";
import { call, setEngine } from "../src/engine.ts";
import { madNormal, mean, pearson, quantile, trimmedMean } from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("usage: example.ts <module.wasm>");
const loaded = await load(await readFile(modulePath));
setEngine(loaded);
const data = [[1, 2, 4, 8]];
const scratch = [[0, 0, 0, 0]];
const formulas: [string, () => number][] = [
  ["=STATS.MEAN({1,2,4,8})", (): number => mean(data)],
  ["=STATS.QUANTILE({1,2,4,8},0.75,6)", (): number => quantile(data, 0.75, 6)],
  ["=STATS.TRIMMED_MEAN({1,2,4,8},0.25)", (): number => trimmedMean(data, 0.25)],
  ["=STATS.MAD_NORMAL({1,2,4,8},{0,0,0,0})", (): number => madNormal(data, scratch)],
  ["=STATS.PEARSON({1,2,4,8},{1,3,6,7})", (): number => pearson(data, [[1, 3, 6, 7]])],
  ["=STATS.QUANTILE({1,2,4,8},2,6)", (): number => quantile(data, 2, 6)],
  [
    "Malformed module call (diagnostic)",
    (): number =>
      call((): number => {
        loaded.f64.call("unknown", []);
        throw new Error("expected a bad-call error");
      }),
  ],
];
console.log("Formula | Result (12 significant digits)");
for (const [formula, evaluate] of formulas) {
  try {
    console.log(`${formula} | ${evaluate().toPrecision(12)}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    const code: unknown = Reflect.get(error, "code");
    if (code !== "#NUM!" && code !== "#VALUE!") throw error;
    console.log(`${formula} | ${error.message}`);
  }
}
