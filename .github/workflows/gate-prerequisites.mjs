// A missing tool or Rust target fails the gate before any build.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import {
  chmodSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const gate = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const repo = fileURLToPath(new URL('../..', import.meta.url));
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go', 'gofumpt',
  'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style', 'mkoctfile', 'nm', 'node',
  'octave', 'perl', 'perlcritic', 'perltidy', 'podchecker', 'prove', 'python3', 'ruff', 'rustup', 'staticcheck', 'tsc',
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
    assert.match(line, /no C files|no JavaScript files|excel\/manifest\.xml|excel\/tools\/addin\.mjs|\$xll_why/);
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
  const result = runPin({});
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

function runRelease(files = null) {
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('# release-check: start\n');
  const end = source.indexOf('# release-check: end');
  assert.ok(start !== -1 && end > start, 'release gate step must exist');
  const root = mkdtempSync(join(tmpdir(), 'stats-release-'));
  try {
    if (files) {
      for (const [name, text] of Object.entries(files)) {
        writeFileSync(join(root, name), text);
      }
    }
    return spawnSync('/bin/bash', ['-c', source.slice(start, end)], {
      cwd: files ? root : repo,
      encoding: 'utf8',
      timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function releaseFiles() {
  return Object.fromEntries(['CITATION.cff', '.zenodo.json'].map((name) => [
    name, readFileSync(join(repo, name), 'utf8'),
  ]));
}

function expectRelease(files, status) {
  const result = runRelease(files);
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, status, `${result.stdout}${result.stderr}`);
}

test('real release files pass with empty owner fields', () => {
  expectRelease(null, 0);
});

test('a filled CITATION.cff DOI fails the release step', () => {
  const files = releaseFiles();
  files['CITATION.cff'] += '\ndoi: "10.0000/example"\n';
  expectRelease(files, 1);
});

test('a filled Zenodo DOI fails the release step', () => {
  const files = releaseFiles();
  const metadata = JSON.parse(files['.zenodo.json']);
  metadata.doi = '10.0000/example';
  files['.zenodo.json'] = JSON.stringify(metadata);
  expectRelease(files, 1);
});

test('release metadata rejects invalid JSON and mismatched titles or licenses', () => {
  for (const [key, value] of [['title', 'different'], ['license', 'MIT'],
    ['publication_date', '2026-12-04']]) {
    const files = releaseFiles();
    const metadata = JSON.parse(files['.zenodo.json']);
    metadata[key] = value;
    files['.zenodo.json'] = JSON.stringify(metadata);
    expectRelease(files, 1);
  }
  const files = releaseFiles();
  files['.zenodo.json'] = '{';
  expectRelease(files, 1);
});

test('each creator ORCID and each citation owner field must be blank', () => {
  const files = releaseFiles();
  const metadata = JSON.parse(files['.zenodo.json']);
  metadata.creators.push({ name: 'Rice, Kevin J.', orcid: 'filled' });
  expectRelease({ ...files, '.zenodo.json': JSON.stringify(metadata) }, 1);
  for (const key of ['orcid', 'doi', 'date-released']) {
    expectRelease({ ...files, 'CITATION.cff': `${files['CITATION.cff']}\n${key}: "filled"\n` }, 1);
    expectRelease({ ...files, 'CITATION.cff': `${files['CITATION.cff']}\n${key}: ""\n` }, 0);
  }
});

test('CI runs setup, prerequisite tests and the project gate for pushes and pull requests', () => {
  const source = readFileSync(join(repo, '.github/workflows/ci.yml'), 'utf8');
  assert.match(source, /^name: gate$/m);
  assert.match(source, /^on: \[push, pull_request\]$/m);
  assert.match(source, /^permissions:\n  contents: read$/m);
  assert.match(source, /runs-on: ubuntu-24\.04/);
  const commands = ['bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs', 'nice -n 10 tools/gate.sh'];
  let previous = -1;
  for (const command of commands) {
    const index = source.indexOf(`run: ${command}`);
    assert.ok(index > previous, command);
    previous = index;
  }
  assert.match(source, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n\s+rustup default 1\.100\.1/);
  assert.doesNotMatch(source, /dtolnay\/rust-toolchain/);
  const pinned = runPin(null);
  assert.equal(pinned.status, 0, `${pinned.stdout}${pinned.stderr}`);
});
