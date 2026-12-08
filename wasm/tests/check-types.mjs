// Names of wasm/js/stats.js against wasm/js/stats.d.ts and package.json; standard library only.
// Usage: node check-types.mjs <module.wasm>
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";

const dir = new URL("../js/", import.meta.url);
const js = await readFile(new URL("stats.js", dir), "utf8");
const dts = await readFile(new URL("stats.d.ts", dir), "utf8");
const pkg = JSON.parse(await readFile(new URL("package.json", dir), "utf8"));
const set = (a) => [...new Set(a)].sort();

assert.ok(!/^\s*export\s*\{/m.test(js) && !/export\s+default/.test(js), "stats.js must use named declarations only");
const wrapper = await import(new URL("stats.js", dir).href);
const jsNames = set([...js.matchAll(/^export\s+(?:async\s+)?(?:const|let|var|function|class)\s+([A-Za-z_$][\w$]*)/gm)].map((r) => r[1]));
assert.deepEqual(jsNames, set(Object.keys(wrapper)), "value exports of stats.js differ from the module");
const dtsNames = set([...dts.matchAll(/^export\s+(?:declare\s+)?(?:const|let|var|function|class)\s+([A-Za-z_$][\w$]*)/gm)].map((r) => r[1]));
assert.deepEqual(dtsNames, jsNames, "value declarations of stats.d.ts differ from stats.js");

const body = /export interface Functions \{\n([\s\S]*?)\n\}/.exec(dts)?.[1] ?? "";
const declared = set([...body.matchAll(/^\s*(?:readonly\s+)?([A-Za-z_$][\w$]*)\s*[(:]/gm)].map((r) => r[1]));
const m = await wrapper.load(await readFile(process.argv[2]));
assert.deepEqual(declared, set(Object.keys(m.f64)), "Functions differs from the members of f64");
assert.deepEqual(set(Object.keys(m.f32)), set(Object.keys(m.f64)), "f32 and f64 members differ");

assert.equal(pkg.private, undefined, "package.json must not be private: it is the npm package @ricemath/stats");
assert.equal(pkg.publishConfig?.access, "public", "package.json must publish with public access");
for (const key of ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"]) assert.equal(pkg[key], undefined, `package.json has ${key}`);
console.log(`types check: ${jsNames.length} value exports, ${declared.length} members declared`);
