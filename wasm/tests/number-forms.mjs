// Given the registry, every JavaScript form exists or has a technical reason on the page.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, ChemPropsError } from '../js/chem-props.js';

const root = new URL('../../', import.meta.url);
const read = (path) => readFileSync(new URL(path, root), 'utf8');
const m = await load(readFileSync(new URL('target/wasm/chem-props.wasm', root)));
const page = read('wasm/js/README.md');
const lines = read('docs/number-forms.tsv').trimEnd().split('\n').map((line) => line.split('\t'));
const columns = lines.shift();
const rows = lines.map((cells) => Object.fromEntries(columns.map((c, i) => [c, cells[i]])));
const camel = (n) => n.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());

// Rust examples have comma-separated arguments, fixed lists, and one parsed loader record.
function split(text) {
  let depth = 0;
  const parts = [''];
  for (const ch of text) {
    if ('[('.includes(ch)) depth++;
    if ('])'.includes(ch)) depth--;
    if (ch === ',' && depth === 0) parts.push('');
    else parts[parts.length - 1] += ch;
  }
  return parts.map((p) => p.trim());
}
function decimal(text) {
  const [significand, power = '0'] = text.replaceAll('_f64', '').split(/e/i);
  const digits = (significand.split('.')[1] ?? '').length;
  const exponent = Number(power) - digits;
  const num = BigInt(significand.replace('.', ''));
  return exponent >= 0 ? { num: num * 10n ** BigInt(exponent), den: 1n }
    : { num, den: 10n ** BigInt(-exponent) };
}
function argument(text, form) {
  if (text.startsWith('&[')) return split(text.slice(2, -1)).map((x) => argument(x, form));
  if (text.includes('parse_record')) return m.f64.parseRecord(/"([^"]+)"/.exec(text)[1]);
  if (form === 'ratio') {
    const r = decimal(text);
    return r.den === 1n ? r.num : r;
  }
  return Number(text.replaceAll('_f64', ''));
}
function outcome(fn) {
  try { return { value: fn() }; }
  catch (e) {
    if (!(e instanceof ChemPropsError)) throw e;
    return { error: e.code, input: e.input };
  }
}
function fround(v) {
  if (Array.isArray(v)) return v.map(fround);
  if (typeof v === 'object') return { ...v, tmin: Math.fround(v.tmin),
    tmax: Math.fround(v.tmax), coefficients: v.coefficients.map(Math.fround) };
  return Math.fround(v);
}

test('Given every registry form, when coverage runs, then every form exists or has a page reason', () => {
  let checked = 0;
  for (const row of rows) {
    const member = camel(row.function);
    for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio']]) {
      for (const api of [m.f64, m.f32]) {
        if (row[column] === '-') {
          assert.equal(api[member + suffix], undefined, `${member}${suffix} is prohibited`);
          continue;
        }
        if (!api[member + suffix]) {
          assert.ok(page.includes(api[member] ? member + suffix : row.function), row.function);
          continue;
        }
        checked++;
        const args = split(row.example).map((a) => argument(a, 'plain'));
        if (column === 'f32') {
          const expected = outcome(() => Math.fround(m.f32[member](...args.map(fround))));
          assert.deepEqual(outcome(() => api[member + suffix](...args)), expected, member + suffix);
        } else {
          const exactArgs = split(row.example).map((a) => argument(a, 'ratio'));
          const actual = outcome(() => api[member + suffix](...exactArgs));
          if (row.ratio === 'exact') {
            assert.deepEqual(actual, { value: { num: 7n, den: 2n } }, member);
          } else assert.deepEqual(actual, outcome(() => m.f64[member](...args)), member + suffix);
        }
      }
    }
  }
  assert.equal(checked, 286);
});

test('Given rounded ratio forms, when passed large integers or malformed fractions, then all refuse them', () => {
  for (const row of rows.filter((r) => r.ratio === 'rounded')) {
    const fn = m.f64[camel(row.function) + 'Ratio'];
    if (!fn) continue;
    const args = split(row.example).map((a) => argument(a, 'ratio'));
    for (const bad of [9007199254740993n, 1n << 63n, -(1n << 63n) - 1n,
      { num: 1n, den: 0n }, { num: 1n << 63n, den: 1n }, { num: 1n, den: 1n << 63n },
      1, { num: 1, den: 2n }, null]) {
      const values = [...args];
      values[0] = Array.isArray(args[0]) ? [bad, ...args[0].slice(1)] : bad;
      assert.throws(() => fn(...values), ChemPropsError, row.function);
    }
  }
});

test('Given exact ratios, when mixed and large inputs are used, then normalized results retain all bits', () => {
  const fn = m.f64.lorentzSigmaRatio;
  assert.deepEqual(fn(9007199254740993n, 1n), { num: 4503599627370497n, den: 1n });
  assert.deepEqual(fn({ num: -3n, den: -2n }, 4n), { num: 11n, den: 4n });
  assert.deepEqual(fn((1n << 63n) - 1n, (1n << 63n) - 1n),
    { num: (1n << 63n) - 1n, den: 1n });
  for (const bad of [0n, -1n, 1n << 63n, { num: 1n, den: 0n }]) {
    assert.throws(() => fn(bad, 1n), ChemPropsError);
  }
});

test('Given f32 boundaries, when inputs or results overflow, then the model reports an error', () => {
  assert.throws(() => m.f64.lorentzSigmaF32(1e40, 1), ChemPropsError);
  assert.throws(() => m.f64.antoinePressureF32(40, 0, 0, 300), ChemPropsError);
  assert.equal(m.f64.lorentzSigmaF32(3.1, 4.2), m.f32.lorentzSigma(Math.fround(3.1), Math.fround(4.2)));
  assert.throws(() => m.f64.lorentzSigmaF32(1), ChemPropsError);
  assert.throws(() => m.f64.lorentzSigmaRatio(1n), ChemPropsError);
});

test('Given an i64 fraction near a rounding boundary, when rounded, then it rounds once to f64', () => {
  // This ratio is just below one; converting its two parts to Number first would give one.
  const r = { num: 9007199254740992n, den: 9007199254740993n };
  assert.equal(m.f64.berthelotEpsilonRatio(r, 1n, 0n), m.f64.berthelotEpsilon(1 - 2 ** -53, 1, 0));
  assert.equal(m.f64.berthelotEpsilonRatio({ num: -(1n << 63n), den: -(1n << 63n) }, 1n, 0n), 1);
});
