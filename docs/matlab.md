# ricemath-chem-props, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-chem-props/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-chem-props/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-chem-props/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#vb)

This library works out the properties of one pure chemical, such as how hard it pushes out of a liquid or how much heat it takes to warm it.
A process engineer needs these numbers to size a pump, a boiler or a distillation column.
A student needs them to check a hand calculation.
The library does not hold a table of chemicals. You bring your own numbers for the chemical, and the library does the maths.
For example, you know the three Antoine numbers of a liquid and its temperature. You call `antoine_pressure`, and it tells you the pressure of the vapor above the liquid at that temperature.
The library has the same functions in many languages, and the answers are the same.

This page covers the MATLAB and Octave package `ricemath.chemprops`. It calls the Rust core through the C library and one MEX gateway (a compiled file that MATLAB and Octave load). The package holds no property data. You give all coefficients and group contributions. The examples use invented numbers.

## Install

The package is in this repository only. It is not on File Exchange, in an Octave package list or in any other registry. Build it from a checkout. You need these tools:

- Rust and `cargo`, to build the C library.
- A C compiler that your MATLAB (`mex`) or Octave (`mkoctfile`) supports.
- Octave 8.0.0 or newer, or MATLAB R2018a or newer. The gate (the test run of this repository) runs Octave only. It does not run MATLAB.
- Linux. Build the Rust static library for the same platform as your MATLAB or Octave. Build again for each Octave ABI (binary interface) and each platform.

The import line for Octave is `pkg load ricemath-chemprops`. For MATLAB, call `addpath` as shown below. Then call every function as `ricemath.chemprops.name(...)`.

### Build with Octave

Run these commands from the repository root, then the Octave commands from the same directory:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-chem-props-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_chem_props_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_chemprops_mex.mex
```

```matlab
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'), fullfile(pwd, 'matlab', 'pkg'));
archive = build_pkg(tempname(), fullfile(pwd, 'target', 'matlab', 'ricemath_chemprops_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-chemprops');
```

`build_pkg(out_dir, mex_file)` stages the helper, namespace, gateway binary/source, DESCRIPTION, both licences and an INDEX from `tools/matlab/gen_mex.py --list`. It
returns `ricemath-chemprops-<version>.tar.gz`, removes staging files, and requires output outside the checkout. Requires Python 3 and Octave >= 8.0.0; installation
downloads nothing. Rebuild for each Octave ABI/platform. Use checkout paths or the installed package. In fresh sessions use `pkg load ricemath-chemprops`; remove it with
`pkg uninstall -local ricemath-chemprops`.

### Build with MATLAB

First build the C static library as above, then in MATLAB on Linux:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_chem_props_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_chemprops_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

Use MATLAB's supported compiler and a Rust static library built for the same platform. MATLAB uses these paths rather than the Octave tarball. The gate has no MATLAB licence and does not run MATLAB.

## Quick start

The first program gets four results and then shows an error. It is the file `matlab/examples/example.m`. Run it with the binding on your path. It prints with `%.12g`, that is, up to 12 significant digits.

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

The second program catches an error and prints its identifier:

```matlab
try
    ricemath.chemprops.antoine_pressure(1, 2, 3, -4);
catch caught
    disp(caught.identifier);
end
```

<!-- output -->
```text
ricemath:chemprops:invalid_input
```

## Functions

Call `ricemath.chemprops.name(arguments)`. `help ricemath.chemprops.name` shows the inputs in your session.

- Numeric inputs are real `double` or `single` arrays.
- A scalar broadcasts against an array. Two arrays must have the same shape. The call does not expand differently shaped arrays.
- A coefficient vector is a fixed vector. All elements share it.
- `group_sum` takes two vectors of equal length (empty is allowed) and returns a scalar.
- Text inputs are char row vectors. MATLAB strings (double quotes) are not accepted.
- `record_eval` takes a scalar temperature. That temperature selects the precision.
- The units are K, Pa, m³/mol, g/mol, J/mol, J/(mol K), Pa s and W/(m K). Antoine and DIPPR functions use the unit of your coefficients. NASA ratios have no unit. Shomate enthalpy is in kJ/mol.
- For more on units and error codes, see the [C API](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) and the [specifications](https://github.com/ricemath/ricemath-chem-props/blob/main/spec/).

| Function | Call | Result | C export |
|---|---|---|---|
| [`acentric_factor`](#acentric_factor) | `ricemath.chemprops.acentric_factor(pc, psat)` | numeric array (broadcast shape) | `rm_chemprops_acentric_factor` |
| [`ambrose_walton_pressure`](#ambrose_walton_pressure) | `ricemath.chemprops.ambrose_walton_pressure(tc, pc, omega, t)` | numeric array (broadcast shape) | `rm_chemprops_ambrose_walton_pressure` |
| [`antoine_pressure`](#antoine_pressure) | `ricemath.chemprops.antoine_pressure(a, b, c, t)` | numeric array (broadcast shape) | `rm_chemprops_antoine_pressure` |
| [`antoine_temperature`](#antoine_temperature) | `ricemath.chemprops.antoine_temperature(a, b, c, p)` | numeric array (broadcast shape) | `rm_chemprops_antoine_temperature` |
| [`cg_omega`](#cg_omega) | `ricemath.chemprops.cg_omega(sum)` | numeric array (broadcast shape) | `rm_chemprops_cg_omega` |
| [`cg_pc`](#cg_pc) | `ricemath.chemprops.cg_pc(sum)` | numeric array (broadcast shape) | `rm_chemprops_cg_pc` |
| [`cg_tb`](#cg_tb) | `ricemath.chemprops.cg_tb(sum)` | numeric array (broadcast shape) | `rm_chemprops_cg_tb` |
| [`cg_tc`](#cg_tc) | `ricemath.chemprops.cg_tc(sum)` | numeric array (broadcast shape) | `rm_chemprops_cg_tc` |
| [`cg_tm`](#cg_tm) | `ricemath.chemprops.cg_tm(sum)` | numeric array (broadcast shape) | `rm_chemprops_cg_tm` |
| [`cg_vc`](#cg_vc) | `ricemath.chemprops.cg_vc(sum)` | numeric array (broadcast shape) | `rm_chemprops_cg_vc` |
| [`chapman_enskog_viscosity`](#chapman_enskog_viscosity) | `ricemath.chemprops.chapman_enskog_viscosity(mw, sigma, eps_k, t)` | numeric array (broadcast shape) | `rm_chemprops_chapman_enskog_viscosity` |
| [`chen_enthalpy`](#chen_enthalpy) | `ricemath.chemprops.chen_enthalpy(tc, pc, tb)` | numeric array (broadcast shape) | `rm_chemprops_chen_enthalpy` |
| [`costald_volume`](#costald_volume) | `ricemath.chemprops.costald_volume(tc, v_star, omega, t)` | numeric array (broadcast shape) | `rm_chemprops_costald_volume` |
| [`dippr_100`](#dippr_100) | `ricemath.chemprops.dippr_100(c, t)` | numeric array (broadcast shape) | `rm_chemprops_dippr_100` |
| [`dippr_101`](#dippr_101) | `ricemath.chemprops.dippr_101(c, t)` | numeric array (broadcast shape) | `rm_chemprops_dippr_101` |
| [`dippr_102`](#dippr_102) | `ricemath.chemprops.dippr_102(c, t)` | numeric array (broadcast shape) | `rm_chemprops_dippr_102` |
| [`dippr_104`](#dippr_104) | `ricemath.chemprops.dippr_104(c, t)` | numeric array (broadcast shape) | `rm_chemprops_dippr_104` |
| [`dippr_105`](#dippr_105) | `ricemath.chemprops.dippr_105(c, t)` | numeric array (broadcast shape) | `rm_chemprops_dippr_105` |
| [`dippr_106`](#dippr_106) | `ricemath.chemprops.dippr_106(c, tc, t)` | numeric array (broadcast shape) | `rm_chemprops_dippr_106` |
| [`dippr_107`](#dippr_107) | `ricemath.chemprops.dippr_107(c, t)` | numeric array (broadcast shape) | `rm_chemprops_dippr_107` |
| [`eucken_conductivity`](#eucken_conductivity) | `ricemath.chemprops.eucken_conductivity(mw, cv, eta)` | numeric array (broadcast shape) | `rm_chemprops_eucken_conductivity` |
| [`eucken_modified_conductivity`](#eucken_modified_conductivity) | `ricemath.chemprops.eucken_modified_conductivity(mw, cv, eta)` | numeric array (broadcast shape) | `rm_chemprops_eucken_modified_conductivity` |
| [`group_sum`](#group_sum) | `ricemath.chemprops.group_sum(counts, values)` | numeric scalar | `rm_chemprops_group_sum` |
| [`is_inchikey`](#is_inchikey) | `ricemath.chemprops.is_inchikey(key)` | logical scalar (format check, not check digit) | `rm_chemprops_is_inchikey` |
| [`joback_cp`](#joback_cp) | `ricemath.chemprops.joback_cp(sums, t)` | numeric array (broadcast shape) | `rm_chemprops_joback_cp` |
| [`joback_gf`](#joback_gf) | `ricemath.chemprops.joback_gf(sum)` | numeric array (broadcast shape) | `rm_chemprops_joback_gf` |
| [`joback_hf`](#joback_hf) | `ricemath.chemprops.joback_hf(sum)` | numeric array (broadcast shape) | `rm_chemprops_joback_hf` |
| [`joback_hfus`](#joback_hfus) | `ricemath.chemprops.joback_hfus(sum)` | numeric array (broadcast shape) | `rm_chemprops_joback_hfus` |
| [`joback_hvap`](#joback_hvap) | `ricemath.chemprops.joback_hvap(sum)` | numeric array (broadcast shape) | `rm_chemprops_joback_hvap` |
| [`joback_pc`](#joback_pc) | `ricemath.chemprops.joback_pc(atoms, sum)` | numeric array (broadcast shape) | `rm_chemprops_joback_pc` |
| [`joback_tb`](#joback_tb) | `ricemath.chemprops.joback_tb(sum)` | numeric array (broadcast shape) | `rm_chemprops_joback_tb` |
| [`joback_tc`](#joback_tc) | `ricemath.chemprops.joback_tc(tb, sum)` | numeric array (broadcast shape) | `rm_chemprops_joback_tc` |
| [`joback_tm`](#joback_tm) | `ricemath.chemprops.joback_tm(sum)` | numeric array (broadcast shape) | `rm_chemprops_joback_tm` |
| [`joback_vc`](#joback_vc) | `ricemath.chemprops.joback_vc(sum)` | numeric array (broadcast shape) | `rm_chemprops_joback_vc` |
| [`joback_viscosity`](#joback_viscosity) | `ricemath.chemprops.joback_viscosity(mw, sums, t)` | numeric array (broadcast shape) | `rm_chemprops_joback_viscosity` |
| [`lee_kesler_acentric`](#lee_kesler_acentric) | `ricemath.chemprops.lee_kesler_acentric(tc, pc, tb)` | numeric array (broadcast shape) | `rm_chemprops_lee_kesler_acentric` |
| [`lee_kesler_pressure`](#lee_kesler_pressure) | `ricemath.chemprops.lee_kesler_pressure(tc, pc, omega, t)` | numeric array (broadcast shape) | `rm_chemprops_lee_kesler_pressure` |
| [`letsou_stiel_viscosity`](#letsou_stiel_viscosity) | `ricemath.chemprops.letsou_stiel_viscosity(tc, pc, omega, mw, t)` | numeric array (broadcast shape) | `rm_chemprops_letsou_stiel_viscosity` |
| [`lydersen_pc`](#lydersen_pc) | `ricemath.chemprops.lydersen_pc(mw, sum)` | numeric array (broadcast shape) | `rm_chemprops_lydersen_pc` |
| [`lydersen_tc`](#lydersen_tc) | `ricemath.chemprops.lydersen_tc(tb, sum)` | numeric array (broadcast shape) | `rm_chemprops_lydersen_tc` |
| [`lydersen_vc`](#lydersen_vc) | `ricemath.chemprops.lydersen_vc(sum)` | numeric array (broadcast shape) | `rm_chemprops_lydersen_vc` |
| [`nasa7_cp_r`](#nasa7_cp_r) | `ricemath.chemprops.nasa7_cp_r(a, t)` | numeric array (broadcast shape) | `rm_chemprops_nasa7_cp_r` |
| [`nasa7_h_rt`](#nasa7_h_rt) | `ricemath.chemprops.nasa7_h_rt(a, t)` | numeric array (broadcast shape) | `rm_chemprops_nasa7_h_rt` |
| [`nasa7_s_r`](#nasa7_s_r) | `ricemath.chemprops.nasa7_s_r(a, t)` | numeric array (broadcast shape) | `rm_chemprops_nasa7_s_r` |
| [`nasa9_cp_r`](#nasa9_cp_r) | `ricemath.chemprops.nasa9_cp_r(a, t)` | numeric array (broadcast shape) | `rm_chemprops_nasa9_cp_r` |
| [`nasa9_h_rt`](#nasa9_h_rt) | `ricemath.chemprops.nasa9_h_rt(a, t)` | numeric array (broadcast shape) | `rm_chemprops_nasa9_h_rt` |
| [`nasa9_s_r`](#nasa9_s_r) | `ricemath.chemprops.nasa9_s_r(a, t)` | numeric array (broadcast shape) | `rm_chemprops_nasa9_s_r` |
| [`parse_record`](#parse_record) | `ricemath.chemprops.parse_record(line)` | struct: `present`, `form`, `count`, `tmin`, `tmax`, `coefficients` | `rm_chemprops_parse_record` |
| [`pitzer_enthalpy`](#pitzer_enthalpy) | `ricemath.chemprops.pitzer_enthalpy(tc, omega, t)` | numeric array (broadcast shape) | `rm_chemprops_pitzer_enthalpy` |
| [`rackett_volume`](#rackett_volume) | `ricemath.chemprops.rackett_volume(tc, pc, zra, t)` | numeric array (broadcast shape) | `rm_chemprops_rackett_volume` |
| [`rackett_volume_ref`](#rackett_volume_ref) | `ricemath.chemprops.rackett_volume_ref(tc, zra, t_ref, v_ref, t)` | numeric array (broadcast shape) | `rm_chemprops_rackett_volume_ref` |
| [`record_eval`](#record_eval) | `ricemath.chemprops.record_eval(record, t)` | numeric scalar | `rm_chemprops_record_eval` |
| [`riedel_enthalpy`](#riedel_enthalpy) | `ricemath.chemprops.riedel_enthalpy(tc, pc, tb)` | numeric array (broadcast shape) | `rm_chemprops_riedel_enthalpy` |
| [`sato_riedel_conductivity`](#sato_riedel_conductivity) | `ricemath.chemprops.sato_riedel_conductivity(tc, tb, mw, t)` | numeric array (broadcast shape) | `rm_chemprops_sato_riedel_conductivity` |
| [`shomate_cp`](#shomate_cp) | `ricemath.chemprops.shomate_cp(c, t)` | numeric array (broadcast shape) | `rm_chemprops_shomate_cp` |
| [`shomate_enthalpy`](#shomate_enthalpy) | `ricemath.chemprops.shomate_enthalpy(c, t)` | numeric array (broadcast shape) | `rm_chemprops_shomate_enthalpy` |
| [`shomate_entropy`](#shomate_entropy) | `ricemath.chemprops.shomate_entropy(c, t)` | numeric array (broadcast shape) | `rm_chemprops_shomate_entropy` |
| [`version`](#version) | `ricemath.chemprops.version()` | char version string | `rm_chemprops_version` |
| [`wagner36_pressure`](#wagner36_pressure) | `ricemath.chemprops.wagner36_pressure(coef, tc, pc, t)` | numeric array (broadcast shape) | `rm_chemprops_wagner36_pressure` |
| [`wagner_pressure`](#wagner_pressure) | `ricemath.chemprops.wagner_pressure(coef, tc, pc, t)` | numeric array (broadcast shape) | `rm_chemprops_wagner_pressure` |
| [`watson_enthalpy`](#watson_enthalpy) | `ricemath.chemprops.watson_enthalpy(tc, t_ref, h_ref, n, t)` | numeric array (broadcast shape) | `rm_chemprops_watson_enthalpy` |

`parse_record` returns a numeric struct. It has no name, InChIKey or CID text. A blank or comment line gives `present = 0`, and you cannot evaluate it. `form` is the C identifier of the form. `count` is the number of active coefficients. `tmin` and `tmax` are the inclusive bounds.

### `acentric_factor`

- **In plain words:** Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature.
- **Call:** `ricemath.chemprops.acentric_factor(pc, psat)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pc` | `double` or `single`, scalar or array | unit of your source | critical pressure | above 0 |
| `psat` | `double` or `single`, scalar or array | unit of your source | vapor pressure at `t = 0.7 tc`, in the same unit as `pc` | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: none. The acentric factor. It has no unit.
- **Errors:** `pc` or `psat` is not finite or is 0 or less. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.acentric_factor(5000000, 1000000);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
-0.301029995664
```

- **Method:** The definition, `omega = -log10(psat / pc) - 1`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `ambrose_walton_pressure`

- **In plain words:** Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does.
- **Call:** `ricemath.chemprops.ambrose_walton_pressure(tc, pc, omega, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `double` or `single`, scalar or array | K | critical temperature in K | above 0 |
| `pc` | `double` or `single`, scalar or array | Pa | critical pressure in Pa | above 0 |
| `omega` | `double` or `single`, scalar or array | unit of your source | acentric factor | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0, not above `tc` |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: Pa. The vapor pressure in Pa.
- **Errors:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.ambrose_walton_pressure(500, 5000000, 0.3, 400);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
878621.638557
```

- **Method:** The Ambrose-Walton corresponding-states equation.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `antoine_pressure`

- **In plain words:** Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid.
- **Call:** `ricemath.chemprops.antoine_pressure(a, b, c, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single`, scalar or array | unit of your source | the Antoine numbers | finite; their unit follows your source |
| `b` | `double` or `single`, scalar or array | unit of your source | the Antoine numbers | finite; their unit follows your source |
| `c` | `double` or `single`, scalar or array | unit of your source | the Antoine numbers | finite; their unit follows your source |
| `t` | `double` or `single`, scalar or array | unit of your source | the temperature, in the unit of your numbers | finite, and `t + c` must be above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: unit of your source. The vapor pressure, in the pressure unit of your numbers.
- **Errors:** An input is not a finite number, `t + c` is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.antoine_pressure(4.5, 1500, -60, 400);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
1.22527985738
```

- **Method:** The base-10 Antoine equation, `log10(p) = a - b / (t + c)`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `antoine_temperature`

- **In plain words:** Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers.
- **Call:** `ricemath.chemprops.antoine_temperature(a, b, c, p)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single`, scalar or array | unit of your source | the Antoine numbers | finite |
| `b` | `double` or `single`, scalar or array | unit of your source | the Antoine numbers | finite |
| `c` | `double` or `single`, scalar or array | unit of your source | the Antoine numbers | finite |
| `p` | `double` or `single`, scalar or array | unit of your source | the pressure, in the unit of your numbers | finite, above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: unit of your source. The temperature, in the unit of your numbers.
- **Errors:** An input is not a finite number, `p` is 0 or less, or no temperature with `t + c` above 0 gives that pressure. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.antoine_temperature(9, 1500, -60, 101325);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
435.536699439
```

- **Method:** The Antoine equation solved for the temperature, `t = b / (a - log10(p)) - c`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `cg_omega`

- **In plain words:** Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `ricemath.chemprops.cg_omega(sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `double` or `single`, scalar or array | unit of your source | the group sum | finite, above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: none. The acentric factor. It has no unit.
- **Errors:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.cg_omega(10);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
2.33451871706
```

- **Method:** Constantinou-Gani: `0.4085 ln(sum + 1.1507)^(1 / 0.5050)`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `cg_pc`

- **In plain words:** Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `ricemath.chemprops.cg_pc(sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `double` or `single`, scalar or array | unit of your source | the group sum | finite |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: Pa. The critical pressure in Pa.
- **Errors:** `sum` is not finite, or the result is 0 or less or does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.cg_pc(10);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
138030.253345
```

- **Method:** Constantinou-Gani: `(1 / (sum + 0.10022)² + 1.3705) * 1e5`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `cg_tb`

- **In plain words:** Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `ricemath.chemprops.cg_tb(sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `double` or `single`, scalar or array | unit of your source | the group sum | finite, above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: K. The normal boiling point in K.
- **Errors:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.cg_tb(10);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
470.553987019
```

- **Method:** Constantinou-Gani: `204.359 ln(sum)`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `cg_tc`

- **In plain words:** Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `ricemath.chemprops.cg_tc(sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `double` or `single`, scalar or array | unit of your source | the group sum | finite, above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: K. The critical temperature in K.
- **Errors:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.cg_tc(10);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
417.062632724
```

- **Method:** Constantinou-Gani: `181.128 ln(sum)`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `cg_tm`

- **In plain words:** Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `ricemath.chemprops.cg_tm(sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `double` or `single`, scalar or array | unit of your source | the group sum | finite, above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: K. The melting point in K.
- **Errors:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.cg_tm(10);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
235.84227815
```

- **Method:** Constantinou-Gani: `102.425 ln(sum)`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `cg_vc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method.
- **Call:** `ricemath.chemprops.cg_vc(sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `double` or `single`, scalar or array | unit of your source | the group sum | finite |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: m³/mol. The critical volume in m³/mol.
- **Errors:** `sum` is not finite, or the result is 0 or less or does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.cg_vc(10);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
0.00999565
```

- **Method:** Constantinou-Gani: `(sum - 0.00435) * 1e-3`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `chapman_enskog_viscosity`

- **In plain words:** Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule.
- **Call:** `ricemath.chemprops.chapman_enskog_viscosity(mw, sigma, eps_k, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `double` or `single`, scalar or array | g/mol | molar mass in g/mol | above 0 |
| `sigma` | `double` or `single`, scalar or array | unit of your source | molecule diameter in angstrom | above 0 |
| `eps_k` | `double` or `single`, scalar or array | K | energy ratio ε/k in K | above 0 |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: Pa s. The viscosity in Pa s.
- **Errors:** An input is not finite, an input is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.chapman_enskog_viscosity(30, 4, 300, 400);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
1.32053474107e-05
```

- **Method:** The Chapman-Enskog equation with the collision integral of Neufeld.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `chen_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does.
- **Call:** `ricemath.chemprops.chen_enthalpy(tc, pc, tb)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `double` or `single`, scalar or array | K | critical temperature in K | above 0 |
| `pc` | `double` or `single`, scalar or array | Pa | critical pressure in Pa | above 0 |
| `tb` | `double` or `single`, scalar or array | K | normal boiling point in K | above 0, below `tc` |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: J/mol. The enthalpy of vaporization at `tb` in J/mol.
- **Errors:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.chen_enthalpy(500, 5000000, 350);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
38615.7018848
```

- **Method:** The Chen equation.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `costald_volume`

- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor.
- **Call:** `ricemath.chemprops.costald_volume(tc, v_star, omega, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `double` or `single`, scalar or array | K | critical temperature in K | above 0 |
| `v_star` | `double` or `single`, scalar or array | m³/mol | the characteristic volume in m³/mol | above 0 |
| `omega` | `double` or `single`, scalar or array | unit of your source | acentric factor | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K. The ratio `t / tc` must be from 0.25 to 0.95 | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: m³/mol. The molar volume in m³/mol.
- **Errors:** An input is not finite, `tc`, `v_star` or `t` is 0 or less, `t / tc` is outside 0.25 to 0.95, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.costald_volume(500, 0.0001, 0.3, 300);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
3.59682570428e-05
```

- **Method:** The COSTALD equation of Hankinson and Thomson.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `dippr_100`

- **In plain words:** Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature.
- **Call:** `ricemath.chemprops.dippr_100(c, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` or `single` vector with 5 elements | unit of your source | five coefficients `[A, B, C, D, E]` | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: unit of your source. The property, in the unit of your coefficients.
- **Errors:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.dippr_100([2 0.5 0 0 0], 300);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
152
```

- **Method:** DIPPR form 100, `A + B t + C t² + D t³ + E t⁴`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `dippr_101`

- **In plain words:** Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid.
- **Call:** `ricemath.chemprops.dippr_101(c, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` or `single` vector with 5 elements | unit of your source | five coefficients `[A, B, C, D, E]` | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: unit of your source. The property, in the unit of your coefficients. It is always above 0.
- **Errors:** A coefficient or `t` is not finite, `t` is 0 or less, or the result is 0 or less or does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.dippr_101([50 -3000 -5 1e-5 2], 300);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
238252.812606
```

- **Method:** DIPPR form 101, `exp(A + B / t + C ln t + D t^E)`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `dippr_102`

- **In plain words:** Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature.
- **Call:** `ricemath.chemprops.dippr_102(c, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` or `single` vector with 4 elements | unit of your source | four coefficients `[A, B, C, D]` | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: unit of your source. The property, in the unit of your coefficients.
- **Errors:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.dippr_102([1e-6 0.5 100 0], 300);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
1.29903810568e-05
```

- **Method:** DIPPR form 102, `A t^B / (1 + C / t + D / t²)`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `dippr_104`

- **In plain words:** Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas.
- **Call:** `ricemath.chemprops.dippr_104(c, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` or `single` vector with 5 elements | unit of your source | five coefficients `[A, B, C, D, E]` | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: unit of your source. The property, in the unit of your coefficients.
- **Errors:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.dippr_104([0.1 1 -100 100000 -10000000], 300);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
0.10332962963
```

- **Method:** DIPPR form 104, `A + B / t + C / t³ + D / t⁸ + E / t⁹`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `dippr_105`

- **In plain words:** Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit.
- **Call:** `ricemath.chemprops.dippr_105(c, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` or `single` vector with 4 elements | unit of your source | four coefficients `[A, B, C, D]` | finite; `B` and `C` above 0 |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0, not above `C` |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: unit of your source. The property, in the unit of your coefficients.
- **Errors:** A coefficient or `t` is not finite, `B` or `C` is 0 or less, `t` is 0 or less or above `C`, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.dippr_105([1000 0.25 500 0.28], 300);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
11691.7174734
```

- **Method:** DIPPR form 105, `A / B^(1 + (1 - t / C)^D)`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `dippr_106`

- **In plain words:** Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension.
- **Call:** `ricemath.chemprops.dippr_106(c, tc, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` or `single` vector with 5 elements | unit of your source | five coefficients `[A, B, C, D, E]` | finite |
| `tc` | `double` or `single`, scalar or array | K | critical temperature in K | finite, above 0 |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0, not above `tc` |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: unit of your source. The property, in the unit of your coefficients.
- **Errors:** A coefficient, `tc` or `t` is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.dippr_106([50000 0.3 0 0 0], 500, 400);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
30851.693136
```

- **Method:** DIPPR form 106, `A (1 - tr)^(B + C tr + D tr² + E tr³)` with `tr = t / tc`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `dippr_107`

- **In plain words:** Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form.
- **Call:** `ricemath.chemprops.dippr_107(c, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` or `single` vector with 5 elements | unit of your source | five coefficients `[A, B, C, D, E]` | finite; `C` and `E` above 0 |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: unit of your source. The property, in the unit of your coefficients.
- **Errors:** A coefficient or `t` is not finite, `C` or `E` is 0 or less, `t` is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.dippr_107([30000 100000 1500 50000 700], 300);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
40503.5836364
```

- **Method:** DIPPR form 107, with a `sinh` term and a `cosh` term.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `eucken_conductivity`

- **In plain words:** Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity.
- **Call:** `ricemath.chemprops.eucken_conductivity(mw, cv, eta)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `double` or `single`, scalar or array | g/mol | molar mass in g/mol | above 0 |
| `cv` | `double` or `single`, scalar or array | J/(mol K) | heat capacity at constant volume in J/ | mol K; above 0 |
| `eta` | `double` or `single`, scalar or array | Pa s | viscosity in Pa s | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: W/(m K). The thermal conductivity in W/(m K).
- **Errors:** An input is not finite, an input is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.eucken_conductivity(30, 20, 1e-5);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
0.0129025136303
```

- **Method:** The Eucken relation, `k = eta (cv + 2.25 R) / M`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `eucken_modified_conductivity`

- **In plain words:** Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom.
- **Call:** `ricemath.chemprops.eucken_modified_conductivity(mw, cv, eta)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `double` or `single`, scalar or array | g/mol | molar mass in g/mol | above 0 |
| `cv` | `double` or `single`, scalar or array | J/(mol K) | heat capacity at constant volume in J/ | mol K; above 0 |
| `eta` | `double` or `single`, scalar or array | Pa s | viscosity in Pa s | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: W/(m K). The thermal conductivity in W/(m K).
- **Errors:** An input is not finite, an input is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.eucken_modified_conductivity(30, 20, 1e-5);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
0.0137055329447
```

- **Method:** The modified Eucken relation, `k = eta (1.32 cv + 1.77 R) / M`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `group_sum`

- **In plain words:** Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds.
- **Call:** `ricemath.chemprops.group_sum(counts, values)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `counts` | `double` or `single` vector (same length as the other vector; empty allowed) | unit of your source | how many groups of each kind | finite, not below 0; fractions are allowed |
| `values` | `double` or `single` vector (same length as the other vector; empty allowed) | unit of your source | the amount of each kind | finite; the same length as `counts` |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: unit of your source. The sum of each count times its amount. An empty list gives 0.
- **Errors:** A count is not finite or is below 0, the lists differ in length, a value is not finite, or the sum does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.group_sum([2 1 3], [10 20 5]);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
55
```

- **Method:** The sum of `counts[k] * values[k]`, added in order.

### `is_inchikey`

- **In plain words:** Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical.
- **Call:** `ricemath.chemprops.is_inchikey(key)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `key` | char row vector | unit of your source | the text to check | none beyond a finite number |

- **Result:** type: logical. A logical scalar. Unit: unit of your source. True when the text has the form of an InChIKey, false when it has not. It does not check that the chemical exists.
- **Errors:** It never fails. It gives false for a text of the wrong form. A wrong argument count or type throws `ricemath:chemprops:bad_argument_count` or `ricemath:chemprops:bad_argument`.
- **Example:** the second block is the real printed result.

```matlab
a = ricemath.chemprops.is_inchikey('ABCDEFGHIJKLMN-OPQRSTUVWX-Y');
b = ricemath.chemprops.is_inchikey('not a key');
fprintf('%d %d\n', a, b);
```

<!-- output -->
```text
1 0
```

- **Method:** The function checks the length and the character classes of the three parts of the key.

### `joback_cp`

- **In plain words:** Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule.
- **Call:** `ricemath.chemprops.joback_cp(sums, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sums` | `double` or `single` vector with 4 elements | unit of your source | four Joback group sums for the heat-capacity terms | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: J/(mol K). The heat capacity in J/(mol K).
- **Errors:** A sum or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.joback_cp([20 -0.1 0.0005 -1e-7], 300);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
27.742
```

- **Method:** Joback: a polynomial of the third degree in the temperature.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `joback_gf`

- **In plain words:** Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements.
- **Call:** `ricemath.chemprops.joback_gf(sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `double` or `single`, scalar or array | unit of your source | the Joback group sum for Gibbs energy | finite |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: J/mol. The Gibbs energy of formation in J/mol. It can be negative.
- **Errors:** `sum` is not finite, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.joback_gf(10);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
63880
```

- **Method:** Joback: `(53.88 + sum) * 1e3`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `joback_hf`

- **In plain words:** Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements.
- **Call:** `ricemath.chemprops.joback_hf(sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `double` or `single`, scalar or array | unit of your source | the Joback group sum for enthalpy of formation | finite |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: J/mol. The enthalpy of formation in J/mol. It can be negative.
- **Errors:** `sum` is not finite, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.joback_hf(10);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
78290
```

- **Method:** Joback: `(68.29 + sum) * 1e3`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `joback_hfus`

- **In plain words:** Estimates the heat that melts one mole of a solid at its melting point.
- **Call:** `ricemath.chemprops.joback_hfus(sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `double` or `single`, scalar or array | unit of your source | the Joback group sum for enthalpy of fusion | finite |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: J/mol. The enthalpy of fusion in J/mol.
- **Errors:** `sum` is not finite, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.joback_hfus(10);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
9120
```

- **Method:** Joback: `(-0.88 + sum) * 1e3`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `joback_hvap`

- **In plain words:** Estimates the heat that turns one mole of liquid into gas at the normal boiling point.
- **Call:** `ricemath.chemprops.joback_hvap(sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `double` or `single`, scalar or array | unit of your source | the Joback group sum for enthalpy of vaporization | finite |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: J/mol. The enthalpy of vaporization in J/mol.
- **Errors:** `sum` is not finite, or the result is below 0 or does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.joback_hvap(10);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
25300
```

- **Method:** Joback: `(15.30 + sum) * 1e3`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `joback_pc`

- **In plain words:** Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum.
- **Call:** `ricemath.chemprops.joback_pc(atoms, sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `atoms` | `double` or `single`, scalar or array | unit of your source | the number of atoms in the molecule | finite, above 0 |
| `sum` | `double` or `single`, scalar or array | unit of your source | the Joback group sum for critical pressure | finite |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: Pa. The critical pressure in Pa.
- **Errors:** `atoms` or `sum` is not finite, `atoms` is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.joback_pc(8, 0.5);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
765638.393887
```

- **Method:** Joback: `1e5 / (0.113 + 0.0032 atoms - sum)²`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `joback_tb`

- **In plain words:** Estimates the normal boiling point of a chemical from the groups in its molecule.
- **Call:** `ricemath.chemprops.joback_tb(sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `double` or `single`, scalar or array | unit of your source | the Joback group sum for boiling point | finite |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: K. The normal boiling point in K.
- **Errors:** `sum` is not finite, or the result is below 0 or does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.joback_tb(25);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
223
```

- **Method:** Joback: `198 + sum`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `joback_tc`

- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its group sum.
- **Call:** `ricemath.chemprops.joback_tc(tb, sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tb` | `double` or `single`, scalar or array | K | normal boiling point in K | above 0 |
| `sum` | `double` or `single`, scalar or array | unit of your source | the Joback group sum for critical temperature | finite |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: K. The critical temperature in K.
- **Errors:** `tb` or `sum` is not finite, `tb` is 0 or less, or the result is below 0 or does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.joback_tc(350, 0.3);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
446.71346522
```

- **Method:** Joback: `tb / (0.584 + 0.965 sum - sum²)`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `joback_tm`

- **In plain words:** Estimates the melting point of a chemical from the groups in its molecule.
- **Call:** `ricemath.chemprops.joback_tm(sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `double` or `single`, scalar or array | unit of your source | the Joback group sum for melting point | finite |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: K. The melting point in K.
- **Errors:** `sum` is not finite, or the result is below 0 or does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.joback_tm(10);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
132.5
```

- **Method:** Joback: `122.5 + sum`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `joback_vc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Call:** `ricemath.chemprops.joback_vc(sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `double` or `single`, scalar or array | unit of your source | the Joback group sum for critical volume | finite |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: m³/mol. The critical volume in m³/mol.
- **Errors:** `sum` is not finite, or the result is below 0 or does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.joback_vc(10);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
2.75e-05
```

- **Method:** Joback: `(17.5 + sum) * 1e-6`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `joback_viscosity`

- **In plain words:** Estimates the viscosity of a liquid at a given temperature from the groups in its molecule.
- **Call:** `ricemath.chemprops.joback_viscosity(mw, sums, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `double` or `single`, scalar or array | g/mol | molar mass in g/mol | above 0 |
| `sums` | `double` or `single` vector with 2 elements | unit of your source | two Joback group sums for viscosity | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: Pa s. The viscosity in Pa s.
- **Errors:** An input is not finite, `mw` or `t` is 0 or less, or the result is below 0 or does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.joback_viscosity(30, [500 -5], 300);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
1.99100845754e-06
```

- **Method:** Joback: `mw * exp((s0 - 597.82) / t + s1 - 11.202)`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `lee_kesler_acentric`

- **In plain words:** Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature.
- **Call:** `ricemath.chemprops.lee_kesler_acentric(tc, pc, tb)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `double` or `single`, scalar or array | K | critical temperature in K | above 0 |
| `pc` | `double` or `single`, scalar or array | Pa | critical pressure in Pa | above 0 |
| `tb` | `double` or `single`, scalar or array | K | normal boiling point in K | above 0, below `tc` |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: none. The acentric factor. It has no unit.
- **Errors:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.lee_kesler_acentric(500, 5000000, 350);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
0.693287576342
```

- **Method:** The Lee-Kesler equation solved for the acentric factor at the normal boiling point.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `lee_kesler_pressure`

- **In plain words:** Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers.
- **Call:** `ricemath.chemprops.lee_kesler_pressure(tc, pc, omega, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `double` or `single`, scalar or array | K | critical temperature in K | above 0 |
| `pc` | `double` or `single`, scalar or array | Pa | critical pressure in Pa | above 0 |
| `omega` | `double` or `single`, scalar or array | unit of your source | acentric factor | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0, not above `tc` |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: Pa. The vapor pressure in Pa.
- **Errors:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.lee_kesler_pressure(500, 5000000, 0.3, 400);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
884069.123019
```

- **Method:** The Lee-Kesler corresponding-states equation, with the reduced temperature and the acentric factor.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `letsou_stiel_viscosity`

- **In plain words:** Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor.
- **Call:** `ricemath.chemprops.letsou_stiel_viscosity(tc, pc, omega, mw, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `double` or `single`, scalar or array | K | critical temperature in K | above 0 |
| `pc` | `double` or `single`, scalar or array | Pa | critical pressure in Pa | above 0 |
| `omega` | `double` or `single`, scalar or array | unit of your source | acentric factor | finite |
| `mw` | `double` or `single`, scalar or array | g/mol | molar mass in g/mol | above 0 |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: Pa s. The viscosity in Pa s.
- **Errors:** An input is not finite, `tc`, `pc`, `mw` or `t` is 0 or less, or the result is 0 or less (the temperature is above the range of the method). The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.letsou_stiel_viscosity(500, 5000000, 0.3, 30, 400);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
9.86073273734e-05
```

- **Method:** The Letsou-Stiel correlation with the reduced temperature.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `lydersen_pc`

- **In plain words:** Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum.
- **Call:** `ricemath.chemprops.lydersen_pc(mw, sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `double` or `single`, scalar or array | g/mol | molar mass in g/mol | above 0 |
| `sum` | `double` or `single`, scalar or array | unit of your source | the Lydersen group sum | finite |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: Pa. The critical pressure in Pa.
- **Errors:** An input is not finite, `mw` is 0 or less, or the result is 0 or less or does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.lydersen_pc(30, 0.5);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
4308035.71429
```

- **Method:** Lydersen: `101325 mw / (0.34 + sum)²`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `lydersen_tc`

- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum.
- **Call:** `ricemath.chemprops.lydersen_tc(tb, sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tb` | `double` or `single`, scalar or array | K | normal boiling point in K | above 0 |
| `sum` | `double` or `single`, scalar or array | unit of your source | the Lydersen group sum | finite |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: K. The critical temperature in K.
- **Errors:** An input is not finite, `tb` is 0 or less, or the result is 0 or less or does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.lydersen_tc(350, 0.3);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
450.45045045
```

- **Method:** Lydersen: `tb / (0.567 + sum - sum²)`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `lydersen_vc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Call:** `ricemath.chemprops.lydersen_vc(sum)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `double` or `single`, scalar or array | unit of your source | the Lydersen group sum | finite |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: m³/mol. The critical volume in m³/mol.
- **Errors:** `sum` is not finite, or the result is 0 or less or does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.lydersen_vc(100);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
0.00014
```

- **Method:** Lydersen: `(40 + sum) * 1e-6`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `nasa7_cp_r`

- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range.
- **Call:** `ricemath.chemprops.nasa7_cp_r(a, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` vector with 7 elements | unit of your source | seven coefficients | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: none. `cp / R`. It has no unit.
- **Errors:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.nasa7_cp_r([3 0.001 0 0 0 -1000 5], 500);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
3.5
```

- **Method:** The NASA 7-term polynomial for heat capacity.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `nasa7_h_rt`

- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries.
- **Call:** `ricemath.chemprops.nasa7_h_rt(a, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` vector with 7 elements | unit of your source | seven coefficients | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: none. `h / (R t)`. It has no unit.
- **Errors:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.nasa7_h_rt([3 0.001 0 0 0 -1000 5], 500);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
1.25
```

- **Method:** The NASA 7-term polynomial for enthalpy.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `nasa7_s_r`

- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy.
- **Call:** `ricemath.chemprops.nasa7_s_r(a, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` vector with 7 elements | unit of your source | seven coefficients | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: none. `s / R`. It has no unit.
- **Errors:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.nasa7_s_r([3 0.001 0 0 0 -1000 5], 500);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
24.1438242953
```

- **Method:** The NASA 7-term polynomial for entropy.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `nasa9_cp_r`

- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Call:** `ricemath.chemprops.nasa9_cp_r(a, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` vector with 9 elements | unit of your source | nine coefficients | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: none. `cp / R`. It has no unit.
- **Errors:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.nasa9_cp_r([0 0 3 0.001 0 0 0 -1000 5], 500);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
3.5
```

- **Method:** The NASA 9-term polynomial for heat capacity.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `nasa9_h_rt`

- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers.
- **Call:** `ricemath.chemprops.nasa9_h_rt(a, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` vector with 9 elements | unit of your source | nine coefficients | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: none. `h / (R t)`. It has no unit.
- **Errors:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.nasa9_h_rt([0 0 3 0.001 0 0 0 -1000 5], 500);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
1.25
```

- **Method:** The NASA 9-term polynomial for enthalpy.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `nasa9_s_r`

- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Call:** `ricemath.chemprops.nasa9_s_r(a, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` vector with 9 elements | unit of your source | nine coefficients | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: none. `s / R`. It has no unit.
- **Errors:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.nasa9_s_r([0 0 3 0.001 0 0 0 -1000 5], 500);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
24.1438242953
```

- **Method:** The NASA 9-term polynomial for entropy.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `parse_record`

- **In plain words:** Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line.
- **Call:** `ricemath.chemprops.parse_record(line)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line` | char row vector | unit of your source | text with 8 fields separated by `;`: name, InChIKey, PubChem CID, property, form, `tmin`, `tmax` and the coefficients. InChIKey and CID may be empty | none beyond a finite number |

- **Result:** type: struct. A struct with the fields `present`, `form`, `count`, `tmin`, `tmax` and `coefficients` (an eight-element double row vector, padded with zeros). Unit: unit of your source. A record, or nothing for an empty line or a line that starts with `#`.
- **Errors:** The line has not 8 fields, the name, InChIKey or CID is not valid, the form is not known, `tmin` or `tmax` is not a valid number in order, or the count of the coefficients is wrong for the form or one of them is not a finite number. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
r = ricemath.chemprops.parse_record('example;;;cp;dippr100;200;400;2 0.5 0 0 0');
fprintf('%d %d %.12g %.12g %.12g\n', r.present, r.count, r.tmin, r.tmax, r.coefficients(2));
```

<!-- output -->
```text
1 5 200 400 0.5
```

- **Method:** The function splits the line, checks each field in order and keeps the coefficients in the record.

### `pitzer_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor.
- **Call:** `ricemath.chemprops.pitzer_enthalpy(tc, omega, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `double` or `single`, scalar or array | K | critical temperature in K | above 0 |
| `omega` | `double` or `single`, scalar or array | unit of your source | acentric factor | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0, not above `tc` |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: J/mol. The enthalpy of vaporization in J/mol.
- **Errors:** An input is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result is below 0. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.pitzer_enthalpy(500, 0.3, 400);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
23205.0849624
```

- **Method:** The Pitzer corresponding-states equation.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `rackett_volume`

- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid.
- **Call:** `ricemath.chemprops.rackett_volume(tc, pc, zra, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `double` or `single`, scalar or array | K | critical temperature in K | above 0 |
| `pc` | `double` or `single`, scalar or array | Pa | critical pressure in Pa | above 0 |
| `zra` | `double` or `single`, scalar or array | none | the Rackett factor | above 0, no unit |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0, not above `tc` |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: m³/mol. The molar volume in m³/mol.
- **Errors:** An input is not finite, one is 0 or less, `t` is above `tc`, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.rackett_volume(500, 5000000, 0.27, 400);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
9.82131271143e-05
```

- **Method:** The Spencer-Danner form of the Rackett equation.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `rackett_volume_ref`

- **In plain words:** Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature.
- **Call:** `ricemath.chemprops.rackett_volume_ref(tc, zra, t_ref, v_ref, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `double` or `single`, scalar or array | K | critical temperature in K | above 0 |
| `zra` | `double` or `single`, scalar or array | unit of your source | the Rackett factor | above 0 |
| `t_ref` | `double` or `single`, scalar or array | K | the known temperature in K | above 0, not above `tc` |
| `v_ref` | `double` or `single`, scalar or array | m³/mol | the volume at `t_ref` in m³/mol | above 0 |
| `t` | `double` or `single`, scalar or array | K | new temperature in K | above 0, not above `tc` |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: m³/mol. The molar volume at `t` in m³/mol.
- **Errors:** An input is not finite, one is 0 or less, `t_ref` or `t` is above `tc`, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.rackett_volume_ref(500, 0.27, 300, 0.0001, 350);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
0.000108276628556
```

- **Method:** The Rackett equation, scaled by the known volume at the reference temperature.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `record_eval`

- **In plain words:** Works out the property of a record at a temperature. It picks the right equation from the form of the record.
- **Call:** `ricemath.chemprops.record_eval(record, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `record` | struct from `parse_record` | unit of your source | a record from `parse_record` | none beyond a finite number |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0, from `tmin` to `tmax` of the record |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: unit of your source. The property, in the unit of the coefficients of the record.
- **Errors:** `t` is not finite, is 0 or less or is outside the range of the record, or the equation of the form fails. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
r = ricemath.chemprops.parse_record('example;;;cp;dippr100;200;400;2 0.5 0 0 0');
x = ricemath.chemprops.record_eval(r, 300);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
152
```

- **Method:** The function calls the function of the form of the record (Antoine, Wagner, DIPPR, NASA 7 or Shomate).

### `riedel_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point.
- **Call:** `ricemath.chemprops.riedel_enthalpy(tc, pc, tb)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `double` or `single`, scalar or array | K | critical temperature in K | above 0 |
| `pc` | `double` or `single`, scalar or array | Pa | critical pressure in Pa | above 0 |
| `tb` | `double` or `single`, scalar or array | K | normal boiling point in K | above 0, below `tc` |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: J/mol. The enthalpy of vaporization at `tb` in J/mol.
- **Errors:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.riedel_enthalpy(500, 5000000, 350);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
40090.9379648
```

- **Method:** The Riedel equation.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `sato_riedel_conductivity`

- **In plain words:** Estimates how well a liquid carries heat. You need its critical and boiling temperatures.
- **Call:** `ricemath.chemprops.sato_riedel_conductivity(tc, tb, mw, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `double` or `single`, scalar or array | K | critical temperature in K | above 0 |
| `tb` | `double` or `single`, scalar or array | K | normal boiling point in K | above 0, below `tc` |
| `mw` | `double` or `single`, scalar or array | g/mol | molar mass in g/mol | above 0 |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0, not above `tc` |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: W/(m K). The thermal conductivity in W/(m K).
- **Errors:** An input is not finite, an input is 0 or less, `tb` is not below `tc`, `t` is above `tc`, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.sato_riedel_conductivity(500, 350, 30, 400);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
0.166694018674
```

- **Method:** The Sato-Riedel correlation.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `shomate_cp`

- **In plain words:** Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers.
- **Call:** `ricemath.chemprops.shomate_cp(c, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` or `single` vector with 8 elements | unit of your source | eight coefficients `[A, B, C, D, E, F, G, H]` | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: J/(mol K). The heat capacity in J/(mol K).
- **Errors:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.shomate_cp([30 5 1 0.1 -0.5 -250 200 -240], 500);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
30.7625
```

- **Method:** The Shomate equation for heat capacity, with `t / 1000` as the variable.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `shomate_enthalpy`

- **In plain words:** Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`.
- **Call:** `ricemath.chemprops.shomate_enthalpy(c, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` or `single` vector with 8 elements | unit of your source | eight coefficients | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: kJ/mol. The enthalpy change from 298.15 K, in kJ/mol.
- **Errors:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.shomate_enthalpy([30 5 1 0.1 -0.5 -250 200 -240], 500);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
6.66822916667
```

- **Method:** The Shomate equation for enthalpy.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `shomate_entropy`

- **In plain words:** Tells you the entropy of one mole of an ideal gas at the temperature `t`.
- **Call:** `ricemath.chemprops.shomate_entropy(c, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` or `single` vector with 8 elements | unit of your source | eight coefficients | finite |
| `t` | `double` or `single`, scalar or array | K | temperature in K | above 0 |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: J/(mol K). The entropy in J/(mol K).
- **Errors:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.shomate_entropy([30 5 1 0.1 -0.5 -250 200 -240], 500);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
182.83475125
```

- **Method:** The Shomate equation for entropy.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `version`

- **In plain words:** Tells you the version of the library.
- **Call:** `ricemath.chemprops.version()`
- **Inputs:** none.

- **Result:** type: char. A char row vector. Unit: unit of your source. The version text, such as the one in `Cargo.toml`.
- **Errors:** It never fails. A wrong argument count or type throws `ricemath:chemprops:bad_argument_count` or `ricemath:chemprops:bad_argument`.
- **Example:** the second block is the real printed result.

```matlab
v = ricemath.chemprops.version();
fprintf('%d\n', ischar(v));
```

<!-- output -->
```text
1
```

- **Method:** The function returns the version of the Rust crate.

### `wagner36_pressure`

- **In plain words:** Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form.
- **Call:** `ricemath.chemprops.wagner36_pressure(coef, tc, pc, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coef` | `double` or `single` vector with 4 elements | none | four Wagner numbers `[A, B, C, D]` | finite, no unit |
| `tc` | `double` or `single`, scalar or array | K | critical temperature in K | finite, above 0 |
| `pc` | `double` or `single`, scalar or array | unit of your source | critical pressure | finite, above 0 |
| `t` | `double` or `single`, scalar or array | K | temperature in K | finite, above 0, not above `tc` |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: unit of your source. The vapor pressure, in the unit of `pc`.
- **Errors:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.wagner36_pressure([-7 1.5 -2 -3], 500, 5000000, 400);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
1006926.89144
```

- **Method:** The Wagner equation with the powers 1, 1.5, 3 and 6 of the distance from the critical point.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `wagner_pressure`

- **In plain words:** Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit.
- **Call:** `ricemath.chemprops.wagner_pressure(coef, tc, pc, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coef` | `double` or `single` vector with 4 elements | none | four Wagner numbers `[A, B, C, D]` | finite, no unit |
| `tc` | `double` or `single`, scalar or array | K | critical temperature in K | finite, above 0 |
| `pc` | `double` or `single`, scalar or array | unit of your source | critical pressure | finite, above 0 |
| `t` | `double` or `single`, scalar or array | K | temperature in K | finite, above 0, not above `tc` |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: unit of your source. The vapor pressure, in the unit of `pc`. At `t = tc` the result is `pc`.
- **Errors:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.wagner_pressure([-7 1.5 -2 -3], 500, 5000000, 400);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
981396.865927
```

- **Method:** The Wagner equation with the powers 1, 1.5, 2.5 and 5 of the distance from the critical point.
- **Single precision:** pass any input as `single`. The call then returns `single`.

### `watson_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature.
- **Call:** `ricemath.chemprops.watson_enthalpy(tc, t_ref, h_ref, n, t)`
- **Inputs:** see the table.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `double` or `single`, scalar or array | K | critical temperature in K | above 0 |
| `t_ref` | `double` or `single`, scalar or array | K | the known temperature in K | above 0, below `tc` |
| `h_ref` | `double` or `single`, scalar or array | J/mol | the heat at `t_ref` in J/mol | above 0 |
| `n` | `double` or `single`, scalar or array | unit of your source | the Watson exponent | above 0; 0.38 is common |
| `t` | `double` or `single`, scalar or array | K | new temperature in K | above 0, not above `tc` |

- **Result:** type: `double`, or `single` when an input is `single`. A numeric value of the broadcast shape. Unit: unit of your source. The enthalpy of vaporization at `t`, in the unit of `h_ref`.
- **Errors:** An input is not finite, one is 0 or less, `t_ref` is not below `tc`, `t` is above `tc`, or the result is below 0. The call throws `ricemath:chemprops:invalid_input` (or `ricemath:chemprops:no_value` when no value exists). Correct the input that the error field names. With two outputs, the call returns the error struct instead.
- **Example:** the second block is the real printed result.

```matlab
x = ricemath.chemprops.watson_enthalpy(500, 350, 30000, 0.38, 400);
fprintf('%.12g\n', x);
```

<!-- output -->
```text
25716.1870666
```

- **Method:** The Watson scaling law, `h = h_ref ((tc - t) / (tc - t_ref))^n`.
- **Single precision:** pass any input as `single`. The call then returns `single`.

## Numbers with an uncertainty

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows this call in each language.

Plain calls do not change. The scalar functions of [the uncertainty scope](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/uncertainty-scope.md) also take a scalar struct with the fields `value` and `std_dev` in place of a number, in the same argument order. The gateway looks for structs only after it finds an argument that is not a plain number. Both calls, side by side:

```matlab
plain = ricemath.chemprops.lorentz_sigma(3, 4);    % 3.5, a plain number
r = ricemath.chemprops.lorentz_sigma(struct('value', 3, 'std_dev', 0.1), ...
                                     struct('value', 4, 'std_dev', 0.1));
% r.value is 3.5, r.std_dev is 0.0707..., r.gradient is [0.5 0.5], r.unavailable is ''
```

The measured inputs are independent: the variance is the sum of `(gradient(i) * std_dev(i))^2`. A plain number, or a struct with `std_dev` 0, is exact. For correlated inputs, use the gradient with the covariance sum. The variance is the sum over i and j of `gradient(i) * gradient(j) * std_dev(i) * std_dev(j) * r(i, j)`. With both deviations 0.1 and full correlation, `std_dev` is 0.1:

```matlab
g = r.gradient; s = 0.1;
correlated = abs(g(1) * s + g(2) * s);    % 0.1
```

An input whose interval of two standard deviations leaves its range, or a nearby corner, makes the call emit a MATLAB warning with the identifier `ricemath:chemprops:near_limit`. The result is still returned. A nominal value out of range, a negative, infinite or NaN `std_dev`, and a struct array throw an error; the error for a bad deviation names `std_dev`. When a nearby jump makes the output unavailable, the error says so. A RiceMath `Uncertain` handle is stored in a plain `double`, so the gateway cannot tell it from a number and cannot recognize it: pass the value and the `std_dev` instead, because the correlations of a handle would be lost. Functions that take arrays stay plain.

## Errors

Every function accepts `out = ricemath.chemprops.name(...)` and `[out, err] = ricemath.chemprops.name(...)`.

- On success, `err` is `[]`.
- With one output, a failed call throws an error. Its identifier is `ricemath:chemprops:<kind_name>`. The kind is `invalid_input`, `no_value`, `null_pointer`, `panic`, `unknown_error` or `unknown`. Catch it with `try ... catch caught`, then read `caught.identifier`.
- With two outputs, a failed call returns `out = []` and an error struct. A broadcast call returns no partial results.
- The error struct has the fields `status`, `kind_name`, `message`, `code`, `set`, `field` and `reason`. Bits in `set` add `expected`, `found`, `index` (uint64), `expected_value` and `found_value` (double). See the [C error details](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md#codes-and-details). `message` keeps the Rust error text.
- A malformed call throws with either output form. The identifier ends in `bad_argument`, `bad_argument_count`, `bad_call` or `unknown_function`. Causes are a wrong coefficient length, shapes that do not match, and an unsupported type.

MATLAB and Octave differ in these points:

- Octave installs the package with `pkg install -local` and loads it with `pkg load`. MATLAB uses `addpath`.
- MATLAB builds the gateway with `mex`. Octave builds it with `mkoctfile --mex`.
- The gate runs Octave only. MATLAB is checked by hand.

## Number types

- A `double` input gives a `double` result.
- If any input is `single`, the library converts the other numeric inputs to `single` and returns `single`. It uses the `_f32` C export.
- Parsing and key checks (`parse_record`, `is_inchikey`) use the double entry. Their inputs carry no precision.
- `version` returns a char row vector. `is_inchikey` returns a logical scalar.

## Accuracy


The MEX returns the Rust core's result bits. Both precisions compute in f64 through `libm`; single inputs round before the call and the result rounds once to f32. A replay test compares both precisions, bits, status codes and detail fields for every generated test row with the native Rust results. Invented inputs measure equation evaluation, not
physical accuracy.

## Release notes

Newest first. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-chem-props/blob/main/CHANGELOG.md).

- **Unreleased:** The MATLAB and Octave package is in this repository only. It has no registry release. No change for a user after the last release.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-chem-props/issues).

## Technical notes

This section is for maintainers.

### Lint and tests

Run `nice -n 10 tools/gate.sh` from the checkout; success ends with `GATE GREEN`. The gate checks generated files with `python3 -I tools/matlab/gen_mex.py --check`, runs
`mh_style --single matlab`, `mh_lint --single matlab` and `mh_metric --single --ci matlab`, then checks the gateway C with GCC warnings and analyzer, clang-tidy and
cppcheck. Do not edit `matlab/generated/` by hand. MATLAB lint exceptions use only `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style --
<reason>`.

`matlab/tests/run_tests.m` runs every `test_*.m` file's `%!test` blocks in under one minute. `test_docs.m` checks the script, output, API index and output-line mutation.
`test_pkg.m` builds, installs, loads and checks the package in an isolated child with temporary paths and package list, then uninstalls and cleans with `onCleanup`.

`build_pkg(out_dir, mex_file)` stages the helper, namespace, gateway binary and source, DESCRIPTION, both licences and an INDEX from `tools/matlab/gen_mex.py --list`. It returns `ricemath-chemprops-<version>.tar.gz`, removes staging files, and needs an output folder outside the checkout. It needs Python 3. Installation downloads nothing. Use `pkg uninstall -local ricemath-chemprops` to remove the package.

The owner runs `checkcode` on handwritten and generated `.m` files, and runs the example in licensed MATLAB, before the page claims MATLAB validation.

`test_docs.m` also runs each example block of this page that has `<!-- output -->` after it, and compares the printed text with the block after it.

### `wagner_temperature`

`ricemath.chemprops.wagner_temperature([-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested vapor pressure.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Single inputs select the float form.
**Result:** Temperature in K.
**Errors:** Invalid input and unavailable values throw errors. Use `[out, err]` to receive error details.
**Example:**

```matlab
fprintf('%.6f\n', ricemath.chemprops.wagner_temperature([-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0));
```
<!-- output -->
```text
250.000000
```

**Method:** Calls the same C and Rust function as the other bindings.

### `wagner36_temperature`

`ricemath.chemprops.wagner36_temperature([-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested vapor pressure.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Single inputs select the float form.
**Result:** Temperature in K.
**Errors:** Invalid input and unavailable values throw errors. Use `[out, err]` to receive error details.
**Example:**

```matlab
fprintf('%.6f\n', ricemath.chemprops.wagner36_temperature([-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0));
```
<!-- output -->
```text
250.000000
```

**Method:** Calls the same C and Rust function as the other bindings.

### `dippr_100_temperature`

`ricemath.chemprops.dippr_100_temperature([2.0, 0.5, 0.0, 0.0, 0.0], 127.0, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested DIPPR property value.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Single inputs select the float form.
**Result:** Temperature in K.
**Errors:** Invalid input and unavailable values throw errors. Use `[out, err]` to receive error details.
**Example:**

```matlab
fprintf('%.6f\n', ricemath.chemprops.dippr_100_temperature([2.0, 0.5, 0.0, 0.0, 0.0], 127.0, 200.0, 450.0));
```
<!-- output -->
```text
250.000000
```

**Method:** Calls the same C and Rust function as the other bindings.

### `dippr_101_temperature`

`ricemath.chemprops.dippr_101_temperature([1.0, -100.0, 0.0, 0.0, 0.0], 1.8221188003905089, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested DIPPR property value.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Single inputs select the float form.
**Result:** Temperature in K.
**Errors:** Invalid input and unavailable values throw errors. Use `[out, err]` to receive error details.
**Example:**

```matlab
fprintf('%.6f\n', ricemath.chemprops.dippr_101_temperature([1.0, -100.0, 0.0, 0.0, 0.0], 1.8221188003905089, 200.0, 450.0));
```
<!-- output -->
```text
250.000000
```

**Method:** Calls the same C and Rust function as the other bindings.

### `dippr_102_temperature`

`ricemath.chemprops.dippr_102_temperature([1.0, 1.0, 0.0, 0.0], 250.0, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested DIPPR property value.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Single inputs select the float form.
**Result:** Temperature in K.
**Errors:** Invalid input and unavailable values throw errors. Use `[out, err]` to receive error details.
**Example:**

```matlab
fprintf('%.6f\n', ricemath.chemprops.dippr_102_temperature([1.0, 1.0, 0.0, 0.0], 250.0, 200.0, 450.0));
```
<!-- output -->
```text
250.000000
```

**Method:** Calls the same C and Rust function as the other bindings.

### `dippr_104_temperature`

`ricemath.chemprops.dippr_104_temperature([1.0, 100.0, 0.0, 0.0, 0.0], 1.4, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested DIPPR property value.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Single inputs select the float form.
**Result:** Temperature in K.
**Errors:** Invalid input and unavailable values throw errors. Use `[out, err]` to receive error details.
**Example:**

```matlab
fprintf('%.6f\n', ricemath.chemprops.dippr_104_temperature([1.0, 100.0, 0.0, 0.0, 0.0], 1.4, 200.0, 450.0));
```
<!-- output -->
```text
250.000000
```

**Method:** Calls the same C and Rust function as the other bindings.

### `dippr_105_temperature`

`ricemath.chemprops.dippr_105_temperature([1.0, 0.25, 600.0, 0.3], 13.008606632701007, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested DIPPR property value.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Single inputs select the float form.
**Result:** Temperature in K.
**Errors:** Invalid input and unavailable values throw errors. Use `[out, err]` to receive error details.
**Example:**

```matlab
fprintf('%.6f\n', ricemath.chemprops.dippr_105_temperature([1.0, 0.25, 600.0, 0.3], 13.008606632701007, 200.0, 450.0));
```
<!-- output -->
```text
250.000000
```

**Method:** Calls the same C and Rust function as the other bindings.

### `dippr_106_temperature`

`ricemath.chemprops.dippr_106_temperature([0.5, 0.3, 0.0, 0.0, 0.0], 600.0, 0.4253486341099755, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested DIPPR property value.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Single inputs select the float form.
**Result:** Temperature in K.
**Errors:** Invalid input and unavailable values throw errors. Use `[out, err]` to receive error details.
**Example:**

```matlab
fprintf('%.6f\n', ricemath.chemprops.dippr_106_temperature([0.5, 0.3, 0.0, 0.0, 0.0], 600.0, 0.4253486341099755, 200.0, 450.0));
```
<!-- output -->
```text
250.000000
```

**Method:** Calls the same C and Rust function as the other bindings.

### `dippr_107_temperature`

`ricemath.chemprops.dippr_107_temperature([1.0, 100.0, 500.0, 0.0, 300.0], 31.408731935228438, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested DIPPR property value.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Single inputs select the float form.
**Result:** Temperature in K.
**Errors:** Invalid input and unavailable values throw errors. Use `[out, err]` to receive error details.
**Example:**

```matlab
fprintf('%.6f\n', ricemath.chemprops.dippr_107_temperature([1.0, 100.0, 500.0, 0.0, 300.0], 31.408731935228438, 200.0, 450.0));
```
<!-- output -->
```text
250.000000
```

**Method:** Calls the same C and Rust function as the other bindings.

### `kay_tc`

`ricemath.chemprops.kay_tc([0.25, 0.75], [400.0, 520.0])`

**In plain words:** Combines component values with mole fractions.
**Inputs:** Equal nonempty arrays x and component values. Mole fractions are nonnegative and sum to 1 within the core tolerance; all inputs are finite. Component tc (K) and pc (one consistent pressure unit) are positive; omega is dimensionless and may be negative. Single inputs select the float form.
**Result:** Critical temperature in K.
**Errors:** Invalid input and unavailable values throw errors. Use `[out, err]` to receive error details.
**Example:**

```matlab
fprintf('%.6f\n', ricemath.chemprops.kay_tc([0.25, 0.75], [400.0, 520.0]));
```
<!-- output -->
```text
490.000000
```

**Method:** Calls the same C and Rust function as the other bindings.

### `kay_pc`

`ricemath.chemprops.kay_pc([0.25, 0.75], [4000000.0, 3100000.0])`

**In plain words:** Combines component values with mole fractions.
**Inputs:** Equal nonempty arrays x and component values. Mole fractions are nonnegative and sum to 1 within the core tolerance; all inputs are finite. Component tc (K) and pc (one consistent pressure unit) are positive; omega is dimensionless and may be negative. Single inputs select the float form.
**Result:** Critical pressure in the units of pc.
**Errors:** Invalid input and unavailable values throw errors. Use `[out, err]` to receive error details.
**Example:**

```matlab
fprintf('%.6f\n', ricemath.chemprops.kay_pc([0.25, 0.75], [4000000.0, 3100000.0]));
```
<!-- output -->
```text
3325000.000000
```

**Method:** Calls the same C and Rust function as the other bindings.

### `kay_omega`

`ricemath.chemprops.kay_omega([0.25, 0.75], [0.1, 0.3])`

**In plain words:** Combines component values with mole fractions.
**Inputs:** Equal nonempty arrays x and component values. Mole fractions are nonnegative and sum to 1 within the core tolerance; all inputs are finite. Component tc (K) and pc (one consistent pressure unit) are positive; omega is dimensionless and may be negative. Single inputs select the float form.
**Result:** Dimensionless acentric factor.
**Errors:** Invalid input and unavailable values throw errors. Use `[out, err]` to receive error details.
**Example:**

```matlab
fprintf('%.6f\n', ricemath.chemprops.kay_omega([0.25, 0.75], [0.1, 0.3]));
```
<!-- output -->
```text
0.250000
```

**Method:** Calls the same C and Rust function as the other bindings.

### `lorentz_sigma`

`ricemath.chemprops.lorentz_sigma(3.0, 4.0)`

**In plain words:** Combines the two component sizes.
**Inputs:** Two positive finite sizes in one unit. Single inputs select the float form.
**Result:** Size in the units of sigma_i and sigma_j.
**Errors:** Invalid input and unavailable values throw errors. Use `[out, err]` to receive error details.
**Example:**

```matlab
fprintf('%.6f\n', ricemath.chemprops.lorentz_sigma(3.0, 4.0));
```
<!-- output -->
```text
3.500000
```

**Method:** Calls the same C and Rust function as the other bindings.

### `berthelot_epsilon`

`ricemath.chemprops.berthelot_epsilon(100.0, 400.0, 0.0)`

**In plain words:** Combines the two component energies with an interaction correction.
**Inputs:** Positive finite energies in one unit; finite dimensionless k_ij < 1. Single inputs select the float form.
**Result:** Energy in the units of eps_i and eps_j.
**Errors:** Invalid input and unavailable values throw errors. Use `[out, err]` to receive error details.
**Example:**

```matlab
fprintf('%.6f\n', ricemath.chemprops.berthelot_epsilon(100.0, 400.0, 0.0));
```
<!-- output -->
```text
200.000000
```

**Method:** Calls the same C and Rust function as the other bindings.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Not in this language: record_eval_propagate, record_eval_u, eucken_conductivity_propagate, eucken_conductivity_u, eucken_modified_conductivity_propagate, eucken_modified_conductivity_u, antoine_pressure_propagate, antoine_pressure_u, antoine_temperature_propagate, antoine_temperature_u, acentric_factor_propagate, acentric_factor_u, ambrose_walton_pressure_propagate, ambrose_walton_pressure_u, lee_kesler_acentric_propagate, lee_kesler_acentric_u, lee_kesler_pressure_propagate, lee_kesler_pressure_u, chen_enthalpy_propagate, chen_enthalpy_u, pitzer_enthalpy_propagate, pitzer_enthalpy_u, riedel_enthalpy_propagate, riedel_enthalpy_u, watson_enthalpy_propagate, watson_enthalpy_u, joback_vc_u, joback_vc_propagate, joback_hf_u, joback_hf_propagate, joback_gf_u, joback_gf_propagate, joback_hvap_u, joback_hvap_propagate, joback_hfus_u, joback_hfus_propagate, lydersen_tc_u, lydersen_tc_propagate, lydersen_pc_u, lydersen_pc_propagate, lydersen_vc_u, lydersen_vc_propagate, lorentz_sigma_u, lorentz_sigma_propagate, berthelot_epsilon_u, berthelot_epsilon_propagate, letsou_stiel_viscosity_u, letsou_stiel_viscosity_propagate, chapman_enskog_viscosity_u, chapman_enskog_viscosity_propagate, sato_riedel_conductivity_u, sato_riedel_conductivity_propagate, cg_tc_u, cg_tc_propagate, cg_pc_u, cg_pc_propagate, cg_vc_u, cg_vc_propagate, cg_tb_u, cg_tb_propagate, cg_tm_u, cg_tm_propagate, cg_omega_u, cg_omega_propagate, rackett_volume_u, rackett_volume_propagate, rackett_volume_ref_u, rackett_volume_ref_propagate, costald_volume_u, costald_volume_propagate, joback_tb_u, joback_tb_propagate, joback_tm_u, joback_tm_propagate, joback_tc_u, joback_tc_propagate, joback_pc_u, joback_pc_propagate, batch_kernel, dippr_100_batch, nasa7_cp_r_batch, shomate_cp_batch (the batch functions of the Rust crate)..
