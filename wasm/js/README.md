# @ricemath/chem-props

JavaScript wrapper and WebAssembly module of the ricemath chemical property functions.
The package holds no property data: all coefficients are inputs of the caller.

```sh
npm install @ricemath/chem-props
```

Node 22 or later. `load()` with no argument loads the `chem-props.wasm` file of the package;
`load(bytes)` takes the bytes or a compiled `WebAssembly.Module` of your own.

```js
import { load, ChemPropsError } from '@ricemath/chem-props';

const m = await load();
console.log(m.version, m.functionNames.length);
try {
  console.log(m.f64.call('antoine_pressure', [4.0, 1000.0, -50.0, 350.0]));
} catch (e) {
  if (e instanceof ChemPropsError) console.log(e.code, e.reason);
}
```

The full interface, the function list and the error codes are in
[docs/wasm.md](https://github.com/ricemath/ricemath-chem-props-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
