// Replay of the fixture rows under Node: the module must give the bits of the native build.
// Usage: node replay.mjs <module.wasm> <fixture_results.tsv>; standard library only.
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { load } from "../js/stats.js";

const [wasmPath, tsvPath] = process.argv.slice(2);
const bytes = await readFile(wasmPath);
const module_ = await WebAssembly.compile(bytes);
assert.deepEqual(WebAssembly.Module.imports(module_), [], "the module has imports");
const m = await load(module_);

const scratch = new DataView(new ArrayBuffer(8));
// The sign and payload of a NaN made by arithmetic depend on the machine (x86 sets the sign bit,
// WebAssembly gives the canonical NaN), so every NaN counts as one value; all other bits are exact.
const canon = (hex) => {
  const b = BigInt("0x" + hex);
  return (b & 0x7ff0000000000000n) === 0x7ff0000000000000n && (b & 0xfffffffffffffn) !== 0n ? "7ff8000000000000" : hex;
};
const bits = (v) => { scratch.setFloat64(0, v); return canon(scratch.getBigUint64(0).toString(16).padStart(16, "0")); };
const flat = (r) => (typeof r === "number" ? [r] : Array.isArray(r) ? r : Object.values(r));
const bitList = (text) => (text === "-" ? [] : text.split(",").map(canon));

const lines = (await readFile(tsvPath, "utf8")).split("\n").filter((l) => l !== "");
const end = lines.pop() ?? "";
const differences = [];
const seen = new Set();
let rows = 0;
for (const line of lines) {
  const [tag, type, number, name, args, results, status, field] = line.split("\t");
  assert.equal(tag, "R", `bad line: ${line}`);
  rows++;
  seen.add(Number(number));
  const calls = type === "f32" ? m.f32 : m.f64;
  let gotStatus = 0, gotField = "-", gotBits = [];
  try {
    const r = calls.call(m.functionNames[Number(number)], bitList(args).map((h) => BigInt(`0x${h}`)));
    gotBits = flat(r).map(bits);
  } catch (e) {
    if (!(e instanceof Error) || e.name !== "StatsError") throw e;
    gotStatus = e.status;
    gotField = e.detail.field || "-";
  }
  if (gotStatus !== Number(status) || gotField !== field || gotBits.join(",") !== bitList(results).join(",")) {
    differences.push(`${name} ${type} function ${number}: native ${status} ${field} ${results}; wasm ${gotStatus} ${gotField} ${gotBits.join(",") || "-"}`);
  }
}
const problems = [...differences.slice(0, 20)];
if (differences.length > 20) problems.push(`... ${differences.length - 20} more differences`);
if (end !== `END ${rows}`) problems.push(`row count ${rows} differs from the line "${end}"`);
for (let n = 0; n < m.functionNames.length; n++) if (!seen.has(n)) problems.push(`function number ${n} (${m.functionNames[n]}) has no line`);

// Three named members must equal the same call through `call`.
const x = [1.25, 2.5, 4.75, 8.125], y = [1, 3, 6, 7];
for (const f of [m.f64, m.f32]) {
  assert.equal(f.mean(x), f.call("mean", x));
  assert.deepEqual(f.pearson(x, y), f.call("pearson", [4, ...x, ...y]));
  assert.deepEqual(f.fisherExact([[1, 2], [3, 4]], 0), f.call("fisher_exact", [1n, 2n, 3n, 4n, 0]));
}

if (problems.length > 0) {
  console.error(problems.join("\n"));
  process.exit(1);
}
console.log(`wasm replay: ${rows} fixture rows with equal bits`);
