// npm package test: node --test wasm/tests/package.mjs (standard library only, under 1 minute with a warm
// cargo cache). Builds the package content with wasm/build-npm.sh when it is missing, packs wasm/js with
// npm pack, installs the tarball offline into a temporary folder, imports @ricemath/stats from there and
// checks load() with no argument and load(bytes) against one recorded row of the fixture results.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const pkgDir = join(root, "wasm", "js");
const work = mkdtempSync(join(tmpdir(), "ricemath-npm-"));

/** @param {string} cmd @param {string[]} args @param {string} cwd */
function run(cmd, args, cwd) {
  const r = spawnSync(cmd, args, { cwd, encoding: "utf8", maxBuffer: 1 << 28 });
  assert.equal(r.status, 0, `${cmd} ${args.join(" ")} failed:\n${r.stdout}\n${r.stderr}`);
  return r.stdout;
}

const copied = ["stats.wasm", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"];
if (!copied.every((f) => existsSync(join(pkgDir, f)))) run("bash", [join(root, "wasm", "build-npm.sh")], root);

/** One f64 row with a value: [function number, argument bits, result bits]. */
function fixtureRow() {
  let tsv = join(root, "target", "wasm", "fixture_results.tsv");
  if (!existsSync(tsv)) {
    tsv = join(work, "fixture_results.tsv");
    writeFileSync(tsv, run("cargo", ["run", "--locked", "--quiet", "-p", "ricemath-stats-wasm", "--example", "fixture_results"], root));
  }
  for (const line of readFileSync(tsv, "utf8").split("\n")) {
    const [tag, type, number, , args, results, status] = line.split("\t");
    if (tag === "R" && type === "f64" && status === "0" && results !== "-" && args !== "-") return { number: Number(number), args, results };
  }
  throw new Error(`no f64 row with a value in ${tsv}`);
}

test("build-npm.sh output is in wasm/js and git-ignored", () => {
  for (const f of copied) {
    assert.ok(existsSync(join(pkgDir, f)), `missing ${f}`);
    const r = spawnSync("git", ["check-ignore", "-q", join("wasm", "js", f)], { cwd: root });
    assert.equal(r.status, 0, `${f} is not git-ignored`);
  }
  const bytes = readFileSync(join(pkgDir, "stats.wasm"));
  assert.deepEqual([...bytes.subarray(0, 4)], [0, 0x61, 0x73, 0x6d], "stats.wasm is not a WebAssembly module");
});

test("package.json: public, version of Cargo.toml, files list", () => {
  const pkg = JSON.parse(readFileSync(join(pkgDir, "package.json"), "utf8"));
  assert.equal("private" in pkg, false);
  const cargo = readFileSync(join(root, "Cargo.toml"), "utf8").match(/^version\s*=\s*"([^"]+)"/m);
  assert.ok(cargo);
  assert.equal(pkg.version, cargo[1]);
  assert.equal(pkg.name, "@ricemath/stats");
  for (const f of ["stats.js", "stats.d.ts", "stats.wasm", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.ok(pkg.files.includes(f), `files lacks ${f}`);
  }
  assert.equal(pkg.publishConfig.access, "public");
  assert.equal(pkg.repository.directory, "wasm/js");
});

test("npm pack tarball installs offline; load() and load(bytes) give the recorded bits", () => {
  const pkg = JSON.parse(readFileSync(join(pkgDir, "package.json"), "utf8"));
  const packed = JSON.parse(run("npm", ["pack", "--json", "--pack-destination", work], pkgDir));
  const listed = packed[0].files.map((/** @type {{path: string}} */ f) => f.path).sort();
  assert.ok(listed.includes("stats.wasm"), "the tarball has no stats.wasm");
  const allowed = new Set([...pkg.files, "package.json"]);
  for (const f of listed) assert.ok(allowed.has(f), `the tarball has ${f}, which is outside "files"`);
  console.log(`npm pack file list: ${listed.join(" ")}`);

  const app = join(work, "app");
  mkdirSync(app);
  writeFileSync(join(app, "package.json"), JSON.stringify({ name: "probe", private: true, type: "module" }));
  run("npm", ["install", "--offline", "--no-audit", "--no-fund", "--no-package-lock", join(work, packed[0].filename)], app);

  const row = fixtureRow();
  writeFileSync(join(app, "probe.mjs"), `
import { readFile } from "node:fs/promises";
import { load } from "@ricemath/stats";
const row = ${JSON.stringify(row)};
const scratch = new DataView(new ArrayBuffer(8));
const bits = (v) => { scratch.setFloat64(0, v); return scratch.getBigUint64(0).toString(16).padStart(16, "0"); };
const flat = (r) => (typeof r === "number" ? [r] : Array.isArray(r) ? r : Object.values(r));
const args = row.args.split(",").map((h) => BigInt("0x" + h));
const out = [];
for (const m of [await load(), await load(await readFile(new URL("./node_modules/@ricemath/stats/stats.wasm", import.meta.url)))]) {
  out.push(flat(m.f64.call(m.functionNames[row.number], args)).map(bits).join(","));
}
console.log(JSON.stringify(out));
`);
  const out = JSON.parse(run(process.execPath, ["probe.mjs"], app));
  assert.deepEqual(out, [row.results, row.results]);
});
