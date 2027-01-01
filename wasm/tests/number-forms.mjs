// Given the registry, every supported JavaScript form exists and preserves its numeric contract.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, ChemPropsError } from '../js/chem-props.js';

const m = await load(readFileSync(new URL('../../target/wasm/chem-props.wasm', import.meta.url)));
test('Given number forms, when called, then precision and exactness are preserved', () => {
  assert.equal(m.f64.lorentzSigmaF32(3, 4), 3.5);
  assert.deepEqual(m.f64.lorentzSigmaRatio(3n, 4n), { num: 7n, den: 2n });
  assert.throws(() => m.f64.cgTcRatio(9007199254740993n), ChemPropsError);
});
