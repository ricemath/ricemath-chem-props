# @ricemath/chem-props

This package calculates chemical property values: vapor pressure, liquid volume, enthalpy, viscosity, thermal conductivity, group-contribution estimates and more.
Every number comes from the packaged `chem-props.wasm` file.
The JavaScript code only moves values in and out of the module.
The package holds no property data: all coefficients are inputs of the caller.

## Install

```sh
npm install @ricemath/chem-props
```

Node 22 or later is required.
The package is an ES module only. Use `import`, not `require`.

## Example (Node)

```js
import { load, ChemPropsError } from '@ricemath/chem-props';

const m = await load();
console.log(m.version, m.functionNames.length);
console.log(m.f64.antoinePressure(8, 1500, -40, 300));
console.log(m.f64.jobackTb(100));
try {
  m.f64.cgTc(0);
} catch (e) {
  if (e instanceof ChemPropsError) console.log(e.code, e.reason);
}
// Expected output:
// 0.1.1 60
// 170.1254279852589
// 298
// invalid_input must be finite and greater than 0
```

## Example (browser)

`load()` with no argument reads the file `chem-props.wasm` next to `chem-props.js`.
A bundler can move that file.
Then read the bytes yourself and pass them to `load`.
You can also pass a compiled `WebAssembly.Module`.
`load` never fetches anything and the module has no imports.

```js
import { load } from '@ricemath/chem-props';

const bytes = await (await fetch('/assets/chem-props.wasm')).arrayBuffer();
const m = await load(bytes);
// or: const m = await load(await WebAssembly.compile(bytes));
console.log(m.f64.antoinePressure(8, 1500, -40, 300));
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
Each of `f64` and `f32` has the members below.

| Member or group | What it does |
|---|---|
| `call(name, args)` | Calls a module function by name with a flat list of numbers. |
| `isInchikey` | Checks the form of an InChIKey. |
| `cgTc`, `cgPc`, `cgVc`, `cgTb`, `cgTm`, `cgOmega` | Constantinou-Gani estimates from a group sum. |
| `rackettVolume`, `rackettVolumeRef`, `costaldVolume` | Saturated liquid volume. |
| `dippr100` to `dippr107` | Correlation equations with caller coefficients. |
| `groupSum` | Sum of group counts times group values. |
| `jobackTb`, `jobackTm`, `jobackTc`, `jobackPc`, `jobackVc` | Joback critical and phase-change estimates. |
| `jobackHf`, `jobackGf`, `jobackHvap`, `jobackHfus`, `jobackCp`, `jobackViscosity` | Joback energy and transport estimates. |
| `lydersenTc`, `lydersenPc`, `lydersenVc` | Lydersen critical-property estimates. |
| `nasa7CpR`, `nasa7HRt`, `nasa7SR`, `nasa9CpR`, `nasa9HRt`, `nasa9SR` | NASA polynomial heat capacity, enthalpy and entropy. |
| `shomateCp`, `shomateEnthalpy`, `shomateEntropy` | Shomate equation. |
| `letsouStielViscosity`, `chapmanEnskogViscosity` | Gas and liquid viscosity. |
| `satoRiedelConductivity`, `euckenConductivity`, `euckenModifiedConductivity` | Thermal conductivity. |
| `antoinePressure`, `antoineTemperature` | Antoine vapor pressure and its inverse. |
| `wagnerPressure`, `wagner36Pressure`, `leeKeslerPressure`, `ambroseWaltonPressure` | Other vapor-pressure equations. |
| `acentricFactor`, `leeKeslerAcentric` | Acentric factor. |
| `watsonEnthalpy`, `pitzerEnthalpy`, `riedelEnthalpy`, `chenEnthalpy` | Enthalpy of vaporization. |
| `parseRecord`, `recordEval` | Read a coefficient record line and evaluate it at a temperature. |

The file `chem-props.d.ts` has the exact argument names.

## Errors

A failed call throws `ChemPropsError`.
It has these fields: `status`, `code`, `input` and `reason`.
`status` is the full code of the module, with the position of the bad parameter.
`code` is the name of the error kind: `invalid_input`, `no_value`, `null_pointer`, `panic` or `unknown_error`.
`input` names the bad input and `reason` tells why.
An unknown function name throws status 100 before any module call.
A call takes at most 16777216 values. A larger call fails with status 100.
A panic in the module is a `WebAssembly.RuntimeError`, not a `ChemPropsError`.

## Numbers and accuracy

All arguments and results are JavaScript numbers (64-bit floats).
`f32` members round each numeric argument to a 32-bit float and widen the result to a 64-bit number.
Temperatures, pressures and other units are the units of the coefficients that you give.
The same bits come out on every platform, because all transcendental functions use `libm`.
The checks use invented inputs and test equation evaluation, not measured physical accuracy.
Use one module instance for each thread. Do not overlap calls on one instance.

## Documentation

The full interface and the function list are in [docs/wasm.md](https://github.com/ricemath/ricemath-chem-props/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
