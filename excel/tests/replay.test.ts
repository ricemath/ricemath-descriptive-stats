import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/stats.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bitList, bits, fields, numberFromBits, results } from "./lib/fixtures.ts";
type Custom = (...args: (number | number[][])[]) => number | number[][];
const bindings = functions as unknown as Record<string, Custom | undefined>;
const optionCounts = [
  1, 1, 0, 0, 0, 0, 1, 0, 2, 3, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 0, 2, 2, 1, 1, 1, 0, 0, 0,
  0, 0, 4, 0, 0, 0, 0, 0, 2, 2, 1, 1, 1, 1, 1, 0, 0, 0, 2, 2, 1, 1, 0, 0, 3, 3, 0, 0,
];
const paired = new Set([0, 1, 2, 3, 4, 5, 9, 14, 15, 16, 17, 24, 28, 29, 30, 48, 50, 51, 52, 54]);
const column = (values: number[]): number[][] => values.map((value: number): number[] => [value]);
function argumentsFor(id: number, hex: string[]): (number | number[][])[] {
  const values = hex.map(numberFromBits);
  const options = values.splice(values.length - (optionCounts[id] ?? 0));
  if (id === 49 || id === 59 || id === 60) {
    const n = values.shift() ?? 0;
    const x = column(values.splice(0, n));
    const m = values.shift() ?? 0;
    const second = column(values.splice(0, m));
    return [x, second, column(values)];
  }
  if (id === 53) {
    const n = values.shift() ?? 0;
    const flat = values.splice(0, n);
    const columns = options[0] ?? 1;
    const design = Array.from({ length: n / columns }, (_: unknown, r: number): number[] =>
      flat.slice(r * columns, (r + 1) * columns),
    );
    return [design, column(values), ...options];
  }
  if (id === 55 || id === 56) {
    const n = values.shift() ?? 0;
    return [column(values.splice(0, n)), column(values)];
  }
  if (id >= 6 && id <= 8) {
    const counts = hex.slice(0, 4).map((h: string): number => Number(BigInt(`0x${h}`)));
    return [[counts.slice(0, 2), counts.slice(2)], ...options];
  }
  if (!paired.has(id)) {
    const n = values.length;
    let need = n;
    if (id === 23) need = (n * (n + 1)) / 2;
    if (id === 33) need = 2 * n;
    if (id === 34) need = (n * (n - 1)) / 2;
    if (id === 35 && options[2] === 0) {
      const r = options[0] === 0 ? values.filter((v: number): boolean => v !== 0).length : n;
      need = Math.max(n, Math.floor((r * (r + 1)) / 4) + 1);
    }
    const scratch = column(Array<number>(need).fill(0));
    const extra =
      id === 20 ? [scratch, scratch] : [23, 31, 32, 33, 34, 35].includes(id) ? [scratch] : [];
    return [column(values), ...options, ...extra];
  }
  const n = values.shift() ?? 0;
  const x = column(values.splice(0, n));
  const y = column(values);
  const need =
    id === 24
      ? n * y.length
      : id === 9
        ? Math.max(n + y.length, Math.floor((n * y.length) / 2) + 1)
        : n * 3;
  const scratch = column(Array<number>(need).fill(0));
  return [x, y, ...options, ...([1, 3, 5, 9, 24].includes(id) ? [scratch] : [])];
}
await test("Given native results, every f64 row replays through its Excel function", async (): Promise<void> => {
  const rows = await results();
  const wasmPath = process.env.RICEMATH_STATS_WASM;
  assert.ok(wasmPath, "RICEMATH_STATS_WASM is unset");
  const loaded = await load(await readFile(wasmPath));
  setEngine(loaded);
  let replayed = 0;
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = [...source.matchAll(/@customfunction (\w+)/g)].map(
    (m: RegExpExecArray): string => m[1] ?? "",
  );
  // Numbers 36 and above have no native rows; excel/tests/sample-tests.test.ts replays them.
  const camel = (name: string): string => name.replace(/_([a-z])/g, (_: string, c: string): string => c.toUpperCase());
  const nativeNames = new Set(loaded.functionNames.slice(0, 36).map(camel));
  const members = Object.keys(loaded.f64).filter((name: string): boolean => name !== "call" && nativeNames.has(name));
  requireBindings(members, bindings);
  for (const name of loaded.functionNames.slice(0, 36)) {
    assert.equal(ids.filter((id: string): boolean => id === name.toUpperCase()).length, 1, name);
  }
  const seen = new Set<string>();
  for (const row of rows) {
    const [, , idText = "", label = "", args = "-", expected = "-", status = "", field] = row;
    const id = Number(idText);
    const name = loaded.functionNames[id];
    assert.ok(name, label);
    const member = name.replace(/_([a-z])/g, (_: string, c: string): string => c.toUpperCase());
    const invoke = bindings[member];
    assert.ok(invoke, `missing custom function: ${member}`);
    replayed++;
    seen.add(member);
    const input = argumentsFor(id, bitList(args));
    if (Number(status) === 0) {
      const actual = invoke(...input);
      const flat = typeof actual === "number" ? [actual] : actual.flat();
      // Counts and sums end with the inside count or the total; the Excel row has the bins only.
      const want = bitList(expected);
      const trimmed = [55, 57, 59].includes(id) ? want.slice(0, -1) : want;
      assert.deepStrictEqual(flat.map(bits), trimmed, label);
    } else {
      const kind = Number(status) & 0xff;
      const code = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(
        (): unknown => invoke(...input),
        (error: unknown): boolean => {
          assert.ok(error instanceof Error, label);
          assert.equal(Reflect.get(error, "code"), code, label);
          if (field !== "-") assert.ok(error.message.includes(`(${field ?? ""})`), label);
          return true;
        },
      );
    }
  }
  for (const member of members) assert.ok(seen.has(member), `no replay rows: ${member}`);
  assert.equal(replayed, rows.length);
  console.log(`Excel replay: ${String(replayed)} f64 rows with equal bits`);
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
    assert.throws((): unknown => invoke(...args), { code: "#NUM!", message: new RegExp(field) });
  };
  for (const value of [NaN, Infinity, -1, 0.5, 2]) {
    rejects("variance", [[[1, 2]], value], "bias");
    rejects("mannWhitney", [[[1]], [[2]], 0, value, 0, [[0, 0]]], "method");
    rejects("mannWhitney", [[[1]], [[2]], 0, 0, value, [[0, 0]]], "continuity");
  }
  const table = Array.from({ length: 2 }, (): number[] => [1, 1]);
  for (const value of [NaN, Infinity, -1, 0.5, 2 ** 53]) {
    table[0] = [value, 1];
    rejects("fisherExact", [table, 0], "table");
  }
  rejects("fisherExact", [[[1, 1, 1, 1]], 0], "table");
  table[0] = [1, 1];
  rejects("fisherExact", [table, 0.5], "alternative");
  rejects("kendallTauBMerge", [[[1, 2]], [[2, 1]], [[0]]], "scratch");
  rejects("mannWhitney", [[[1]], [[2]], 0, 0, 0, []], "scratch");
});

function requireBindings(members: string[], available: Record<string, Custom | undefined>): void {
  for (const member of members) {
    assert.equal(typeof available[member], "function", `missing custom function: ${member}`);
  }
}
await test("Given a missing wrapper binding, coverage fails and names the member", (): void => {
  const missing = { ...bindings, rank: undefined };
  assert.throws((): void => {
    requireBindings(["rank"], missing);
  }, /missing custom function: rank/);
});
