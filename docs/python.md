# Python

## Status

The `pyrmathchemprops` package is in `python/`. maturin builds an abi3 platform wheel from
`python/pyproject.toml`. The wheel tag is `cp311-abi3-<platform>`, for CPython 3.11 and later.
The wheel uses the compiled pyo3 module `pyrmathchemprops._native_pyo3` and also holds the ctypes
layer. It binds the local C library and embeds no property data. All coefficients and group
contributions are caller inputs; example inputs are invented and describe no fluid.

## Install

Install the package from PyPI:

```sh
pip install pyrmathchemprops
```

The package supports Python 3.11 and later. PyPI gets platform wheels for these platforms:

- Linux x86_64 and aarch64
- macOS x86_64 and arm64
- Windows x64

Then import the package:

```python
import pyrmathchemprops
```

An installed wheel uses its compiled pyo3 module `pyrmathchemprops._native_pyo3`.
It loads no C library. It needs no `RICEMATH_CHEM_PROPS_LIB` and no Rust toolchain.
The wheel also holds the ctypes layer. The package uses that layer only when it cannot import
the compiled module. The ctypes layer then needs `RICEMATH_CHEM_PROPS_LIB`.

### Build from source

You need a Rust toolchain and maturin. maturin calls cargo for `python/pyo3`.
Run this command from the repository root:

```sh
cd python && maturin build --release --locked --out ../target/wheels
```

`tools/gate.sh` builds this wheel, installs it in a fresh virtual environment, checks that
`pyrmathchemprops._native_pyo3` is the compiled module in use, and replays the fixture results
through it with equal bits for f64 and f32. `.github/workflows/wheels.yml` builds the same wheel
with maturin-action for Linux x86_64 and aarch64, macOS x86_64 and arm64 and Windows x64; it
keeps the wheels as an artifact and has no publish step.

Call overhead, ctypes vs pyo3: one scalar call (`antoine_pressure`, f64) took about 15 µs
through the ctypes layer and about 0.4 µs through the pyo3 module (best of 5 runs of 200 000
calls, Linux x86_64, CPython 3.14). The ctypes layer builds argument and detail structures
for each call; the pyo3 module converts the arguments in Rust.

## Why ctypes

The package uses only the Python standard library and `ctypes.CDLL`. There is no
Python extension to compile and no separate implementation of the correlations.
The Rust core, through the C boundary, computes every numerical result. Python
annotations are provided by `python/pyrmathchemprops/__init__.pyi`.

The pyo3 module `pyrmathchemprops._native_pyo3` (Cargo package `python/pyo3`) holds every public function of the
ctypes layer, with the same names, parameter names and `_f32` forms, the class `Record` and the
exception classes. When the module is importable, `import pyrmathchemprops` takes the functions,
`Record`, the exception classes and `__version__` from it and loads no C library; else it uses
the ctypes layer. An invalid input raises the same status as the C library, with the C position
of the argument in the high bits. Slice arguments are read through the buffer protocol when the item type is the
type of the form (f64 or f32), else item by item, as the ctypes layer reads them. The math runs
with the GIL released. The module has no `unsafe` block and no numpy dependency. The stubs are
`pyrmathchemprops/_native_pyo3.pyi`. `python/pyo3/tests/test_pyo3_parity.py` checks names,
signatures, results bit for bit, error classes, buffer inputs, the backend choice and the stubs.

## Setup

From the repository root, build the C shared library, then run the example:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-chem-props-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the source package importable. Without
`RICEMATH_CHEM_PROPS_LIB`, the loader looks first in `_lib/` next to `_native.py` (an
installed wheel), then in this checkout at `target/release/libricemath_chem_props_capi.so` on Linux,
`libricemath_chem_props_capi.dylib` on macOS, or
`ricemath_chem_props_capi.dll` on Windows. To select another shared-library path,
set `RICEMATH_CHEM_PROPS_LIB` before importing the package, for example on Linux:

```sh
PYTHONPATH=python RICEMATH_CHEM_PROPS_LIB="$PWD/target/release/libricemath_chem_props_capi.so" python3 python/examples/example.py
```

The environment variable selects the library; the package must still be on the
Python import path. A missing selected library raises `LibraryNotFoundError`
during import. An incompatible library can raise the underlying ctypes load or
symbol error. No installation or download is needed for the runtime package.

## API

Import with `import pyrmathchemprops as chem`. Function arguments accept
positional or keyword values in the order shown. Fixed arrays accept sequences
of exactly the indicated length; group slices may be empty and must have equal
lengths. Text arguments are Python strings encoded as UTF-8. `record_eval` takes
a `Record`. Real inputs are converted to the selected C precision.

Every numerical function has a default double entry and an `_f32` twin, both
returning a Python `float`. The twin rounds inputs to C float and returns its
single-precision result exactly represented as a Python float. Numerical units
and domains follow the [C API](c-api.md) and [Rust specifications](../spec/): K, Pa,
m³/mol, g/mol, Pa s and W/(m K), with coefficient-dependent Antoine and DIPPR
units. NASA functions return dimensionless ratios; Shomate enthalpy is kJ/mol.

The table lists every public function and both C symbols. C status/out/detail
arguments are handled internally; a nonzero status raises `ChemPropsError` as
described below. Invalid Python argument binding or conversion may instead raise
`TypeError`, `ValueError` (including wrong fixed-array length), or `OverflowError`
before a C call occurs.

| Python functions | Arguments | C functions | Python result |
|---|---|---|---|
| `cg_omega`, `cg_omega_f32` | `sum` | `rm_chemprops_cg_omega`, `rm_chemprops_cg_omega_f32` | `float` |
| `cg_pc`, `cg_pc_f32` | `sum` | `rm_chemprops_cg_pc`, `rm_chemprops_cg_pc_f32` | `float` |
| `cg_tb`, `cg_tb_f32` | `sum` | `rm_chemprops_cg_tb`, `rm_chemprops_cg_tb_f32` | `float` |
| `cg_tc`, `cg_tc_f32` | `sum` | `rm_chemprops_cg_tc`, `rm_chemprops_cg_tc_f32` | `float` |
| `cg_tm`, `cg_tm_f32` | `sum` | `rm_chemprops_cg_tm`, `rm_chemprops_cg_tm_f32` | `float` |
| `cg_vc`, `cg_vc_f32` | `sum` | `rm_chemprops_cg_vc`, `rm_chemprops_cg_vc_f32` | `float` |
| `costald_volume`, `costald_volume_f32` | `tc, v_star, omega, t` | `rm_chemprops_costald_volume`, `rm_chemprops_costald_volume_f32` | `float` |
| `dippr_100`, `dippr_100_f32` | `c, t` | `rm_chemprops_dippr_100`, `rm_chemprops_dippr_100_f32` | `float` |
| `dippr_101`, `dippr_101_f32` | `c, t` | `rm_chemprops_dippr_101`, `rm_chemprops_dippr_101_f32` | `float` |
| `dippr_102`, `dippr_102_f32` | `c, t` | `rm_chemprops_dippr_102`, `rm_chemprops_dippr_102_f32` | `float` |
| `dippr_104`, `dippr_104_f32` | `c, t` | `rm_chemprops_dippr_104`, `rm_chemprops_dippr_104_f32` | `float` |
| `dippr_105`, `dippr_105_f32` | `c, t` | `rm_chemprops_dippr_105`, `rm_chemprops_dippr_105_f32` | `float` |
| `dippr_106`, `dippr_106_f32` | `c, tc, t` | `rm_chemprops_dippr_106`, `rm_chemprops_dippr_106_f32` | `float` |
| `dippr_107`, `dippr_107_f32` | `c, t` | `rm_chemprops_dippr_107`, `rm_chemprops_dippr_107_f32` | `float` |
| `group_sum`, `group_sum_f32` | `counts, values` | `rm_chemprops_group_sum`, `rm_chemprops_group_sum_f32` | `float` |
| `is_inchikey`, `is_inchikey_f32` | `key` | `rm_chemprops_is_inchikey`, `rm_chemprops_is_inchikey_f32` | `bool` |
| `joback_cp`, `joback_cp_f32` | `sums, t` | `rm_chemprops_joback_cp`, `rm_chemprops_joback_cp_f32` | `float` |
| `joback_gf`, `joback_gf_f32` | `sum` | `rm_chemprops_joback_gf`, `rm_chemprops_joback_gf_f32` | `float` |
| `joback_hf`, `joback_hf_f32` | `sum` | `rm_chemprops_joback_hf`, `rm_chemprops_joback_hf_f32` | `float` |
| `joback_hfus`, `joback_hfus_f32` | `sum` | `rm_chemprops_joback_hfus`, `rm_chemprops_joback_hfus_f32` | `float` |
| `joback_hvap`, `joback_hvap_f32` | `sum` | `rm_chemprops_joback_hvap`, `rm_chemprops_joback_hvap_f32` | `float` |
| `joback_pc`, `joback_pc_f32` | `atoms, sum` | `rm_chemprops_joback_pc`, `rm_chemprops_joback_pc_f32` | `float` |
| `joback_tb`, `joback_tb_f32` | `sum` | `rm_chemprops_joback_tb`, `rm_chemprops_joback_tb_f32` | `float` |
| `joback_tc`, `joback_tc_f32` | `tb, sum` | `rm_chemprops_joback_tc`, `rm_chemprops_joback_tc_f32` | `float` |
| `joback_tm`, `joback_tm_f32` | `sum` | `rm_chemprops_joback_tm`, `rm_chemprops_joback_tm_f32` | `float` |
| `joback_vc`, `joback_vc_f32` | `sum` | `rm_chemprops_joback_vc`, `rm_chemprops_joback_vc_f32` | `float` |
| `joback_viscosity`, `joback_viscosity_f32` | `mw, sums, t` | `rm_chemprops_joback_viscosity`, `rm_chemprops_joback_viscosity_f32` | `float` |
| `rackett_volume`, `rackett_volume_f32` | `tc, pc, zra, t` | `rm_chemprops_rackett_volume`, `rm_chemprops_rackett_volume_f32` | `float` |
| `rackett_volume_ref`, `rackett_volume_ref_f32` | `tc, zra, t_ref, v_ref, t` | `rm_chemprops_rackett_volume_ref`, `rm_chemprops_rackett_volume_ref_f32` | `float` |
| `lydersen_tc`, `lydersen_tc_f32` | `tb, sum` | `rm_chemprops_lydersen_tc`, `rm_chemprops_lydersen_tc_f32` | `float` |
| `lydersen_pc`, `lydersen_pc_f32` | `mw, sum` | `rm_chemprops_lydersen_pc`, `rm_chemprops_lydersen_pc_f32` | `float` |
| `lydersen_vc`, `lydersen_vc_f32` | `sum` | `rm_chemprops_lydersen_vc`, `rm_chemprops_lydersen_vc_f32` | `float` |
| `nasa7_cp_r`, `nasa7_cp_r_f32` | `a, t` | `rm_chemprops_nasa7_cp_r`, `rm_chemprops_nasa7_cp_r_f32` | `float` |
| `nasa7_h_rt`, `nasa7_h_rt_f32` | `a, t` | `rm_chemprops_nasa7_h_rt`, `rm_chemprops_nasa7_h_rt_f32` | `float` |
| `nasa7_s_r`, `nasa7_s_r_f32` | `a, t` | `rm_chemprops_nasa7_s_r`, `rm_chemprops_nasa7_s_r_f32` | `float` |
| `nasa9_cp_r`, `nasa9_cp_r_f32` | `a, t` | `rm_chemprops_nasa9_cp_r`, `rm_chemprops_nasa9_cp_r_f32` | `float` |
| `nasa9_h_rt`, `nasa9_h_rt_f32` | `a, t` | `rm_chemprops_nasa9_h_rt`, `rm_chemprops_nasa9_h_rt_f32` | `float` |
| `nasa9_s_r`, `nasa9_s_r_f32` | `a, t` | `rm_chemprops_nasa9_s_r`, `rm_chemprops_nasa9_s_r_f32` | `float` |
| `shomate_cp`, `shomate_cp_f32` | `c, t` | `rm_chemprops_shomate_cp`, `rm_chemprops_shomate_cp_f32` | `float` |
| `shomate_enthalpy`, `shomate_enthalpy_f32` | `c, t` | `rm_chemprops_shomate_enthalpy`, `rm_chemprops_shomate_enthalpy_f32` | `float` |
| `shomate_entropy`, `shomate_entropy_f32` | `c, t` | `rm_chemprops_shomate_entropy`, `rm_chemprops_shomate_entropy_f32` | `float` |
| `letsou_stiel_viscosity`, `letsou_stiel_viscosity_f32` | `tc, pc, omega, mw, t` | `rm_chemprops_letsou_stiel_viscosity`, `rm_chemprops_letsou_stiel_viscosity_f32` | `float` |
| `chapman_enskog_viscosity`, `chapman_enskog_viscosity_f32` | `mw, sigma, eps_k, t` | `rm_chemprops_chapman_enskog_viscosity`, `rm_chemprops_chapman_enskog_viscosity_f32` | `float` |
| `sato_riedel_conductivity`, `sato_riedel_conductivity_f32` | `tc, tb, mw, t` | `rm_chemprops_sato_riedel_conductivity`, `rm_chemprops_sato_riedel_conductivity_f32` | `float` |
| `eucken_conductivity`, `eucken_conductivity_f32` | `mw, cv, eta` | `rm_chemprops_eucken_conductivity`, `rm_chemprops_eucken_conductivity_f32` | `float` |
| `eucken_modified_conductivity`, `eucken_modified_conductivity_f32` | `mw, cv, eta` | `rm_chemprops_eucken_modified_conductivity`, `rm_chemprops_eucken_modified_conductivity_f32` | `float` |
| `antoine_pressure`, `antoine_pressure_f32` | `a, b, c, t` | `rm_chemprops_antoine_pressure`, `rm_chemprops_antoine_pressure_f32` | `float` |
| `antoine_temperature`, `antoine_temperature_f32` | `a, b, c, p` | `rm_chemprops_antoine_temperature`, `rm_chemprops_antoine_temperature_f32` | `float` |
| `wagner_pressure`, `wagner_pressure_f32` | `coef, tc, pc, t` | `rm_chemprops_wagner_pressure`, `rm_chemprops_wagner_pressure_f32` | `float` |
| `wagner36_pressure`, `wagner36_pressure_f32` | `coef, tc, pc, t` | `rm_chemprops_wagner36_pressure`, `rm_chemprops_wagner36_pressure_f32` | `float` |
| `lee_kesler_pressure`, `lee_kesler_pressure_f32` | `tc, pc, omega, t` | `rm_chemprops_lee_kesler_pressure`, `rm_chemprops_lee_kesler_pressure_f32` | `float` |
| `ambrose_walton_pressure`, `ambrose_walton_pressure_f32` | `tc, pc, omega, t` | `rm_chemprops_ambrose_walton_pressure`, `rm_chemprops_ambrose_walton_pressure_f32` | `float` |
| `acentric_factor`, `acentric_factor_f32` | `pc, psat` | `rm_chemprops_acentric_factor`, `rm_chemprops_acentric_factor_f32` | `float` |
| `lee_kesler_acentric`, `lee_kesler_acentric_f32` | `tc, pc, tb` | `rm_chemprops_lee_kesler_acentric`, `rm_chemprops_lee_kesler_acentric_f32` | `float` |
| `watson_enthalpy`, `watson_enthalpy_f32` | `tc, t_ref, h_ref, n, t` | `rm_chemprops_watson_enthalpy`, `rm_chemprops_watson_enthalpy_f32` | `float` |
| `pitzer_enthalpy`, `pitzer_enthalpy_f32` | `tc, omega, t` | `rm_chemprops_pitzer_enthalpy`, `rm_chemprops_pitzer_enthalpy_f32` | `float` |
| `riedel_enthalpy`, `riedel_enthalpy_f32` | `tc, pc, tb` | `rm_chemprops_riedel_enthalpy`, `rm_chemprops_riedel_enthalpy_f32` | `float` |
| `chen_enthalpy`, `chen_enthalpy_f32` | `tc, pc, tb` | `rm_chemprops_chen_enthalpy`, `rm_chemprops_chen_enthalpy_f32` | `float` |
| `parse_record`, `parse_record_f32` | `line` | `rm_chemprops_parse_record`, `rm_chemprops_parse_record_f32` | `Record` |
| `record_eval`, `record_eval_f32` | `record, t` | `rm_chemprops_record_eval`, `rm_chemprops_record_eval_f32` | `float` |

| `wagner_temperature`, `wagner_temperature_f32` | `coef, tc, pc, p, t_lo, t_hi` | `rm_chemprops_wagner_temperature`, `rm_chemprops_wagner_temperature_f32` | `float` |
| `wagner36_temperature`, `wagner36_temperature_f32` | `coef, tc, pc, p, t_lo, t_hi` | `rm_chemprops_wagner36_temperature`, `rm_chemprops_wagner36_temperature_f32` | `float` |
| `dippr_100_temperature`, `dippr_100_temperature_f32` | `c, y, t_lo, t_hi` | `rm_chemprops_dippr_100_temperature`, `rm_chemprops_dippr_100_temperature_f32` | `float` |
| `dippr_101_temperature`, `dippr_101_temperature_f32` | `c, y, t_lo, t_hi` | `rm_chemprops_dippr_101_temperature`, `rm_chemprops_dippr_101_temperature_f32` | `float` |
| `dippr_102_temperature`, `dippr_102_temperature_f32` | `c, y, t_lo, t_hi` | `rm_chemprops_dippr_102_temperature`, `rm_chemprops_dippr_102_temperature_f32` | `float` |
| `dippr_104_temperature`, `dippr_104_temperature_f32` | `c, y, t_lo, t_hi` | `rm_chemprops_dippr_104_temperature`, `rm_chemprops_dippr_104_temperature_f32` | `float` |
| `dippr_105_temperature`, `dippr_105_temperature_f32` | `c, y, t_lo, t_hi` | `rm_chemprops_dippr_105_temperature`, `rm_chemprops_dippr_105_temperature_f32` | `float` |
| `dippr_106_temperature`, `dippr_106_temperature_f32` | `c, tc, y, t_lo, t_hi` | `rm_chemprops_dippr_106_temperature`, `rm_chemprops_dippr_106_temperature_f32` | `float` |
| `dippr_107_temperature`, `dippr_107_temperature_f32` | `c, y, t_lo, t_hi` | `rm_chemprops_dippr_107_temperature`, `rm_chemprops_dippr_107_temperature_f32` | `float` |
| `kay_tc`, `kay_tc_f32` | `x, tc` | `rm_chemprops_kay_tc`, `rm_chemprops_kay_tc_f32` | `float` |
| `kay_pc`, `kay_pc_f32` | `x, pc` | `rm_chemprops_kay_pc`, `rm_chemprops_kay_pc_f32` | `float` |
| `kay_omega`, `kay_omega_f32` | `x, omega` | `rm_chemprops_kay_omega`, `rm_chemprops_kay_omega_f32` | `float` |
| `lorentz_sigma`, `lorentz_sigma_f32` | `sigma_i, sigma_j` | `rm_chemprops_lorentz_sigma`, `rm_chemprops_lorentz_sigma_f32` | `float` |
| `berthelot_epsilon`, `berthelot_epsilon_f32` | `eps_i, eps_j, k_ij` | `rm_chemprops_berthelot_epsilon`, `rm_chemprops_berthelot_epsilon_f32` | `float` |

The remaining public names describe records, version information, and errors:

| Python name | C counterpart | Meaning |
|---|---|---|
| `Record` | `RmChempropsRecord` | Caller-owned numeric record, described below |
| `__version__` | `rm_chemprops_version` | Version string of the loaded C library |
| `ChemPropsError` | Nonzero status and `RmChempropsErrorDetail` | Base exception |
| `InvalidInputError` | Kind 1 | Invalid input; also a `ValueError` |
| `NoValueError` | Kind 2 | Numeric failure; also an `ArithmeticError` |
| `NullPointerError` | Kind 3 | Null required pointer |
| `PanicError` | Kind 4 | C boundary caught an internal panic |
| `UnknownError` | Kind 5 or an unrecognized kind | Unknown failure |
| `LibraryNotFoundError` | No C call | Import-time missing library; an `OSError` |

Every `ChemPropsError` copies these fields from its call; no later call changes them:

| Field | Python type | Meaning |
|---|---|---|
| `status` | int | Full encoded C status |
| `kind` | int | Low status byte, as returned by `rm_chemprops_error_kind` |
| `kind_name` | str | Name returned by `rm_chemprops_error_kind_name` |
| `name` | str | Core field name from C detail `field` |
| `reason` | str | Explanation from C detail `reason` |
| `position` | int or None | Zero-based C parameter position if encoded |
| `expected`, `found`, `index` | int or None | Integer detail values when their presence bits are set |
| `expected_value`, `found_value` | float or None | Real detail values when their presence bits are set |

Unset numeric details are `None`; the current C boundary leaves these unset.
`LibraryNotFoundError` has the ordinary `OSError` interface, without C detail fields.

`Record` has fields `present`, `form`, `count`, `tmin`, `tmax`, and
`coefficients` (an eight-element double array). Both parsers store double bounds
and coefficients, including `parse_record_f32`. Blank or comment lines return a
zeroed `Record` with `present == 0`; evaluation requires `present == 1`.
Prefer `parse_record` to assigning form codes by hand. The numeric record holds
no compound metadata or borrowed strings. See the [C record description](c-api.md)
for form codes and the [loader guide](guide/load-and-evaluate-caller-coefficients.md)
for the eight-field text format and temperature bounds.

## Threads

The C library has no stored state. Every Python call creates its own output and
error detail struct, and ctypes releases the Python lock during the C call.
Threads can share immutable inputs. Do not mutate input sequences or a `Record`
while another thread uses them. Calls do not retain references to output details.

`test_threads_equal_serial_bits` in `python/tests/test_threads.py` uses
`ThreadPoolExecutor(max_workers=8)` to run every R-line call four times, including
both precisions, successful calls, invalid inputs, and numeric failures. It checks
result bits and exception classes and fields against serial calls, within 20 s.
The replay file has no `is_inchikey` rows; its two entries have separate package tests.

## Equal bits

`python/tests/test_replay.py` decodes every native R line from
`RICEMATH_CHEM_PROPS_RESULTS`, reconstructs the Python arguments, and compares
result bits, status and field name with the Rust results. This includes signed
zero and all numeric record fields. It also checks the END count and coverage.
These checks measure equation evaluation with invented inputs, not physical accuracy.

The project gate builds the C library, generates native results, and runs all
Python tests when pytest is installed. To repeat just that Python step after building:

```sh
mkdir -p target/python
cargo run --offline --locked -j 2 --quiet -p ricemath-chem-props-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_CHEM_PROPS_LIB="$PWD/target/release/libricemath_chem_props_capi.so" RICEMATH_CHEM_PROPS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
```

## Example

[`python/examples/example.py`](../python/examples/example.py) imports only the
package and `sys`. It uses the invented inputs of the [C example](c-api.md),
prints double results with `.15g` and the float result with `.6g`, then catches
an invalid-temperature error and prints its detail fields.

`test_example_output` in `python/tests/test_example.py` runs the script in a
subprocess and checks its stdout against this nonempty block and the C example
block. `test_document_sections_and_api` checks the guide sections and every
`__all__` name in the API tables. `test_project_document_entries` checks the Python
README section placement, changelog entry, and plan row. The existing gate runs
these tests.

<!-- expected output of python/examples/example.py -->

```text
antoine_pressure = 1.22527985738286
dippr_100 = 152
rackett_volume = 0.00011503150432343
joback_tb_f32 = 298
eucken_conductivity = 0.0129025136302816
error code=1025 kind=1 name=invalid_input position=3 field=t reason=must be finite and greater than 0
```
### `wagner_temperature`

- **Call:** `wagner_temperature(coef, tc, pc, p, t_lo, t_hi)`.
- **In plain words:** Finds the temperature for the requested property value.
- **Inputs:** `coef`: 4 finite coefficients; `tc`: a finite scalar; `pc`: a finite scalar; `p`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`.
- **Result:** A number in K.
- **Errors:** Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.
- **Method:** Calls the Rust core. `wagner_temperature_f32` rounds inputs to float first.
- **Example:**

```python
import pyrmathchemprops as chem
print(f"{chem.wagner_temperature([-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0):.6f}")
```

```text
250.000000
```

### `wagner36_temperature`

- **Call:** `wagner36_temperature(coef, tc, pc, p, t_lo, t_hi)`.
- **In plain words:** Finds the temperature for the requested property value.
- **Inputs:** `coef`: 4 finite coefficients; `tc`: a finite scalar; `pc`: a finite scalar; `p`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`.
- **Result:** A number in K.
- **Errors:** Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.
- **Method:** Calls the Rust core. `wagner36_temperature_f32` rounds inputs to float first.
- **Example:**

```python
import pyrmathchemprops as chem
print(f"{chem.wagner36_temperature([-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0):.6f}")
```

```text
250.000000
```

### `dippr_100_temperature`

- **Call:** `dippr_100_temperature(c, y, t_lo, t_hi)`.
- **In plain words:** Finds the temperature for the requested property value.
- **Inputs:** `c`: 5 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`.
- **Result:** A number in K.
- **Errors:** Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.
- **Method:** Calls the Rust core. `dippr_100_temperature_f32` rounds inputs to float first.
- **Example:**

```python
import pyrmathchemprops as chem
print(f"{chem.dippr_100_temperature([2.0, 0.5, 0.0, 0.0, 0.0], 127.0, 200.0, 450.0):.6f}")
```

```text
250.000000
```

### `dippr_101_temperature`

- **Call:** `dippr_101_temperature(c, y, t_lo, t_hi)`.
- **In plain words:** Finds the temperature for the requested property value.
- **Inputs:** `c`: 5 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`.
- **Result:** A number in K.
- **Errors:** Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.
- **Method:** Calls the Rust core. `dippr_101_temperature_f32` rounds inputs to float first.
- **Example:**

```python
import pyrmathchemprops as chem
print(f"{chem.dippr_101_temperature([1.0, -100.0, 0.0, 0.0, 0.0], 1.8221188003905089, 200.0, 450.0):.6f}")
```

```text
250.000000
```

### `dippr_102_temperature`

- **Call:** `dippr_102_temperature(c, y, t_lo, t_hi)`.
- **In plain words:** Finds the temperature for the requested property value.
- **Inputs:** `c`: 4 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`.
- **Result:** A number in K.
- **Errors:** Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.
- **Method:** Calls the Rust core. `dippr_102_temperature_f32` rounds inputs to float first.
- **Example:**

```python
import pyrmathchemprops as chem
print(f"{chem.dippr_102_temperature([1.0, 1.0, 0.0, 0.0], 250.0, 200.0, 450.0):.6f}")
```

```text
250.000000
```

### `dippr_104_temperature`

- **Call:** `dippr_104_temperature(c, y, t_lo, t_hi)`.
- **In plain words:** Finds the temperature for the requested property value.
- **Inputs:** `c`: 5 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`.
- **Result:** A number in K.
- **Errors:** Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.
- **Method:** Calls the Rust core. `dippr_104_temperature_f32` rounds inputs to float first.
- **Example:**

```python
import pyrmathchemprops as chem
print(f"{chem.dippr_104_temperature([1.0, 100.0, 0.0, 0.0, 0.0], 1.4, 200.0, 450.0):.6f}")
```

```text
250.000000
```

### `dippr_105_temperature`

- **Call:** `dippr_105_temperature(c, y, t_lo, t_hi)`.
- **In plain words:** Finds the temperature for the requested property value.
- **Inputs:** `c`: 4 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`.
- **Result:** A number in K.
- **Errors:** Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.
- **Method:** Calls the Rust core. `dippr_105_temperature_f32` rounds inputs to float first.
- **Example:**

```python
import pyrmathchemprops as chem
print(f"{chem.dippr_105_temperature([1.0, 0.25, 600.0, 0.3], 13.008606632701007, 200.0, 450.0):.6f}")
```

```text
250.000000
```

### `dippr_106_temperature`

- **Call:** `dippr_106_temperature(c, tc, y, t_lo, t_hi)`.
- **In plain words:** Finds the temperature for the requested property value.
- **Inputs:** `c`: 5 finite coefficients; `tc`: a finite scalar; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`.
- **Result:** A number in K.
- **Errors:** Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.
- **Method:** Calls the Rust core. `dippr_106_temperature_f32` rounds inputs to float first.
- **Example:**

```python
import pyrmathchemprops as chem
print(f"{chem.dippr_106_temperature([0.5, 0.3, 0.0, 0.0, 0.0], 600.0, 0.4253486341099755, 200.0, 450.0):.6f}")
```

```text
250.000000
```

### `dippr_107_temperature`

- **Call:** `dippr_107_temperature(c, y, t_lo, t_hi)`.
- **In plain words:** Finds the temperature for the requested property value.
- **Inputs:** `c`: 5 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`.
- **Result:** A number in K.
- **Errors:** Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.
- **Method:** Calls the Rust core. `dippr_107_temperature_f32` rounds inputs to float first.
- **Example:**

```python
import pyrmathchemprops as chem
print(f"{chem.dippr_107_temperature([1.0, 100.0, 500.0, 0.0, 300.0], 31.408731935228438, 200.0, 450.0):.6f}")
```

```text
250.000000
```

### `kay_tc`

- **Call:** `kay_tc(x, tc)`.
- **In plain words:** Computes the mixture average.
- **Inputs:** `x`: a vector in component order; `tc`: a vector in component order. Vectors have the same nonzero length. Mole fractions are nonnegative and sum to 1 within `1e-9`. Critical temperatures and pressures are positive; acentric factors are finite.
- **Result:** A number in K.
- **Errors:** Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.
- **Method:** Calls the Rust core. `kay_tc_f32` rounds inputs to float first.
- **Example:**

```python
import pyrmathchemprops as chem
print(f"{chem.kay_tc([0.25, 0.75], [400.0, 520.0]):.6f}")
```

```text
490.000000
```

### `kay_pc`

- **Call:** `kay_pc(x, pc)`.
- **In plain words:** Computes the mixture average.
- **Inputs:** `x`: a vector in component order; `pc`: a vector in component order. Vectors have the same nonzero length. Mole fractions are nonnegative and sum to 1 within `1e-9`. Critical temperatures and pressures are positive; acentric factors are finite.
- **Result:** A number in the caller pressure unit.
- **Errors:** Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.
- **Method:** Calls the Rust core. `kay_pc_f32` rounds inputs to float first.
- **Example:**

```python
import pyrmathchemprops as chem
print(f"{chem.kay_pc([0.25, 0.75], [4000000.0, 3100000.0]):.6f}")
```

```text
3325000.000000
```

### `kay_omega`

- **Call:** `kay_omega(x, omega)`.
- **In plain words:** Computes the mixture average.
- **Inputs:** `x`: a vector in component order; `omega`: a vector in component order. Vectors have the same nonzero length. Mole fractions are nonnegative and sum to 1 within `1e-9`. Critical temperatures and pressures are positive; acentric factors are finite.
- **Result:** A number in dimensionless.
- **Errors:** Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.
- **Method:** Calls the Rust core. `kay_omega_f32` rounds inputs to float first.
- **Example:**

```python
import pyrmathchemprops as chem
print(f"{chem.kay_omega([0.25, 0.75], [0.1, 0.3]):.6f}")
```

```text
0.250000
```

### `lorentz_sigma`

- **Call:** `lorentz_sigma(sigma_i, sigma_j)`.
- **In plain words:** Combines the parameters of two unlike molecules.
- **Inputs:** `sigma_i`: a finite scalar; `sigma_j`: a finite scalar. Diameters are positive and use the same unit.
- **Result:** A number in the input length unit.
- **Errors:** Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.
- **Method:** Calls the Rust core. `lorentz_sigma_f32` rounds inputs to float first.
- **Example:**

```python
import pyrmathchemprops as chem
print(f"{chem.lorentz_sigma(3.0, 4.0):.6f}")
```

```text
3.500000
```

### `berthelot_epsilon`

- **Call:** `berthelot_epsilon(eps_i, eps_j, k_ij)`.
- **In plain words:** Combines the parameters of two unlike molecules.
- **Inputs:** `eps_i`: a finite scalar; `eps_j`: a finite scalar; `k_ij`: a finite scalar. Energies are nonnegative and use the same unit. The dimensionless `k_ij` is less than 1.
- **Result:** A number in the input energy unit.
- **Errors:** Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.
- **Method:** Calls the Rust core. `berthelot_epsilon_f32` rounds inputs to float first.
- **Example:**

```python
import pyrmathchemprops as chem
print(f"{chem.berthelot_epsilon(100.0, 400.0, 0.0):.6f}")
```

```text
200.000000
```


