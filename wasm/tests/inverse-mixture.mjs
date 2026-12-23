// Given generated references, when every new named member runs, then values and errors agree.
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { load, ChemPropsError } from '../js/chem-props.js';
const m = await load(readFileSync(process.argv[2]));
const rows = (file) => readFileSync(new URL(`../../tests/data/${file}.tsv`, import.meta.url), 'utf8')
  .trim().split('\n').filter((s) => !s.startsWith('#')).map((s) => s.split('\t'));
const nums = (s) => s.split(' ').map(Number);
const camel = (s) => s.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
export const testedNames = new Set();
const seen = testedNames;
for (const type of ['f64', 'f32']) {
  const api = m[type];
  for (const [name, params, t, y, lo, hi] of rows('inverse')) {
    const p = nums(params);
    const n = name.startsWith('wagner') || /10[25]_/.test(name) ? 4 : 5;
    const args = [p.slice(0, n), ...p.slice(n), Number(y), Number(lo), Number(hi)];
    const got = api[camel(name)](...args);
    assert.ok(Math.abs(got - Number(t)) <= (type === 'f64' ? 1e-8 : 1e-5) * Number(t), name);
    assert.throws(() => api[camel(name)](args[0], ...args.slice(1, -1), 0), ChemPropsError);
    seen.add(name);
  }
  for (const [name, a, b, c, expected] of rows('mixture')) {
    const args = name.startsWith('kay_') ? [nums(a), nums(b)]
      : [Number(a), Number(b), ...(c === '-' ? [] : [Number(c)])];
    const got = api[camel(name)](...args);
    const eps = type === 'f64' ? Number.EPSILON : 2 ** -23;
    assert.ok(Math.abs(got - Number(expected)) <= 4 * eps * Math.max(Math.abs(Number(expected)), 1e-300), name);
    assert.throws(() => api[camel(name)](name.startsWith('kay_') ? [] : -1, ...args.slice(1)), ChemPropsError);
    seen.add(name);
  }
}
// Every Kay wrapper preserves the C position of the component-array error.
for (const type of ['f64', 'f32']) {
  for (const [name, input] of [['kayTc', 'tc'], ['kayPc', 'pc'], ['kayOmega', 'omega']]) {
    assert.throws(() => m[type][name]([1], [NaN]), (e) =>
      e instanceof ChemPropsError && e.status === 769 && e.input === input);
    assert.throws(() => m[type][name]([0.5, 0.5], [1]), ChemPropsError);
  }
}
assert.equal(seen.size, 14);
assert.equal(m.functionNames.length, 74);
console.log('inverse and mixture: 14 named functions, both precisions, reference rows and invalid inputs pass');
