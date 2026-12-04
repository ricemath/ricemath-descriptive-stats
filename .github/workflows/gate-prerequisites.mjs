// A missing tool or Rust target fails the gate before any build.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const gate = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const repo = fileURLToPath(new URL('../..', import.meta.url));
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go', 'gofumpt',
  'goimports', 'golangci-lint', 'nm', 'node', 'perl', 'perlcritic', 'perltidy',
  'podchecker', 'prove', 'python3', 'ruff', 'rustup', 'staticcheck', 'tsc',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown'];

function writeStub(directory, name, body) {
  const path = join(directory, name);
  writeFileSync(path, `#!/bin/bash\n${body}\n`);
  chmodSync(path, 0o755);
}

function runGate({ missingTool, missingTarget, rustupFailure = false } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'stats-gate-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    for (const tool of tools) {
      if (tool === missingTool) continue;
      let body = 'exit 0';
      if (tool === 'rustup') {
        const listed = targets.filter((name) => name !== missingTarget);
        const quoted = listed.map((name) => `'${name}'`).join(' ');
        body = rustupFailure ? 'exit 9' : `printf '%s\\n' ${quoted}`;
      }
      if (tool === 'cargo') {
        body = 'echo "unexpected cargo invocation" >&2; exit 73';
      }
      writeStub(bin, tool, body);
    }
    return spawnSync('/bin/bash', [gate], {
      cwd: root,
      env: { HOME: root, PATH: bin },
      encoding: 'utf8',
      timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function check(result, message) {
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 1);
  const output = `${result.stdout}${result.stderr}`;
  assert.ok(output.includes(`gate: ERROR: ${message}`), output);
  assert.doesNotMatch(output, /SKIPPED/);
  assert.doesNotMatch(output, /GATE GREEN/);
  assert.doesNotMatch(output, /unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before a build`, () => {
    check(runGate({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}

for (const target of targets) {
  test(`missing Rust target ${target} fails before a build`, () => {
    check(
      runGate({ missingTarget: target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`,
    );
  });
}

test('Rust target discovery failure is diagnosed', () => {
  check(runGate({ rustupFailure: true }), 'cannot list installed Rust targets');
});

test('the gate requires the same tools and Rust targets', () => {
  const source = readFileSync(gate, 'utf8');
  const toolLine = source.match(/for tool in (.+); do/);
  const targetLine = source.match(/for target in (.+); do/);
  assert.ok(toolLine);
  assert.ok(targetLine);
  assert.deepEqual(toolLine[1].trim().split(/\s+/), tools);
  assert.deepEqual(targetLine[1].trim().split(/\s+/), targets);
});

test('named steps do not skip a missing tool or Rust target', () => {
  const source = readFileSync(gate, 'utf8');
  assert.doesNotMatch(source, /\bhave_go\b/);
  assert.doesNotMatch(source, /\bhave\(\)/);
  const skipped = source.split('\n').filter((line) => line.includes('SKIPPED'));
  assert.ok(skipped.length > 0);
  for (const line of skipped) {
    assert.match(line, /no C files|no JavaScript files|excel\/manifest\.xml|excel\/tools\/addin\.mjs/);
  }
  const race = source.slice(
    source.indexOf('step "Go: tests with the race detector'),
    source.indexOf('step "Go: cross builds'),
  );
  assert.match(race, /CGO_ENABLED=1/);
  assert.doesNotMatch(race, /CGO_ENABLED=0|SKIPPED/);
});

function pinSource() {
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('# pin-check: start\n');
  const end = source.indexOf('# pin-check: end');
  assert.ok(start !== -1 && end > start);
  return source.slice(start, end);
}

function runPin(files) {
  const root = mkdtempSync(join(tmpdir(), 'stats-pin-'));
  try {
    if (files) {
      mkdirSync(join(root, '.github/workflows'), { recursive: true });
      for (const [name, text] of Object.entries(files)) {
        writeFileSync(join(root, '.github/workflows', name), text);
      }
    }
    const script = [
      'set -euo pipefail',
      'fail() { printf \'gate: ERROR: %s\\n\' "$*" >&2; exit 1; }',
      pinSource(),
      'check_workflow_action_pins',
    ].join('\n');
    return spawnSync('/bin/bash', ['-c', script], {
      cwd: files ? root : repo,
      encoding: 'utf8',
      timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('no workflow file passes the pin check', () => {
  const result = runPin(null);
  assert.ifError(result.error);
  assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
});

test('an unpinned uses line fails the pin check', () => {
  const result = runPin({
    'ci.yml': 'jobs:\n  gate:\n    steps:\n      - uses: actions/checkout@v4\n',
  });
  assert.ifError(result.error);
  assert.equal(result.status, 1);
  assert.match(`${result.stdout}${result.stderr}`, /not pinned by full commit hash/);
  assert.doesNotMatch(`${result.stdout}${result.stderr}`, /GATE GREEN/);
});

test('a pinned uses line passes the pin check', () => {
  const hash = '0123456789abcdef0123456789abcdef01234567';
  const result = runPin({
    'ci.yml': [
      `      - uses: actions/checkout@${hash} # v4`,
      `        uses: owner/repo/path@${hash} # v1`,
      '',
    ].join('\n'),
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
});
