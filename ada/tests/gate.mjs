// Check the Ada gate when the build tool is absent, without running a build.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

const source = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const start = source.indexOf('export RICEMATH_ADA_BUILD=');
const end = source.indexOf('unset RICEMATH_ADA_BUILD', start);
assert.ok(start >= 0 && end > start);
const section = source.slice(start, end);

test('without gprbuild every Ada step skips even if other tools exist', () => {
  const directory = mkdtempSync(join(tmpdir(), 'stats-ada-gate-'));
  try {
    for (const tool of ['gnatformat', 'gnatcheck', 'gnatprove', 'gprls']) {
      const path = join(directory, tool);
      writeFileSync(path, '#!/bin/bash\necho "unexpected Ada tool invocation" >&2\nexit 9\n');
      chmodSync(path, 0o755);
    }
    const result = spawnSync('/bin/bash', ['-euc', `${section}\necho GATE GREEN`], {
      env: { HOME: directory, PATH: directory }, encoding: 'utf8', timeout: 1000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.equal(result.stderr, '');
    assert.deepEqual(result.stdout.trim().split('\n'), [
      'SKIPPED: gprbuild', 'SKIPPED: gnatformat', 'SKIPPED: gnatcheck',
      'SKIPPED: gnatprove', 'SKIPPED: aunit', 'GATE GREEN',
    ]);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
});
