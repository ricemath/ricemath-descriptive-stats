import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/stats.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bitList, bits, fields, numberFromBits, results } from "./lib/fixtures.ts";

type Custom = (...args: (number | number[][])[]) => number | number[][];
const bindings = functions as unknown as Record<string, Custom | undefined>;
const optionCounts = [1, 1, 0, 0, 0, 0, 1, 0, 2, 3, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0];
const paired = new Set([0, 1, 2, 3, 4, 5, 9, 14, 15, 16, 17]);
const column = (values: number[]): number[][] => values.map((value: number): number[] => [value]);

function argumentsFor(id: number, hex: string[]): (number | number[][])[] {
  const values = hex.map(numberFromBits);
  const options = values.splice(values.length - (optionCounts[id] ?? 0));
  if (id >= 6 && id <= 8) {
    const counts = hex.slice(0, 4).map((h: string): number => Number(BigInt(`0x${h}`)));
    return [[counts.slice(0, 2), counts.slice(2)], ...options];
  }
  if (!paired.has(id)) return [column(values), ...options];
  const n = values.shift() ?? 0;
  const x = column(values.splice(0, n));
  const y = column(values);
  const need = id === 9 ? Math.max(n + y.length, Math.floor((n * y.length) / 2) + 1) : n * 3;
  const scratch = column(Array<number>(need).fill(0));
  return [x, y, ...options, ...([1, 3, 5, 9].includes(id) ? [scratch] : [])];
}

await test("Given native results, every bound f64 row replays through its Excel function", async (): Promise<void> => {
  const rows = await results();
  const wasmPath = process.env.RICEMATH_STATS_WASM;
  assert.ok(wasmPath, "RICEMATH_STATS_WASM is unset");
  const loaded = await load(await readFile(wasmPath));
  setEngine(loaded);
  let replayed = 0;
  const unbound = new Map<string, number>();
  const seen = new Set<string>();
  for (const row of rows) {
    const [, , idText = "", label = "", args = "-", expected = "-", status = "", field] = row;
    const id = Number(idText);
    const name = loaded.functionNames[id];
    assert.ok(name, label);
    const member = name.replace(/_([a-z])/g, (_: string, c: string): string => c.toUpperCase());
    const invoke = bindings[member];
    if (invoke === undefined) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    replayed++;
    seen.add(member);
    const input = argumentsFor(id, bitList(args));
    if (Number(status) === 0) {
      const actual = invoke(...input);
      const flat = typeof actual === "number" ? [actual] : actual.flat();
      assert.deepStrictEqual(flat.map(bits), bitList(expected), label);
    } else {
      const kind = Number(status) & 0xff;
      const code = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(
        (): void => {
          invoke(...input);
        },
        (error: unknown): boolean => {
          assert.ok(error instanceof Error, label);
          assert.equal(Reflect.get(error, "code"), code, label);
          if (field !== "-") assert.ok(error.message.includes(`(${field ?? ""})`), label);
          return true;
        },
      );
    }
  }
  assert.equal(seen.size, 20, "all twenty custom functions must be exercised");
  console.log(
    `Excel replay: ${String(replayed)} f64 rows with equal bits; unbound: ${JSON.stringify(Object.fromEntries(unbound))}`,
  );
});

await test("Given fixture files, tab rows and absent bit vectors are read without hex parsing", async (): Promise<void> => {
  assert.deepStrictEqual(bitList("-"), []);
  const samples = await fields(new URL("../../tests/fixtures/samples.tsv", import.meta.url));
  assert.equal(samples.length - 1, 1320);
  const stems =
    "values correlation_tests hl_shift kendall_merge odds_ratio weighted_quantile weighted_variance";
  const names = stems.split(" ").flatMap((s: string): string[] => [s, `${s}_f32`]);
  for (const name of names) {
    const dir = name.startsWith("values") ? "fixtures" : "data";
    const rows = await fields(new URL(`../../tests/${dir}/${name}.tsv`, import.meta.url));
    assert.ok(rows.length > 0, name);
  }
});

await test("Given invalid options, counts or workspace, new bindings return named Excel errors", (): void => {
  const rejects = (name: string, args: (number | number[][])[], field: string): void => {
    const invoke = bindings[name];
    assert.ok(invoke);
    assert.throws(
      (): void => {
        invoke(...args);
      },
      { code: "#NUM!", message: new RegExp(`\\(${field}\\)`) },
    );
  };
  for (const value of [NaN, Infinity, -1, 0.5, 2]) {
    rejects("variance", [[[1, 2]], value], "bias");
    rejects("mannWhitney", [[[1]], [[2]], 0, value, 0, [[0, 0]]], "method");
    rejects("mannWhitney", [[[1]], [[2]], 0, 0, value, [[0, 0]]], "continuity");
  }
  for (const value of [NaN, Infinity, -1, 0.5, 2 ** 53])
    rejects(
      "fisherExact",
      [
        [
          [value, 1],
          [1, 1],
        ],
        0,
      ],
      "table",
    );
  rejects("fisherExact", [[[1, 1, 1, 1]], 0], "table");
  rejects(
    "fisherExact",
    [
      [
        [1, 1],
        [1, 1],
      ],
      0.5,
    ],
    "alternative",
  );
  rejects("kendallTauBMerge", [[[1, 2]], [[2, 1]], [[0]]], "scratch");
  rejects("mannWhitney", [[[1]], [[2]], 0, 0, 0, []], "scratch");
});
