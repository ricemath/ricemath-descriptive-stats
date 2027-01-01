// Check the Ada gate when the build tool is absent, without running a build.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

const source = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const start = source.indexOf('export RICEMATH_ADA_BUILD=');
const end = source.indexOf('unset RICEMATH_ADA_BUILD', start);
assert.ok(start >= 0 && end > start);
const section = source.slice(start, end);
const functions = source.slice(source.indexOf('fail()'), source.indexOf('# A test may source'));

test('without gprbuild the Ada step fails before running a tool and names gprbuild', () => {
  const directory = mkdtempSync(join(tmpdir(), 'stats-ada-gate-'));
  try {
    for (const tool of ['gnatformat', 'gnatcheck', 'gnatprove', 'gprls']) {
      const path = join(directory, tool);
      writeFileSync(path, '#!/bin/bash\necho "unexpected Ada tool invocation" >&2\nexit 9\n');
      chmodSync(path, 0o755);
    }
    const result = spawnSync('/bin/bash', ['-euc', `${functions}\n${section}\necho GATE GREEN`], {
      env: { HOME: directory, PATH: directory }, encoding: 'utf8', timeout: 1000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.equal(result.stderr, 'MISSING TOOL: gprbuild\n');
    assert.equal(result.stdout, '');
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
});

// Run the helper checks even when the optional AUnit dependency is absent.
test('Ada reader, replay bounds, and float edge cases', { timeout: 55000 }, t => {
  const probe = spawnSync('gnatmake', ['--version'], { encoding: 'utf8' });
  if (probe.error?.code === 'ENOENT') {
    t.skip('gnatmake is unavailable');
    return;
  }
  assert.ifError(probe.error);
  assert.equal(probe.status, 0, probe.stderr);
  mkdirSync('target/ada/focused', { recursive: true });
  const build = spawnSync('nice', ['-n', '10', 'gnatmake', '-q', '-j2',
    '-gnat2022', '-gnatwa', '-gnatwe', '-gnata', '-gnatVa', '-gnatVF',
    '-ffp-contract=off', '-O1', '-Iada/src', '-Iada/tests',
    '-D', 'target/ada/focused', '-o', 'target/ada/check_helpers',
    'ada/tests/check_helpers.adb'], { encoding: 'utf8', timeout: 45000 });
  assert.ifError(build.error);
  assert.equal(build.status, 0, build.stdout + build.stderr);
  const run = spawnSync('target/ada/check_helpers', [], {
    encoding: 'utf8', timeout: 8000,
  });
  assert.ifError(run.error);
  assert.equal(run.status, 0, run.stdout + run.stderr);
  assert.match(run.stdout, /Ada reader, replay, and float checks passed/);
});

test('without the AUnit project the AUnit step fails and names AUnit', () => {
  const directory = mkdtempSync(join(tmpdir(), 'stats-ada-gate-'));
  try {
    for (const [tool, code] of [['gprbuild', 0], ['gprls', 4]]) {
      const path = join(directory, tool);
      writeFileSync(path, `#!/bin/bash\nexit ${code}\n`);
      chmodSync(path, 0o755);
    }
    const aunit = section.slice(section.indexOf('if ! command -v gprbuild'));
    assert.ok(aunit.startsWith('if ! command -v gprbuild'));
    const result = spawnSync('/bin/bash', ['-euc', `${aunit}\necho GATE GREEN`], {
      env: { HOME: directory, PATH: directory }, encoding: 'utf8', timeout: 5000,
    });
    assert.ifError(result.error);
    assert.notEqual(result.status, 0, result.stdout + result.stderr);
    assert.match(result.stderr, /AUnit is missing/);
    assert.doesNotMatch(result.stdout, /SKIPPED: aunit|GATE GREEN/);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
});
