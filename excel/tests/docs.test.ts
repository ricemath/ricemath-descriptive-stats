//! Keep the Excel guide, runnable example, and function index consistent.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string): string {
  const start = document.indexOf(marker);
  assert.ok(start >= 0, "missing example output marker");
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)\\n```").exec(document.slice(start));
  assert.ok(match, `missing ${language} block after example marker`);
  return (match[1] ?? "") + "\n";
}

function sameLines(actual: string, expected: string, label: string): void {
  const found = actual.split("\n");
  const wanted = expected.split("\n");
  for (let index = 0; index < Math.max(found.length, wanted.length); index++) {
    assert.equal(found[index], wanted[index], `${label} line ${String(index + 1)}`);
  }
}

await test("Given the guide, when read, then required user sections and installation steps exist", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), section);
  }
  assert.match(document, /CustomFunctionsRuntime 1.1/);
  assert.ok(!document.includes("TODO"));
});

await test("Given the module, when the example runs, then its output and source equal the guide", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const modulePath = process.env.RICEMATH_STATS_WASM;
  assert.ok(modulePath, "RICEMATH_STATS_WASM is unset");
  const example = new URL("../examples/example.ts", import.meta.url);
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", fileURLToPath(example), modulePath],
    {
      encoding: "utf8",
      timeout: 10000,
    },
  );
  assert.equal(result.status, 0, result.stderr);
  sameLines(result.stdout, block(document, "text"), "example output");
  sameLines(await readFile(example, "utf8"), block(document, "ts"), "example source");
});

await test("Given an altered document output line, when compared, then the mismatch names that line", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const output = block(document, "text");
  const lines = output.split("\n");
  const original = lines[1];
  assert.ok(original);
  const changed = document.replace(original, "changed output");
  assert.throws((): void => {
    sameLines(output, block(changed, "text"), "example output");
  }, /example output line 2/);
});

await test("Given functions.json, when indexed, then every Excel id appears once in the guide table", async (): Promise<void> => {
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  const document = await readFile(documentUrl, "utf8");
  const ids = [...document.matchAll(/^\| `STATS\.([A-Z_]+)` \[details\]\(#[a-z_]+\) \|/gm)].map(
    (match: RegExpExecArray): string => match[1] ?? "",
  );
  assert.deepEqual(
    ids.sort(),
    metadata.functions.map((fn: { id: string }): string => fn.id).sort(),
  );
  for (const fn of metadata.functions) {
    const name = fn.id.toLowerCase();
    const section = document.split(`### ${name}\n`)[1]?.split("\n### ")[0];
    assert.ok(section, `missing section ${name}`);
    for (const label of [
      "In plain words",
      "Call",
      "Inputs",
      "Result",
      "Errors",
      "Example",
      "Method",
    ]) {
      assert.ok(section.includes(`**${label}:**`), `${name}: ${label}`);
    }
    assert.ok(section.includes("| Name | Type and size | Unit | Meaning | Limits |"), name);
  }
});

await test("Given the README, when read, then the Excel binding link appears once", async (): Promise<void> => {
  const readme = await readFile(new URL("../../README.md", import.meta.url), "utf8");
  assert.equal(
    [
      ...readme.matchAll(
        /\]\(https:\/\/github\.com\/ricemath\/ricemath-descriptive-stats\/blob\/main\/docs\/excel\.md\)/g,
      ),
    ].length,
    1,
  );
});

await test("Given the language pages, when read, then user sections are ordered and links are absolute", async (): Promise<void> => {
  for (const path of ["matlab.md", "excel.md"]) {
    const document = await readFile(new URL(`../../docs/${path}`, import.meta.url), "utf8");
    let previous = -1;
    for (const name of [
      "Install",
      "Quick start",
      "Functions",
      "Errors",
      "Number types",
      "Accuracy",
      "Release notes",
      "Help",
      "Technical notes",
    ]) {
      const position = document.indexOf(`\n## ${name}\n`);
      assert.ok(position > previous, `${path}: ${name}`);
      previous = position;
    }
    for (const link of document.matchAll(/\]\(([^)]+)\)/g)) {
      assert.match(link[1] ?? "", /^(https:\/\/|#)/, path);
    }
    assert.ok(document.trimEnd().endsWith("<!-- user-page -->"), path);
  }
});
