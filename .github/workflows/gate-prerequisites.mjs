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
  'javac', 'java', 'javadoc', 'dotnet', 'R', 'Rscript',
  'c++', 'cargo', 'cc', 'clang-tidy', 'cobc', 'cppcheck', 'fpm', 'g++', 'gcc', 'gfortran', 'go', 'gofumpt',
  'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style', 'mkoctfile', 'nm', 'node',
  'octave', 'perl', 'perlcritic', 'perltidy', 'podchecker', 'prove', 'python3', 'ruff', 'rustup', 'staticcheck', 'tsc',
  'gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', 'qemu-aarch64', 'aarch64-linux-gnu-gcc',
  'x86_64-w64-mingw32-gcc', 'wine', 'pyright', 'maturin', 'pkg-config',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown'];

function writeStub(directory, name, body) {
  const path = join(directory, name);
  writeFileSync(path, `#!/bin/bash\n${body}\n`);
  chmodSync(path, 0o755);
}

function runGate({ missingTool, missingTarget, rustupFailure = false, homeGnatcheck = false,
  preflightOnly = false } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'stats-gate-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    for (const tool of tools) {
      if (tool === missingTool) continue;
      let directory = bin;
      if (tool === 'gnatcheck' && homeGnatcheck) {
        directory = join(root, '.local/opt/gnatcheck/gate-bin');
        mkdirSync(directory, { recursive: true });
      }
      let body = 'exit 0';
      if (tool === 'rustup') {
        const listed = targets.filter((name) => name !== missingTarget);
        const quoted = listed.map((name) => `'${name}'`).join(' ');
        body = rustupFailure ? 'exit 9' : `printf '%s\\n' ${quoted}`;
      }
      if (tool === 'cargo') {
        body = preflightOnly ? 'exit 0' : 'echo "unexpected cargo invocation" >&2; exit 73';
      }
      writeStub(directory, tool, body);
    }
    const source = readFileSync(gate, 'utf8');
    let args = [gate];
    if (preflightOnly) {
      const end = source.indexOf('\ncd "$(dirname');
      assert.ok(end > 0, 'preflight must end before gate steps');
      args = ['-c', `${source.slice(0, end)}\nprintf 'PREREQUISITES OK\\n'`];
    }
    return spawnSync('/bin/bash', args, {
      cwd: root,
      env: { HOME: root, PATH: bin },
      encoding: 'utf8',
      timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('preflight finds gnatcheck in its tool folder before checking prerequisites', () => {
  const result = runGate({ homeGnatcheck: true, preflightOnly: true });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
  assert.equal(result.stdout, 'PREREQUISITES OK\n');
  assert.equal(result.stderr, '');
});

function check(result, message) {
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 1);
  const output = `${result.stdout}${result.stderr}`;
  assert.ok(output.includes(message), output);
  assert.doesNotMatch(output, /SKIPPED/);
  assert.doesNotMatch(output, /GATE GREEN/);
  assert.doesNotMatch(output, /unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before a build`, () => {
    check(runGate({ missingTool: tool }), `MISSING TOOL: ${tool}`);
  });
}

for (const target of targets) {
  test(`missing Rust target ${target} fails before a build`, () => {
    check(
      runGate({ missingTarget: target }),
      `MISSING TOOL: Rust target ${target}`,
    );
  });
}

test('Rust target discovery failure is diagnosed', () => {
  check(runGate({ rustupFailure: true }), 'MISSING TOOL: rustup target list');
});

test('the gate requires the same tools and Rust targets', () => {
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('\nrequire_tools ');
  assert.ok(start !== -1);
  const block = source.slice(start + 1, source.indexOf('\n\n', start + 1)).replace(/\\\n/g, ' ');
  const words = block.trim().split(/\s+/);
  for (const name of tools) assert.ok(words.includes(name), name);
  for (const name of targets) assert.ok(words.includes(`target:${name}`), name);
  const programs = words.slice(1).filter((name) => !name.includes(':'));
  assert.deepEqual(programs.toSorted(), tools.toSorted());
});

test('require_tools names every missing tool at one time and exits 1', () => {
  const result = spawnSync('/bin/bash', ['-c', `GATE_FUNCTIONS_ONLY=1 source "${gate}"; require_tools nosuchtool-a nosuchtool-b`], {
    env: { HOME: '/nonexistent', PATH: '/usr/bin:/bin' }, encoding: 'utf8',
  });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /MISSING TOOL: nosuchtool-a\nMISSING TOOL: nosuchtool-b/);
});

test('the setup installs no tool, language or Rust target', () => {
  // The tools come from the shared gate image; the setup only fetches crates for this repository.
  const setup = readFileSync(join(repo, '.github/workflows/gate-setup.sh'), 'utf8');
  const installers = [/apt-get/, /\bapt\b/, /\bnpm\s+install/, /\bpip3?\s+install/, /\bgo\s+install/,
    /rustup\s+(toolchain|target|component)\s+(install|add)/, /\bsudo\b/, /\bcpanm?\b/, /\bgem\s+install/];
  for (const pattern of installers) {
    assert.doesNotMatch(setup, pattern);
  }
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
});

test('named steps do not skip a missing tool or Rust target', () => {
  const source = readFileSync(gate, 'utf8');
  assert.doesNotMatch(source, /\bhave_go\b/);
  assert.doesNotMatch(source, /\bhave\(\)/);
  const skipped = source.split('\n').filter((line) => line.includes('SKIPPED'));
  assert.equal(skipped.length, 0);
  for (const line of skipped) {
    assert.match(line, /no C files|no JavaScript files|excel\/manifest\.xml|excel\/tools\/addin\.mjs|\$xll_why|SKIPPED: (gprbuild|gnatformat|gnatcheck|gnatprove|qemu-aarch64)"$/);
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

test('CI runs the gate in the shared image with a full checkout, setup, prerequisite tests and the project gate', () => {
  const source = readFileSync(join(repo, '.github/workflows/ci.yml'), 'utf8');
  assert.match(source, /^name: gate$/m);
  assert.match(source, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n/m);
  assert.match(source, /^permissions:\n  contents: read$/m);
  assert.match(source, /runs-on: ubuntu-24\.04/);
  assert.match(source, /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}$/m);
  assert.match(source, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n\s+with:\n\s+fetch-depth: 0\n/);
  assert.match(source, /run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"/);
  const commands = ['bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs', 'nice -n 10 tools/gate.sh'];
  let previous = -1;
  for (const command of commands) {
    const index = source.indexOf(`run: ${command}`);
    assert.ok(index > previous, command);
    previous = index;
  }
  assert.doesNotMatch(source, /rustup|dtolnay|setup-node|setup-go|apt-get|npm install|pip install/);
  const pinned = runPin(null);
  assert.equal(pinned.status, 0, `${pinned.stdout}${pinned.stderr}`);
});

function packageList() {
  // The files of this repository that the include list of Cargo.toml packs, as cargo lists them.
  const list = ['.cargo_vcs_info.json', 'Cargo.lock', 'Cargo.toml', 'Cargo.toml.orig', 'README.md',
    'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE', 'PROVENANCE.md', 'CHANGELOG.md', 'CITATION.cff'];
  for (const folder of ['src', 'tests', 'examples']) {
    for (const name of readdirSync(join(repo, folder), { recursive: true })) {
      const path = `${folder}/${name}`;
      if (statSync(join(repo, path)).isFile()) list.push(path);
    }
  }
  return list;
}

function runPackage(cargoBody) {
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('# package-check: start\n');
  const end = source.indexOf('# package-check: end');
  assert.ok(start !== -1 && end > start, 'package gate step must exist');
  const root = mkdtempSync(join(tmpdir(), 'stats-package-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    writeStub(bin, 'cargo', cargoBody);
    return spawnSync('/bin/bash', ['-c', source.slice(start, end)], {
      cwd: repo,
      encoding: 'utf8',
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
      timeout: 30000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function listStub(list) {
  return `cat <<'LIST'\n${list.join('\n')}\nLIST`;
}

test('the package list of this repository passes and prints the count and size', () => {
  const list = packageList();
  const result = runPackage(listStub(list));
  assert.ifError(result.error);
  assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
  assert.match(result.stdout, new RegExp(`^crates\\.io package: ok, ${list.length} files, archive \\d+ bytes$`, 'm'));
});

test('an extra path in the package list fails and the message names it', () => {
  const result = runPackage(listStub([...packageList(), 'tools/gate.sh']));
  assert.equal(result.status, 1, `${result.stdout}${result.stderr}`);
  assert.match(result.stderr, /path not allowed in the package: tools\/gate\.sh/);
});

test('a package list without LICENSE-MIT fails', () => {
  const result = runPackage(listStub(packageList().filter((path) => path !== 'LICENSE-MIT')));
  assert.equal(result.status, 1, `${result.stdout}${result.stderr}`);
  assert.match(result.stderr, /required path missing from the package: LICENSE-MIT/);
});

test('a failing cargo package fails the package step', () => {
  const result = runPackage('exit 1');
  assert.equal(result.status, 1, `${result.stdout}${result.stderr}`);
  assert.match(result.stderr, /cargo package --list failed/);
});

function checkReleaseWorkflow(source) {
  assert.match(source, /^name: release$/m);
  assert.match(source, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n\nenv:\n/m);
  assert.doesNotMatch(source, /pull_request|schedule|branches/);
  assert.equal((source.match(/secrets\./g) ?? []).length, 0);
  const publish = source.slice(source.indexOf('\n  publish-crate:\n'));
  const check = source.slice(source.indexOf('\n  check:\n'), source.indexOf('\n  publish-crate:\n'));
  assert.ok(check.length > 0 && publish.length > 0, 'jobs check and publish-crate must exist');
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write$/m);
  assert.equal((source.match(/id-token/g) ?? []).length, 1);
  assert.doesNotMatch(check, /id-token/);
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /run: cargo package --locked/);
  assert.match(publish, /id: exists/);
  assert.match(publish, /id: auth/);
  assert.equal((source.match(/CARGO_REGISTRY_TOKEN/g) ?? []).length, 1);
  assert.match(publish, /^      - run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}$/m);
  for (const line of source.split('\n').filter((text) => /^\s*-?\s*uses:/.test(text))) {
    assert.match(line, /@[0-9a-f]{40} # \S+$/, line);
  }
}

test('the release workflow runs on v tags, a manual start runs only the check job, and publishes with trusted publishing', () => {
  checkReleaseWorkflow(readFileSync(join(repo, '.github/workflows/release.yml'), 'utf8'));
});

test('the release workflow mutations fail the check: a stored token, id-token in the check job, no environment', () => {
  const source = readFileSync(join(repo, '.github/workflows/release.yml'), 'utf8');
  const mutations = [
    source.replace('CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}', 'CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}'),
    source
      .replace('    environment: crates-io\n    permissions:\n      contents: read\n      id-token: write\n',
        '    environment: crates-io\n    permissions:\n      contents: read\n')
      .replace('  check:\n    runs-on: ubuntu-24.04\n', '  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n'),
    source.replace('    environment: crates-io\n', ''),
  ];
  for (const mutated of mutations) {
    assert.notEqual(mutated, source, 'each mutation must change the file');
    assert.throws(() => checkReleaseWorkflow(mutated), assert.AssertionError);
  }
});
