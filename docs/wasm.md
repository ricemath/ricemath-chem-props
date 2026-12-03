# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: crate, ABI, compound and first 28 numeric functions | Implemented |
| 2: remaining numbered calls | Pending |
| 3: JavaScript wrapper | Pending |
| 4: gate, types and fixture replay | Pending |
| 5: wrapper documentation and example | Pending |

## Module ABI

Build with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-chem-props-wasm`. The module has no imports and exports `memory`. No wasm-bindgen or JavaScript runtime is required.
All entry points below have the prefix `rm_chemprops_wasm_`. Addresses and counts are wasm32 `u32`; statuses are `i32`. Strings returned by name/version helpers are static, zero-terminated UTF-8; an unknown function name returns address zero.

| Export (without prefix) | Arguments → result |
|---|---|
| `args` | `count: u32` → argument buffer address; zero if count exceeds 16777216 |
| `call`, `call_f32` | `function: u32` → status |
| `result_ptr`, `result_len` | none → result buffer address, number of f64 elements respectively |
| `error_ptr` | none → address of the current C error detail |
| `function_count`, `function_name` | none → 60; `function: u32` → name address respectively |
| `status_name`, `version` | `status: i32` → status name address; none → crate version address respectively |

Call `args(count)`, obtain a fresh view of `memory.buffer`, write `count` f64 values, then call `call(number)` or `call_f32(number)`. Read `result_len()` f64 values at `result_ptr()` after success, or read the detail at `error_ptr()` after failure. Recreate memory views after allocations because memory can grow. Treat buffers as read-only except the argument buffer. A new `args` request clears results and details; an oversized request makes calls fail until a valid request. Result pointers remain valid until the next buffer request or call. Details remain valid at the same address until overwritten. State is per thread (one state in the wasm instance); do not overlap calls or retain borrowed buffer views across calls.
`call_f32` rounds every numeric property argument (including coefficients and contributions) to f32 before invoking the core, then widens its result to f64. Byte encodings and length prefixes must be exact integers in either entry point. Coefficients are flattened in array order, with no fixed-array length prefix. For two adjacent slices, prefix the first slice with its length; the second consumes the rest. Number 0 takes ASCII byte values without a terminator and returns 0 or 1. An invalid key syntax returns 0; a non-ASCII or nonintegral byte is a bad call.
Status 0 is success. Core failures use the [C API codes and fields](c-api.md#codes-and-details), including C parameter positions (which count C length arguments). Status `RM_CHEMPROPS_WASM_BAD_CALL = 100` has name `bad_call`: unknown/reserved number, wrong argument count, malformed byte/length, or too many values. Every failed call leaves an empty result list. Each call resets details; numeric presence fields are zero. `is_inchikey` is a predicate and has no core error.
The detail record is the C `RmChempropsErrorDetail`, little-endian: `code: i32` at 0, `set: u32` at 4, `expected`, `found`, `index` as u64 at 8/16/24; `expected_value`, `found_value` as f64 at 32/40; zero-terminated `field: char[32]` at 48 and `reason: char[128]` at 80. Total size 208 bytes, alignment 8. No property result in this part is a struct; each success returns one f64. Future result structs will flatten fields in declaration order. C symbols linked from the dependency are not part of this numbered ABI.

Function numbers follow the 60 C export declarations. Array notation gives the exact element count. All results below are one scalar; units and domains are those of the [core API](../src/lib.rs). Numbers 29–59 are reserved for part 2 and currently return 100.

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
| 29: `lydersen_tc`; 30: `lydersen_pc`; 31: `lydersen_vc` | reserved (part 2) | none |
| 32: `nasa7_cp_r`; 33: `nasa7_h_rt`; 34: `nasa7_s_r`; 35: `nasa9_cp_r`; 36: `nasa9_h_rt`; 37: `nasa9_s_r` | reserved (part 2) | none |
| 38: `shomate_cp`; 39: `shomate_enthalpy`; 40: `shomate_entropy`; 41: `letsou_stiel_viscosity`; 42: `chapman_enskog_viscosity`; 43: `sato_riedel_conductivity` | reserved (part 2) | none |
| 44: `eucken_conductivity`; 45: `eucken_modified_conductivity`; 46: `antoine_pressure`; 47: `antoine_temperature`; 48: `wagner_pressure`; 49: `wagner36_pressure` | reserved (part 2) | none |
| 50: `lee_kesler_pressure`; 51: `ambrose_walton_pressure`; 52: `acentric_factor`; 53: `lee_kesler_acentric`; 54: `watson_enthalpy`; 55: `pitzer_enthalpy` | reserved (part 2) | none |
| 56: `riedel_enthalpy`; 57: `chen_enthalpy`; 58: `parse_record`; 59: `record_eval` | reserved (part 2) | none |
