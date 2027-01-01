// README test of @ricemath/chem-props: runs every js block of wasm/js/README.md that a text block follows
// (quick start, errors and one example for each function) on a temporary copy of the built package,
// compares its output with the text block, and checks the sections, the function sections, the links
// and the old repository name.
// A block with an import line runs as it is. Another block runs after the line `const f = m.f64;`.
// Usage: node --test wasm/tests/readme.mjs (needs wasm/js/chem-props.wasm or target/wasm/chem-props.wasm)
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const pkgDir = join(root, 'wasm/js');
const readmePath = process.env.RICEMATH_CHEM_PROPS_README ?? join(pkgDir, 'README.md');
const lines = readFileSync(readmePath, 'utf8').split('\n');

const SECTIONS = ['## Install', '## Quick start', '## Functions', '## Errors', '## Number types', '## Numbers with an uncertainty',
  '## Accuracy', '## Release notes', '## Help', '## Technical notes'];
const OLD_NAME = 'ricemath-chem-props-rust';
const PRELUDE = "import { load } from '@ricemath/chem-props';\nconst m = await load();\nconst f = m.f64;\n";

/** Every js block that a text block follows: { code, expected, line }. */
function pairs() {
  const found = [];
  for (let i = 0; i < lines.length; i++) {
    if (lines[i] !== '```js') continue;
    const close = lines.indexOf('```', i + 1);
    let next = close + 1;
    while (lines[next] === '') next++;
    if (lines[next] !== '```text') continue;
    const end = lines.indexOf('```', next + 1);
    found.push({ code: lines.slice(i + 1, close).join('\n'), expected: lines.slice(next + 1, end), line: i + 1 });
  }
  return found;
}

function builtWasm() {
  const wasm = [join(pkgDir, 'chem-props.wasm'), join(root, 'target/wasm/chem-props.wasm')]
    .find((p) => existsSync(p));
  assert.ok(wasm, 'the built chem-props.wasm exists');
  return wasm;
}

function installedCopy() {
  const folder = mkdtempSync(join(tmpdir(), 'chem-props-readme-'));
  const installed = join(folder, 'node_modules/@ricemath/chem-props');
  mkdirSync(installed, { recursive: true });
  for (const f of ['package.json', 'chem-props.js', 'chem-props.d.ts', 'number-forms.js', 'number-forms.d.ts', 'number-runtime.js']) {
    copyFileSync(join(pkgDir, f), join(installed, f));
  }
  copyFileSync(builtWasm(), join(installed, 'chem-props.wasm'));
  return folder;
}

test('each example block runs on the built package and prints the text block after it', () => {
  const all = pairs();
  assert.ok(all.length >= 76, `the page has the quick start, the error example and 74 function examples (found ${all.length})`);
  const folder = installedCopy();
  try {
    for (const { code, expected, line } of all) {
      const program = code.includes('import ') ? code : PRELUDE + code;
      writeFileSync(join(folder, 'example.mjs'), program);
      const out = execFileSync(process.execPath, ['example.mjs'], { cwd: folder, encoding: 'utf8' });
      assert.deepEqual(out.trimEnd().split('\n'), expected, `the example at line ${line}`);
    }
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test('each public function has a section with the parts of the row', () => {
  const dts = readFileSync(join(pkgDir, 'chem-props.d.ts'), 'utf8');
  const start = dts.indexOf('export interface Functions');
  const body = dts.slice(start, dts.indexOf('\n}', start));
  const names = [...new Set([...body.matchAll(/^ {2}(\w+)\(/gm)].map((x) => x[1]))]
    .filter((n) => n !== 'call' && n !== 'propagate');
  assert.equal(names.length, 74);
  const text = lines.join('\n');
  for (const name of names) {
    const at = lines.indexOf(`### \`${name}\``);
    assert.ok(at >= 0, `${name} has a section`);
    const next = lines.findIndex((l, i) => i > at && l.startsWith('### '));
    const section = lines.slice(at, next < 0 ? undefined : next).join('\n');
    for (const part of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
      assert.ok(section.includes(`**${part}`), `${name} has ${part}`);
    }
    assert.ok(text.includes(`(#${name.toLowerCase()})`), `${name} is in the index`);
  }
});

test('the sections are in the order of the row', () => {
  const found = lines.filter((l) => /^#{1,2} /.test(l));
  assert.equal(found[0], '# @ricemath/chem-props, for JavaScript and TypeScript');
  assert.deepEqual(found.slice(1), SECTIONS);
  assert.ok(lines.indexOf('<!-- user-page -->') > 0);
});

test('every link is https or a # link, and no line names the old repository', () => {
  lines.forEach((line, i) => {
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://') || m[1].startsWith('#'), `line ${i + 1} has a bad link: ${m[1]}`);
    }
    for (const m of line.matchAll(/<(\w+:\/\/[^>]*)>/g)) {
      assert.ok(m[1].startsWith('https://'), `line ${i + 1} has a link that is not https: ${m[1]}`);
    }
    assert.ok(!line.includes(OLD_NAME), `line ${i + 1} names ${OLD_NAME}: ${line}`);
  });
  const doc = lines.find((l) => l.includes('https://github.com/ricemath/ricemath-chem-props/blob/main/docs/wasm.md'));
  assert.ok(doc, 'the link to docs/wasm.md is present');
});
