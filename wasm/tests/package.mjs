// Package test of @ricemath/chem-props: npm pack in wasm/js, install the tarball offline into a
// temporary folder, then load() with no argument and load(bytes) from the installed copy.
// Run wasm/build-npm.sh first. Usage: node --test wasm/tests/package.mjs
// The fixture results come from RICEMATH_CHEM_PROPS_RESULTS (a fixture_results.tsv file) or,
// without it, from the native example `fixture_results` (cargo run). No value is typed here.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const pkgDir = join(root, 'wasm/js');
const manifest = JSON.parse(readFileSync(join(pkgDir, 'package.json'), 'utf8'));

function fixtureLines() {
  const path = process.env.RICEMATH_CHEM_PROPS_RESULTS;
  const text = path ? readFileSync(path, 'utf8') : execFileSync('cargo', [
    'run', '--offline', '--locked', '--quiet', '-p', 'ricemath-chem-props-wasm',
    '--example', 'fixture_results',
  ], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 28 });
  return text.split('\n').filter((l) => l.startsWith('R\t'));
}

const words = new BigUint64Array(1);
const reals = new Float64Array(words.buffer);
const toBits = (v) => { reals[0] = v; return words[0].toString(16).padStart(16, '0'); };
const fromHex = (h) => { words[0] = BigInt(`0x${h}`); return reals[0]; };

test('package.json is publishable', () => {
  assert.equal('private' in manifest, false);
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  assert.equal(manifest.version, /^version = "([^"]+)"/m.exec(cargo)?.[1]);
  for (const f of ['chem-props.wasm', 'chem-props.js', 'chem-props.d.ts', 'README.md',
    'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(manifest.files.includes(f), `files lists ${f}`);
  }
  assert.equal(manifest.name, '@ricemath/chem-props');
});

test('package.json repository, homepage, bugs and keywords name the current repository', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repo = /^repository = "([^"]+)"/m.exec(cargo)?.[1];
  assert.ok(repo, 'Cargo.toml has a repository field');
  assert.equal(manifest.repository?.url, `git+${repo}.git`, 'field repository.url');
  assert.equal(manifest.repository?.directory, 'wasm/js', 'field repository.directory');
  assert.ok(manifest.homepage?.startsWith(repo), 'field homepage starts with the repository');
  assert.ok(manifest.bugs?.url?.startsWith(repo), 'field bugs.url starts with the repository');
  assert.ok(Array.isArray(manifest.keywords) && manifest.keywords.includes('wasm'),
    'field keywords lists "wasm"');
  const rootVersion = /^version = "([^"]+)"/m.exec(cargo)?.[1];
  assert.equal(manifest.version, rootVersion, 'field version equals the Cargo.toml version');
});

test('npm pack tarball installs offline; load() and load(bytes) match the fixture results', async () => {
  for (const f of ['chem-props.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(pkgDir, f)), `wasm/js/${f} is missing: run wasm/build-npm.sh`);
  }
  const folder = mkdtempSync(join(tmpdir(), 'chem-props-npm-'));
  try {
    const packed = JSON.parse(execFileSync('npm', ['pack', '--json', '--pack-destination', folder],
      { cwd: pkgDir, encoding: 'utf8' }));
    const listed = packed[0].files.map((f) => f.path).sort();
    assert.ok(listed.includes('chem-props.wasm'), 'the tarball lists chem-props.wasm');
    const allowed = new Set([...manifest.files, 'package.json']);
    assert.deepEqual(listed.filter((p) => !allowed.has(p)), [], 'no file outside "files"');
    for (const p of listed) {
      const text = readFileSync(join(pkgDir, p), 'latin1');
      assert.ok(!text.includes('ricemath-chem-props-rust'),
        `file ${p} must not contain the old name ricemath-chem-props-rust`);
    }

    const app = join(folder, 'app');
    mkdirSync(app);
    writeFileSync(join(app, 'package.json'), '{"name":"app","private":true}\n');
    execFileSync('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
      join(folder, packed[0].filename)], { cwd: app, encoding: 'utf8' });
    const installed = join(app, 'node_modules/@ricemath/chem-props');
    for (const name of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
      assert.deepEqual(readFileSync(join(installed, name)), readFileSync(join(root, name)),
        `installed package ${name} matches the repository root`);
    }
    const entry = JSON.parse(readFileSync(join(installed, 'package.json'), 'utf8')).exports['.'].import;
    const { load } = await import(pathToFileURL(join(installed, entry)).href);

    const fromPackage = await load();
    const fromBytes = await load(readFileSync(join(installed, 'chem-props.wasm')));
    const row = fixtureLines().map((l) => l.split('\t'))
      .find((f) => f[1] === 'f64' && f[6] === '0' && f[5] !== '-');
    assert.ok(row, 'a fixture row without an error');
    const [, , number, , argHex, resultHex] = row;
    const name = fromPackage.functionNames[Number(number)];
    const args = argHex === '-' ? [] : argHex.split(',').map(fromHex);
    for (const m of [fromPackage, fromBytes]) {
      const got = m.f64.call(name, args);
      const flat = typeof got === 'object'
        ? [got.present, got.form, got.count, got.tmin, got.tmax, ...got.coefficients] : [got];
      assert.equal(flat.map(toBits).join(','), resultHex, `${name} bits`);
    }
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});
