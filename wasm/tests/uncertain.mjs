// Uncertainty test of the JavaScript wrapper under Node: reference table, errors, warnings, correlation.
// Usage: node --test wasm/tests/uncertain.mjs (needs wasm/js/chem-props.wasm or target/wasm/chem-props.wasm)
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const wasm = [join(root, 'wasm/js/chem-props.wasm'), join(root, 'target/wasm/chem-props.wasm')]
  .find((p) => existsSync(p));
assert.ok(wasm, 'the built chem-props.wasm exists');
const { load, ChemPropsError } = await import(new URL('../js/chem-props.js', import.meta.url).href);
const m = await load(readFileSync(wasm));
const camel = (n) => n.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const bits = (v) => new BigUint64Array(new Float64Array([v]).buffer)[0];
const near = (a, b, tol, what) => assert.ok(Math.abs(a - b) <= tol * Math.max(Math.abs(b), 1e-300) + 1e-300, `${what}: ${a} vs ${b}`);

/** Rows of tests/data/uncertain_reference.tsv for the `_propagate` form. */
function reference() {
  const rows = [];
  for (const line of readFileSync(join(root, 'tests/data/uncertain_reference.tsv'), 'utf8').split('\n')) {
    if (line.startsWith('#') || !line.includes('_propagate\t')) continue;
    const [name, n, ...rest] = line.split('\t');
    const k = Number(n);
    const nums = rest.map(Number);
    rows.push({ name: name.replace('_propagate', ''), x: nums.slice(0, k), value: nums[k], gradient: nums.slice(k + 1, 2 * k + 1) });
  }
  return rows;
}

test('JavaScript agrees with uncertainty references', () => {
  const rows = reference();
  assert.ok(rows.length >= 30);
  let checked = 0;
  for (const { name, x, value, gradient } of rows) {
    const f = m.f64[camel(name)];
    if (!f || name === 'record_eval') continue;
    const u = x.map((v) => 1e-4 * Math.abs(v) + 1e-6);
    const mixed = x.map((v, i) => (i % 2 === 0 ? { value: v, stdDev: u[i] } : v));
    const plain = f(...x);
    const r = f(...mixed);
    assert.equal(bits(r.value), bits(plain), `${name}: nominal bits`);
    near(r.value, value, 1e-9, `${name} value`);
    gradient.forEach((g, i) => near(r.gradient[i], g, 1e-8, `${name} gradient ${i}`));
    const variance = x.reduce((s, _, i) => s + (i % 2 === 0 ? (gradient[i] * u[i]) ** 2 : 0), 0);
    near(r.stdDev, Math.sqrt(variance), 1e-8, `${name} stdDev`);
    const exact = f(...x.map((v) => ({ value: v, stdDev: 0 })));
    assert.equal(exact.stdDev, 0);
    checked++;
  }
  assert.ok(checked >= 25, `checked ${checked}`);
});

test('plain calls stay plain', () => {
  assert.equal(typeof m.f64.cgTc(3), 'number');
  assert.equal(bits(m.f64.cgTc(3)), bits(m.f64.cgTc({ value: 3, stdDev: 0.1 }).value));
  assert.throws(() => m.f64.cgTc(-1), ChemPropsError);
});

test('JavaScript rejects invalid uncertainty inputs', () => {
  class Uncertain { constructor() { this.nominal = 1; this.std_dev = 0.1; } }
  assert.throws(() => m.f64.cgTc(new Uncertain()), /correlation/);
  for (const s of [-1, Infinity, NaN]) {
    assert.throws(() => m.f64.cgTc({ value: 3, stdDev: s }), /std_dev/);
  }
  assert.throws(() => m.f64.cgTc({ value: -1, stdDev: 0.1 }), /greater than 0/);
  assert.throws(() => m.f64.cgTc('x'), ChemPropsError);
});

test('JavaScript reports limits and warns', () => {
  const warned = [];
  const original = console.warn;
  console.warn = (...a) => warned.push(a.join(' '));
  try {
    const r = m.f64.cgTc({ value: 1.2, stdDev: 0.3 });
    assert.deepEqual(r.warnings, ['near_limit']);
    assert.deepEqual(r.nearLimitInputs, ['sum']);
    assert.equal(warned.length, 1);
    assert.match(warned[0], /sum/);
    assert.deepEqual(m.f64.cgTc({ value: 3, stdDev: 0.1 }).warnings, []);
    assert.equal(warned.length, 1);
  } finally {
    console.warn = original;
  }
});

test('JavaScript documents and verifies propagation', () => {
  const a = { value: 3, stdDev: 1 };
  const b = { value: 4, stdDev: 1 };
  const independent = m.f64.lorentzSigma(a, b);
  near(independent.stdDev, Math.sqrt(0.5), 1e-12, 'independent');
  const full = m.f64.propagate('lorentz_sigma', [a, b], [[1, 0], [0, 1]]);
  assert.equal(full.stdDev, independent.stdDev);
  const same = m.f64.propagate('lorentz_sigma', [a, b], [[1, 1], [1, 1]]);
  near(same.stdDev, 1, 1e-12, 'fully correlated');
  const [g1, g2] = independent.gradient;
  near(same.stdDev ** 2, (g1 + g2) ** 2, 1e-12, 'covariance sum');
  const t = m.f64.propagate('antoine_pressure', [8, 1700, -40, { value: 300, stdDev: 1 }]);
  const exactT = m.f64.antoinePressure(8, 1700, -40, { value: 300, stdDev: 0 });
  assert.equal(exactT.stdDev, 0);
  assert.ok(t.stdDev > 0);
  assert.throws(() => m.f64.propagate('lorentz_sigma', [a, b], [[1, 2], [2, 1]]), /r/);
});
