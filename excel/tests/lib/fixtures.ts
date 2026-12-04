import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
/** Read tab fields, excluding comments and empty lines. */
export async function fields(path: string | URL): Promise<string[][]> {
  return (await readFile(path, "utf8"))
    .split(/\r?\n/)
    .filter((line: string): boolean => line.length > 0 && !line.startsWith("#"))
    .map((line: string): string[] => line.split("\t"));
}
/** A dash is an absent vector, never a hexadecimal number. */
export function bitList(value: string): string[] {
  return value === "-" ? [] : value.split(",");
}
export function numberFromBits(hex: string): number {
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}
export function bits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}
/** Check the complete native stream before selecting its double-precision rows. */
export async function results(): Promise<string[][]> {
  const path = process.env.RICEMATH_STATS_RESULTS;
  assert.ok(path, "RICEMATH_STATS_RESULTS is unset");
  const rows = await fields(path);
  assert.deepStrictEqual(rows.pop(), [`END ${String(rows.length)}`]);
  for (const row of rows) {
    assert.equal(row[0], "R");
    assert.equal(row.length, 8);
    assert.ok(row[1] === "f64" || row[1] === "f32");
  }
  return rows.filter((row: string[]): boolean => row[1] === "f64");
}
