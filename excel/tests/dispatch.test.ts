import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

import { load, STATUS, StatsError } from "../../wasm/js/stats.js";
import type { TestResult } from "../../wasm/js/stats.js";
import { call, engine, setEngine } from "../src/engine.ts";
import type { Engine } from "../src/engine.ts";
import { pearson, pearsonTest, spearman, spearmanTest } from "../src/functions.ts";

const sampleX: readonly number[] = [1.25, 2.5, 4.75, 8.125, 9];
const sampleY: readonly number[] = [1, 3, 6, 7, 10];

function column(values: readonly number[]): number[][] {
  return values.map((value: number): number[] => [value]);
}

function workspace(count: number): number[][] {
  return Array.from({ length: count }, (): number[] => [0]);
}

async function openEngine(): Promise<Engine> {
  const wasmPath = process.env.RICEMATH_STATS_WASM;
  if (wasmPath === undefined || wasmPath.length === 0) {
    throw new Error("RICEMATH_STATS_WASM is unset");
  }
  const loaded = await load(await readFile(wasmPath));
  setEngine(loaded);
  return loaded;
}

function sameTest(actual: number[][], expected: TestResult): void {
  assert.deepStrictEqual(actual, [[expected.statistic, expected.p_value]]);
}

await test("engine() before setEngine throws", (): void => {
  assert.throws(
    (): void => {
      engine();
    },
    (caught: unknown): boolean => {
      if (!(caught instanceof Error)) {
        return false;
      }
      assert.match(caught.message, /setEngine/);
      return true;
    },
  );
});

await test("correlation functions match f64 bit for bit", async (): Promise<void> => {
  const loaded = await openEngine();
  const x = column(sampleX);
  const y = column(sampleY);
  const scratch = workspace(sampleX.length * 3);
  assert.deepStrictEqual(pearson(x, y), loaded.f64.pearson(sampleX, sampleY));
  assert.deepStrictEqual(spearman(x, y, scratch), loaded.f64.spearman(sampleX, sampleY));
  sameTest(pearsonTest(x, y, 0), loaded.f64.pearsonTest(sampleX, sampleY, 0));
  sameTest(spearmanTest(x, y, 2, scratch), loaded.f64.spearmanTest(sampleX, sampleY, 2));
});

await test("invalid input throws #NUM! naming the input", async (): Promise<void> => {
  await openEngine();
  assert.throws(
    (): void => {
      pearson([[Number.NaN], [1]], [[1], [2]]);
    },
    (caught: unknown): boolean => {
      if (!(caught instanceof Error)) {
        return false;
      }
      assert.match(caught.message, /#NUM!/);
      assert.match(caught.message, /\(x\)/);
      return true;
    },
  );
});

await test("other StatsError kinds become #VALUE!", (): void => {
  assert.throws(
    (): void => {
      call((): number => {
        throw new StatsError(STATUS.BAD_CALL, "bad_call", "", "bad call");
      });
    },
    (caught: unknown): boolean => {
      if (!(caught instanceof Error)) {
        return false;
      }
      assert.match(caught.message, /#VALUE!/);
      return true;
    },
  );
});

await test("a non-StatsError passes through call", (): void => {
  const error = new Error("pass");
  assert.throws(
    (): void => {
      call((): number => {
        throw error;
      });
    },
    (caught: unknown): boolean => caught === error,
  );
});
