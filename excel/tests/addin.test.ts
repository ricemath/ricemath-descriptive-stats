//! Metadata, manifest, and shared-runtime build contracts, without Excel.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

const root = resolve(import.meta.dirname, "../..");
function fixture(): string {
  const dir = mkdtempSync(join(tmpdir(), "stats-addin-"));
  cpSync(join(root, "excel"), join(dir, "excel"), { recursive: true });
  cpSync(join(root, "wasm/js"), join(dir, "wasm/js"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(dir, "excel/tools/addin.mjs"), ...args], { encoding: "utf8" });
}
function edit(dir: string, path: string, before: string, after: string): void {
  const file = join(dir, path);
  const source = readFileSync(file, "utf8");
  assert.ok(source.includes(before), before);
  writeFileSync(file, source.replace(before, after));
}
await test("Given JSDoc, when checked, then 82 functions have matching registration ids", (): void => {
await test("Given JSDoc, when checked, then 90 functions have matching registration ids", (): void => {
  const result = run(root, "functions-json", "--check");
  assert.equal(result.status, 0, String(result.stderr));
  const metadata = JSON.parse(readFileSync(join(root, "excel/generated/functions.json"), "utf8")) as {
    functions: { id: string; name: string; parameters: { dimensionality: string }[] }[];
  };
  assert.equal(metadata.functions.length, 82);
  assert.equal(metadata.functions.length, 90);
  const registration = readFileSync(join(root, "excel/src/register.ts"), "utf8");
  const ids = [...registration.matchAll(/^  ([A-Z_]+): functions\./gm)].map((m): string => m[1] ?? "");
  assert.deepEqual(ids.sort(), metadata.functions.map((f): string => f.id).sort());
  assert.ok(metadata.functions.some((f): boolean => f.parameters.some((p): boolean => p.dimensionality === "matrix")));
});
await test("Given changed or missing documentation, when checked, then the function is named", (): void => {
  for (const replacement of ["@param x Changed description.", "@param x"]) {
    const dir = fixture();
    edit(dir, "excel/src/functions.ts", "@param x Sample values in the data unit. At least three finite values.", replacement);
    const result = run(dir, "functions-json", "--check");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /PEARSON_TEST/);
  }
  const dir = fixture();
  edit(dir, "excel/src/functions.ts", "Pearson's coefficient and its Student-t p-value with n - 2 degrees of freedom.", "");
  assert.match(String(run(dir, "functions-json", "--check").stderr), /PEARSON_TEST/);
});
await test("Given valid or broken manifests, when checked, then resources and XML are validated", (): void => {
  assert.equal(run(root, "check-manifest").status, 0);
  for (const [before, after] of [['DefaultValue="STATS"', 'DefaultValue="WRONG"'], ["/excel/src/register.js", "/missing.js"], ["</Hosts>", "</Host>"], ["0.1.2.0", "0.2.0.0"]]) {
    const dir = fixture();
    edit(dir, "excel/manifest.xml", before ?? "", after ?? "");
    const result = run(dir, "check-manifest");
    assert.notEqual(result.status, 0, `${String(before)}: ${String(result.stderr)}`);
    assert.notEqual(run(dir, "build", join(dir, "dist")).status, 0);
  }
});
await test("Given tsc, when built, then the repository layout and runtime assets are present", (): void => {
  const dir = fixture();
  const out = join(dir, "dist");
  const result = run(dir, "build", out);
  assert.equal(result.status, 0, String(result.stderr));
  for (const file of ["excel/src/register.js", "excel/src/engine.js", "excel/src/functions.js", "wasm/js/stats.js", "excel/src/functions.html", "excel/generated/functions.json", "excel/manifest.xml"]) {
    assert.ok(existsSync(join(out, file)), file);
  }
  assert.match(String(result.stdout), /SKIPPED:.*wasm/);
});
await test("Given Office readiness, when initialized, then engine and errors precede all associations", (): void => {
  const source = readFileSync(join(root, "excel/src/register.ts"), "utf8");
  const script = `
    import assert from 'node:assert/strict';
    import { stripTypeScriptTypes } from 'node:module';
    let ready, factory;
    const calls = [];
    globalThis.Office = { onReady: callback => { ready = callback; } };
    globalThis.CustomFunctions = {
      ErrorCode: { invalidNumber: 'num', notAvailable: 'na', invalidValue: 'value' },
      Error: class extends Error { constructor(code, message) { super(message); this.code = code; } },
      associate: id => calls.push(id),
    };
    globalThis.fetch = async url => {
      assert.ok(url.href.endsWith('/ricemath_descriptive_stats_wasm.wasm'));
      calls.push('fetch');
      return { ok: true, arrayBuffer: async () => new ArrayBuffer(0) };
    };
    const prefix = \`const functions = new Proxy({}, { get: () => () => 0 });
      async function load() { globalThis.trace.push('load'); return 'loaded'; }
      function setEngine(value) { if (value !== 'loaded') throw Error('engine'); globalThis.trace.push('engine'); }
      function setErrorFactory(value) { globalThis.saveFactory(value); }\`;
    globalThis.trace = calls;
    globalThis.saveFactory = value => { factory = value; calls.push('factory'); };
    const code = prefix + stripTypeScriptTypes(${JSON.stringify(source)}.replace(/^import .*;$/gm, '').replaceAll('import.meta.url', JSON.stringify('https://localhost:3000/excel/src/register.js')));
    const runtime = await import('data:text/javascript,' + encodeURIComponent(code));
    assert.deepEqual(calls, []);
    await ready();
    assert.deepEqual(calls.slice(0, 4), ['fetch', 'load', 'engine', 'factory']);
    assert.deepEqual(calls.slice(4).sort(), Object.keys(runtime.associations).sort());
    for (const [code, expected] of [['#NUM!', 'num'], ['#N/A', 'na'], ['#VALUE!', 'value']]) {
      const error = new factory(code, 'reason');
      assert.equal(error.code, expected); assert.equal(error.message, 'reason');
    }
    calls.length = 0;
    globalThis.fetch = async () => ({ ok: false, status: 404 });
    await assert.rejects(ready, /Module fetch failed: 404/);
    assert.deepEqual(calls, []);
  `;
  const result = spawnSync(process.execPath, ["--input-type=module", "-e", script], { encoding: "utf8" });
  assert.equal(result.status, 0, result.stderr);
});
