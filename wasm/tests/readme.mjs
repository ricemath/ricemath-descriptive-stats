// npm page test: node --test wasm/tests/readme.mjs (standard library only). Builds the module with cargo,
// stages the files of wasm/js in a temporary folder, packs them with npm pack, installs the tarball offline
// and runs the first Node example of wasm/js/README.md there. Writes nothing into wasm/js.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const pkgDir = join(root, "wasm", "js");
const readme = readFileSync(join(pkgDir, "README.md"), "utf8");

const SECTIONS = ["# @ricemath/stats", "## Install", "## Example (Node)", "## Example (browser)",
  "## Functions", "## Errors", "## Numbers and accuracy", "## Documentation", "## Licence"];

/** @param {string} cmd @param {string[]} args @param {string} cwd */
function run(cmd, args, cwd) {
  const r = spawnSync(cmd, args, { cwd, encoding: "utf8", maxBuffer: 1 << 28 });
  assert.equal(r.status, 0, `${cmd} ${args.join(" ")} failed:\n${r.stdout}\n${r.stderr}`);
  return r.stdout;
}

/** Level 1 and 2 headings outside code blocks. @param {string} text */
function headings(text) {
  let fenced = false;
  return text.split("\n").filter((line) => {
    if (line.startsWith("```")) fenced = !fenced;
    return !fenced && /^##? /.test(line);
  });
}

/** Targets of inline links, reference definitions, autolinks, HTML attributes and bare URLs.
 * @param {string} text */
function linkTargets(text) {
  const patterns = [/\]\(\s*([^)\s]*)/g, /^\s*\[[^\]]+\]:\s*(\S+)/gm, /<([a-z][a-z0-9+.-]*:[^>\s]*)>/gi,
    /\b(?:href|src)\s*=\s*["']([^"']*)/gi, /\b([a-z][a-z0-9+.-]*:\/\/[^\s)>"'`]*)/gi];
  return patterns.flatMap((p) => [...text.matchAll(p)].map((m) => m[1]));
}

/** One message for each line that names the old repository. @param {string} text */
function oldNameFailures(text) {
  return text.split("\n").flatMap((line, i) =>
    line.includes("ricemath-descriptive-stats-rust") ? [`line ${i + 1} names the old repository: ${line}`] : []);
}

test("the sections are present and in order", () => {
  assert.deepEqual(headings(readme), SECTIONS);
});

test("every link starts with https://", () => {
  const targets = linkTargets(readme);
  assert.ok(targets.length > 0, "the README has no link");
  assert.deepEqual(targets.filter((target) => !target.startsWith("https://")), []);
});

test("no line names ricemath-descriptive-stats-rust", () => {
  assert.deepEqual(oldNameFailures(readme), []);
});

test("the old name check fails and names the line", () => {
  const bad = "see https://github.com/ricemath/ricemath-descriptive-stats-rust";
  const lineNumber = readme.split("\n").length + 1;
  assert.deepEqual(oldNameFailures(`${readme}\n${bad}`), [`line ${lineNumber} names the old repository: ${bad}`]);
});

test("the first Node example runs on the packed package and prints the output of its comments", (t) => {
  const section = readme.split("\n## Example (Node)\n")[1]?.split("\n## ")[0];
  const code = section?.match(/^```js\n([\s\S]*?)^```$/m)?.[1];
  assert.ok(code, "no js block in ## Example (Node)");
  const expected = [...code.matchAll(/^\s*\/\/ => (.*)$/gm)].map((m) => m[1]);
  assert.ok(expected.length > 0, "the example has no // => comment");

  const work = mkdtempSync(join(tmpdir(), "ricemath-npm-readme-"));
  t.after(() => rmSync(work, { recursive: true, force: true }));
  run("cargo", ["build", "--offline", "--locked", "--release", "--target", "wasm32-unknown-unknown",
    "-p", "ricemath-descriptive-stats-wasm"], root);
  const target = resolve(root, process.env.CARGO_TARGET_DIR ?? "target");
  const staged = join(work, "package");
  mkdirSync(staged);
  for (const f of ["package.json", "stats.js", "stats.d.ts", "README.md"]) copyFileSync(join(pkgDir, f), join(staged, f));
  for (const f of ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) copyFileSync(join(root, f), join(staged, f));
  copyFileSync(join(target, "wasm32-unknown-unknown", "release", "ricemath_descriptive_stats_wasm.wasm"), join(staged, "stats.wasm"));
  const packed = JSON.parse(run("npm", ["pack", "--json", "--pack-destination", work], staged));

  const app = join(work, "app");
  mkdirSync(app);
  writeFileSync(join(app, "package.json"), JSON.stringify({ name: "probe", private: true, type: "module" }));
  run("npm", ["install", "--offline", "--no-audit", "--no-fund", "--no-package-lock", join(work, packed[0].filename)], app);
  writeFileSync(join(app, "example.mjs"), code);
  assert.deepEqual(run(process.execPath, ["example.mjs"], app).trimEnd().split("\n"), expected);
});
