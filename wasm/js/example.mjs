// Example for docs/wasm.md. Usage: node wasm/js/example.mjs path/to/chem-props.wasm
import { readFileSync } from 'node:fs';
import { load, ChemPropsError } from './chem-props.js';

const m = await load(readFileSync(process.argv[2]));
const f = m.f64;
console.log(`version ${m.version}, ${m.functionNames.length} functions`);
console.log(`antoinePressure ${f.antoinePressure(8, 1500, -40, 300)}`);
console.log(`dippr101 ${f.dippr101([73.649, -7258.2, -7.3037, 4.1653e-6, 2], 300)}`);
console.log(`jobackTb ${f.jobackTb(100)}`);
console.log(`rackettVolume ${f.rackettVolume(500, 5e6, 0.27, 300)}`);
console.log(`nasa7CpR f32 ${m.f32.nasa7CpR([3.5, 1e-3, 0, 0, 0, 0, 0], 300)}`);
try {
  f.cgTc(0);
} catch (e) {
  if (!(e instanceof ChemPropsError)) throw e;
  console.log(`error status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
