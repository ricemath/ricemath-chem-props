import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const start = gate.indexOf('ada_tool()');
const end = gate.indexOf('step "C library: header is generated"', start);
assert.ok(start >= 0 && end > start, 'Ada gate steps must exist');
const steps = gate.slice(start, end);

test('Given no gprbuild, when Ada gate steps run, then all five steps skip', () => {
  const bin = mkdtempSync(join(tmpdir(), 'chemprops-ada-gate-'));
  // Other Ada tools must not run when the project builder is absent.
  for (const tool of ['gnatformat', 'gnatcheck', 'gnatprove', 'gprls']) {
    writeFileSync(join(bin, tool), '#!/bin/bash\nexit 79\n', { mode: 0o755 });
  }
  const result = spawnSync('/bin/bash', ['-c',
    `set -euo pipefail\nstep() { :; }\n${steps}\necho 'GATE GREEN'\n`,
  ], { env: { PATH: bin }, encoding: 'utf8', timeout: 1000 });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.equal(result.stdout, [
    'SKIPPED: gprbuild', 'SKIPPED: gnatformat', 'SKIPPED: gnatcheck',
    'SKIPPED: gnatprove', 'SKIPPED: aunit', 'GATE GREEN', '',
  ].join('\n'));
});
