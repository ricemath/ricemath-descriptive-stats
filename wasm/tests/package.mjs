// npm package test: node --test wasm/tests/package.mjs (standard library only, under 1 minute with a warm
// cargo cache). Builds the package content with wasm/build-npm.sh when it is missing, packs wasm/js with
// npm pack, installs the tarball offline into a temporary folder, imports @ricemath/stats from there and
// checks load() with no argument and load(bytes) against one recorded row of the fixture results.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { gunzipSync } from "node:zlib";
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
    writeFileSync(tsv, run("cargo", ["run", "--locked", "--quiet", "-p", "ricemath-descriptive-stats-wasm", "--example", "fixture_results", "--", "all"], root));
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

/** Root Cargo.toml repository URL and version. */
function rootCargo() {
  const text = readFileSync(join(root, "Cargo.toml"), "utf8");
  const version = text.match(/^version\s*=\s*"([^"]+)"/m);
  const repo = text.match(/^repository\s*=\s*"([^"]+)"/m);
  assert.ok(version, "root Cargo.toml has no version");
  assert.ok(repo, "root Cargo.toml has no repository");
  return { version: version[1], repository: repo[1] };
}

/** Returns a list of failure messages; each message names the field that failed. */
function metadataFailures(pkg, cargo) {
  const fails = [];
  if (pkg.repository?.url !== "git+" + cargo.repository + ".git") fails.push(`repository.url must be "git+${cargo.repository}.git" (is "${pkg.repository?.url}")`);
  if (!String(pkg.homepage ?? "").startsWith(cargo.repository)) fails.push(`homepage must start with "${cargo.repository}"`);
  if (!String(pkg.bugs?.url ?? "").startsWith(cargo.repository)) fails.push(`bugs.url must start with "${cargo.repository}"`);
  if (pkg.version !== cargo.version) fails.push(`version must equal the root Cargo.toml version "${cargo.version}" (is "${pkg.version}")`);
  if (!Array.isArray(pkg.keywords) || pkg.keywords.length === 0) fails.push("keywords must be a non-empty list");
  return fails;
}

test("package.json metadata matches the root Cargo.toml repository", () => {
  const pkg = JSON.parse(readFileSync(join(pkgDir, "package.json"), "utf8"));
  const cargo = rootCargo();
  assert.deepEqual(metadataFailures(pkg, cargo), []);
});

test("package.json metadata check fails on the old repository name", () => {
  const pkg = JSON.parse(readFileSync(join(pkgDir, "package.json"), "utf8"));
  pkg.repository.url = "git+https://github.com/ricemath/ricemath-descriptive-stats-rust.git";
  const fails = metadataFailures(pkg, rootCargo());
  assert.ok(fails.some((m) => m.includes("repository.url")), `no failure names repository.url: ${fails.join("; ")}`);
});

test("npm pack tarball installs offline; load() and load(bytes) give the recorded bits", () => {
  const pkg = JSON.parse(readFileSync(join(pkgDir, "package.json"), "utf8"));
  const packed = JSON.parse(run("npm", ["pack", "--json", "--pack-destination", work], pkgDir));
  const listed = packed[0].files.map((/** @type {{path: string}} */ f) => f.path).sort();
  assert.ok(listed.includes("stats.wasm"), "the tarball has no stats.wasm");
  const allowed = new Set([...pkg.files, "package.json"]);
  for (const f of listed) assert.ok(allowed.has(f), `the tarball has ${f}, which is outside "files"`);
  console.log(`npm pack file list: ${listed.join(" ")}`);
  const tarText = gunzipSync(readFileSync(join(work, packed[0].filename))).toString("latin1");
  assert.equal(tarText.includes("ricemath-descriptive-stats-rust"), false, "the tarball contains the old name ricemath-descriptive-stats-rust");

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
