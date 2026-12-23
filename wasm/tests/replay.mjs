// Replays the `R` lines of the native example `fixture_results` through the module under Node.
// Usage: node wasm/tests/replay.mjs <chem-props.wasm> <fixture_results.tsv>
// Standard library only. Exit 1 on any difference of status, bits (NaN by bits) or detail field.
import { readFileSync } from 'node:fs';

const MAX_SHOWN = 20;
const [wasmPath, resultsPath] = process.argv.slice(2);
if (!wasmPath || !resultsPath) {
  console.error('usage: replay.mjs <chem-props.wasm> <fixture_results.tsv>');
  process.exit(1);
}
const wrapper = new URL('../js/chem-props.js', import.meta.url);
const { load, ChemPropsError } = await import(wrapper.href);

const bytes = readFileSync(wasmPath);
const compiled = await WebAssembly.compile(bytes);
const imports = WebAssembly.Module.imports(compiled);
if (imports.length !== 0) {
  console.error(`wasm replay: the module has imports: ${JSON.stringify(imports)}`);
  process.exit(1);
}
const m = await load(compiled);

const words = new BigUint64Array(1);
const reals = new Float64Array(words.buffer);
const toBits = (v) => { reals[0] = v; return words[0].toString(16).padStart(16, '0'); };
const fromHex = (h) => { words[0] = BigInt(`0x${h}`); return reals[0]; };
const parseList = (s) => (s === '-' ? [] : s.split(','));
const flatten = (r) => (typeof r === 'object'
  ? [r.present, r.form, r.count, r.tmin, r.tmax, ...r.coefficients] : [r]);

const lines = readFileSync(resultsPath, 'utf8').split('\n').filter((l) => l !== '');
const last = lines.pop() ?? '';
const end = /^END (\d+)$/.exec(last);
const differences = [];
const seen = new Set();
const samples = new Map(); // `${type} ${function}` -> the first row without an error
let count = 0;
for (const line of lines) {
  const f = line.split('\t');
  if (f.length !== 8 || f[0] !== 'R' || !m[f[1]]) {
    differences.push(`bad line: ${line.slice(0, 120)}`);
    continue;
  }
  const [, type, number, kase, argHex, resultHex, status, detail] = f;
  const n = Number(number);
  const name = m.functionNames[n];
  seen.add(n);
  count++;
  const args = parseList(argHex).map(fromHex);
  let gotStatus = 0;
  let gotDetail = '-';
  let gotBits = [];
  try {
    gotBits = flatten(m[type].call(name, args)).map(toBits);
  } catch (e) {
    if (!(e instanceof ChemPropsError)) throw e;
    gotStatus = e.status;
    gotDetail = e.input || '-';
  }
  const wantBits = parseList(resultHex);
  if (gotStatus === 0 && !samples.has(`${type} ${n}`)) samples.set(`${type} ${n}`, args);
  if (gotStatus !== Number(status) || gotDetail !== detail
    || gotBits.join(',') !== wantBits.join(',')) {
    differences.push(`${type} ${name} case ${kase}: native status ${status} field ${detail} `
      + `bits ${wantBits.join(',') || '-'}; wasm status ${gotStatus} field ${gotDetail} `
      + `bits ${gotBits.join(',') || '-'}`);
  }
}
if (!end || Number(end[1]) !== count) {
  differences.push(`count: END line says ${end ? end[1] : 'nothing'}, ${count} rows were replayed`);
}
// The expansion references exercise the appended functions through both named precisions.
const { testedNames } = await import('./inverse-mixture.mjs');
for (const name of testedNames) seen.add(m.functionNames.indexOf(name));
// is_inchikey (0) has no fixture row; the three members below and the unit tests cover it.
for (let n = 1; n < m.functionNames.length; n++) {
  if (!seen.has(n)) differences.push(`function ${n} (${m.functionNames[n]}) has no line`);
}

// Three named members give the bits of `call`.
const sameBits = (a, b) => flatten(a).map(toBits).join(',') === flatten(b).map(toBits).join(',');
for (const type of ['f64', 'f32']) {
  const api = m[type];
  const at = (name) => samples.get(`${type} ${m.functionNames.indexOf(name)}`);
  const antoine = at('antoine_pressure');
  const dippr = at('dippr_106');
  const record = at('record_eval');
  if (!antoine || !dippr || !record) {
    differences.push(`${type}: no sample row for a named member`);
    continue;
  }
  if (!sameBits(api.antoinePressure(...antoine), api.call('antoine_pressure', antoine))) {
    differences.push(`${type} antoinePressure differs from call`);
  }
  if (!sameBits(api.dippr106(dippr.slice(0, 5), dippr[5], dippr[6]), api.call('dippr_106', dippr))) {
    differences.push(`${type} dippr106 differs from call`);
  }
  const parsed = { present: record[0], form: record[1], count: record[2], tmin: record[3],
    tmax: record[4], coefficients: record.slice(5, 13) };
  if (!sameBits(api.recordEval(parsed, record[13]), api.call('record_eval', record))) {
    differences.push(`${type} recordEval differs from call`);
  }
}

if (differences.length > 0) {
  for (const d of differences.slice(0, MAX_SHOWN)) console.error(d);
  if (differences.length > MAX_SHOWN) console.error(`... ${differences.length - MAX_SHOWN} more`);
  console.error(`wasm replay: ${differences.length} differences`);
  process.exit(1);
}
console.log(`wasm replay: ${count} fixture rows with equal bits`);
