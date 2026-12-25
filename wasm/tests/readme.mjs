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

const SECTIONS = ["# @ricemath/stats, for JavaScript and TypeScript", "## Install", "## Quick start",
  "## Functions", "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help",
  "## Technical notes"];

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

test("every link starts with https:// or is a # link inside the page", () => {
  const targets = linkTargets(readme);
  assert.ok(targets.length > 0, "the README has no link");
  assert.deepEqual(targets.filter((target) => !target.startsWith("https://") && !target.startsWith("#")), []);
});

test("no line names ricemath-descriptive-stats-rust", () => {
  assert.deepEqual(oldNameFailures(readme), []);
});

test("the old name check fails and names the line", () => {
  const bad = "see https://github.com/ricemath/ricemath-descriptive-stats-rust";
  const lineNumber = readme.split("\n").length + 1;
  assert.deepEqual(oldNameFailures(`${readme}\n${bad}`), [`line ${lineNumber} names the old repository: ${bad}`]);
});

/** The first js block of a subsection of the page. @param {string} title */
function quickStart(title) {
  const section = readme.split(`\n### ${title}\n`)[1]?.split("\n#")[0];
  const code = section?.match(/^```js\n([\s\S]*?)^```$/m)?.[1];
  assert.ok(code, `no js block in ### ${title}`);
  return code;
}

/** The lines that a program must print: the text of each `// =>` comment. @param {string} code */
const expectedLines = (code) => [...code.matchAll(/^\s*\/\/ => (.*)$/gm)].map((m) => m[1]);

test("the Node examples run on the packed package and print the output of their comments", (t) => {
  const programs = ["In Node", "An error"].map(quickStart);
  for (const code of programs) assert.ok(expectedLines(code).length > 0, "an example has no // => comment");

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
  programs.forEach((code, i) => {
    writeFileSync(join(app, `example${i}.mjs`), code);
    assert.deepEqual(run(process.execPath, [`example${i}.mjs`], app).trimEnd().split("\n"), expectedLines(code));
  });
});

test("every function example runs and prints the output that the page shows", async () => {
  const target = resolve(root, process.env.CARGO_TARGET_DIR ?? "target");
  const wasm = join(target, "wasm32-unknown-unknown", "release", "ricemath_descriptive_stats_wasm.wasm");
  const { load } = await import(join(pkgDir, "stats.js"));
  const m = await load(readFileSync(wasm));
  const section = readme.split("\n## Functions\n")[1].split("\n## Errors\n")[0];
  const blocks = [...section.matchAll(/^### `(\w+)`\n[\s\S]*?^ {2}```js\n([\s\S]*?)^ {2}```$/gm)];
<<<<<<< HEAD
  assert.equal(blocks.length, 54, "each of the 54 functions needs one js example");
=======
  assert.equal(blocks.length, 61, "each of the 61 functions needs one js example");
>>>>>>> origin/dev-001
  const AsyncFunction = Object.getPrototypeOf(async () => {}).constructor;
  for (const [, name, indented] of blocks) {
    const code = indented.replace(/^ {2}/gm, "");
    const lines = [];
    const real = console.log;
    console.log = (...a) => lines.push(a.join(" "));
    try {
      await new AsyncFunction("m", code)(m);
    } finally {
      console.log = real;
    }
    assert.deepEqual(lines, expectedLines(code), `example of ${name}`);
  }
});
