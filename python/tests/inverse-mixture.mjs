// Given generated references, when each Python backend is called, then both precisions
// agree with the references and invalid inputs raise the package error.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
const source = String.raw`
import importlib, math, os
from pathlib import Path
backend = os.environ.get('CHEMPROPS_TEST_BACKEND', 'ctypes')
if backend == 'pyo3':
    import pyrmathchemprops
    pyrmathchemprops.__path__.append(os.environ.get('RICEMATH_CHEM_PROPS_PYO3_DIR', 'target/pyo3/pkg'))
m = importlib.import_module('pyrmathchemprops._functions' if backend == 'ctypes' else 'pyrmathchemprops._native_pyo3')
functions = m.FUNCTIONS if backend == 'ctypes' else vars(m)
seen = set()
for file in ('inverse', 'mixture'):
    for line in Path('tests/data/' + file + '.tsv').read_text().splitlines():
        if line.startswith('#'): continue
        row = line.split('\t')
        name = row[0]
        a = list(map(float, row[1].split()))
        if file == 'inverse':
            n = 4 if name.startswith('wagner') or name.startswith(('dippr_102', 'dippr_105')) else 5
            args = [a[:n], *a[n:], *map(float, row[3:6])]
            expected = float(row[2])
            bad = [*args[:-1], args[-2]]
        else:
            b = list(map(float, row[2].split()))
            args = [a, b] if name.startswith('kay_') else [*a, *b]
            if row[3] != '-': args.append(float(row[3]))
            expected = float(row[4])
            bad = [([] if name.startswith('kay_') else -1), *args[1:]]
        for suffix, eps in (('', 2.220446049250313e-16), ('_f32', 1.1920928955078125e-7)):
            f = functions[name + suffix]
            result = f(*args)
            tolerance = ((1e-5 if suffix else 1e-8) * expected if file == 'inverse'
                         else 4 * eps * max(abs(expected), 1e-300))
            assert abs(result - expected) <= tolerance, (backend, name, result, expected)
            try:
                f(*bad)
            except Exception as error:
                assert type(error).__name__ in ('InvalidInputError', 'NoValueError'), type(error)
            else:
                raise AssertionError('invalid input accepted: ' + name)
        seen.add(name)
assert len(seen) == 14
print(backend + ': 14 functions, both precisions, references and invalid inputs pass')
`;
for (const backend of ['ctypes', 'pyo3']) {
  const result = spawnSync('python3', ['-c', source], {
    encoding: 'utf8',
    env: { ...process.env, PYTHONPATH: 'python', CHEMPROPS_TEST_BACKEND: backend },
    timeout: 60000,
  });
  assert.equal(result.status, 0, result.stderr || result.error?.message);
  process.stdout.write(result.stdout);
}
