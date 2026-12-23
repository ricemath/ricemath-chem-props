// Given the published native binding examples, when compiled or interpreted, then
// each displayed output equals the actual output. These tests need the C library.
import assert from 'node:assert/strict';
import { readFileSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
const root = process.cwd();
const build = mkdtempSync(join(tmpdir(), 'chemprops-page-'));
function run(command, args, options = {}) {
  const result = spawnSync(command, args, { encoding: 'utf8', timeout: 60000, ...options });
  assert.equal(result.status, 0, `${command}: ${result.stderr || result.error?.message}`);
  return result.stdout.trim();
}
for (const language of ['fortran', 'cobol', 'perl']) {
  const text = readFileSync(`docs/${language}.md`, 'utf8');
  const parts = text.split(/^### `\w+`$/m).slice(1);
  let checked = 0;
  for (const part of parts) {
    const body = new RegExp('```' + language + '\\n([\\s\\S]*?)\\n```').exec(part)?.[1];
    const output = /Result \(six decimal places\): `(.*?)`/.exec(part)?.[1];
    if (!body || !output) continue;
    let actual;
    if (language === 'perl') {
      actual = run('perl', ['-Iperl/lib', '-e', body]);
    } else if (language === 'fortran') {
      const source = join(build, 'example.f90');
      const executable = join(build, 'example-fortran');
      writeFileSync(source, `program example\nuse iso_c_binding\nuse ricemath_chemprops\nimplicit none\nreal(c_double) :: out\ninteger(c_int32_t) :: status\n${body}\nif (status /= 0) error stop 1\nprint '(f24.6)', out\nend program\n`);
      run('gfortran', ['-std=f2018', '-ffree-line-length-none', '-J', build,
        'fortran/src/ricemath_chemprops_c.f90', 'fortran/src/ricemath_chemprops.f90', source,
        '-Ltarget/release', `-Wl,-rpath,${root}/target/release`, '-lricemath_chem_props_capi', '-o', executable]);
      actual = run(executable, []);
    } else {
      const source = join(build, 'example.cob');
      const executable = join(build, 'example-cobol');
      const scaffolding = [...text.matchAll(/```cobol\n([\s\S]*?)\n```/g)];
      writeFileSync(source, `${scaffolding[0][1]}\n${body}\n${scaffolding[1][1]}\n`);
      run('cobc', ['-x', '-free', '-fstatic-call', '-Icobol/copy', source,
        '-Ltarget/release', '-lricemath_chem_props_capi', '-Q', `-Wl,-rpath,${root}/target/release`, '-o', executable],
        { env: { ...process.env, COB_CC: '/usr/bin/gcc' } });
      actual = run(executable, []);
    }
    assert.equal(actual, output, `${language} example ${checked}`);
    checked += 1;
  }
  assert.equal(checked, 14, `${language}: missing examples`);
  console.log(`${language}: ${checked} documented examples pass`);
}
