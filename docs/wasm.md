# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: crate, ABI, compound and first 28 numeric functions | done |
| 2: remaining numbered calls | done |
| 3: JavaScript wrapper | done |
| 4: gate, types and fixture replay | done |
| 5: wrapper documentation and example | done |

## Install from npm

```sh
npm install @ricemath/chem-props
```

Node 22 or later is required. The package is an ES module. The npm page is https://www.npmjs.com/package/@ricemath/chem-props. The source is https://github.com/ricemath/ricemath-chem-props.

## Build

The owner installs the target once: `rustup target add wasm32-unknown-unknown`. Then build from the repository root:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-chem-props-wasm
```

The module is `target/wasm32-unknown-unknown/release/ricemath_chem_props_wasm.wasm`.

## Use from Node

Read the `.wasm` file, pass the bytes to `load` from `wasm/js/chem-props.js`, then call members of `f64` or `f32`. See the code under [JavaScript wrapper](#javascript-wrapper) and the full program in `wasm/js/example.mjs`. Node 22 or later is required.

## Rules

- One instance per thread. The module keeps one call state; do not share an instance between threads or overlap calls.
- The module has no imports. `WebAssembly.instantiate` needs an empty import list.
- `f32` members round every numeric property argument to f32 and widen the result to f64.
- A call takes at most 16777216 values; a larger request fails with status 100.
- A panic in the module is a `WebAssembly.RuntimeError`, not a `ChemPropsError`.
- The package `wasm/js/package.json` is the npm package `@ricemath/chem-props`. `wasm/build-npm.sh` builds the module into it, and `.github/workflows/npm.yml` publishes it on a tag `npm-v*`. With no argument, `load()` loads the packaged `chem-props.wasm`.

## Example

`wasm/js/example.mjs` prints one line for each of five members and one error. The gate runs it on the built module and compares its output with the block below.

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_chem_props_wasm.wasm
```

<!-- expected output of wasm/js/example.mjs -->
```text
version 0.1.2, 74 functions
antoinePressure 170.1254279852589
dippr101 3537.44834545549
jobackTb 298
rackettVolume 0.00008194782195686445
nasa7CpR f32 3.799999952316284
error status=257 code=invalid_input input=sum reason=must be finite and greater than 0
```

## Module ABI

Build with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-chem-props-wasm`. The module has no imports and exports `memory`. No wasm-bindgen or JavaScript runtime is required.
All entry points below have the prefix `rm_chemprops_wasm_`. Addresses and counts are wasm32 `u32`; statuses are `i32`. Strings returned by name/version helpers are static, zero-terminated UTF-8; an unknown function name returns address zero.

| Export (without prefix) | Arguments → result |
|---|---|
| `args` | `count: u32` → argument buffer address; zero if count exceeds 16777216 |
| `call`, `call_f32` | `function: u32` → status |
| `result_ptr`, `result_len` | none → result buffer address, number of f64 elements respectively |
| `error_ptr` | none → address of the current C error detail |
| `function_count`, `function_name` | none → 74; `function: u32` → name address respectively |
| `status_name`, `version` | `status: i32` → status name address; none → crate version address respectively |

Call `args(count)`, obtain a fresh view of `memory.buffer`, write `count` f64 values, then call `call(number)` or `call_f32(number)`. Read `result_len()` f64 values at `result_ptr()` after success, or read the detail at `error_ptr()` after failure. Recreate memory views after allocations because memory can grow. Treat buffers as read-only except the argument buffer. A new `args` request clears results and details; an oversized request makes calls fail until a valid request. Result pointers remain valid until the next buffer request or call. Details remain valid at the same address until overwritten. State is per thread (one state in the wasm instance); do not overlap calls or retain borrowed buffer views across calls.
`call_f32` rounds every numeric property argument outside a loader record (including coefficients and contributions) to f32 before invoking the core, then widens its result to f64. Byte encodings and length prefixes must be exact integers in either entry point. Coefficients are flattened in array order, with no fixed-array length prefix. For two adjacent slices, prefix the first slice with its length; the second consumes the rest. Number 0 takes ASCII byte values without a terminator and returns 0 or 1. An invalid key syntax returns 0; a non-ASCII or nonintegral byte is a bad call.
Status 0 is success. Core failures use the [C API codes and fields](c-api.md#codes-and-details), including C parameter positions (which count C length arguments). Status `RM_CHEMPROPS_WASM_BAD_CALL = 100` has name `bad_call`: unknown/reserved number, wrong argument count, malformed byte/length, or too many values. Every failed call leaves an empty result list. Each call resets details; numeric presence fields are zero. `is_inchikey` is a predicate and has no core error.
The detail record is the C `RmChempropsErrorDetail`, little-endian: `code: i32` at 0, `set: u32` at 4, `expected`, `found`, `index` as u64 at 8/16/24; `expected_value`, `found_value` as f64 at 32/40; zero-terminated `field: char[32]` at 48 and `reason: char[128]` at 80. Total size 208 bytes, alignment 8. No property result in this part is a struct; each success returns one f64. Future result structs will flatten fields in declaration order. C symbols linked from the dependency are not part of this numbered ABI.

Function numbers follow the 74 C export declarations. Numbers 0 through 59 retain their existing meanings. Numbers 60 through 73 are appended below. For Kay calls, pass `[n, ...x, ...values]`, where n is the length of x; the remaining values form the component array. Array notation gives the exact element count. Numeric results below are one scalar; units and domains are those of the [core API](../src/lib.rs).

| Number: function | Flattened arguments | Result |
|---|---|---|
| 0: `is_inchikey` | key ASCII bytes | boolean (0 or 1) |
| 1: `cg_tc`; 2: `cg_pc`; 3: `cg_vc`; 4: `cg_tb`; 5: `cg_tm`; 6: `cg_omega` | sum | scalar |
| 7: `rackett_volume` | tc, pc, zra, t | volume |
| 8: `rackett_volume_ref` | tc, zra, t_ref, v_ref, t | volume |
| 9: `costald_volume` | tc, v_star, omega, t | volume |
| 10: `dippr_100`; 11: `dippr_101`; 13: `dippr_104`; 16: `dippr_107` | c[5], t | scalar |
| 12: `dippr_102`; 14: `dippr_105` | c[4], t | scalar |
| 15: `dippr_106` | c[5], tc, t | scalar |
| 17: `group_sum` | counts_len, counts[counts_len], values[rest] | sum |
| 18: `joback_tb`; 19: `joback_tm`; 22: `joback_vc`; 23: `joback_hf`; 24: `joback_gf`; 25: `joback_hvap`; 26: `joback_hfus` | sum | scalar |
| 20: `joback_tc` | tb, sum | temperature |
| 21: `joback_pc` | atoms, sum | pressure |
| 27: `joback_cp` | sums[4], t | heat capacity |
| 28: `joback_viscosity` | mw, sums[2], t | viscosity |
| 29: `lydersen_tc` | tb, sum | temperature |
| 30: `lydersen_pc` | mw, sum | pressure |
| 31: `lydersen_vc` | sum | volume |
| 32: `nasa7_cp_r`; 33: `nasa7_h_rt`; 34: `nasa7_s_r` | a[7], t | dimensionless |
| 35: `nasa9_cp_r`; 36: `nasa9_h_rt`; 37: `nasa9_s_r` | a[9], t | dimensionless |
| 38: `shomate_cp`; 39: `shomate_enthalpy`; 40: `shomate_entropy` | c[8], t | caller units (see core) |
| 41: `letsou_stiel_viscosity` | tc, pc, omega, mw, t | viscosity |
| 42: `chapman_enskog_viscosity` | mw, sigma, eps_k, t | viscosity |
| 43: `sato_riedel_conductivity` | tc, tb, mw, t | conductivity |
| 44: `eucken_conductivity`; 45: `eucken_modified_conductivity` | mw, cv, eta | conductivity |
| 46: `antoine_pressure` | a, b, c, t | pressure |
| 47: `antoine_temperature` | a, b, c, p | temperature |
| 48: `wagner_pressure`; 49: `wagner36_pressure` | coef[4], tc, pc, t | pressure |
| 50: `lee_kesler_pressure`; 51: `ambrose_walton_pressure` | tc, pc, omega, t | pressure |
| 52: `acentric_factor` | pc, psat | acentric factor |
| 53: `lee_kesler_acentric` | tc, pc, tb | acentric factor |
| 54: `watson_enthalpy` | tc, t_ref, h_ref, n, t | enthalpy |
| 55: `pitzer_enthalpy` | tc, omega, t | enthalpy |
| 56: `riedel_enthalpy`; 57: `chen_enthalpy` | tc, pc, tb | enthalpy |
| 58: `parse_record` | line UTF-8 bytes, no terminator | record[13] |
| 59: `record_eval` | record[13], t | scalar |

The numeric record is `[present, form, count, tmin, tmax, c0, …, c7]`, matching the fields of the C record. Form numbers 0–11 are `antoine`, `wagner25`, `wagner36`, `dippr100`, `dippr101`, `dippr102`, `dippr104`, `dippr105`, `dippr106`, `dippr107`, `nasa7`, `shomate`. Parsing a blank or comment line succeeds with thirteen zeros. Text fields are validated by the core and are not retained in the numeric record.

`record_eval` requires `present = 1`, an integer form code 0–11, and an integer coefficient count 0–8. Invalid form/count encodings return 100; an absent record returns the C invalid-input code for `record`. As with the C record, `count` is metadata; the form selects the coefficients used. The record's bounds and coefficients stay f64 in both entry points, as in the core loader; only `t` and the evaluation result use f32 in `call_f32`. Parsing also preserves f64 bits in both entry points. Line bytes must be exact integers 0–255 (otherwise 100); invalid UTF-8 returns the C invalid-input code for `line`.

## JavaScript wrapper

`wasm/js/chem-props.js` is an ES module for Node 22 and browsers. It exports
`STATUS` (frozen C kinds and `BAD_CALL: 100`), `ChemPropsError`, and `load`.
`await load(source)` accepts an `ArrayBuffer`, any typed-array view (including a
Node Buffer or a subarray), or a compiled `WebAssembly.Module`. It performs no
imports or network access. The returned object has exactly `version`, `exports`
(the raw module exports), `functionNames`, `f64`, and `f32`.

Both precision objects provide `call(name, args)` for the flattened ABI above and
the named members below. Function numbers are discovered by name from the module.
Named members accept coefficient arrays, strings for `key` and `line`, and a
record object for `record`. `groupSum` supplies the counts length automatically.
Results are numbers, except `isInchikey` (boolean) and `parseRecord` (a frozen
object with `present`, `form`, `count`, `tmin`, `tmax`, and frozen `coefficients`).
Blank/comment records have `present: 0`. `recordEval` accepts that same object.
All property calculations and precision conversion run in WebAssembly.

`ChemPropsError` has `status` (the full C code, including parameter position),
`code` (the module's kind name), `input` (the detail field), and `reason`.
Unknown function names throw status 100 before any module call. Memory views
are recreated after ABI calls, so growth does not leave detached views in use.
The hand-written `chem-props.d.ts` declares the same members and result types.

```js
import { load, ChemPropsError } from './wasm/js/chem-props.js';
// bytes is a caller-supplied ArrayBuffer or typed array; loading never fetches.
const m = await load(bytes);
console.log(m.version, m.f64.antoinePressure(8, 1500, -40, 300));
try { m.f32.cgTc(0); } catch (e) {
  if (e instanceof ChemPropsError) console.log(e.status, e.input, e.reason);
}
```

After building, run this Node smoke check from the repository root. It checks
the pressure round trip, both error paths, and declaration/member parity.

```sh
node --input-type=module <<'JS'
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, ChemPropsError } from './wasm/js/chem-props.js';
const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_chem_props_wasm.wasm'));
const p = m.f64.antoinePressure(8, 1500, -40, 300);
const t = m.f64.antoineTemperature(8, 1500, -40, p);
assert.ok(Math.abs(t - 300) < 1e-12);
assert.throws(() => m.f64.cgTc(0), e => e instanceof ChemPropsError && e.status === 257 && e.code === 'invalid_input' && e.input === 'sum');
assert.throws(() => m.f64.call('unknown', []), e => e instanceof ChemPropsError && e.status === 100);
const d = readFileSync('wasm/js/chem-props.d.ts', 'utf8').split('export interface Functions {')[1].split('\n}')[0];
assert.deepEqual([...new Set([...d.matchAll(/^  (\w+)\(/gm)].map(x => x[1]))].filter(n => n !== 'propagate').sort(), Object.keys(m.f64).sort());
console.log(p, t, 'wrapper smoke: PASS');
JS
```

| Member | Module function | Arguments |
|---|---|---|
| `isInchikey` | `is_inchikey` | key |
| `cgTc` | `cg_tc` | sum |
| `cgPc` | `cg_pc` | sum |
| `cgVc` | `cg_vc` | sum |
| `cgTb` | `cg_tb` | sum |
| `cgTm` | `cg_tm` | sum |
| `cgOmega` | `cg_omega` | sum |
| `rackettVolume` | `rackett_volume` | tc, pc, zra, t |
| `rackettVolumeRef` | `rackett_volume_ref` | tc, zra, tRef, vRef, t |
| `costaldVolume` | `costald_volume` | tc, vStar, omega, t |
| `dippr100` | `dippr_100` | c, t |
| `dippr101` | `dippr_101` | c, t |
| `dippr102` | `dippr_102` | c, t |
| `dippr104` | `dippr_104` | c, t |
| `dippr105` | `dippr_105` | c, t |
| `dippr106` | `dippr_106` | c, tc, t |
| `dippr107` | `dippr_107` | c, t |
| `groupSum` | `group_sum` | counts, values |
| `jobackTb` | `joback_tb` | sum |
| `jobackTm` | `joback_tm` | sum |
| `jobackTc` | `joback_tc` | tb, sum |
| `jobackPc` | `joback_pc` | atoms, sum |
| `jobackVc` | `joback_vc` | sum |
| `jobackHf` | `joback_hf` | sum |
| `jobackGf` | `joback_gf` | sum |
| `jobackHvap` | `joback_hvap` | sum |
| `jobackHfus` | `joback_hfus` | sum |
| `jobackCp` | `joback_cp` | sums, t |
| `jobackViscosity` | `joback_viscosity` | mw, sums, t |
| `lydersenTc` | `lydersen_tc` | tb, sum |
| `lydersenPc` | `lydersen_pc` | mw, sum |
| `lydersenVc` | `lydersen_vc` | sum |
| `nasa7CpR` | `nasa7_cp_r` | a, t |
| `nasa7HRt` | `nasa7_h_rt` | a, t |
| `nasa7SR` | `nasa7_s_r` | a, t |
| `nasa9CpR` | `nasa9_cp_r` | a, t |
| `nasa9HRt` | `nasa9_h_rt` | a, t |
| `nasa9SR` | `nasa9_s_r` | a, t |
| `shomateCp` | `shomate_cp` | c, t |
| `shomateEnthalpy` | `shomate_enthalpy` | c, t |
| `shomateEntropy` | `shomate_entropy` | c, t |
| `letsouStielViscosity` | `letsou_stiel_viscosity` | tc, pc, omega, mw, t |
| `chapmanEnskogViscosity` | `chapman_enskog_viscosity` | mw, sigma, epsK, t |
| `satoRiedelConductivity` | `sato_riedel_conductivity` | tc, tb, mw, t |
| `euckenConductivity` | `eucken_conductivity` | mw, cv, eta |
| `euckenModifiedConductivity` | `eucken_modified_conductivity` | mw, cv, eta |
| `antoinePressure` | `antoine_pressure` | a, b, c, t |
| `antoineTemperature` | `antoine_temperature` | a, b, c, p |
| `wagnerPressure` | `wagner_pressure` | coef, tc, pc, t |
| `wagner36Pressure` | `wagner36_pressure` | coef, tc, pc, t |
| `leeKeslerPressure` | `lee_kesler_pressure` | tc, pc, omega, t |
| `ambroseWaltonPressure` | `ambrose_walton_pressure` | tc, pc, omega, t |
| `acentricFactor` | `acentric_factor` | pc, psat |
| `leeKeslerAcentric` | `lee_kesler_acentric` | tc, pc, tb |
| `watsonEnthalpy` | `watson_enthalpy` | tc, tRef, hRef, n, t |
| `pitzerEnthalpy` | `pitzer_enthalpy` | tc, omega, t |
| `riedelEnthalpy` | `riedel_enthalpy` | tc, pc, tb |
| `chenEnthalpy` | `chen_enthalpy` | tc, pc, tb |
| `parseRecord` | `parse_record` | line |
| `recordEval` | `record_eval` | record, t |

The 14 inverse and mixture functions are available in both precisions. See the [JavaScript function calls and checked examples](../wasm/js/README.md#functions).

| Number | Function | Flat arguments |
|---|---|---|
| 60 | `wagner_temperature` | `coef[4], tc, pc, p, t_lo, t_hi` |
| 61 | `wagner36_temperature` | `coef[4], tc, pc, p, t_lo, t_hi` |
| 62 | `dippr_100_temperature` | `c[5], y, t_lo, t_hi` |
| 63 | `dippr_101_temperature` | `c[5], y, t_lo, t_hi` |
| 64 | `dippr_102_temperature` | `c[4], y, t_lo, t_hi` |
| 65 | `dippr_104_temperature` | `c[5], y, t_lo, t_hi` |
| 66 | `dippr_105_temperature` | `c[4], y, t_lo, t_hi` |
| 67 | `dippr_106_temperature` | `c[5], tc, y, t_lo, t_hi` |
| 68 | `dippr_107_temperature` | `c[5], y, t_lo, t_hi` |
| 69 | `kay_tc` | `n, x[n], tc[]` |
| 70 | `kay_pc` | `n, x[n], pc[]` |
| 71 | `kay_omega` | `n, x[n], omega[]` |
| 72 | `lorentz_sigma` | `sigma_i, sigma_j` |
| 73 | `berthelot_epsilon` | `eps_i, eps_j, k_ij` |

## Numbers with an uncertainty

Plain calls do not change. A named member also takes `{ value, stdDev }` records in place of
numbers, in the same argument order, for the scalar functions of `docs/uncertainty-scope.md`.
The wrapper checks for records only after the plain path finds a value that is not a number.
Both calls, side by side:

```js
const plain = m.f64.lorentzSigma(3, 4);                                       // 3.5
const r = m.f64.lorentzSigma({ value: 3, stdDev: 0.1 }, { value: 4, stdDev: 0.1 });
// r.value 3.5, r.stdDev 0.0707..., r.gradient [0.5, 0.5]
```

The inputs are independent by default (identity correlation): the variance is the sum of
`(gradient[i] * stdDev[i])^2`. To give correlations, call
`m.f64.propagate('lorentz_sigma', [a, b], [[1, 1], [1, 1]])` (a method that `Object.keys` does not list): the variance is then the full
sum over i and j of `gradient[i] * gradient[j] * stdDev[i] * stdDev[j] * r[i][j]`. With
`a.stdDev = b.stdDev = 0.1` and full correlation, `stdDev` is `|0.5 * 0.1 + 0.5 * 0.1|` = 0.1,
where independent inputs give 0.0707....

The module exports `rm_chemprops_wasm_propagate(function)` and `rm_chemprops_wasm_propagate_f32`
for this. Put the values, the standard deviations and, optionally, the row-major correlation
matrix in the argument buffer (function 59, `record_eval`, takes the 13 record numbers first).
The result is `[value, stdDev, warning, ...gradient]`; `warning` is the 1-based position of the
input whose interval leaves its range, or 0. Failures use the error detail of the plain calls.
A RiceMath `Uncertain` object is refused because it would lose its correlations.
