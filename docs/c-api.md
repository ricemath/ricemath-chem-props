# C library

`ricemath-chem-props-capi` is a thin C boundary over the Rust core. It has no
formula of its own: successful numerical outputs have the same bits as the
corresponding Rust result. It exports 123 functions: 120 entry points for 60 core
functions, plus three error and version helpers. It is not published.
All coefficients and group contributions are caller inputs; no property data is embedded.

## Build and link

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-chem-props-capi
```

The Linux outputs are `target/release/libricemath_chem_props_capi.a` and
`target/release/libricemath_chem_props_capi.so`. Include
`capi/include/ricemath_chemprops.h`. These Linux C99 commands build and run the
example with the static library, then with the shared library:

```sh
mkdir -p target/capi
cc -std=c99 -I capi/include capi/examples/example.c target/release/libricemath_chem_props_capi.a -ldl -lpthread -lm -o target/capi/example-static
target/capi/example-static
cc -std=c99 -I capi/include capi/examples/example.c -L target/release -lricemath_chem_props_capi -Wl,-rpath,'$ORIGIN/../release' -o target/capi/example-shared
target/capi/example-shared
```

The runtime path resolves relative to the shared example executable. For another
installation layout, adjust it to the directory containing the shared library.
The header also supports C++11 through `extern "C"`.

Generate the header from the C boundary with `python3 -I tools/gen_capi.py`;
`python3 -I tools/gen_capi.py --check` verifies that it is current. Do not edit the
header by hand. The gate checks its declarations against exported symbols.

## Names, arguments and outputs

A core function `name` becomes `rm_chemprops_name` for `double` and
`rm_chemprops_name_f32` for `float`. The `_f32` entries compute through the core's
`f64` path and round once at the end. Text and record representations remain the
same for both entries. The three helpers have no `_f32` variant.

Numerical entries return an `int32_t` status code and write through `out` only on
success. `out` precedes the final, optional `RmChempropsErrorDetail *detail`.
A successful call clears the whole detail; a failed call replaces the whole detail
and leaves `out` unchanged. Pass `NULL` for detail when it is not needed.

Every required pointer must be nonnull, even for an empty slice. Inputs must be
aligned and readable for the stated length; outputs and nonnull detail must be
aligned, writable, and disjoint from inputs and each other. A null check cannot
validate a dangling pointer or an undersized buffer. Fixed arrays have no length
argument: provide exactly the documented number of readable elements.
Text inputs are UTF-8 byte spans with explicit `size_t` lengths, without a required
trailing zero. `is_inchikey` writes an `int32_t` boolean, 0 or 1.

Temperatures are K, pressures Pa, molar volumes m³/mol, molar mass `mw` g/mol,
viscosities Pa s, and conductivities W/(m K). Antoine and DIPPR units follow the
caller coefficients. Consult the corresponding [core module](../src/) and
[specification](../spec/) for domains, coefficient order, and each method's units.

## Codes and details

Code 0 is success. For failures, `rm_chemprops_error_kind(code)` returns the low
byte (`code & 255`). A failure located at C parameter position `p`, counted from
zero in header order, has code `kind + 256 * (p + 1)`. Decode its position as
`code / 256 - 1`; -1 means no position is encoded. Some core fields, such as fields
inside a record, do not map to a single C parameter and have no encoded position.
Null required pointers are checked in signature order before the core is called.

| Constant | Kind | Name from `rm_chemprops_error_kind_name(code)` |
|---|---:|---|
| `RM_CHEMPROPS_OK` | 0 | `ok` |
| `RM_CHEMPROPS_INVALID_INPUT` | 1 | `invalid_input` |
| `RM_CHEMPROPS_NO_VALUE` | 2 | `no_value` |
| `RM_CHEMPROPS_NULL_POINTER` | 3 | `null_pointer` |
| `RM_CHEMPROPS_PANIC` | 4 | `panic` |
| `RM_CHEMPROPS_UNKNOWN_ERROR` | 5 | `unknown_error` |

Unrecognized low bytes have name `unknown`. Kind-name and version helpers return
static zero-terminated strings; do not modify or free them. They do not take detail.
The default `std` build catches unwinding internal panics and reports kind 4.

`RmChempropsErrorDetail` has the following fields (use the header's struct layout):

| Field | C type | Meaning |
|---|---|---|
| `code` | `int32_t` | Complete encoded status code |
| `set` | `uint32_t` | Presence bits for numeric fields |
| `expected`, `found`, `index` | `uint64_t` | Expected integer, found integer, failing index |
| `expected_value`, `found_value` | `double` | Expected and found real values |
| `field` | `char[32]` | Core error field name, or C argument name for a null pointer |
| `reason` | `char[128]` | Error explanation |

Presence bits are `RM_CHEMPROPS_DETAIL_EXPECTED` (1), `FOUND` (2), `INDEX` (4),
`EXPECTED_VALUE` (8), and `FOUND_VALUE` (16), each with the same
`RM_CHEMPROPS_DETAIL_` prefix. Unset fields are zero. The current boundary leaves
these numeric fields unset; the field and reason strings carry the core error.
Strings are UTF-8, truncated at a character boundary if necessary, and always
zero-terminated. No error string is allocated or returned separately.

## Threads

The boundary has no stored error state. Each call uses the caller's output and
detail objects. Concurrent callers may share immutable inputs and must use separate
writable outputs and details, or synchronize access themselves.

## Function table

Each row names both C entries explicitly. Arguments below omit `out` and `detail`,
which follow in that order; real scalars and arrays use `double` in the first entry
and `float` in the `_f32` entry. Each returns `int32_t` status. The output column
describes `*out`. Rust targets are relative to `ricemath_chem_props`.

| C functions | Input arguments, in order | Output | Rust function |
|---|---|---|---|
| `rm_chemprops_is_inchikey`, `rm_chemprops_is_inchikey_f32` | `const char *key, size_t key_len` | int32_t, 0 or 1 | `is_inchikey` |
| `rm_chemprops_cg_tc`, `rm_chemprops_cg_tc_f32` | `real sum` | real | `constantinou_gani::cg_tc` |
| `rm_chemprops_cg_pc`, `rm_chemprops_cg_pc_f32` | `real sum` | real | `constantinou_gani::cg_pc` |
| `rm_chemprops_cg_vc`, `rm_chemprops_cg_vc_f32` | `real sum` | real | `constantinou_gani::cg_vc` |
| `rm_chemprops_cg_tb`, `rm_chemprops_cg_tb_f32` | `real sum` | real | `constantinou_gani::cg_tb` |
| `rm_chemprops_cg_tm`, `rm_chemprops_cg_tm_f32` | `real sum` | real | `constantinou_gani::cg_tm` |
| `rm_chemprops_cg_omega`, `rm_chemprops_cg_omega_f32` | `real sum` | real | `constantinou_gani::cg_omega` |
| `rm_chemprops_rackett_volume`, `rm_chemprops_rackett_volume_f32` | `real tc, real pc, real zra, real t` | real | `density::rackett_volume` |
| `rm_chemprops_rackett_volume_ref`, `rm_chemprops_rackett_volume_ref_f32` | `real tc, real zra, real t_ref, real v_ref, real t` | real | `density::rackett_volume_ref` |
| `rm_chemprops_costald_volume`, `rm_chemprops_costald_volume_f32` | `real tc, real v_star, real omega, real t` | real | `density::costald_volume` |
| `rm_chemprops_dippr_100`, `rm_chemprops_dippr_100_f32` | `const real *c, real t (array: 5 elements)` | real | `dippr::dippr_100` |
| `rm_chemprops_dippr_101`, `rm_chemprops_dippr_101_f32` | `const real *c, real t (array: 5 elements)` | real | `dippr::dippr_101` |
| `rm_chemprops_dippr_102`, `rm_chemprops_dippr_102_f32` | `const real *c, real t (array: 4 elements)` | real | `dippr::dippr_102` |
| `rm_chemprops_dippr_104`, `rm_chemprops_dippr_104_f32` | `const real *c, real t (array: 5 elements)` | real | `dippr::dippr_104` |
| `rm_chemprops_dippr_105`, `rm_chemprops_dippr_105_f32` | `const real *c, real t (array: 4 elements)` | real | `dippr::dippr_105` |
| `rm_chemprops_dippr_106`, `rm_chemprops_dippr_106_f32` | `const real *c, real tc, real t (array: 5 elements)` | real | `dippr::dippr_106` |
| `rm_chemprops_dippr_107`, `rm_chemprops_dippr_107_f32` | `const real *c, real t (array: 5 elements)` | real | `dippr::dippr_107` |
| `rm_chemprops_group_sum`, `rm_chemprops_group_sum_f32` | `const real *counts, size_t counts_len, const real *values, size_t values_len` | real | `groups::group_sum` |
| `rm_chemprops_joback_tb`, `rm_chemprops_joback_tb_f32` | `real sum` | real | `joback::joback_tb` |
| `rm_chemprops_joback_tm`, `rm_chemprops_joback_tm_f32` | `real sum` | real | `joback::joback_tm` |
| `rm_chemprops_joback_tc`, `rm_chemprops_joback_tc_f32` | `real tb, real sum` | real | `joback::joback_tc` |
| `rm_chemprops_joback_pc`, `rm_chemprops_joback_pc_f32` | `real atoms, real sum` | real | `joback::joback_pc` |
| `rm_chemprops_joback_vc`, `rm_chemprops_joback_vc_f32` | `real sum` | real | `joback::joback_vc` |
| `rm_chemprops_joback_hf`, `rm_chemprops_joback_hf_f32` | `real sum` | real | `joback::joback_hf` |
| `rm_chemprops_joback_gf`, `rm_chemprops_joback_gf_f32` | `real sum` | real | `joback::joback_gf` |
| `rm_chemprops_joback_hvap`, `rm_chemprops_joback_hvap_f32` | `real sum` | real | `joback::joback_hvap` |
| `rm_chemprops_joback_hfus`, `rm_chemprops_joback_hfus_f32` | `real sum` | real | `joback::joback_hfus` |
| `rm_chemprops_joback_cp`, `rm_chemprops_joback_cp_f32` | `const real *sums, real t (array: 4 elements)` | real | `joback::joback_cp` |
| `rm_chemprops_joback_viscosity`, `rm_chemprops_joback_viscosity_f32` | `real mw, const real *sums, real t (array: 2 elements)` | real | `joback::joback_viscosity` |
| `rm_chemprops_lydersen_tc`, `rm_chemprops_lydersen_tc_f32` | `real tb, real sum` | real | `lydersen::lydersen_tc` |
| `rm_chemprops_lydersen_pc`, `rm_chemprops_lydersen_pc_f32` | `real mw, real sum` | real | `lydersen::lydersen_pc` |
| `rm_chemprops_lydersen_vc`, `rm_chemprops_lydersen_vc_f32` | `real sum` | real | `lydersen::lydersen_vc` |
| `rm_chemprops_nasa7_cp_r`, `rm_chemprops_nasa7_cp_r_f32` | `const real *a, real t (array: 7 elements)` | real | `nasa::nasa7_cp_r` |
| `rm_chemprops_nasa7_h_rt`, `rm_chemprops_nasa7_h_rt_f32` | `const real *a, real t (array: 7 elements)` | real | `nasa::nasa7_h_rt` |
| `rm_chemprops_nasa7_s_r`, `rm_chemprops_nasa7_s_r_f32` | `const real *a, real t (array: 7 elements)` | real | `nasa::nasa7_s_r` |
| `rm_chemprops_nasa9_cp_r`, `rm_chemprops_nasa9_cp_r_f32` | `const real *a, real t (array: 9 elements)` | real | `nasa::nasa9_cp_r` |
| `rm_chemprops_nasa9_h_rt`, `rm_chemprops_nasa9_h_rt_f32` | `const real *a, real t (array: 9 elements)` | real | `nasa::nasa9_h_rt` |
| `rm_chemprops_nasa9_s_r`, `rm_chemprops_nasa9_s_r_f32` | `const real *a, real t (array: 9 elements)` | real | `nasa::nasa9_s_r` |
| `rm_chemprops_shomate_cp`, `rm_chemprops_shomate_cp_f32` | `const real *c, real t (array: 8 elements)` | real | `nasa::shomate_cp` |
| `rm_chemprops_shomate_enthalpy`, `rm_chemprops_shomate_enthalpy_f32` | `const real *c, real t (array: 8 elements)` | real | `nasa::shomate_enthalpy` |
| `rm_chemprops_shomate_entropy`, `rm_chemprops_shomate_entropy_f32` | `const real *c, real t (array: 8 elements)` | real | `nasa::shomate_entropy` |
| `rm_chemprops_letsou_stiel_viscosity`, `rm_chemprops_letsou_stiel_viscosity_f32` | `real tc, real pc, real omega, real mw, real t` | real | `transport::letsou_stiel_viscosity` |
| `rm_chemprops_chapman_enskog_viscosity`, `rm_chemprops_chapman_enskog_viscosity_f32` | `real mw, real sigma, real eps_k, real t` | real | `transport::chapman_enskog_viscosity` |
| `rm_chemprops_sato_riedel_conductivity`, `rm_chemprops_sato_riedel_conductivity_f32` | `real tc, real tb, real mw, real t` | real | `transport::sato_riedel_conductivity` |
| `rm_chemprops_eucken_conductivity`, `rm_chemprops_eucken_conductivity_f32` | `real mw, real cv, real eta` | real | `transport::eucken_conductivity` |
| `rm_chemprops_eucken_modified_conductivity`, `rm_chemprops_eucken_modified_conductivity_f32` | `real mw, real cv, real eta` | real | `transport::eucken_modified_conductivity` |
| `rm_chemprops_antoine_pressure`, `rm_chemprops_antoine_pressure_f32` | `real a, real b, real c, real t` | real | `vapor::antoine_pressure` |
| `rm_chemprops_antoine_temperature`, `rm_chemprops_antoine_temperature_f32` | `real a, real b, real c, real p` | real | `vapor::antoine_temperature` |
| `rm_chemprops_wagner_pressure`, `rm_chemprops_wagner_pressure_f32` | `const real *coef, real tc, real pc, real t (array: 4 elements)` | real | `vapor::wagner_pressure` |
| `rm_chemprops_wagner36_pressure`, `rm_chemprops_wagner36_pressure_f32` | `const real *coef, real tc, real pc, real t (array: 4 elements)` | real | `vapor::wagner36_pressure` |
| `rm_chemprops_lee_kesler_pressure`, `rm_chemprops_lee_kesler_pressure_f32` | `real tc, real pc, real omega, real t` | real | `vapor_cs::lee_kesler_pressure` |
| `rm_chemprops_ambrose_walton_pressure`, `rm_chemprops_ambrose_walton_pressure_f32` | `real tc, real pc, real omega, real t` | real | `vapor_cs::ambrose_walton_pressure` |
| `rm_chemprops_acentric_factor`, `rm_chemprops_acentric_factor_f32` | `real pc, real psat` | real | `vapor_cs::acentric_factor` |
| `rm_chemprops_lee_kesler_acentric`, `rm_chemprops_lee_kesler_acentric_f32` | `real tc, real pc, real tb` | real | `vapor_cs::lee_kesler_acentric` |
| `rm_chemprops_watson_enthalpy`, `rm_chemprops_watson_enthalpy_f32` | `real tc, real t_ref, real h_ref, real n, real t` | real | `vaporization::watson_enthalpy` |
| `rm_chemprops_pitzer_enthalpy`, `rm_chemprops_pitzer_enthalpy_f32` | `real tc, real omega, real t` | real | `vaporization::pitzer_enthalpy` |
| `rm_chemprops_riedel_enthalpy`, `rm_chemprops_riedel_enthalpy_f32` | `real tc, real pc, real tb` | real | `vaporization::riedel_enthalpy` |
| `rm_chemprops_chen_enthalpy`, `rm_chemprops_chen_enthalpy_f32` | `real tc, real pc, real tb` | real | `vaporization::chen_enthalpy` |
| `rm_chemprops_parse_record`, `rm_chemprops_parse_record_f32` | `const char *line, size_t line_len` | RmChempropsRecord | `loader::parse_record` |
| `rm_chemprops_record_eval`, `rm_chemprops_record_eval_f32` | `const RmChempropsRecord *record, real t` | real | `loader::record_eval` |

| Helper C function | Arguments | Return value | Rust target |
|---|---|---|---|
| `rm_chemprops_error_kind` | `int32_t code` | `int32_t` low byte | C boundary helper |
| `rm_chemprops_error_kind_name` | `int32_t code` | `const char *` static kind name | C boundary helper |
| `rm_chemprops_version` | `void` | `const char *` static version | `VERSION` |

`RmChempropsRecord` owns the numeric portion of a parsed record: `int32_t present`,
`int32_t form`, `uint64_t count`, `double tmin`, `double tmax`, and
`double coefficients[8]`. It holds no borrowed strings. Blank and comment lines
succeed with a zeroed record (`present = 0`); evaluation requires `present = 1`.
The `_f32` parser still stores double coefficients. Form codes, in order 0 to 11,
are Antoine, Wagner25, Wagner36, Dippr100, Dippr101, Dippr102, Dippr104, Dippr105,
Dippr106, Dippr107, Nasa7, and Shomate. Prefer parsing to constructing these fields.

## Example

[`capi/examples/example.c`](../capi/examples/example.c) is a C99 program using the
standard library and this header. Its invented inputs describe no compound. It
checks each status before printing five typical results from different modules,
including one `_f32` result, then prints the full detail of an invalid temperature.
Double results use `%.15g`; the float result uses `%.6g` after promotion to double.

The gate compiles and runs it against both library forms and compares each output
with this block. It skips that comparison when `cc` is unavailable.

<!-- expected output of capi/examples/example.c -->

```text
antoine_pressure = 1.22527985738286
dippr_100 = 152
rackett_volume = 0.00011503150432343
joback_tb_f32 = 298
eucken_conductivity = 0.0129025136302816
error code=1025 kind=1 name=invalid_input position=3 field=t reason=must be finite and greater than 0
```
