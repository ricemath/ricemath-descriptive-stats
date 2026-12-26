//! Replay the worksheet examples through the Office binding without Excel.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/stats.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

function argumentsOf(formula: string): unknown[] {
  const inside = formula.slice(formula.indexOf("(") + 1, -1);
  const parts = inside.match(/\{[^}]*\}|[^,]+/g) ?? [];
  return parts.map((part: string): unknown =>
    part.startsWith("{")
      ? part
          .slice(1, -1)
          .split(";")
          .map((row: string): number[] => row.split(",").map(Number))
      : Number(part),
  );
}

function render(value: unknown): string {
  if (typeof value === "number") return value.toPrecision(12);
  if (typeof value === "string") return value;
  if (value instanceof Error) return "#N/A";
  assert.ok(Array.isArray(value));
  return "[" + value.map(render).join(", ") + "]";
}

await test("Given worksheet examples, when replayed through the binding, then every shown result matches", async (): Promise<void> => {
  const modulePath = process.env.RICEMATH_STATS_WASM;
  assert.ok(modulePath, "RICEMATH_STATS_WASM is unset");
  setEngine(await load(await readFile(modulePath)));
  const document = await readFile(new URL("../../docs/excel.md", import.meta.url), "utf8");
  const blocks = [
    ...document.matchAll(/```excel\n(=STATS\.([A-Z_]+)\([^\n]*\))\n```\s*```text\n([^\n]+)\n```/g),
  ];
  assert.ok(blocks.length >= 38, "missing function or quick-start examples");
  const covered = new Set<string>();
  for (const block of blocks) {
    const formula = block[1] ?? "";
    const id = block[2] ?? "";
    covered.add(id);
    const name = id
      .toLowerCase()
      .replace(/_([a-z])/g, (_: string, letter: string): string => letter.toUpperCase());
    const fn: unknown = Reflect.get(functions, name);
    assert.equal(typeof fn, "function", id);
    let actual: string;
    try {
      actual = render(
        Reflect.apply(fn as (...args: unknown[]) => unknown, undefined, argumentsOf(formula)),
      );
    } catch (error: unknown) {
      assert.ok(error instanceof Error);
      assert.equal(formula, "=STATS.QUANTILE({12,14,15,19},2,6)", "unexpected example failure");
      actual = error.message;
    }
    assert.equal(actual, block[3], formula);
  }
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  assert.deepEqual(
    [...covered].sort(),
    metadata.functions.map((fn: { id: string }): string => fn.id).sort(),
  );
});
