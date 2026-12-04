import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/stats.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

type Custom = (...args: (number | number[][])[]) => number | number[][];
const bindings = functions as unknown as Record<string, Custom | undefined>;
const scratch = [Array<number>(64).fill(0)];
function invoke(name: string, ...args: (number | number[][])[]): number | number[][] {
  const fn = bindings[name];
  assert.ok(fn, `missing custom function: ${name}`);
  return fn(...args);
}
await test("Given two valid inputs, all part 3 functions equal wrapper bits", async (): Promise<void> => {
  const path = process.env.RICEMATH_STATS_WASM;
  assert.ok(path);
  const loaded = await load(await readFile(path));
  setEngine(loaded);
  for (const x of [
    [1, 2, 4, 8],
    [-0, 0, 3, 3],
  ]) {
    const range = [x.slice(0, 2), x.slice(2)];
    const weights = [
      [1, 2],
      [3, 4],
    ];
    const cases: [string, (number | number[][])[], number | number[]][] = [
      ["rank", [range, 0, scratch, scratch], loaded.f64.rank(x, 0)],
      ["trimmedMean", [range, 0.25], loaded.f64.trimmedMean(x, 0.25)],
      ["winsorizedMean", [range, 0], loaded.f64.winsorizedMean(x, 0)],
      ["hodgesLehmann", [range, scratch], loaded.f64.hodgesLehmann(x)],
      ["hodgesLehmannShift", [range, [[2, 5]], scratch], loaded.f64.hodgesLehmannShift(x, [2, 5])],
      ["quantile", [range, 0.1, 0], loaded.f64.quantile(x, 0.1, 0)],
      ["quantileSorted", [range, 1, 8], loaded.f64.quantileSorted(x, 1, 8)],
      ["iqr", [range, 6], loaded.f64.iqr(x, 6)],
      ["weightedQuantile", [range, weights, 0], loaded.f64.weightedQuantile(x, weights.flat(), 0)],
      [
        "weightedQuantileSorted",
        [range, weights, 1],
        loaded.f64.weightedQuantileSorted(x, weights.flat(), 1),
      ],
      ["weightedMedian", [range, weights], loaded.f64.weightedMedian(x, weights.flat())],
      ["mad", [range, scratch], loaded.f64.mad(x)],
      ["madNormal", [range, scratch], loaded.f64.madNormal(x)],
      ["sn", [range, scratch], loaded.f64.sn(x)],
      ["qn", [range, scratch], loaded.f64.qn(x)],
    ];
    const result = loaded.f64.wilcoxon(x, 2, 0, 1, 1);
    cases.push(["wilcoxon", [range, 2, 0, 1, 1, scratch], [result.statistic, result.p_value]]);
    for (const [name, args, expected] of cases) {
      const actual = invoke(name, ...args);
      const values = typeof actual === "number" ? [actual] : actual.flat();
      assert.deepStrictEqual(values.map(bits), [expected].flat().map(bits), name);
    }
  }
});
await test("Given invalid module inputs, part 3 returns named Excel errors", (): void => {
  const cases: [string, (number | number[][])[], string][] = [
    ["rank", [[[NaN]], 0, scratch, scratch], "data"],
    ["trimmedMean", [[[1]], 0.5], "proportion"],
    ["quantileSorted", [[[2, 1]], 0.5, 6], "data"],
    ["mad", [[[1]], []], "scratch"],
    ["wilcoxon", [[[0]], 0, 0, 1, 0, scratch], "#NUM!"],
  ];
  for (const [name, args, field] of cases) {
    assert.throws((): unknown => invoke(name, ...args), {
      code: "#NUM!",
      message: new RegExp(field),
    });
  }
});
await test("Given invalid codes or short buffers, when called, then validation names the input", (): void => {
  for (const value of [NaN, Infinity, -1, 0.5, 9]) {
    for (const name of ["quantile", "quantileSorted"]) {
      assert.throws((): unknown => invoke(name, [[1]], 0.5, value), {
        code: "#NUM!",
        message: /kind/,
      });
    }
    assert.throws((): unknown => invoke("rank", [[1]], value, scratch, scratch), {
      code: "#NUM!",
      message: /method/,
    });
    assert.throws((): unknown => invoke("wilcoxon", [[1]], value, 0, 1, 0, scratch), {
      code: "#NUM!",
      message: /zero/,
    });
  }
  const cases: [string, (number | number[][])[], string][] = [
    ["rank", [[[1]], 0, [], scratch], "order"],
    ["rank", [[[1]], 0, scratch, []], "out"],
    ["hodgesLehmann", [[[1, 2]], [[0, 0]]], "scratch"],
    ["hodgesLehmannShift", [[[1, 2]], [[3, 4]], [[0, 0, 0]]], "scratch"],
    ["sn", [[[1, 2]], [[0, 0, 0]]], "scratch"],
    ["qn", [[[1, 2, 3]], [[0, 0]]], "scratch"],
    ["wilcoxon", [[[1, 2, 3, 4]], 0, 0, 0, 0, [[0, 0, 0, 0, 0]]], "scratch"],
  ];
  for (const [name, args, field] of cases) {
    assert.throws((): unknown => invoke(name, ...args), {
      code: "#NUM!",
      message: new RegExp(field),
    });
  }
});
