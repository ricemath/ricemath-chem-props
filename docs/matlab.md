# MATLAB and Octave

## Status

`ricemath.chemprops` is not published (including on File Exchange). It calls the Rust core through the C library and one MEX
gateway. All coefficients and group contributions are caller inputs; no property data is embedded. The example uses invented
inputs. Version matches `Cargo.toml`.

## Build with Octave

From the repository root, use the gate's Linux build commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-chem-props-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_chem_props_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_chemprops_mex.mex
```

In Octave, with this checkout as the current directory:

```matlab
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'), fullfile(pwd, 'matlab', 'pkg'));
archive = build_pkg(tempname(), fullfile(pwd, 'target', 'matlab', 'ricemath_chemprops_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-chemprops');
```

`build_pkg(out_dir, mex_file)` requires an output directory outside the checkout. It stages the helper, generated namespace,
prebuilt gateway, gateway source, DESCRIPTION, both licences and an INDEX from `tools/matlab/gen_mex.py --list`. It returns
`ricemath-chemprops-<version>.tar.gz` and removes staging files. Python 3 and Octave >= 8.0.0 are required; installation downloads
nothing. This binary package targets the build host's Octave ABI and platform; rebuild for other targets. Use checkout paths or
the installed package. In a fresh session, `pkg load ricemath-chemprops` suffices; remove it with `pkg uninstall -local
ricemath-chemprops`.

## Build with MATLAB

First build the C static library as above, then in MATLAB on Linux:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_chem_props_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_chemprops_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

Use MATLAB's supported compiler and a Rust static library built for the same platform. MATLAB uses these paths rather than the
Octave tarball. The gate has no MATLAB licence and does not run MATLAB. Under D54, the owner runs `checkcode` on handwritten and
generated `.m` files and runs the example in licensed MATLAB before claiming MATLAB validation.

## API

Call `ricemath.chemprops.name(arguments)`; `help ricemath.chemprops.name` describes inputs. Numeric inputs are real `double` or
`single` arrays. Any `single` input selects the C `_f32` export, converts other numeric inputs to single, and produces a `single`
result; otherwise double. Scalars broadcast against arrays of identical shape; differently shaped arrays do not expand.
Coefficients are fixed vectors shared by all elements. `group_sum` takes equal-length vectors (empty allowed) and returns a
scalar. Text inputs are char row vectors, not MATLAB strings. `record_eval` takes a scalar temperature that selects precision.
Parsing and key checking use C's double entry because their inputs carry no precision selection.

The table names both precision exports. The gateway handles C status, output pointers and error details. Units and domains follow
the [C API](c-api.md) and [Rust specifications](../spec/): K, Pa, m³/mol, g/mol, J/mol, J/(mol K), Pa s, W/(m K). Antoine and
DIPPR use coefficient units; NASA ratios are dimensionless; Shomate enthalpy is kJ/mol.

| C export | MATLAB/Octave call | Arguments | Result / fields |
|---|---|---|---|
| `rm_chemprops_acentric_factor`, `rm_chemprops_acentric_factor_f32` | `ricemath.chemprops.acentric_factor(pc, psat)` | pc, psat | numeric array (broadcast shape) |
| `rm_chemprops_ambrose_walton_pressure`, `rm_chemprops_ambrose_walton_pressure_f32` | `ricemath.chemprops.ambrose_walton_pressure(tc, pc, omega, t)` | tc, pc, omega, t | numeric array (broadcast shape) |
| `rm_chemprops_antoine_pressure`, `rm_chemprops_antoine_pressure_f32` | `ricemath.chemprops.antoine_pressure(a, b, c, t)` | a, b, c, t | numeric array (broadcast shape) |
| `rm_chemprops_antoine_temperature`, `rm_chemprops_antoine_temperature_f32` | `ricemath.chemprops.antoine_temperature(a, b, c, p)` | a, b, c, p | numeric array (broadcast shape) |
| `rm_chemprops_cg_omega`, `rm_chemprops_cg_omega_f32` | `ricemath.chemprops.cg_omega(sum)` | sum | numeric array (broadcast shape) |
| `rm_chemprops_cg_pc`, `rm_chemprops_cg_pc_f32` | `ricemath.chemprops.cg_pc(sum)` | sum | numeric array (broadcast shape) |
| `rm_chemprops_cg_tb`, `rm_chemprops_cg_tb_f32` | `ricemath.chemprops.cg_tb(sum)` | sum | numeric array (broadcast shape) |
| `rm_chemprops_cg_tc`, `rm_chemprops_cg_tc_f32` | `ricemath.chemprops.cg_tc(sum)` | sum | numeric array (broadcast shape) |
| `rm_chemprops_cg_tm`, `rm_chemprops_cg_tm_f32` | `ricemath.chemprops.cg_tm(sum)` | sum | numeric array (broadcast shape) |
| `rm_chemprops_cg_vc`, `rm_chemprops_cg_vc_f32` | `ricemath.chemprops.cg_vc(sum)` | sum | numeric array (broadcast shape) |
| `rm_chemprops_chapman_enskog_viscosity`, `rm_chemprops_chapman_enskog_viscosity_f32` | `ricemath.chemprops.chapman_enskog_viscosity(mw, sigma, eps_k, t)` | mw, sigma, eps_k, t | numeric array (broadcast shape) |
| `rm_chemprops_chen_enthalpy`, `rm_chemprops_chen_enthalpy_f32` | `ricemath.chemprops.chen_enthalpy(tc, pc, tb)` | tc, pc, tb | numeric array (broadcast shape) |
| `rm_chemprops_costald_volume`, `rm_chemprops_costald_volume_f32` | `ricemath.chemprops.costald_volume(tc, v_star, omega, t)` | tc, v_star, omega, t | numeric array (broadcast shape) |
| `rm_chemprops_dippr_100`, `rm_chemprops_dippr_100_f32` | `ricemath.chemprops.dippr_100(c, t)` | c[5], t | numeric array (broadcast shape) |
| `rm_chemprops_dippr_101`, `rm_chemprops_dippr_101_f32` | `ricemath.chemprops.dippr_101(c, t)` | c[5], t | numeric array (broadcast shape) |
| `rm_chemprops_dippr_102`, `rm_chemprops_dippr_102_f32` | `ricemath.chemprops.dippr_102(c, t)` | c[4], t | numeric array (broadcast shape) |
| `rm_chemprops_dippr_104`, `rm_chemprops_dippr_104_f32` | `ricemath.chemprops.dippr_104(c, t)` | c[5], t | numeric array (broadcast shape) |
| `rm_chemprops_dippr_105`, `rm_chemprops_dippr_105_f32` | `ricemath.chemprops.dippr_105(c, t)` | c[4], t | numeric array (broadcast shape) |
| `rm_chemprops_dippr_106`, `rm_chemprops_dippr_106_f32` | `ricemath.chemprops.dippr_106(c, tc, t)` | c[5], tc, t | numeric array (broadcast shape) |
| `rm_chemprops_dippr_107`, `rm_chemprops_dippr_107_f32` | `ricemath.chemprops.dippr_107(c, t)` | c[5], t | numeric array (broadcast shape) |
| `rm_chemprops_eucken_conductivity`, `rm_chemprops_eucken_conductivity_f32` | `ricemath.chemprops.eucken_conductivity(mw, cv, eta)` | mw, cv, eta | numeric array (broadcast shape) |
| `rm_chemprops_eucken_modified_conductivity`, `rm_chemprops_eucken_modified_conductivity_f32` | `ricemath.chemprops.eucken_modified_conductivity(mw, cv, eta)` | mw, cv, eta | numeric array (broadcast shape) |
| `rm_chemprops_group_sum`, `rm_chemprops_group_sum_f32` | `ricemath.chemprops.group_sum(counts, values)` | counts, values | numeric scalar |
| `rm_chemprops_is_inchikey` | `ricemath.chemprops.is_inchikey(key)` | key | logical scalar (format check, not check digit) |
| `rm_chemprops_joback_cp`, `rm_chemprops_joback_cp_f32` | `ricemath.chemprops.joback_cp(sums, t)` | sums[4], t | numeric array (broadcast shape) |
| `rm_chemprops_joback_gf`, `rm_chemprops_joback_gf_f32` | `ricemath.chemprops.joback_gf(sum)` | sum | numeric array (broadcast shape) |
| `rm_chemprops_joback_hf`, `rm_chemprops_joback_hf_f32` | `ricemath.chemprops.joback_hf(sum)` | sum | numeric array (broadcast shape) |
| `rm_chemprops_joback_hfus`, `rm_chemprops_joback_hfus_f32` | `ricemath.chemprops.joback_hfus(sum)` | sum | numeric array (broadcast shape) |
| `rm_chemprops_joback_hvap`, `rm_chemprops_joback_hvap_f32` | `ricemath.chemprops.joback_hvap(sum)` | sum | numeric array (broadcast shape) |
| `rm_chemprops_joback_pc`, `rm_chemprops_joback_pc_f32` | `ricemath.chemprops.joback_pc(atoms, sum)` | atoms, sum | numeric array (broadcast shape) |
| `rm_chemprops_joback_tb`, `rm_chemprops_joback_tb_f32` | `ricemath.chemprops.joback_tb(sum)` | sum | numeric array (broadcast shape) |
| `rm_chemprops_joback_tc`, `rm_chemprops_joback_tc_f32` | `ricemath.chemprops.joback_tc(tb, sum)` | tb, sum | numeric array (broadcast shape) |
| `rm_chemprops_joback_tm`, `rm_chemprops_joback_tm_f32` | `ricemath.chemprops.joback_tm(sum)` | sum | numeric array (broadcast shape) |
| `rm_chemprops_joback_vc`, `rm_chemprops_joback_vc_f32` | `ricemath.chemprops.joback_vc(sum)` | sum | numeric array (broadcast shape) |
| `rm_chemprops_joback_viscosity`, `rm_chemprops_joback_viscosity_f32` | `ricemath.chemprops.joback_viscosity(mw, sums, t)` | mw, sums[2], t | numeric array (broadcast shape) |
| `rm_chemprops_lee_kesler_acentric`, `rm_chemprops_lee_kesler_acentric_f32` | `ricemath.chemprops.lee_kesler_acentric(tc, pc, tb)` | tc, pc, tb | numeric array (broadcast shape) |
| `rm_chemprops_lee_kesler_pressure`, `rm_chemprops_lee_kesler_pressure_f32` | `ricemath.chemprops.lee_kesler_pressure(tc, pc, omega, t)` | tc, pc, omega, t | numeric array (broadcast shape) |
| `rm_chemprops_letsou_stiel_viscosity`, `rm_chemprops_letsou_stiel_viscosity_f32` | `ricemath.chemprops.letsou_stiel_viscosity(tc, pc, omega, mw, t)` | tc, pc, omega, mw, t | numeric array (broadcast shape) |
| `rm_chemprops_lydersen_pc`, `rm_chemprops_lydersen_pc_f32` | `ricemath.chemprops.lydersen_pc(mw, sum)` | mw, sum | numeric array (broadcast shape) |
| `rm_chemprops_lydersen_tc`, `rm_chemprops_lydersen_tc_f32` | `ricemath.chemprops.lydersen_tc(tb, sum)` | tb, sum | numeric array (broadcast shape) |
| `rm_chemprops_lydersen_vc`, `rm_chemprops_lydersen_vc_f32` | `ricemath.chemprops.lydersen_vc(sum)` | sum | numeric array (broadcast shape) |
| `rm_chemprops_nasa7_cp_r`, `rm_chemprops_nasa7_cp_r_f32` | `ricemath.chemprops.nasa7_cp_r(a, t)` | a[7], t | numeric array (broadcast shape) |
| `rm_chemprops_nasa7_h_rt`, `rm_chemprops_nasa7_h_rt_f32` | `ricemath.chemprops.nasa7_h_rt(a, t)` | a[7], t | numeric array (broadcast shape) |
| `rm_chemprops_nasa7_s_r`, `rm_chemprops_nasa7_s_r_f32` | `ricemath.chemprops.nasa7_s_r(a, t)` | a[7], t | numeric array (broadcast shape) |
| `rm_chemprops_nasa9_cp_r`, `rm_chemprops_nasa9_cp_r_f32` | `ricemath.chemprops.nasa9_cp_r(a, t)` | a[9], t | numeric array (broadcast shape) |
| `rm_chemprops_nasa9_h_rt`, `rm_chemprops_nasa9_h_rt_f32` | `ricemath.chemprops.nasa9_h_rt(a, t)` | a[9], t | numeric array (broadcast shape) |
| `rm_chemprops_nasa9_s_r`, `rm_chemprops_nasa9_s_r_f32` | `ricemath.chemprops.nasa9_s_r(a, t)` | a[9], t | numeric array (broadcast shape) |
| `rm_chemprops_parse_record` | `ricemath.chemprops.parse_record(line)` | line | struct: `present`, `form`, `count`, `tmin`, `tmax`, `coefficients` |
| `rm_chemprops_pitzer_enthalpy`, `rm_chemprops_pitzer_enthalpy_f32` | `ricemath.chemprops.pitzer_enthalpy(tc, omega, t)` | tc, omega, t | numeric array (broadcast shape) |
| `rm_chemprops_rackett_volume`, `rm_chemprops_rackett_volume_f32` | `ricemath.chemprops.rackett_volume(tc, pc, zra, t)` | tc, pc, zra, t | numeric array (broadcast shape) |
| `rm_chemprops_rackett_volume_ref`, `rm_chemprops_rackett_volume_ref_f32` | `ricemath.chemprops.rackett_volume_ref(tc, zra, t_ref, v_ref, t)` | tc, zra, t_ref, v_ref, t | numeric array (broadcast shape) |
| `rm_chemprops_record_eval`, `rm_chemprops_record_eval_f32` | `ricemath.chemprops.record_eval(record, t)` | record, t | numeric scalar |
| `rm_chemprops_riedel_enthalpy`, `rm_chemprops_riedel_enthalpy_f32` | `ricemath.chemprops.riedel_enthalpy(tc, pc, tb)` | tc, pc, tb | numeric array (broadcast shape) |
| `rm_chemprops_sato_riedel_conductivity`, `rm_chemprops_sato_riedel_conductivity_f32` | `ricemath.chemprops.sato_riedel_conductivity(tc, tb, mw, t)` | tc, tb, mw, t | numeric array (broadcast shape) |
| `rm_chemprops_shomate_cp`, `rm_chemprops_shomate_cp_f32` | `ricemath.chemprops.shomate_cp(c, t)` | c[8], t | numeric array (broadcast shape) |
| `rm_chemprops_shomate_enthalpy`, `rm_chemprops_shomate_enthalpy_f32` | `ricemath.chemprops.shomate_enthalpy(c, t)` | c[8], t | numeric array (broadcast shape) |
| `rm_chemprops_shomate_entropy`, `rm_chemprops_shomate_entropy_f32` | `ricemath.chemprops.shomate_entropy(c, t)` | c[8], t | numeric array (broadcast shape) |
| `rm_chemprops_version` | `ricemath.chemprops.version()` | none | char version string |
| `rm_chemprops_wagner36_pressure`, `rm_chemprops_wagner36_pressure_f32` | `ricemath.chemprops.wagner36_pressure(coef, tc, pc, t)` | coef[4], tc, pc, t | numeric array (broadcast shape) |
| `rm_chemprops_wagner_pressure`, `rm_chemprops_wagner_pressure_f32` | `ricemath.chemprops.wagner_pressure(coef, tc, pc, t)` | coef[4], tc, pc, t | numeric array (broadcast shape) |
| `rm_chemprops_watson_enthalpy`, `rm_chemprops_watson_enthalpy_f32` | `ricemath.chemprops.watson_enthalpy(tc, t_ref, h_ref, n, t)` | tc, t_ref, h_ref, n, t | numeric array (broadcast shape) |

`parse_record` returns a numeric struct without name, InChIKey or CID text. Blank/comment records have `present = 0` and cannot be
evaluated. `form` is the C identifier, `count` the active coefficient count, `tmin`/`tmax` the inclusive bounds, and
`coefficients` an eight-element double row vector padded with zeros. `record_eval` selects precision from its temperature.

Every wrapper supports these two forms:

```matlab
out = ricemath.chemprops.dippr_100([2 0.5 0 0 0], 300);
[out, err] = ricemath.chemprops.dippr_100([2 0.5 0 0 0], 300);
```

On success `err` is `[]`. A C failure throws in the one-output form, using identifier `ricemath:chemprops:<kind_name>`:
`invalid_input`, `no_value`, `null_pointer`, `panic`, `unknown_error` or `unknown`. With two outputs it returns `out = []` and an
error struct; broadcasting returns no partial results. Fields are `status`, `kind_name`, `message`, `code`, `set`, `field`, and
`reason`. Presence bits in `set` add `expected`, `found`, `index` (uint64), `expected_value` and `found_value` (double); see [C
error details](c-api.md#codes-and-details). `message` preserves the Rust error text; each call owns its detail. The gateway uses
`rm_chemprops_error_kind_name`; it and `rm_chemprops_error_kind` have no public wrapper.

Malformed arguments throw with either output form: the same identifier prefix with `bad_argument`, `bad_argument_count`,
`bad_call` or `unknown_function`. Examples include wrong coefficient lengths, incompatible shapes and unsupported types. `version`
returns a char string and empty error; `is_inchikey` returns a logical scalar.

## Bits

The MEX returns the Rust core's result bits. Both precisions compute in f64 through `libm`; single inputs round before the call
and the result rounds once to f32. Replay checks both precisions, bits, status codes and detail fields for every generated fixture
row against native Rust results. Invented inputs measure equation evaluation, not physical accuracy.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the checkout; success ends with `GATE GREEN`. The gate checks generated files with `python3 -I
tools/matlab/gen_mex.py --check`, runs `mh_style --single matlab`, `mh_lint --single matlab` and `mh_metric --single --ci matlab`,
then checks the gateway C with GCC warnings and analyzer, clang-tidy and cppcheck. Do not edit `matlab/generated/` by hand. MATLAB
lint exceptions use only `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

To run the Octave tests after building the gateway:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-chem-props-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_CHEM_PROPS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` runs every `test_*.m` file's `%!test` blocks in under one minute. `test_docs.m` checks the script,
output and every `--list` name; its mutation test checks that an edited output line fails with the line number. `test_pkg.m`
builds and installs in a child Octave process with a temporary prefix and package list, removes checkout paths, checks installed
locations and a calculation, then uninstalls and removes temporary folders with `onCleanup`. The user's package list is unchanged.

## Example

Run `matlab/examples/example.m` with the binding on your path. Four calls cover vapor, DIPPR, Joback (single) and transport; the
last uses the two-output error form. Output uses `%.12g`.

```matlab
% Invented coefficients and contributions, not property data.
% Copyright (c) 2026 Kevin J. Rice
pressure = ricemath.chemprops.antoine_pressure(4.5, 1500, -60, 400);
fprintf('Antoine pressure: %.12g\n', pressure);
cp = ricemath.chemprops.dippr_100([2 0.5 0 0 0], 300);
fprintf('DIPPR heat capacity: %.12g\n', cp);
tb = ricemath.chemprops.joback_tb(single(25));
fprintf('Joback boiling temperature: %.12g\n', tb);
conductivity = ricemath.chemprops.eucken_conductivity(30, 20, 1e-5);
fprintf('Eucken conductivity: %.12g\n', conductivity);
[unused, err] = ricemath.chemprops.antoine_pressure(1, 2, 3, -4);
fprintf('Error: %.12g %s (%s)\n', err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
Antoine pressure: 1.22527985738
DIPPR heat capacity: 152
Joback boiling temperature: 223
Eucken conductivity: 0.0129025136303
Error: 1025 invalid_input (t)
```
