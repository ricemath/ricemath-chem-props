// Checks the names of wasm/js/chem-props.d.ts against wasm/js/chem-props.js and package.json.
// Usage: node wasm/tests/check-types.mjs <chem-props.wasm>
// Standard library only. Exit 1 on any difference.
import { readFileSync } from 'node:fs';

const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error('usage: check-types.mjs <chem-props.wasm>');
  process.exit(1);
}
const dir = new URL('../js/', import.meta.url);
const source = readFileSync(new URL('chem-props.js', dir), 'utf8');
const types = readFileSync(new URL('chem-props.d.ts', dir), 'utf8');
const formTypes = readFileSync(new URL('number-forms.d.ts', dir), 'utf8');
const pkg = JSON.parse(readFileSync(new URL('package.json', dir), 'utf8'));
const problems = [];
const sorted = (set) => [...set].sort();
const diff = (what, a, b) => {
  const left = new Set(a);
  const right = new Set(b);
  for (const x of left) if (!right.has(x)) problems.push(`${what}: ${x} is only on the left`);
  for (const x of right) if (!left.has(x)) problems.push(`${what}: ${x} is only on the right`);
};

// Value exports of the module: only `export const|class|function NAME` forms are allowed.
if (/^export\s*(\{|default\b)/m.test(source)) problems.push('chem-props.js uses export { or export default');
const declared = /^export\s+(?:async\s+)?(?:const|let|var|class|function)\s+([A-Za-z_$][\w$]*)/gm;
const exported = sorted([...source.matchAll(declared)].map((x) => x[1]));
const actual = sorted(Object.keys(await import(new URL('chem-props.js', dir).href)));
diff('exports of chem-props.js (source, import)', exported, actual);

// Every value export has a declaration in the .d.ts, and every value declaration an export.
const valueDecl = /^export\s+(?:declare\s+)?(?:const|class|function)\s+([A-Za-z_$][\w$]*)/gm;
const typed = sorted([...types.matchAll(valueDecl)].map((x) => x[1]));
diff('value exports (chem-props.js, chem-props.d.ts)', actual, typed);

// The members of `Functions` are the keys of `f64`.
const body = /export interface Functions extends NumberForms \{([\s\S]*?)^\}/m.exec(types);
const members = body ? [...body[1].matchAll(/^ {2}([A-Za-z_$][\w$]*)\(/gm)].map((x) => x[1])
  .filter((n) => n !== 'propagate') : [];
members.push(...[...formTypes.matchAll(/^ {2}([A-Za-z_$][\w$]*)\(/gm)].map((x) => x[1]));
if (members.length === 0) problems.push('no members of Functions found in chem-props.d.ts');
const { load } = await import(new URL('chem-props.js', dir).href);
const m = await load(readFileSync(wasmPath));
diff('Functions (chem-props.d.ts, Object.keys(f64))', members, Object.keys(m.f64));
diff('Functions (chem-props.d.ts, Object.keys(f32))', members, Object.keys(m.f32));

// package.json: a public npm package (no "private" key), version of the root Cargo.toml,
// the packaged files listed, no dependencies.
if (Object.hasOwn(pkg, 'private')) problems.push('package.json has a "private" key');
const cargo = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8');
const cargoVersion = /^\[package\][^[]*?^version\s*=\s*"([^"]+)"/m.exec(cargo)?.[1];
if (pkg.version !== cargoVersion) problems.push(`package.json version ${pkg.version} is not ${cargoVersion}`);
const wantFiles = ['chem-props.js', 'chem-props.d.ts', 'number-forms.js', 'number-forms.d.ts', 'number-runtime.js', 'chem-props.wasm', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];
diff('files (package.json, expected)', pkg.files ?? [], wantFiles);
if (pkg.publishConfig?.access !== 'public') problems.push('package.json publishConfig.access is not public');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  if (pkg[key] !== undefined) problems.push(`package.json has ${key}`);
}

if (problems.length > 0) {
  for (const p of problems) console.error(p);
  console.error(`types check: ${problems.length} problems`);
  process.exit(1);
}
console.log(`types check: ${actual.length} value exports and ${members.length} members of Functions agree`);
