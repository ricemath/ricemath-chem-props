# @ricemath/chem-props, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-chem-props/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-chem-props/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-chem-props/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-chem-props/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-chem-props/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-chem-props/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-chem-props/blob/main/vb/README.md)

This library works out the properties of one pure chemical, such as how hard it pushes out of a liquid or how much heat it takes to warm it.
A process engineer needs these numbers to size a pump, a boiler or a distillation column.
A student needs them to check a hand calculation.
The library does not hold a table of chemicals. You bring your own numbers for the chemical, and the library does the maths.
For example, you know the three Antoine numbers of a liquid and its temperature. You call `antoinePressure`, and it tells you the pressure of the vapor above the liquid at that temperature.
The library has the same functions in many languages, and the answers are the same.
This package runs the library in Node and in a browser. It has types for TypeScript.

## Install

```sh
npm install @ricemath/chem-props
```

- The package is `@ricemath/chem-props` on npm. The newest release is 0.1.1 (2026-12-10).
- Node 22 or later is required.
- Browsers: any browser that can run WebAssembly. The package has no native code, so it runs on every platform that Node 22 or a modern browser supports.
- The package is an ES module only. Use `import`, not `require`.
- The import line:

```js
import { load, ChemPropsError } from '@ricemath/chem-props';
```

`load()` reads the module and gives you the functions. The package holds no property data: all coefficients are inputs of the caller.

## Quick start

Node. This program gets a result:

```js
import { load } from '@ricemath/chem-props';

const m = await load();
console.log(m.version, m.functionNames.length);
console.log(m.f64.antoinePressure(8, 1500, -40, 300));
console.log(m.f64.jobackTb(100));
```

```text
0.1.2 74
170.1254279852589
298
```

This program shows an error:

```js
import { load, ChemPropsError } from '@ricemath/chem-props';

const m = await load();
try {
  m.f64.cgTc(0);
} catch (e) {
  if (e instanceof ChemPropsError) console.log(e.code, e.reason);
}
```

```text
invalid_input must be finite and greater than 0
```

Browser. `load()` with no argument reads the file `chem-props.wasm` next to `chem-props.js`.
A bundler can move that file. Then read the bytes yourself and pass them to `load`.
You can also pass a compiled `WebAssembly.Module`.
`load` never fetches anything by itself, and the module has no imports.

```js
import { load } from '@ricemath/chem-props';

const bytes = await (await fetch('/assets/chem-props.wasm')).arrayBuffer();
const m = await load(bytes);
// or: const m = await load(await WebAssembly.compile(bytes));
console.log(m.f64.antoinePressure(8, 1500, -40, 300));
```

`load()` returns an object `m` with `version`, `exports`, `functionNames`, `f64` and `f32`.
`f64` has each function below. `f32` has the same functions in single precision.
`m.f64.call(name, args)` calls a module function by its module name with a flat list of numbers.

## Number types

The plain methods take JavaScript numbers and return numbers. Add `F32` to round
all real inputs with `Math.fround` and return a single precision number. Add `Ratio`
to pass integers as `bigint`, fractions as `{ num, den }` with bigint parts, or a
mixture of both. Array arguments take arrays of those values. These methods are
available in both `m.f64` and `m.f32`; their ending chooses the number form.

```js
console.log(m.f64.lorentzSigma(3, 4)); // 3.5
console.log(m.f64.lorentzSigmaF32(3, 4)); // 3.5
console.log(m.f64.lorentzSigmaRatio(3n, 4n)); // { num: 7n, den: 2n }
console.log(m.f64.lorentzSigmaRatio({ num: 3n, den: 2n }, 4n)); // { num: 11n, den: 4n }
console.log(m.f64.jobackTbRatio(100n)); // 298
```

An exact result is a reduced fraction with a positive denominator. Other results
are numbers: each fraction is rounded once to double precision before the plain
method runs. A bare bigint that would change when converted to a number is an
error, so `jobackTbRatio(9007199254740993n)` fails. The exact `lorentzSigmaRatio`
can keep that integer. Each input integer and each fraction part must fit in a
signed 64 bit integer. Zero denominators are errors. F32 inputs above its finite
range become infinity and the model reports an error; a result outside its range
also reports an error. The plain methods and their errors do not change.

`isInchikey` and `parseRecord` have no number forms because they take text.
`recordEvalRatio` is absent: loader records store floating point coefficients,
so they cannot carry exact fractions. `recordEvalF32` rounds the real record
fields and temperature. The Rust batch functions `dippr_100_batch`,
`nasa7_cp_r_batch`, and `shomate_cp_batch` have no JavaScript forms: their caller
owned output slices are not exposed by the existing packed binding. The internal
`batch_kernel` has no public JavaScript binding. No separate `I64` methods are
needed: integers use `Ratio` with bigint inputs.

## Functions

Each function is a member of `m.f64` and of `m.f32`. The examples use `f` for `m.f64`.
Each name in the table links to its section.
The file `chem-props.d.ts` in the package has the TypeScript types of all of them.
Not in this language: Compound (the Rust type that makes a checked key for a chemical)..

| Function | What it does |
|---|---|
| [`wagnerTemperature`](#wagnertemperature) | Finds the temperature that gives the requested vapor pressure. |
| [`wagner36Temperature`](#wagner36temperature) | Finds the temperature that gives the requested vapor pressure. |
| [`dippr100Temperature`](#dippr100temperature) | Finds the temperature that gives the requested DIPPR property value. |
| [`dippr101Temperature`](#dippr101temperature) | Finds the temperature that gives the requested DIPPR property value. |
| [`dippr102Temperature`](#dippr102temperature) | Finds the temperature that gives the requested DIPPR property value. |
| [`dippr104Temperature`](#dippr104temperature) | Finds the temperature that gives the requested DIPPR property value. |
| [`dippr105Temperature`](#dippr105temperature) | Finds the temperature that gives the requested DIPPR property value. |
| [`dippr106Temperature`](#dippr106temperature) | Finds the temperature that gives the requested DIPPR property value. |
| [`dippr107Temperature`](#dippr107temperature) | Finds the temperature that gives the requested DIPPR property value. |
| [`kayTc`](#kaytc) | Combines component values with mole fractions. |
| [`kayPc`](#kaypc) | Combines component values with mole fractions. |
| [`kayOmega`](#kayomega) | Combines component values with mole fractions. |
| [`lorentzSigma`](#lorentzsigma) | Combines the two component sizes. |
| [`berthelotEpsilon`](#berthelotepsilon) | Combines the two component energies with an interaction correction. |
| [`isInchikey`](#isinchikey) | Tells you if a text has the form of an InChIKey. |
| [`cgTc`](#cgtc) | Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method. |
| [`cgPc`](#cgpc) | Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method. |
| [`cgVc`](#cgvc) | Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method. |
| [`cgTb`](#cgtb) | Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method. |
| [`cgTm`](#cgtm) | Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method. |
| [`cgOmega`](#cgomega) | Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method. |
| [`rackettVolume`](#rackettvolume) | Tells you the volume of one mole of a liquid at a given temperature. |
| [`rackettVolumeRef`](#rackettvolumeref) | Tells you the volume of one mole of a liquid at a new temperature. |
| [`costaldVolume`](#costaldvolume) | Tells you the volume of one mole of a liquid at a given temperature. |
| [`dippr100`](#dippr100) | Works out a property at a temperature from a polynomial. |
| [`dippr101`](#dippr101) | Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid. |
| [`dippr102`](#dippr102) | Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature. |
| [`dippr104`](#dippr104) | Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas. |
| [`dippr105`](#dippr105) | Works out the density of a liquid at a given temperature. |
| [`dippr106`](#dippr106) | Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension. |
| [`dippr107`](#dippr107) | Works out the heat capacity of an ideal gas at a given temperature. |
| [`groupSum`](#groupsum) | Adds up the parts of a molecule. |
| [`jobackTb`](#jobacktb) | Estimates the normal boiling point of a chemical from the groups in its molecule. |
| [`jobackTm`](#jobacktm) | Estimates the melting point of a chemical from the groups in its molecule. |
| [`jobackTc`](#jobacktc) | Estimates the critical temperature of a chemical. |
| [`jobackPc`](#jobackpc) | Estimates the critical pressure of a chemical. |
| [`jobackVc`](#jobackvc) | Estimates the volume of one mole of a chemical at its critical point. |
| [`jobackHf`](#jobackhf) | Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements. |
| [`jobackGf`](#jobackgf) | Estimates the Gibbs energy of formation of an ideal gas. |
| [`jobackHvap`](#jobackhvap) | Estimates the heat that turns one mole of liquid into gas at the normal boiling point. |
| [`jobackHfus`](#jobackhfus) | Estimates the heat that melts one mole of a solid at its melting point. |
| [`jobackCp`](#jobackcp) | Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule. |
| [`jobackViscosity`](#jobackviscosity) | Estimates the viscosity of a liquid at a given temperature from the groups in its molecule. |
| [`lydersenTc`](#lydersentc) | Estimates the critical temperature of a chemical. |
| [`lydersenPc`](#lydersenpc) | Estimates the critical pressure of a chemical. |
| [`lydersenVc`](#lydersenvc) | Estimates the volume of one mole of a chemical at its critical point. |
| [`nasa7CpR`](#nasa7cpr) | Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. |
| [`nasa7HRt`](#nasa7hrt) | Tells you the enthalpy of an ideal gas, as a ratio to `R t`. |
| [`nasa7SR`](#nasa7sr) | Tells you the entropy of an ideal gas, as a ratio to the gas constant. |
| [`nasa9CpR`](#nasa9cpr) | Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. |
| [`nasa9HRt`](#nasa9hrt) | Tells you the enthalpy of an ideal gas, as a ratio to `R t`. |
| [`nasa9SR`](#nasa9sr) | Tells you the entropy of an ideal gas, as a ratio to the gas constant. |
| [`shomateCp`](#shomatecp) | Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. |
| [`shomateEnthalpy`](#shomateenthalpy) | Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`. |
| [`shomateEntropy`](#shomateentropy) | Tells you the entropy of one mole of an ideal gas at the temperature `t`. |
| [`letsouStielViscosity`](#letsoustielviscosity) | Estimates the viscosity of a liquid at a high temperature. |
| [`chapmanEnskogViscosity`](#chapmanenskogviscosity) | Estimates the viscosity of a dilute gas at a given temperature. |
| [`satoRiedelConductivity`](#satoriedelconductivity) | Estimates how well a liquid carries heat. |
| [`euckenConductivity`](#euckenconductivity) | Estimates how well a dilute gas carries heat. |
| [`euckenModifiedConductivity`](#euckenmodifiedconductivity) | Estimates how well a dilute gas carries heat. |
| [`antoinePressure`](#antoinepressure) | Tells you the vapor pressure of a liquid at a given temperature. |
| [`antoineTemperature`](#antoinetemperature) | Tells you at which temperature a liquid has a given vapor pressure. |
| [`wagnerPressure`](#wagnerpressure) | Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. |
| [`wagner36Pressure`](#wagner36pressure) | Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. |
| [`leeKeslerPressure`](#leekeslerpressure) | Gives a rough vapor pressure when you know only the critical point and the acentric factor. |
| [`ambroseWaltonPressure`](#ambrosewaltonpressure) | Gives a rough vapor pressure from the critical point and the acentric factor. |
| [`acentricFactor`](#acentricfactor) | Tells you the acentric factor of a chemical. |
| [`leeKeslerAcentric`](#leekesleracentric) | Estimates the acentric factor when you know the critical point and the normal boiling point. |
| [`watsonEnthalpy`](#watsonenthalpy) | Tells you the heat that turns one mole of liquid into gas at a new temperature. |
| [`pitzerEnthalpy`](#pitzerenthalpy) | Tells you the heat that turns one mole of liquid into gas at a given temperature. |
| [`riedelEnthalpy`](#riedelenthalpy) | Tells you the heat that turns one mole of liquid into gas at the normal boiling point. |
| [`chenEnthalpy`](#chenenthalpy) | Tells you the heat that turns one mole of liquid into gas at the normal boiling point. |
| [`parseRecord`](#parserecord) | Reads one line of text with the coefficients of one chemical and one property. |
| [`recordEval`](#recordeval) | Works out the property of a record at a temperature. |

### `isInchikey`

- **In plain words:** Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical.
- **Call:** `m.f64.isInchikey(key: string): boolean`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `key` | `string` | — | the text to check | — |

- **Result:** Type `boolean`. True when the text has the form of an InChIKey, false when it has not. It does not check that the chemical exists.
- **Errors:** It never fails. It gives false for a text of the wrong form.
- **Example** (`f` is `m.f64`):

```js
console.log(f.isInchikey("BSYNRYMUTXBXSQ-UHFFFAOYSA-N"), f.isInchikey("abc"));
```

```text
true false
```

- **Method:** The function checks the length and the character classes of the three parts of the key.

### `cgTc`

- **In plain words:** Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `m.f64.cgTc(sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `number` | — | the group sum | finite, above 0 |

- **Result:** Type `number`. The critical temperature in K.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.cgTc` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.cgTc(5));
```

```text
291.5142702033637
```

- **Method:** Constantinou-Gani: `181.128 ln(sum)`.

### `cgPc`

- **In plain words:** Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `m.f64.cgPc(sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `number` | — | the group sum | finite |

- **Result:** Type `number`. The critical pressure in Pa.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `sum` is not finite, or the result is 0 or less or does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.cgPc` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.cgPc(5));
```

```text
140894.34344895172
```

- **Method:** Constantinou-Gani: `(1 / (sum + 0.10022)² + 1.3705) * 1e5`.

### `cgVc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method.
- **Call:** `m.f64.cgVc(sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `number` | — | the group sum | finite |

- **Result:** Type `number`. The critical volume in m³/mol.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `sum` is not finite, or the result is 0 or less or does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.cgVc` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.cgVc(5));
```

```text
0.004995650000000001
```

- **Method:** Constantinou-Gani: `(sum - 0.00435) * 1e-3`.

### `cgTb`

- **In plain words:** Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `m.f64.cgTb(sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `number` | — | the group sum | finite, above 0 |

- **Result:** Type `number`. The normal boiling point in K.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.cgTb` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.cgTb(5));
```

```text
328.9031223471203
```

- **Method:** Constantinou-Gani: `204.359 ln(sum)`.

### `cgTm`

- **In plain words:** Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `m.f64.cgTm(sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `number` | — | the group sum | finite, above 0 |

- **Result:** Type `number`. The melting point in K.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.cgTm` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.cgTm(5));
```

```text
164.8466781810627
```

- **Method:** Constantinou-Gani: `102.425 ln(sum)`.

### `cgOmega`

- **In plain words:** Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `m.f64.cgOmega(sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `number` | — | the group sum | finite, above 0 |

- **Result:** Type `number`. The acentric factor. It has no unit.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.cgOmega` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.cgOmega(5));
```

```text
1.3321731859140113
```

- **Method:** Constantinou-Gani: `0.4085 ln(sum + 1.1507)^(1 / 0.5050)`.

### `rackettVolume`

- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid.
- **Call:** `m.f64.rackettVolume(tc: number, pc: number, zra: number, t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `number` | K | critical temperature | above 0 |
| `pc` | `number` | Pa | critical pressure | above 0 |
| `zra` | `number` | none | the Rackett factor | above 0, no unit |
| `t` | `number` | K | temperature | above 0, not above `tc` |

- **Result:** Type `number`. The molar volume in m³/mol.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, one is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.rackettVolume` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.rackettVolume(500, 5e6, 0.27, 300));
```

```text
0.00008194782195686445
```

- **Method:** The Spencer-Danner form of the Rackett equation.

### `rackettVolumeRef`

- **In plain words:** Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature.
- **Call:** `m.f64.rackettVolumeRef(tc: number, zra: number, tRef: number, vRef: number, t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `number` | K | critical temperature | above 0 |
| `zra` | `number` | — | the Rackett factor | above 0 |
| `tRef` | `number` | K | the known temperature | above 0, not above `tc` |
| `vRef` | `number` | m³/mol | the volume at `t_ref` | above 0 |
| `t` | `number` | K | new temperature | above 0, not above `tc` |

- **Result:** Type `number`. The molar volume at `t` in m³/mol.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, one is 0 or less, `t_ref` or `t` is above `tc`, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.rackettVolumeRef` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.rackettVolumeRef(500, 0.27, 300, 1e-4, 350));
```

```text
0.00010827662855604894
```

- **Method:** The Rackett equation, scaled by the known volume at the reference temperature.

### `costaldVolume`

- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor.
- **Call:** `m.f64.costaldVolume(tc: number, vStar: number, omega: number, t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `number` | K | critical temperature | above 0 |
| `vStar` | `number` | m³/mol | the characteristic volume | above 0 |
| `omega` | `number` | — | acentric factor | finite |
| `t` | `number` | K | temperature. The ratio `t / tc` must be from 0.25 to 0.95 | above 0 |

- **Result:** Type `number`. The molar volume in m³/mol.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, `tc`, `v_star` or `t` is 0 or less, `t / tc` is outside 0.25 to 0.95, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.costaldVolume` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.costaldVolume(500, 1.2e-4, 0.3, 300));
```

```text
0.00004316190845130467
```

- **Method:** The COSTALD equation of Hankinson and Thomson.

### `dippr100`

- **In plain words:** Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature.
- **Call:** `m.f64.dippr100(c: number[], t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `number[]` | — | five coefficients `[A, B, C, D, E]` | finite |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. The property, in the unit of your coefficients.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.dippr100` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.dippr100([1, 2, 3, 0, 0], 300));
```

```text
270601
```

- **Method:** DIPPR form 100, `A + B t + C t² + D t³ + E t⁴`.

### `dippr101`

- **In plain words:** Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid.
- **Call:** `m.f64.dippr101(c: number[], t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `number[]` | — | five coefficients `[A, B, C, D, E]` | finite |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. The property, in the unit of your coefficients. It is always above 0.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A coefficient or `t` is not finite, `t` is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.dippr101` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.dippr101([73.649, -7258.2, -7.3037, 4.1653e-6, 2], 300));
```

```text
3537.44834545549
```

- **Method:** DIPPR form 101, `exp(A + B / t + C ln t + D t^E)`.

### `dippr102`

- **In plain words:** Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature.
- **Call:** `m.f64.dippr102(c: number[], t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `number[]` | — | four coefficients `[A, B, C, D]` | finite |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. The property, in the unit of your coefficients.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.dippr102` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.dippr102([1e-6, 0.5, 100, 0], 300));
```

```text
0.000012990381056766581
```

- **Method:** DIPPR form 102, `A t^B / (1 + C / t + D / t²)`.

### `dippr104`

- **In plain words:** Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas.
- **Call:** `m.f64.dippr104(c: number[], t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `number[]` | — | five coefficients `[A, B, C, D, E]` | finite |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. The property, in the unit of your coefficients.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.dippr104` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.dippr104([0.1, -50, 1e7, 0, 0], 300));
```

```text
0.3037037037037037
```

- **Method:** DIPPR form 104, `A + B / t + C / t³ + D / t⁸ + E / t⁹`.

### `dippr105`

- **In plain words:** Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit.
- **Call:** `m.f64.dippr105(c: number[], t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `number[]` | — | four coefficients `[A, B, C, D]` | finite; `B` and `C` above 0 |
| `t` | `number` | K | temperature | above 0, not above `C` |

- **Result:** Type `number`. The property, in the unit of your coefficients.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A coefficient or `t` is not finite, `B` or `C` is 0 or less, `t` is 0 or less or above `C`, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.dippr105` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.dippr105([1, 0.25, 500, 0.28], 300));
```

```text
11.691717473394682
```

- **Method:** DIPPR form 105, `A / B^(1 + (1 - t / C)^D)`.

### `dippr106`

- **In plain words:** Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension.
- **Call:** `m.f64.dippr106(c: number[], tc: number, t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `number[]` | — | five coefficients `[A, B, C, D, E]` | finite |
| `tc` | `number` | K | critical temperature | finite, above 0 |
| `t` | `number` | K | temperature | above 0, not above `tc` |

- **Result:** Type `number`. The property, in the unit of your coefficients.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A coefficient, `tc` or `t` is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.dippr106` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.dippr106([5e7, 0.38, 0, 0, 0], 500, 300));
```

```text
35298219.63209633
```

- **Method:** DIPPR form 106, `A (1 - tr)^(B + C tr + D tr² + E tr³)` with `tr = t / tc`.

### `dippr107`

- **In plain words:** Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form.
- **Call:** `m.f64.dippr107(c: number[], t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `number[]` | — | five coefficients `[A, B, C, D, E]` | finite; `C` and `E` above 0 |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. The property, in the unit of your coefficients.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A coefficient or `t` is not finite, `C` or `E` is 0 or less, `t` is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.dippr107` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.dippr107([3e4, 8e4, 1500, 5e4, 700], 300));
```

```text
40412.775531711355
```

- **Method:** DIPPR form 107, with a `sinh` term and a `cosh` term.

### `groupSum`

- **In plain words:** Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds.
- **Call:** `m.f64.groupSum(counts: number[], values: number[]): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `counts` | `number[]` | — | how many groups of each kind | finite, not below 0; fractions are allowed |
| `values` | `number[]` | — | the amount of each kind | finite; the same length as `counts` |

- **Result:** Type `number`. The sum of each count times its amount. An empty list gives 0.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A count is not finite or is below 0, the lists differ in length, a value is not finite, or the sum does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.groupSum` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.groupSum([2, 1, 3], [10, 20, 5]));
```

```text
55
```

- **Method:** The sum of `counts[k] * values[k]`, added in order.

### `jobackTb`

- **In plain words:** Estimates the normal boiling point of a chemical from the groups in its molecule.
- **Call:** `m.f64.jobackTb(sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `number` | — | the Joback group sum for boiling point | finite |

- **Result:** Type `number`. The normal boiling point in K.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `sum` is not finite, or the result is below 0 or does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.jobackTb` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.jobackTb(100));
```

```text
298
```

- **Method:** Joback: `198 + sum`.

### `jobackTm`

- **In plain words:** Estimates the melting point of a chemical from the groups in its molecule.
- **Call:** `m.f64.jobackTm(sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `number` | — | the Joback group sum for melting point | finite |

- **Result:** Type `number`. The melting point in K.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `sum` is not finite, or the result is below 0 or does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.jobackTm` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.jobackTm(100));
```

```text
222.5
```

- **Method:** Joback: `122.5 + sum`.

### `jobackTc`

- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its group sum.
- **Call:** `m.f64.jobackTc(tb: number, sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tb` | `number` | K | normal boiling point | above 0 |
| `sum` | `number` | — | the Joback group sum for critical temperature | finite |

- **Result:** Type `number`. The critical temperature in K.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `tb` or `sum` is not finite, `tb` is 0 or less, or the result is below 0 or does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.jobackTc` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.jobackTc(350, 0.3));
```

```text
446.7134652201659
```

- **Method:** Joback: `tb / (0.584 + 0.965 sum - sum²)`.

### `jobackPc`

- **In plain words:** Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum.
- **Call:** `m.f64.jobackPc(atoms: number, sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `atoms` | `number` | — | the number of atoms in the molecule | finite, above 0 |
| `sum` | `number` | — | the Joback group sum for critical pressure | finite |

- **Result:** Type `number`. The critical pressure in Pa.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `atoms` or `sum` is not finite, `atoms` is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.jobackPc` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.jobackPc(10, 0.2));
```

```text
33057851.239669427
```

- **Method:** Joback: `1e5 / (0.113 + 0.0032 atoms - sum)²`.

### `jobackVc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Call:** `m.f64.jobackVc(sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `number` | — | the Joback group sum for critical volume | finite |

- **Result:** Type `number`. The critical volume in m³/mol.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `sum` is not finite, or the result is below 0 or does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.jobackVc` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.jobackVc(100));
```

```text
0.0001175
```

- **Method:** Joback: `(17.5 + sum) * 1e-6`.

### `jobackHf`

- **In plain words:** Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements.
- **Call:** `m.f64.jobackHf(sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `number` | — | the Joback group sum for enthalpy of formation | finite |

- **Result:** Type `number`. The enthalpy of formation in J/mol. It can be negative.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `sum` is not finite, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.jobackHf` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.jobackHf(-100));
```

```text
-31709.999999999993
```

- **Method:** Joback: `(68.29 + sum) * 1e3`.

### `jobackGf`

- **In plain words:** Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements.
- **Call:** `m.f64.jobackGf(sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `number` | — | the Joback group sum for Gibbs energy | finite |

- **Result:** Type `number`. The Gibbs energy of formation in J/mol. It can be negative.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `sum` is not finite, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.jobackGf` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.jobackGf(-100));
```

```text
-46120
```

- **Method:** Joback: `(53.88 + sum) * 1e3`.

### `jobackHvap`

- **In plain words:** Estimates the heat that turns one mole of liquid into gas at the normal boiling point.
- **Call:** `m.f64.jobackHvap(sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `number` | — | the Joback group sum for enthalpy of vaporization | finite |

- **Result:** Type `number`. The enthalpy of vaporization in J/mol.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `sum` is not finite, or the result is below 0 or does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.jobackHvap` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.jobackHvap(10));
```

```text
25300
```

- **Method:** Joback: `(15.30 + sum) * 1e3`.

### `jobackHfus`

- **In plain words:** Estimates the heat that melts one mole of a solid at its melting point.
- **Call:** `m.f64.jobackHfus(sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `number` | — | the Joback group sum for enthalpy of fusion | finite |

- **Result:** Type `number`. The enthalpy of fusion in J/mol.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `sum` is not finite, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.jobackHfus` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.jobackHfus(10));
```

```text
9120
```

- **Method:** Joback: `(-0.88 + sum) * 1e3`.

### `jobackCp`

- **In plain words:** Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule.
- **Call:** `m.f64.jobackCp(sums: number[], t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sums` | `number[]` | — | four Joback group sums for the heat-capacity terms | finite |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. The heat capacity in J/(mol K).
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A sum or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.jobackCp` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.jobackCp([20, -0.1, 3e-4, -2e-7], 300));
```

```text
7.0419999999999945
```

- **Method:** Joback: a polynomial of the third degree in the temperature.

### `jobackViscosity`

- **In plain words:** Estimates the viscosity of a liquid at a given temperature from the groups in its molecule.
- **Call:** `m.f64.jobackViscosity(mw: number, sums: number[], t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `number` | g/mol | molar mass | above 0 |
| `sums` | `number[]` | — | two Joback group sums for viscosity | finite |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. The viscosity in Pa s.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, `mw` or `t` is 0 or less, or the result is below 0 or does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.jobackViscosity` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.jobackViscosity(78, [600, -3], 300));
```

```text
0.00005338266412050999
```

- **Method:** Joback: `mw * exp((s0 - 597.82) / t + s1 - 11.202)`.

### `lydersenTc`

- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum.
- **Call:** `m.f64.lydersenTc(tb: number, sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tb` | `number` | K | normal boiling point | above 0 |
| `sum` | `number` | — | the Lydersen group sum | finite |

- **Result:** Type `number`. The critical temperature in K.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, `tb` is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.lydersenTc` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.lydersenTc(350, 0.3));
```

```text
450.45045045045043
```

- **Method:** Lydersen: `tb / (0.567 + sum - sum²)`.

### `lydersenPc`

- **In plain words:** Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum.
- **Call:** `m.f64.lydersenPc(mw: number, sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `number` | g/mol | molar mass | above 0 |
| `sum` | `number` | — | the Lydersen group sum | finite |

- **Result:** Type `number`. The critical pressure in Pa.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, `mw` is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.lydersenPc` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.lydersenPc(78, 0.3));
```

```text
19295288.0859375
```

- **Method:** Lydersen: `101325 mw / (0.34 + sum)²`.

### `lydersenVc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Call:** `m.f64.lydersenVc(sum: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `number` | — | the Lydersen group sum | finite |

- **Result:** Type `number`. The critical volume in m³/mol.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `sum` is not finite, or the result is 0 or less or does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.lydersenVc` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.lydersenVc(100));
```

```text
0.00014
```

- **Method:** Lydersen: `(40 + sum) * 1e-6`.

### `nasa7CpR`

- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range.
- **Call:** `m.f64.nasa7CpR(a: number[], t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number[]` | — | seven coefficients | finite |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. `cp / R`. It has no unit.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.nasa7CpR` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.nasa7CpR([3.5, 1e-3, 0, 0, 0, 0, 0], 300));
```

```text
3.8
```

- **Method:** The NASA 7-term polynomial for heat capacity.

### `nasa7HRt`

- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries.
- **Call:** `m.f64.nasa7HRt(a: number[], t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number[]` | — | seven coefficients | finite |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. `h / (R t)`. It has no unit.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.nasa7HRt` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.nasa7HRt([3.5, 1e-3, 0, 0, 0, 0, 0], 300));
```

```text
3.65
```

- **Method:** The NASA 7-term polynomial for enthalpy.

### `nasa7SR`

- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy.
- **Call:** `m.f64.nasa7SR(a: number[], t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number[]` | — | seven coefficients | finite |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. `s / R`. It has no unit.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.nasa7SR` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.nasa7SR([3.5, 1e-3, 0, 0, 0, 0, 0], 300));
```

```text
20.263238661296704
```

- **Method:** The NASA 7-term polynomial for entropy.

### `nasa9CpR`

- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Call:** `m.f64.nasa9CpR(a: number[], t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number[]` | — | nine coefficients | finite |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. `cp / R`. It has no unit.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.nasa9CpR` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.nasa9CpR([0, 0, 3.5, 1e-3, 0, 0, 0, 0, 0], 300));
```

```text
3.8
```

- **Method:** The NASA 9-term polynomial for heat capacity.

### `nasa9HRt`

- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers.
- **Call:** `m.f64.nasa9HRt(a: number[], t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number[]` | — | nine coefficients | finite |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. `h / (R t)`. It has no unit.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.nasa9HRt` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.nasa9HRt([0, 0, 3.5, 1e-3, 0, 0, 0, 0, 0], 300));
```

```text
3.65
```

- **Method:** The NASA 9-term polynomial for enthalpy.

### `nasa9SR`

- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Call:** `m.f64.nasa9SR(a: number[], t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number[]` | — | nine coefficients | finite |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. `s / R`. It has no unit.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.nasa9SR` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.nasa9SR([0, 0, 3.5, 1e-3, 0, 0, 0, 0, 0], 300));
```

```text
20.263238661296704
```

- **Method:** The NASA 9-term polynomial for entropy.

### `shomateCp`

- **In plain words:** Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers.
- **Call:** `m.f64.shomateCp(c: number[], t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `number[]` | — | eight coefficients `[A, B, C, D, E, F, G, H]` | finite |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. The heat capacity in J/(mol K).
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.shomateCp` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.shomateCp([30, 5, 1, 0, 0, 0, 0, 0], 300));
```

```text
31.59
```

- **Method:** The Shomate equation for heat capacity, with `t / 1000` as the variable.

### `shomateEnthalpy`

- **In plain words:** Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`.
- **Call:** `m.f64.shomateEnthalpy(c: number[], t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `number[]` | — | eight coefficients | finite |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. The enthalpy change from 298.15 K, in kJ/mol.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.shomateEnthalpy` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.shomateEnthalpy([30, 5, 1, 0, 0, 0, 0, 0], 300));
```

```text
9.234
```

- **Method:** The Shomate equation for enthalpy.

### `shomateEntropy`

- **In plain words:** Tells you the entropy of one mole of an ideal gas at the temperature `t`.
- **Call:** `m.f64.shomateEntropy(c: number[], t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `number[]` | — | eight coefficients | finite |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. The entropy in J/(mol K).
- **Errors:** `ChemPropsError` with code `invalid_input`, when: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.shomateEntropy` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.shomateEntropy([30, 5, 1, 0, 0, 0, 0, 0], 300));
```

```text
-34.57418412977808
```

- **Method:** The Shomate equation for entropy.

### `letsouStielViscosity`

- **In plain words:** Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor.
- **Call:** `m.f64.letsouStielViscosity(tc: number, pc: number, omega: number, mw: number, t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `number` | K | critical temperature | above 0 |
| `pc` | `number` | Pa | critical pressure | above 0 |
| `omega` | `number` | — | acentric factor | finite |
| `mw` | `number` | g/mol | molar mass | above 0 |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. The viscosity in Pa s.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, `tc`, `pc`, `mw` or `t` is 0 or less, or the result is 0 or less (the temperature is above the range of the method). Correct the input that `error.input` names.
- **Single precision:** `m.f32.letsouStielViscosity` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.letsouStielViscosity(500, 5e6, 0.3, 100, 400));
```

```text
0.0001800315251256508
```

- **Method:** The Letsou-Stiel correlation with the reduced temperature.

### `chapmanEnskogViscosity`

- **In plain words:** Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule.
- **Call:** `m.f64.chapmanEnskogViscosity(mw: number, sigma: number, epsK: number, t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `number` | g/mol | molar mass | above 0 |
| `sigma` | `number` | angstrom | molecule diameter | above 0 |
| `epsK` | `number` | K | energy ratio ε/k | above 0 |
| `t` | `number` | K | temperature | above 0 |

- **Result:** Type `number`. The viscosity in Pa s.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, an input is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.chapmanEnskogViscosity` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.chapmanEnskogViscosity(28, 3.7, 90, 300));
```

```text
0.00001766459384717864
```

- **Method:** The Chapman-Enskog equation with the collision integral of Neufeld.

### `satoRiedelConductivity`

- **In plain words:** Estimates how well a liquid carries heat. You need its critical and boiling temperatures.
- **Call:** `m.f64.satoRiedelConductivity(tc: number, tb: number, mw: number, t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `number` | K | critical temperature | above 0 |
| `tb` | `number` | K | normal boiling point | above 0, below `tc` |
| `mw` | `number` | g/mol | molar mass | above 0 |
| `t` | `number` | K | temperature | above 0, not above `tc` |

- **Result:** Type `number`. The thermal conductivity in W/(m K).
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, an input is 0 or less, `tb` is not below `tc`, `t` is above `tc`, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.satoRiedelConductivity` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.satoRiedelConductivity(500, 350, 78, 300));
```

```text
0.1455903936913077
```

- **Method:** The Sato-Riedel correlation.

### `euckenConductivity`

- **In plain words:** Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity.
- **Call:** `m.f64.euckenConductivity(mw: number, cv: number, eta: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `number` | g/mol | molar mass | above 0 |
| `cv` | `number` | — | heat capacity at constant volume in J/(mol K) | above 0 |
| `eta` | `number` | Pa | viscosity s | above 0 |

- **Result:** Type `number`. The thermal conductivity in W/(m K).
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, an input is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.euckenConductivity` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.euckenConductivity(28, 20.8, 1.8e-5));
```

```text
0.025397704858400226
```

- **Method:** The Eucken relation, `k = eta (cv + 2.25 R) / M`.

### `euckenModifiedConductivity`

- **In plain words:** Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom.
- **Call:** `m.f64.euckenModifiedConductivity(mw: number, cv: number, eta: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `number` | g/mol | molar mass | above 0 |
| `cv` | `number` | — | heat capacity at constant volume in J/(mol K) | above 0 |
| `eta` | `number` | Pa | viscosity s | above 0 |

- **Result:** Type `number`. The thermal conductivity in W/(m K).
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, an input is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.euckenModifiedConductivity` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.euckenModifiedConductivity(28, 20.8, 1.8e-5));
```

```text
0.02711095639337008
```

- **Method:** The modified Eucken relation, `k = eta (1.32 cv + 1.77 R) / M`.

### `antoinePressure`

- **In plain words:** Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid.
- **Call:** `m.f64.antoinePressure(a: number, b: number, c: number, t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | — | the Antoine numbers | finite; their unit follows your source |
| `b` | `number` | — | the Antoine numbers | finite; their unit follows your source |
| `c` | `number` | — | the Antoine numbers | finite; their unit follows your source |
| `t` | `number` | the unit of your numbers | the temperature, in the unit of your numbers | finite, and `t + c` must be above 0 |

- **Result:** Type `number`. The vapor pressure, in the pressure unit of your numbers.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not a finite number, `t + c` is 0 or less, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.antoinePressure` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.antoinePressure(8, 1500, -40, 300));
```

```text
170.1254279852589
```

- **Method:** The base-10 Antoine equation, `log10(p) = a - b / (t + c)`.

### `antoineTemperature`

- **In plain words:** Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers.
- **Call:** `m.f64.antoineTemperature(a: number, b: number, c: number, p: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | — | the Antoine numbers | finite |
| `b` | `number` | — | the Antoine numbers | finite |
| `c` | `number` | — | the Antoine numbers | finite |
| `p` | `number` | the unit of your numbers | the pressure, in the unit of your numbers | finite, above 0 |

- **Result:** Type `number`. The temperature, in the unit of your numbers.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not a finite number, `p` is 0 or less, or no temperature with `t + c` above 0 gives that pressure. Correct the input that `error.input` names.
- **Single precision:** `m.f32.antoineTemperature` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.antoineTemperature(8, 1500, -40, 1e5));
```

```text
540
```

- **Method:** The Antoine equation solved for the temperature, `t = b / (a - log10(p)) - c`.

### `wagnerPressure`

- **In plain words:** Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit.
- **Call:** `m.f64.wagnerPressure(coef: number[], tc: number, pc: number, t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coef` | `number[]` | none | four Wagner numbers `[A, B, C, D]` | finite, no unit |
| `tc` | `number` | K | critical temperature | finite, above 0 |
| `pc` | `number` | — | critical pressure | finite, above 0 |
| `t` | `number` | K | temperature | finite, above 0, not above `tc` |

- **Result:** Type `number`. The vapor pressure, in the unit of `pc`. At `t = tc` the result is `pc`.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.wagnerPressure` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.wagnerPressure([-7, 1.5, -2.5, -3], 500, 5e6, 400));
```

```text
970485.6247520036
```

- **Method:** The Wagner equation with the powers 1, 1.5, 2.5 and 5 of the distance from the critical point.

### `wagner36Pressure`

- **In plain words:** Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form.
- **Call:** `m.f64.wagner36Pressure(coef: number[], tc: number, pc: number, t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coef` | `number[]` | none | four Wagner numbers `[A, B, C, D]` | finite, no unit |
| `tc` | `number` | K | critical temperature | finite, above 0 |
| `pc` | `number` | — | critical pressure | finite, above 0 |
| `t` | `number` | K | temperature | finite, above 0, not above `tc` |

- **Result:** Type `number`. The vapor pressure, in the unit of `pc`.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.wagner36Pressure` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.wagner36Pressure([-7, 1.5, -2.5, -3], 500, 5e6, 400));
```

```text
1001904.8226206915
```

- **Method:** The Wagner equation with the powers 1, 1.5, 3 and 6 of the distance from the critical point.

### `leeKeslerPressure`

- **In plain words:** Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers.
- **Call:** `m.f64.leeKeslerPressure(tc: number, pc: number, omega: number, t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `number` | K | critical temperature | above 0 |
| `pc` | `number` | Pa | critical pressure | above 0 |
| `omega` | `number` | — | acentric factor | finite |
| `t` | `number` | K | temperature | above 0, not above `tc` |

- **Result:** Type `number`. The vapor pressure in Pa.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.leeKeslerPressure` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.leeKeslerPressure(500, 5e6, 0.3, 400));
```

```text
884069.1230187368
```

- **Method:** The Lee-Kesler corresponding-states equation, with the reduced temperature and the acentric factor.

### `ambroseWaltonPressure`

- **In plain words:** Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does.
- **Call:** `m.f64.ambroseWaltonPressure(tc: number, pc: number, omega: number, t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `number` | K | critical temperature | above 0 |
| `pc` | `number` | Pa | critical pressure | above 0 |
| `omega` | `number` | — | acentric factor | finite |
| `t` | `number` | K | temperature | above 0, not above `tc` |

- **Result:** Type `number`. The vapor pressure in Pa.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.ambroseWaltonPressure` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.ambroseWaltonPressure(500, 5e6, 0.3, 400));
```

```text
878621.6385569018
```

- **Method:** The Ambrose-Walton corresponding-states equation.

### `acentricFactor`

- **In plain words:** Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature.
- **Call:** `m.f64.acentricFactor(pc: number, psat: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pc` | `number` | — | critical pressure | above 0 |
| `psat` | `number` | the unit of your numbers | vapor pressure at `t = 0.7 tc`, in the same unit as `pc` | above 0 |

- **Result:** Type `number`. The acentric factor. It has no unit.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `pc` or `psat` is not finite or is 0 or less. Correct the input that `error.input` names.
- **Single precision:** `m.f32.acentricFactor` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.acentricFactor(5e6, 5e5));
```

```text
0
```

- **Method:** The definition, `omega = -log10(psat / pc) - 1`.

### `leeKeslerAcentric`

- **In plain words:** Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature.
- **Call:** `m.f64.leeKeslerAcentric(tc: number, pc: number, tb: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `number` | K | critical temperature | above 0 |
| `pc` | `number` | Pa | critical pressure | above 0 |
| `tb` | `number` | K | normal boiling point | above 0, below `tc` |

- **Result:** Type `number`. The acentric factor. It has no unit.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result does not fit in the number type. Correct the input that `error.input` names.
- **Single precision:** `m.f32.leeKeslerAcentric` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.leeKeslerAcentric(500, 5e6, 350));
```

```text
0.6932875763422338
```

- **Method:** The Lee-Kesler equation solved for the acentric factor at the normal boiling point.

### `watsonEnthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature.
- **Call:** `m.f64.watsonEnthalpy(tc: number, tRef: number, hRef: number, n: number, t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `number` | K | critical temperature | above 0 |
| `tRef` | `number` | K | the known temperature | above 0, below `tc` |
| `hRef` | `number` | J/mol | the heat at `t_ref` | above 0 |
| `n` | `number` | — | the Watson exponent | above 0; 0.38 is common |
| `t` | `number` | K | new temperature | above 0, not above `tc` |

- **Result:** Type `number`. The enthalpy of vaporization at `t`, in the unit of `h_ref`.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, one is 0 or less, `t_ref` is not below `tc`, `t` is above `tc`, or the result is below 0. Correct the input that `error.input` names.
- **Single precision:** `m.f32.watsonEnthalpy` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.watsonEnthalpy(500, 350, 30000, 0.38, 400));
```

```text
25716.18706662066
```

- **Method:** The Watson scaling law, `h = h_ref ((tc - t) / (tc - t_ref))^n`.

### `pitzerEnthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor.
- **Call:** `m.f64.pitzerEnthalpy(tc: number, omega: number, t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `number` | K | critical temperature | above 0 |
| `omega` | `number` | — | acentric factor | finite |
| `t` | `number` | K | temperature | above 0, not above `tc` |

- **Result:** Type `number`. The enthalpy of vaporization in J/mol.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result is below 0. Correct the input that `error.input` names.
- **Single precision:** `m.f32.pitzerEnthalpy` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.pitzerEnthalpy(500, 0.3, 400));
```

```text
23205.084962419092
```

- **Method:** The Pitzer corresponding-states equation.

### `riedelEnthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point.
- **Call:** `m.f64.riedelEnthalpy(tc: number, pc: number, tb: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `number` | K | critical temperature | above 0 |
| `pc` | `number` | Pa | critical pressure | above 0 |
| `tb` | `number` | K | normal boiling point | above 0, below `tc` |

- **Result:** Type `number`. The enthalpy of vaporization at `tb` in J/mol.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0. Correct the input that `error.input` names.
- **Single precision:** `m.f32.riedelEnthalpy` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.riedelEnthalpy(500, 5e6, 350));
```

```text
40090.93796479713
```

- **Method:** The Riedel equation.

### `chenEnthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does.
- **Call:** `m.f64.chenEnthalpy(tc: number, pc: number, tb: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `number` | K | critical temperature | above 0 |
| `pc` | `number` | Pa | critical pressure | above 0 |
| `tb` | `number` | K | normal boiling point | above 0, below `tc` |

- **Result:** Type `number`. The enthalpy of vaporization at `tb` in J/mol.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0. Correct the input that `error.input` names.
- **Single precision:** `m.f32.chenEnthalpy` takes the same arguments. It rounds each number to a 32-bit float before the call. It gives a 64-bit number.
- **Example** (`f` is `m.f64`):

```js
console.log(f.chenEnthalpy(500, 5e6, 350));
```

```text
38615.70188476758
```

- **Method:** The Chen equation.

### `parseRecord`

- **In plain words:** Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line.
- **Call:** `m.f64.parseRecord(line: string): RecordResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line` | `string` | — | text with 8 fields separated by | — |
| `;` | `number` | — | name, InChIKey, PubChem CID, property, form, `tmin`, `tmax` and the coefficients. InChIKey and CID may be empty. `tmin` must be above 0 and `tmax` above `tmin` | — |

- **Result:** A record, or nothing for an empty line or a line that starts with `#`. The type is `RecordResult`. Its fields are: `present` (1 when a record was read, 0 for an empty or comment line), `form` (the number of the form), `count` (the number of coefficients), `tmin` and `tmax` (the temperature range, in K) and `coefficients` (a frozen array of numbers).
- **Errors:** `ChemPropsError` with code `invalid_input`, when: The line has not 8 fields, the name, InChIKey or CID is not valid, the form is not known, `tmin` or `tmax` is not a valid number in order, or the count of the coefficients is wrong for the form or one of them is not a finite number. Correct the input that `error.input` names.
- **Example** (`f` is `m.f64`):

```js
console.log(JSON.stringify(f.parseRecord("invented;;;vapor pressure;antoine;250;400;8 1500 -40")));
```

```text
{"present":1,"form":0,"count":3,"tmin":250,"tmax":400,"coefficients":[8,1500,-40,0,0,0,0,0]}
```

- **Method:** The function splits the line, checks each field in order and keeps the coefficients in the record.

### `recordEval`

- **In plain words:** Works out the property of a record at a temperature. It picks the right equation from the form of the record.
- **Call:** `m.f64.recordEval(record: RecordResult, t: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `record` | `RecordResult` | — | a record from `parseRecord` | — |
| `t` | `number` | K | temperature | above 0, from `tmin` to `tmax` of the record |

- **Result:** Type `number`. The property, in the unit of the coefficients of the record.
- **Errors:** `ChemPropsError` with code `invalid_input`, when: `t` is not finite, is 0 or less or is outside the range of the record, or the equation of the form fails. Correct the input that `error.input` names.
- **Example** (`f` is `m.f64`):

```js
console.log(f.recordEval(f.parseRecord("invented;;;vapor pressure;antoine;250;400;8 1500 -40"), 300));
```

```text
170.1254279852589
```

- **Method:** The function calls the function of the form of the record (Antoine, Wagner, DIPPR, NASA 7 or Shomate).

### `wagnerTemperature`

- **Call:** `m.f64.wagnerTemperature([-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0)`
- **In plain words:** Finds the temperature that gives the requested vapor pressure.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
- **Result:** Temperature in K.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Failures throw `ChemPropsError` with `input` and `reason`.
- **Example:**

```js
console.log((f.wagnerTemperature([-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0)).toFixed(6));
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. Use `m.f32.wagnerTemperature` for single precision.

### `wagner36Temperature`

- **Call:** `m.f64.wagner36Temperature([-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0)`
- **In plain words:** Finds the temperature that gives the requested vapor pressure.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
- **Result:** Temperature in K.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Failures throw `ChemPropsError` with `input` and `reason`.
- **Example:**

```js
console.log((f.wagner36Temperature([-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0)).toFixed(6));
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. Use `m.f32.wagner36Temperature` for single precision.

### `dippr100Temperature`

- **Call:** `m.f64.dippr100Temperature([2.0, 0.5, 0.0, 0.0, 0.0], 127.0, 200.0, 450.0)`
- **In plain words:** Finds the temperature that gives the requested DIPPR property value.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
- **Result:** Temperature in K.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Failures throw `ChemPropsError` with `input` and `reason`.
- **Example:**

```js
console.log((f.dippr100Temperature([2.0, 0.5, 0.0, 0.0, 0.0], 127.0, 200.0, 450.0)).toFixed(6));
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. Use `m.f32.dippr100Temperature` for single precision.

### `dippr101Temperature`

- **Call:** `m.f64.dippr101Temperature([1.0, -100.0, 0.0, 0.0, 0.0], 1.8221188003905089, 200.0, 450.0)`
- **In plain words:** Finds the temperature that gives the requested DIPPR property value.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
- **Result:** Temperature in K.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Failures throw `ChemPropsError` with `input` and `reason`.
- **Example:**

```js
console.log((f.dippr101Temperature([1.0, -100.0, 0.0, 0.0, 0.0], 1.8221188003905089, 200.0, 450.0)).toFixed(6));
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. Use `m.f32.dippr101Temperature` for single precision.

### `dippr102Temperature`

- **Call:** `m.f64.dippr102Temperature([1.0, 1.0, 0.0, 0.0], 250.0, 200.0, 450.0)`
- **In plain words:** Finds the temperature that gives the requested DIPPR property value.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
- **Result:** Temperature in K.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Failures throw `ChemPropsError` with `input` and `reason`.
- **Example:**

```js
console.log((f.dippr102Temperature([1.0, 1.0, 0.0, 0.0], 250.0, 200.0, 450.0)).toFixed(6));
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. Use `m.f32.dippr102Temperature` for single precision.

### `dippr104Temperature`

- **Call:** `m.f64.dippr104Temperature([1.0, 100.0, 0.0, 0.0, 0.0], 1.4, 200.0, 450.0)`
- **In plain words:** Finds the temperature that gives the requested DIPPR property value.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
- **Result:** Temperature in K.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Failures throw `ChemPropsError` with `input` and `reason`.
- **Example:**

```js
console.log((f.dippr104Temperature([1.0, 100.0, 0.0, 0.0, 0.0], 1.4, 200.0, 450.0)).toFixed(6));
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. Use `m.f32.dippr104Temperature` for single precision.

### `dippr105Temperature`

- **Call:** `m.f64.dippr105Temperature([1.0, 0.25, 600.0, 0.3], 13.008606632701007, 200.0, 450.0)`
- **In plain words:** Finds the temperature that gives the requested DIPPR property value.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
- **Result:** Temperature in K.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Failures throw `ChemPropsError` with `input` and `reason`.
- **Example:**

```js
console.log((f.dippr105Temperature([1.0, 0.25, 600.0, 0.3], 13.008606632701007, 200.0, 450.0)).toFixed(6));
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. Use `m.f32.dippr105Temperature` for single precision.

### `dippr106Temperature`

- **Call:** `m.f64.dippr106Temperature([0.5, 0.3, 0.0, 0.0, 0.0], 600.0, 0.4253486341099755, 200.0, 450.0)`
- **In plain words:** Finds the temperature that gives the requested DIPPR property value.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
- **Result:** Temperature in K.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Failures throw `ChemPropsError` with `input` and `reason`.
- **Example:**

```js
console.log((f.dippr106Temperature([0.5, 0.3, 0.0, 0.0, 0.0], 600.0, 0.4253486341099755, 200.0, 450.0)).toFixed(6));
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. Use `m.f32.dippr106Temperature` for single precision.

### `dippr107Temperature`

- **Call:** `m.f64.dippr107Temperature([1.0, 100.0, 500.0, 0.0, 300.0], 31.408731935228438, 200.0, 450.0)`
- **In plain words:** Finds the temperature that gives the requested DIPPR property value.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
- **Result:** Temperature in K.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Failures throw `ChemPropsError` with `input` and `reason`.
- **Example:**

```js
console.log((f.dippr107Temperature([1.0, 100.0, 500.0, 0.0, 300.0], 31.408731935228438, 200.0, 450.0)).toFixed(6));
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. Use `m.f32.dippr107Temperature` for single precision.

### `kayTc`

- **Call:** `m.f64.kayTc([0.25, 0.75], [400.0, 520.0])`
- **In plain words:** Combines component values with mole fractions.
- **Inputs:** Equal nonempty arrays x and component values. Mole fractions are nonnegative and sum to 1 within the core tolerance; all inputs are finite. Component tc (K) and pc (one consistent pressure unit) are positive; omega is dimensionless and may be negative.
- **Result:** Critical temperature in K.
- **Errors:** Invalid input reports an invalid fraction, length, component value or interaction factor. No value reports an unrepresentable result. Failures throw `ChemPropsError` with `input` and `reason`.
- **Example:**

```js
console.log((f.kayTc([0.25, 0.75], [400.0, 520.0])).toFixed(6));
```

```text
490.000000
```

- **Method:** The core applies the Kay weighted sum. Use `m.f32.kayTc` for single precision.

### `kayPc`

- **Call:** `m.f64.kayPc([0.25, 0.75], [4000000.0, 3100000.0])`
- **In plain words:** Combines component values with mole fractions.
- **Inputs:** Equal nonempty arrays x and component values. Mole fractions are nonnegative and sum to 1 within the core tolerance; all inputs are finite. Component tc (K) and pc (one consistent pressure unit) are positive; omega is dimensionless and may be negative.
- **Result:** Critical pressure in the units of pc.
- **Errors:** Invalid input reports an invalid fraction, length, component value or interaction factor. No value reports an unrepresentable result. Failures throw `ChemPropsError` with `input` and `reason`.
- **Example:**

```js
console.log((f.kayPc([0.25, 0.75], [4000000.0, 3100000.0])).toFixed(6));
```

```text
3325000.000000
```

- **Method:** The core applies the Kay weighted sum. Use `m.f32.kayPc` for single precision.

### `kayOmega`

- **Call:** `m.f64.kayOmega([0.25, 0.75], [0.1, 0.3])`
- **In plain words:** Combines component values with mole fractions.
- **Inputs:** Equal nonempty arrays x and component values. Mole fractions are nonnegative and sum to 1 within the core tolerance; all inputs are finite. Component tc (K) and pc (one consistent pressure unit) are positive; omega is dimensionless and may be negative.
- **Result:** Dimensionless acentric factor.
- **Errors:** Invalid input reports an invalid fraction, length, component value or interaction factor. No value reports an unrepresentable result. Failures throw `ChemPropsError` with `input` and `reason`.
- **Example:**

```js
console.log((f.kayOmega([0.25, 0.75], [0.1, 0.3])).toFixed(6));
```

```text
0.250000
```

- **Method:** The core applies the Kay weighted sum. Use `m.f32.kayOmega` for single precision.

### `lorentzSigma`

- **Call:** `m.f64.lorentzSigma(3.0, 4.0)`
- **In plain words:** Combines the two component sizes.
- **Inputs:** Two positive finite sizes in one unit.
- **Result:** Size in the units of sigma_i and sigma_j.
- **Errors:** Invalid input reports an invalid fraction, length, component value or interaction factor. No value reports an unrepresentable result. Failures throw `ChemPropsError` with `input` and `reason`.
- **Example:**

```js
console.log((f.lorentzSigma(3.0, 4.0)).toFixed(6));
```

```text
3.500000
```

- **Method:** The core applies the Lorentz arithmetic mean. Use `m.f32.lorentzSigma` for single precision.

### `berthelotEpsilon`

- **Call:** `m.f64.berthelotEpsilon(100.0, 400.0, 0.0)`
- **In plain words:** Combines the two component energies with an interaction correction.
- **Inputs:** Positive finite energies in one unit; finite dimensionless k_ij < 1.
- **Result:** Energy in the units of eps_i and eps_j.
- **Errors:** Invalid input reports an invalid fraction, length, component value or interaction factor. No value reports an unrepresentable result. Failures throw `ChemPropsError` with `input` and `reason`.
- **Example:**

```js
console.log((f.berthelotEpsilon(100.0, 400.0, 0.0)).toFixed(6));
```

```text
200.000000
```

- **Method:** The core applies the Berthelot geometric mean and interaction factor. Use `m.f32.berthelotEpsilon` for single precision.

## Errors

A failed call throws `ChemPropsError`. It is a subclass of `Error`.
It has four fields:

- `status`: the full number code of the module. It includes the position of the bad parameter.
- `code`: the name of the kind of error. It is one of `invalid_input`, `no_value`, `null_pointer`, `panic`, `unknown_error` or `bad_call`.
- `input`: the name of the bad input.
- `reason`: why the input is bad.

When it is thrown:

- An input is outside its limits (for example not finite, or 0 or less when it must be above 0). `code` is `invalid_input`. Correct the input that `input` names.
- The result does not exist or does not fit in a number. `code` is `invalid_input` or `no_value`.
- You call an unknown function name with `call`, give a wrong count of arguments, or pass more than 16777216 values in one call. The status is 100 and `code` is `bad_call`. The module does not run.
- A panic in the module is a `WebAssembly.RuntimeError`, not a `ChemPropsError`.

`STATUS` is an exported object with the status numbers.

## Number types

- All arguments and results are JavaScript numbers (64-bit floats).
- A list of numbers is a JavaScript array of numbers (`number[]`).
- `isInchikey` takes a string and gives a `boolean`.
- `parseRecord` takes a string and gives a `RecordResult` object. `recordEval` takes that object.
- `f32` members round each numeric argument to a 32-bit float and widen the result to a 64-bit number.
- Temperatures, pressures and other units are the units of the coefficients that you give. Each input table shows the unit.

## Numbers with an uncertainty

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows this call in each language.

A plain call does not change: numbers in, one number out. The same member also takes a
`{ value, stdDev }` record in place of a number, in the same argument order. The plain call
and the call with uncertainty, side by side:

```js
const plain = f.lorentzSigma(3, 4);
const r = f.lorentzSigma({ value: 3, stdDev: 0.1 }, { value: 4, stdDev: 0.1 });
console.log(plain);
console.log(r.value, r.stdDev);
console.log(r.gradient);
```

```text
3.5
3.5 0.07071067811865477
[ 0.5, 0.5 ]
```

The inputs are independent unless you give a correlation matrix: the result `stdDev` is the
square root of the sum over i and j of `gradient[i] * gradient[j] * stdDev[i] * stdDev[j] * r[i][j]`,
and `r` is the identity matrix by default. A plain number is exact (`stdDev` 0). A temperature
`stdDev` is a temperature difference. `value` has the same bits as the plain call.

To give correlations, call `propagate(name, values, correlation)` with the module name of the
function (`'lorentz_sigma'`) and a square matrix in the order of the arguments. Fully correlated
inputs add their contributions: the result `stdDev` is `|gradient[0] * 0.1 + gradient[1] * 0.1|`.

```js
const a = { value: 3, stdDev: 0.1 };
const b = { value: 4, stdDev: 0.1 };
const independent = f.propagate('lorentz_sigma', [a, b]);
const correlated = f.propagate('lorentz_sigma', [a, b], [[1, 1], [1, 1]]);
const [ga, gb] = independent.gradient;
console.log(independent.stdDev, correlated.stdDev);
console.log(Math.abs(ga * a.stdDev + gb * b.stdDev));
```

```text
0.07071067811865477 0.1
0.1
```

- The result has `value`, `stdDev`, `gradient` (the partial derivatives, in argument order),
  `warnings` and `nearLimitInputs`.
- When the interval of two standard deviations of an input leaves its range, `warnings` is
  `['near_limit']`, `nearLimitInputs` names the input and `console.warn` prints the same.
- A nominal value outside its range throws the same error as the plain call. A negative, infinite or
  NaN `stdDev` throws `invalid_input` with the field `std_dev`.
- A result with no usable `stdDev` (for example a pole within two standard deviations) throws
  `no_value` with the reason, because each function has one output.
- A RiceMath `Uncertain` object is refused: turning it into a record drops its correlations with
  other numbers. Pass records and the correlation matrix to `propagate` instead.
- Functions with an array argument (coefficient arrays, counts, sums) take plain numbers only.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/validation-report.json) holds the reference-row counts and worst errors for each numerical function with reference data, in double and single precision.
A 60-digit mpmath oracle gives the reference results.
Each entry reports `rows`, `error_rows` and the largest `abs(result - oracle) / (epsilon * scale)`.
The WebAssembly module gives the same bits as the native build on every platform.
These checks measure equation evaluation with invented inputs, not physical accuracy.
No check compares the results with an independent property library.
The method constants are not yet checked against the cited originals.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-chem-props/blob/main/CHANGELOG.md).

- **JavaScript 0.1.1 (2026-12-10).** The package `@ricemath/chem-props` is on npm. It runs the WebAssembly module of the library from Node and from a browser. It has a documented example for Node and for a browser.

## Help

Open an issue on the [issues page](https://github.com/ricemath/ricemath-chem-props/issues).

Not in this language: record_eval_propagate, record_eval_u, eucken_conductivity_propagate, eucken_conductivity_u, eucken_modified_conductivity_propagate, eucken_modified_conductivity_u, antoine_pressure_propagate, antoine_pressure_u, antoine_temperature_propagate, antoine_temperature_u, acentric_factor_propagate, acentric_factor_u, ambrose_walton_pressure_propagate, ambrose_walton_pressure_u, lee_kesler_acentric_propagate, lee_kesler_acentric_u, lee_kesler_pressure_propagate, lee_kesler_pressure_u, chen_enthalpy_propagate, chen_enthalpy_u, pitzer_enthalpy_propagate, pitzer_enthalpy_u, riedel_enthalpy_propagate, riedel_enthalpy_u, watson_enthalpy_propagate, watson_enthalpy_u, joback_vc_u, joback_vc_propagate, joback_hf_u, joback_hf_propagate, joback_gf_u, joback_gf_propagate, joback_hvap_u, joback_hvap_propagate, joback_hfus_u, joback_hfus_propagate, lydersen_tc_u, lydersen_tc_propagate, lydersen_pc_u, lydersen_pc_propagate, lydersen_vc_u, lydersen_vc_propagate, lorentz_sigma_u, lorentz_sigma_propagate, berthelot_epsilon_u, berthelot_epsilon_propagate, letsou_stiel_viscosity_u, letsou_stiel_viscosity_propagate, chapman_enskog_viscosity_u, chapman_enskog_viscosity_propagate, sato_riedel_conductivity_u, sato_riedel_conductivity_propagate, cg_tc_u, cg_tc_propagate, cg_pc_u, cg_pc_propagate, cg_vc_u, cg_vc_propagate, cg_tb_u, cg_tb_propagate, cg_tm_u, cg_tm_propagate, cg_omega_u, cg_omega_propagate, rackett_volume_u, rackett_volume_propagate, rackett_volume_ref_u, rackett_volume_ref_propagate, costald_volume_u, costald_volume_propagate, joback_tb_u, joback_tb_propagate, joback_tm_u, joback_tm_propagate, joback_tc_u, joback_tc_propagate, joback_pc_u, joback_pc_propagate, batch_kernel, dippr_100_batch, nasa7_cp_r_batch, shomate_cp_batch (the batch functions of the Rust crate).

## Technical notes

- Every number comes from the packaged `chem-props.wasm` file. The JavaScript code only moves values in and out of the module.
- All transcendental functions use `libm`, so the same bits come out on every platform.
- Use one module instance for each thread. Do not overlap calls on one instance.
- The full interface and the function list are in [docs/wasm.md](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/wasm.md).
- Test: `node --test wasm/tests/readme.mjs` runs each example block of this page and compares its output with the text block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
