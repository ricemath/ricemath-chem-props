// README test of @ricemath/chem-props: runs the first "Example (Node)" block of wasm/js/README.md
// on a temporary copy of the built package, compares its output with the comments of the block,
// and checks the section order, the links and the old repository name.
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

const SECTIONS = ['# @ricemath/chem-props', '## Install', '## Example (Node)', '## Example (browser)',
  '## Functions', '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];
const OLD_NAME = 'ricemath-chem-props-rust';

function firstBlockOf(heading) {
  const start = lines.indexOf(heading);
  assert.ok(start >= 0, `${heading} exists`);
  const open = lines.findIndex((l, i) => i > start && l === '```js');
  assert.ok(open > start, 'a js block follows the heading');
  const close = lines.findIndex((l, i) => i > open && l === '```');
  return lines.slice(open + 1, close);
}

test('the first Node example runs on the built package and prints its expected output', () => {
  const block = firstBlockOf('## Example (Node)');
  const marker = block.findIndex((l) => l.startsWith('// Expected output'));
  assert.ok(marker > 0, 'the block has an "// Expected output" comment');
  const expected = block.slice(marker + 1).map((l) => l.replace(/^\/\/ ?/, ''));
  const code = block.slice(0, marker).join('\n');
  const wasm = [join(pkgDir, 'chem-props.wasm'), join(root, 'target/wasm/chem-props.wasm')]
    .find((p) => existsSync(p));
  assert.ok(wasm, 'the built chem-props.wasm exists');
  const folder = mkdtempSync(join(tmpdir(), 'chem-props-readme-'));
  try {
    const installed = join(folder, 'node_modules/@ricemath/chem-props');
    mkdirSync(installed, { recursive: true });
    for (const f of ['package.json', 'chem-props.js', 'chem-props.d.ts']) {
      copyFileSync(join(pkgDir, f), join(installed, f));
    }
    copyFileSync(wasm, join(installed, 'chem-props.wasm'));
    writeFileSync(join(folder, 'example.mjs'), code);
    const out = execFileSync(process.execPath, ['example.mjs'], { cwd: folder, encoding: 'utf8' });
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test('the sections are in the order of the row', () => {
  const found = lines.filter((l) => /^#{1,2} /.test(l));
  assert.deepEqual(found, SECTIONS);
});

test('every link starts with https:// and no line names the old repository', () => {
  lines.forEach((line, i) => {
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://'), `line ${i + 1} has a link that is not https: ${m[1]}`);
    }
    for (const m of line.matchAll(/<(\w+:\/\/[^>]*)>/g)) {
      assert.ok(m[1].startsWith('https://'), `line ${i + 1} has a link that is not https: ${m[1]}`);
    }
    assert.ok(!line.includes(OLD_NAME), `line ${i + 1} names ${OLD_NAME}: ${line}`);
  });
  const doc = lines.find((l) => l.includes('https://github.com/ricemath/ricemath-chem-props/blob/HEAD/docs/wasm.md'));
  assert.ok(doc, 'the Documentation link is present');
});
