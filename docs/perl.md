# Math::RiceMath::ChemProps, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#vb)

This library works out the properties of one pure chemical, such as how hard it pushes out of a liquid or how much heat it takes to warm it.
A process engineer needs these numbers to size a pump, a boiler or a distillation column.
A student needs them to check a hand calculation.
The library does not hold a table of chemicals. You bring your own numbers for the chemical, and the library does the maths.
For example, you know the three Antoine numbers of a liquid and its temperature. You call `antoine_pressure`, and it tells you the pressure of the vapor above the liquid at that temperature.
The library has the same functions in many languages, and the answers are the same.

This page is for Perl. The module `Math::RiceMath::ChemProps` calls the library through FFI::Platypus. Version 0.1.2 is a source distribution in the `perl/` folder of the repository. It is not on CPAN.

## Install

Install the prebuilt C library from the [project releases](https://github.com/ricemath/ricemath-chem-props/releases), or install the C library on your system. Set `RICEMATH_CHEM_PROPS_LIB` to its path when it is outside the standard search paths.

Install the Perl module from CPAN:

```sh
cpanm Math::RiceMath::ChemProps
```

See [Math::RiceMath::ChemProps on MetaCPAN](https://metacpan.org/pod/Math::RiceMath::ChemProps).

To build from source, use a checkout. You need:

- Perl 5.20 or newer, with the core modules.
- [FFI::Platypus](https://metacpan.org/pod/FFI::Platypus) 2.00 or newer. This is the only module that the library needs beyond Perl itself.
- A Rust toolchain (`cargo`) to build the C library that the module calls.
- Linux or macOS. The default library file is `libricemath_chem_props_capi.so` on Linux and `libricemath_chem_props_capi.dylib` on macOS.

From the root of the checkout, build the C library and run the example:

```sh
cargo build --release -p ricemath-chem-props-capi
perl -Iperl/lib perl/examples/example.pl
```

- `-Iperl/lib` makes the module of the checkout available to Perl.
- The module looks for the library in `target/release/` of the checkout. To use another file, set `RICEMATH_CHEM_PROPS_LIB` to the path of an existing library file before the first call.
- If no library file is found, the first call throws `Math::RiceMath::ChemProps::Error::LibraryNotFound`.
- To install the Perl module itself, run `perl Makefile.PL`, `make` and `make install` in the `perl/` folder. The install does not include the C library. You must build it and set `RICEMATH_CHEM_PROPS_LIB`.

Import only the functions that you need. There are no default exports:

```perl
use Math::RiceMath::ChemProps qw(antoine_pressure dippr_100);
```

The input values on this page are invented. They show how to call a function. They do not describe a real chemical. The library holds no property data: you give all coefficients.

## Quick start

A program that gets a result:

<!-- example: quick-result -->

```perl example
use Math::RiceMath::ChemProps qw(antoine_pressure);
printf "%.10f\n", antoine_pressure( 4.5, 1500, -60, 400 );
```

Printed result:

```text
1.2252798574
```

A program that shows an error. The call gives `t + c` equal to 0, so the function throws. `eval` catches the error object, and `$@` holds it:

<!-- example: quick-error -->

```perl example
use Math::RiceMath::ChemProps qw(antoine_pressure);
my $result = eval { antoine_pressure( 4.5, 1500, -60, 60 ) };
if ( my $error = $@ ) {
    print "Caught ", ref $error, ": ", $error->kind_name, " ", $error->field, "\n";
}
```

Printed result:

```text
Caught Math::RiceMath::ChemProps::Error::InvalidInput: invalid_input t
```

The full script `perl/examples/example.pl` runs five calls and one caught error. Run it with `perl -Iperl/lib perl/examples/example.pl`. This is the complete script:

```perl
package main;

use strict;
use warnings;

use Carp                      qw(croak);
use Math::RiceMath::ChemProps qw(
    antoine_pressure dippr_100 group_sum rackett_volume nasa7_cp_r
);

# Invented inputs illustrate the API; they are not property data for a fluid.
printf "Antoine pressure: %.6f (coefficient units)\n", antoine_pressure( 4.5, 1500, -60, 400 );
printf "DIPPR 100: %.6f (coefficient units)\n",        dippr_100( [ 1, 0.01, 0, 0, 0 ], 300 );
printf "Group sum: %.6f\n",                            group_sum( [ 2, 1 ], [ 10, 5 ] );
printf "Rackett volume: %.9f m^3/mol\n",               rackett_volume( 600, 5e6, 0.25, 300 );
printf "NASA 7 cp/R: %.6f\n",                          nasa7_cp_r( [ 3.5, 0, 0, 0, 0, 0, 0 ], 300 );

my $ok    = eval { antoine_pressure( 4.5, 1500, -60, 0 ); 1 };
my $error = $@;
croak 'expected an invalid-input error'
    if $ok || !ref $error || !$error->isa('Math::RiceMath::ChemProps::Error::InvalidInput');
printf "Caught %s: %s\n", $error->kind_name, $error->field;

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
Antoine pressure: 1.225280 (coefficient units)
DIPPR 100: 4.000000 (coefficient units)
Group sum: 25.000000
Rackett volume: 0.000079995 m^3/mol
NASA 7 cp/R: 3.500000
Caught invalid_input: t
```

## Functions

Arguments are positional, in the order of the tables. An array argument is an array reference of exactly the length that the table gives. The two arrays of `group_sum` have equal lengths, may be empty, and hold counts that are not below 0. Each function has a twin with the suffix `_f32` (see [Number types](#number-types)).

Not in this language: Compound::new.

`Compound::new` of the Rust crate has no Perl function. Use `is_inchikey` to check an InChIKey and keep names in your own data.

| Functions | Arguments in order | Result |
|---|---|---|
| [`acentric_factor`](#acentric_factor), `acentric_factor_f32` | `$pc`, `$psat` | number: Acentric factor (unitless) |
| [`ambrose_walton_pressure`](#ambrose_walton_pressure), `ambrose_walton_pressure_f32` | `$tc`, `$pc`, `$omega`, `$t` | number: Vapor pressure (Pa) (Ambrose-Walton) |
| [`antoine_pressure`](#antoine_pressure), `antoine_pressure_f32` | `$a`, `$b`, `$c`, `$t` | number: Vapor pressure (coefficient pressure units) (Antoine) |
| [`antoine_temperature`](#antoine_temperature), `antoine_temperature_f32` | `$a`, `$b`, `$c`, `$p` | number: Saturation temperature (coefficient temperature units) (Antoine) |
| [`cg_omega`](#cg_omega), `cg_omega_f32` | `$sum` | number: Acentric factor (unitless) (Constantinou-Gani-O'Connell) |
| [`cg_pc`](#cg_pc), `cg_pc_f32` | `$sum` | number: Critical pressure (Pa) (Constantinou-Gani) |
| [`cg_tb`](#cg_tb), `cg_tb_f32` | `$sum` | number: Normal boiling temperature (K) (Constantinou-Gani) |
| [`cg_tc`](#cg_tc), `cg_tc_f32` | `$sum` | number: Critical temperature (K) (Constantinou-Gani) |
| [`cg_tm`](#cg_tm), `cg_tm_f32` | `$sum` | number: Melting temperature (K) (Constantinou-Gani) |
| [`cg_vc`](#cg_vc), `cg_vc_f32` | `$sum` | number: Critical molar volume (m³/mol) (Constantinou-Gani) |
| [`chapman_enskog_viscosity`](#chapman_enskog_viscosity), `chapman_enskog_viscosity_f32` | `$mw`, `$sigma`, `$eps_k`, `$t` | number: Gas viscosity (Pa s) (Chapman-Enskog/Neufeld) |
| [`chen_enthalpy`](#chen_enthalpy), `chen_enthalpy_f32` | `$tc`, `$pc`, `$tb` | number: Enthalpy of vaporization (J/mol) (Chen) |
| [`costald_volume`](#costald_volume), `costald_volume_f32` | `$tc`, `$v_star`, `$omega`, `$t` | number: Saturated liquid molar volume (m³/mol) (COSTALD) |
| [`dippr_100`](#dippr_100), `dippr_100_f32` | `$c` (arrayref, 5), `$t` | number: Property (coefficient units) (DIPPR 100) |
| [`dippr_101`](#dippr_101), `dippr_101_f32` | `$c` (arrayref, 5), `$t` | number: Property (coefficient units) (DIPPR 101) |
| [`dippr_102`](#dippr_102), `dippr_102_f32` | `$c` (arrayref, 4), `$t` | number: Property (coefficient units) (DIPPR 102) |
| [`dippr_104`](#dippr_104), `dippr_104_f32` | `$c` (arrayref, 5), `$t` | number: Property (coefficient units) (DIPPR 104) |
| [`dippr_105`](#dippr_105), `dippr_105_f32` | `$c` (arrayref, 4), `$t` | number: Density (coefficient units) (DIPPR 105) |
| [`dippr_106`](#dippr_106), `dippr_106_f32` | `$c` (arrayref, 5), `$tc`, `$t` | number: Property (coefficient units) (DIPPR 106) |
| [`dippr_107`](#dippr_107), `dippr_107_f32` | `$c` (arrayref, 5), `$t` | number: Heat capacity (coefficient units) (DIPPR 107) |
| [`eucken_conductivity`](#eucken_conductivity), `eucken_conductivity_f32` | `$mw`, `$cv`, `$eta` | number: Gas thermal conductivity (W/(m K)) (Eucken) |
| [`eucken_modified_conductivity`](#eucken_modified_conductivity), `eucken_modified_conductivity_f32` | `$mw`, `$cv`, `$eta` | number: Gas thermal conductivity (W/(m K)) (Modified Eucken) |
| [`group_sum`](#group_sum), `group_sum_f32` | `$counts` (arrayref), `$values` (arrayref) | number: Weighted contribution sum (contribution units) |
| [`is_inchikey`](#is_inchikey), `is_inchikey_f32` | `$key` (text) | integer boolean, 0 or 1 (format check only) |
| [`joback_cp`](#joback_cp), `joback_cp_f32` | `$sums` (arrayref, 4), `$t` | number: Ideal-gas heat capacity (J/(mol K)) (Joback) |
| [`joback_gf`](#joback_gf), `joback_gf_f32` | `$sum` | number: Gibbs energy of formation (J/mol) (Joback) |
| [`joback_hf`](#joback_hf), `joback_hf_f32` | `$sum` | number: Enthalpy of formation (J/mol) (Joback) |
| [`joback_hfus`](#joback_hfus), `joback_hfus_f32` | `$sum` | number: Enthalpy of fusion (J/mol) (Joback) |
| [`joback_hvap`](#joback_hvap), `joback_hvap_f32` | `$sum` | number: Enthalpy of vaporization (J/mol) (Joback) |
| [`joback_pc`](#joback_pc), `joback_pc_f32` | `$atoms`, `$sum` | number: Critical pressure (Pa) (Joback) |
| [`joback_tb`](#joback_tb), `joback_tb_f32` | `$sum` | number: Normal boiling temperature (K) (Joback) |
| [`joback_tc`](#joback_tc), `joback_tc_f32` | `$tb`, `$sum` | number: Critical temperature (K) (Joback) |
| [`joback_tm`](#joback_tm), `joback_tm_f32` | `$sum` | number: Melting temperature (K) (Joback) |
| [`joback_vc`](#joback_vc), `joback_vc_f32` | `$sum` | number: Critical molar volume (m³/mol) (Joback) |
| [`joback_viscosity`](#joback_viscosity), `joback_viscosity_f32` | `$mw`, `$sums` (arrayref, 2), `$t` | number: Liquid viscosity (Pa s) (Joback) |
| [`lee_kesler_acentric`](#lee_kesler_acentric), `lee_kesler_acentric_f32` | `$tc`, `$pc`, `$tb` | number: Acentric factor (unitless) (Lee-Kesler) |
| [`lee_kesler_pressure`](#lee_kesler_pressure), `lee_kesler_pressure_f32` | `$tc`, `$pc`, `$omega`, `$t` | number: Vapor pressure (Pa) (Lee-Kesler) |
| [`letsou_stiel_viscosity`](#letsou_stiel_viscosity), `letsou_stiel_viscosity_f32` | `$tc`, `$pc`, `$omega`, `$mw`, `$t` | number: Liquid viscosity (Pa s) (Letsou-Stiel) |
| [`lydersen_pc`](#lydersen_pc), `lydersen_pc_f32` | `$mw`, `$sum` | number: Critical pressure (Pa) (Lydersen) |
| [`lydersen_tc`](#lydersen_tc), `lydersen_tc_f32` | `$tb`, `$sum` | number: Critical temperature (K) (Lydersen) |
| [`lydersen_vc`](#lydersen_vc), `lydersen_vc_f32` | `$sum` | number: Critical molar volume (m³/mol) (Lydersen) |
| [`nasa7_cp_r`](#nasa7_cp_r), `nasa7_cp_r_f32` | `$a` (arrayref, 7), `$t` | number: Heat capacity / R (unitless) (NASA 7-term) |
| [`nasa7_h_rt`](#nasa7_h_rt), `nasa7_h_rt_f32` | `$a` (arrayref, 7), `$t` | number: Enthalpy / (R T) (unitless) (NASA 7-term) |
| [`nasa7_s_r`](#nasa7_s_r), `nasa7_s_r_f32` | `$a` (arrayref, 7), `$t` | number: Entropy / R (unitless) (NASA 7-term) |
| [`nasa9_cp_r`](#nasa9_cp_r), `nasa9_cp_r_f32` | `$a` (arrayref, 9), `$t` | number: Heat capacity / R (unitless) (NASA 9-term) |
| [`nasa9_h_rt`](#nasa9_h_rt), `nasa9_h_rt_f32` | `$a` (arrayref, 9), `$t` | number: Enthalpy / (R T) (unitless) (NASA 9-term) |
| [`nasa9_s_r`](#nasa9_s_r), `nasa9_s_r_f32` | `$a` (arrayref, 9), `$t` | number: Entropy / R (unitless) (NASA 9-term) |
| [`parse_record`](#parse_record), `parse_record_f32` | `$line` (text) | owned numeric record object (including absent records) |
| [`pitzer_enthalpy`](#pitzer_enthalpy), `pitzer_enthalpy_f32` | `$tc`, `$omega`, `$t` | number: Enthalpy of vaporization (J/mol) (Pitzer) |
| [`rackett_volume`](#rackett_volume), `rackett_volume_f32` | `$tc`, `$pc`, `$zra`, `$t` | number: Saturated liquid molar volume (m³/mol) (Rackett) |
| [`rackett_volume_ref`](#rackett_volume_ref), `rackett_volume_ref_f32` | `$tc`, `$zra`, `$t_ref`, `$v_ref`, `$t` | number: Saturated liquid molar volume (m³/mol) (Rackett) |
| [`record_eval`](#record_eval), `record_eval_f32` | `$record` (record), `$t` | number: property in the record coefficient units |
| [`riedel_enthalpy`](#riedel_enthalpy), `riedel_enthalpy_f32` | `$tc`, `$pc`, `$tb` | number: Enthalpy of vaporization (J/mol) (Riedel) |
| [`sato_riedel_conductivity`](#sato_riedel_conductivity), `sato_riedel_conductivity_f32` | `$tc`, `$tb`, `$mw`, `$t` | number: Liquid thermal conductivity (W/(m K)) (Sato-Riedel) |
| [`shomate_cp`](#shomate_cp), `shomate_cp_f32` | `$c` (arrayref, 8), `$t` | number: Heat capacity (J/(mol K)) (Shomate) |
| [`shomate_enthalpy`](#shomate_enthalpy), `shomate_enthalpy_f32` | `$c` (arrayref, 8), `$t` | number: H − H(298.15 K) (kJ/mol) (Shomate) |
| [`shomate_entropy`](#shomate_entropy), `shomate_entropy_f32` | `$c` (arrayref, 8), `$t` | number: Entropy (J/(mol K)) (Shomate) |
| [`wagner36_pressure`](#wagner36_pressure), `wagner36_pressure_f32` | `$coef` (arrayref, 4), `$tc`, `$pc`, `$t` | number: Vapor pressure (Pa) (Wagner 3-6) |
| [`wagner_pressure`](#wagner_pressure), `wagner_pressure_f32` | `$coef` (arrayref, 4), `$tc`, `$pc`, `$t` | number: Vapor pressure (Pa) (Wagner 2.5-5) |
| [`watson_enthalpy`](#watson_enthalpy), `watson_enthalpy_f32` | `$tc`, `$t_ref`, `$h_ref`, `$n`, `$t` | number: Enthalpy of vaporization (reference enthalpy units) (Watson) |

### `acentric_factor`

- **In plain words:** Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature.
- **Call:** `my $value = acentric_factor($pc, $psat);` The twin `acentric_factor_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pc` | number | none | critical pressure | above 0 |
  | `psat` | number | unit of your numbers | vapor pressure at `t = 0.7 tc`, in the same unit as `pc` | above 0 |

- **Result:** A Perl number (a double). The acentric factor. It has no unit.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `pc` or `psat` is not finite or is 0 or less. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: acentric_factor -->

  ```perl example
  use Math::RiceMath::ChemProps qw(acentric_factor);
  printf "%.10f\n", acentric_factor( 5e6, 2.5e5 );
  ```

  Printed result:

  ```text
  0.3010299957
  ```

- **Method:** The definition, `omega = -log10(psat / pc) - 1`.

### `ambrose_walton_pressure`

- **In plain words:** Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does.
- **Call:** `my $value = ambrose_walton_pressure($tc, $pc, $omega, $t);` The twin `ambrose_walton_pressure_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | critical temperature in K | above 0 |
  | `pc` | number | Pa | critical pressure in Pa | above 0 |
  | `omega` | number | none | acentric factor | finite |
  | `t` | number | K | temperature in K | above 0, not above `tc` |

- **Result:** A Perl number (a double). The vapor pressure in Pa.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: ambrose_walton_pressure -->

  ```perl example
  use Math::RiceMath::ChemProps qw(ambrose_walton_pressure);
  printf "%.10f\n", ambrose_walton_pressure( 600, 5e6, 0.25, 400 );
  ```

  Printed result:

  ```text
  172048.9212103893
  ```

- **Method:** The Ambrose-Walton corresponding-states equation.

### `antoine_pressure`

- **In plain words:** Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid.
- **Call:** `my $value = antoine_pressure($a, $b, $c, $t);` The twin `antoine_pressure_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | number | unit of your numbers | the Antoine numbers | finite; their unit follows your source |
  | `b` | number | unit of your numbers | the Antoine numbers | finite; their unit follows your source |
  | `c` | number | unit of your numbers | the Antoine numbers | finite; their unit follows your source |
  | `t` | number | unit of your numbers | the temperature, in the unit of your numbers | finite, and `t + c` must be above 0 |

- **Result:** A Perl number (a double). The vapor pressure, in the pressure unit of your numbers.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not a finite number, `t + c` is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: antoine_pressure -->

  ```perl example
  use Math::RiceMath::ChemProps qw(antoine_pressure);
  printf "%.10f\n", antoine_pressure( 4.5, 1500, -60, 400 );
  ```

  Printed result:

  ```text
  1.2252798574
  ```

- **Method:** The base-10 Antoine equation, `log10(p) = a - b / (t + c)`.

### `antoine_temperature`

- **In plain words:** Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers.
- **Call:** `my $value = antoine_temperature($a, $b, $c, $p);` The twin `antoine_temperature_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | number | none | the Antoine numbers | finite |
  | `b` | number | none | the Antoine numbers | finite |
  | `c` | number | none | the Antoine numbers | finite |
  | `p` | number | unit of your numbers | the pressure, in the unit of your numbers | finite, above 0 |

- **Result:** A Perl number (a double). The temperature, in the unit of your numbers.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not a finite number, `p` is 0 or less, or no temperature with `t + c` above 0 gives that pressure. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: antoine_temperature -->

  ```perl example
  use Math::RiceMath::ChemProps qw(antoine_temperature);
  printf "%.10f\n", antoine_temperature( 4.5, 1500, -60, 1.5 );
  ```

  Printed result:

  ```text
  406.9083391599
  ```

- **Method:** The Antoine equation solved for the temperature, `t = b / (a - log10(p)) - c`.

### `cg_omega`

- **In plain words:** Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `my $value = cg_omega($sum);` The twin `cg_omega_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | the group sum | finite, above 0 |

- **Result:** A Perl number (a double). The acentric factor. It has no unit.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: cg_omega -->

  ```perl example
  use Math::RiceMath::ChemProps qw(cg_omega);
  printf "%.10f\n", cg_omega( 1.5 );
  ```

  Printed result:

  ```text
  0.3883859890
  ```

- **Method:** Constantinou-Gani: `0.4085 ln(sum + 1.1507)^(1 / 0.5050)`.

### `cg_pc`

- **In plain words:** Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `my $value = cg_pc($sum);` The twin `cg_pc_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | the group sum | finite |

- **Result:** A Perl number (a double). The critical pressure in Pa.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `sum` is not finite, or the result is 0 or less or does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: cg_pc -->

  ```perl example
  use Math::RiceMath::ChemProps qw(cg_pc);
  printf "%.10f\n", cg_pc( 1.5 );
  ```

  Printed result:

  ```text
  176101.7600276701
  ```

- **Method:** Constantinou-Gani: `(1 / (sum + 0.10022)² + 1.3705) * 1e5`.

### `cg_tb`

- **In plain words:** Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `my $value = cg_tb($sum);` The twin `cg_tb_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | the group sum | finite, above 0 |

- **Result:** A Perl number (a double). The normal boiling point in K.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: cg_tb -->

  ```perl example
  use Math::RiceMath::ChemProps qw(cg_tb);
  printf "%.10f\n", cg_tb( 1.5 );
  ```

  Printed result:

  ```text
  82.8604440279
  ```

- **Method:** Constantinou-Gani: `204.359 ln(sum)`.

### `cg_tc`

- **In plain words:** Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `my $value = cg_tc($sum);` The twin `cg_tc_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | the group sum | finite, above 0 |

- **Result:** A Perl number (a double). The critical temperature in K.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: cg_tc -->

  ```perl example
  use Math::RiceMath::ChemProps qw(cg_tc);
  printf "%.10f\n", cg_tc( 1.5 );
  ```

  Printed result:

  ```text
  73.4410841014
  ```

- **Method:** Constantinou-Gani: `181.128 ln(sum)`.

### `cg_tm`

- **In plain words:** Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `my $value = cg_tm($sum);` The twin `cg_tm_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | the group sum | finite, above 0 |

- **Result:** A Perl number (a double). The melting point in K.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: cg_tm -->

  ```perl example
  use Math::RiceMath::ChemProps qw(cg_tm);
  printf "%.10f\n", cg_tm( 1.5 );
  ```

  Printed result:

  ```text
  41.5297636980
  ```

- **Method:** Constantinou-Gani: `102.425 ln(sum)`.

### `cg_vc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method.
- **Call:** `my $value = cg_vc($sum);` The twin `cg_vc_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | the group sum | finite |

- **Result:** A Perl number (a double). The critical volume in m³/mol.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `sum` is not finite, or the result is 0 or less or does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: cg_vc -->

  ```perl example
  use Math::RiceMath::ChemProps qw(cg_vc);
  printf "%.10f\n", cg_vc( 1.5 );
  ```

  Printed result:

  ```text
  0.0014956500
  ```

- **Method:** Constantinou-Gani: `(sum - 0.00435) * 1e-3`.

### `chapman_enskog_viscosity`

- **In plain words:** Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule.
- **Call:** `my $value = chapman_enskog_viscosity($mw, $sigma, $eps_k, $t);` The twin `chapman_enskog_viscosity_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mw` | number | g/mol | molar mass in g/mol | above 0 |
  | `sigma` | number | angstrom | molecule diameter in angstrom | above 0 |
  | `eps_k` | number | K | energy ratio ε/k in K | above 0 |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). The viscosity in Pa s.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, an input is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: chapman_enskog_viscosity -->

  ```perl example
  use Math::RiceMath::ChemProps qw(chapman_enskog_viscosity);
  printf "%.10f\n", chapman_enskog_viscosity( 28, 3.7, 90, 300 );
  ```

  Printed result:

  ```text
  0.0000176646
  ```

- **Method:** The Chapman-Enskog equation with the collision integral of Neufeld.

### `chen_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does.
- **Call:** `my $value = chen_enthalpy($tc, $pc, $tb);` The twin `chen_enthalpy_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | critical temperature in K | above 0 |
  | `pc` | number | Pa | critical pressure in Pa | above 0 |
  | `tb` | number | K | normal boiling point in K | above 0, below `tc` |

- **Result:** A Perl number (a double). The enthalpy of vaporization at `tb` in J/mol.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: chen_enthalpy -->

  ```perl example
  use Math::RiceMath::ChemProps qw(chen_enthalpy);
  printf "%.10f\n", chen_enthalpy( 600, 5e6, 400 );
  ```

  Printed result:

  ```text
  39391.5527383863
  ```

- **Method:** The Chen equation.

### `costald_volume`

- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor.
- **Call:** `my $value = costald_volume($tc, $v_star, $omega, $t);` The twin `costald_volume_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | critical temperature in K | above 0 |
  | `v_star` | number | m³/mol | the characteristic volume in m³/mol | above 0 |
  | `omega` | number | none | acentric factor | finite |
  | `t` | number | K | temperature in K. The ratio `t / tc` must be from 0.25 to 0.95 | above 0 |

- **Result:** A Perl number (a double). The molar volume in m³/mol.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, `tc`, `v_star` or `t` is 0 or less, `t / tc` is outside 0.25 to 0.95, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: costald_volume -->

  ```perl example
  use Math::RiceMath::ChemProps qw(costald_volume);
  printf "%.10f\n", costald_volume( 600, 2.5e-4, 0.25, 300 );
  ```

  Printed result:

  ```text
  0.0000851011
  ```

- **Method:** The COSTALD equation of Hankinson and Thomson.

### `dippr_100`

- **In plain words:** Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature.
- **Call:** `my $value = dippr_100($c, $t);` The twin `dippr_100_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | arrayref of 5 numbers | none | five coefficients `[A, B, C, D, E]` | finite |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). The property, in the unit of your coefficients.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: dippr_100 -->

  ```perl example
  use Math::RiceMath::ChemProps qw(dippr_100);
  printf "%.10f\n", dippr_100( [ 1, 0.01, 0, 0, 0 ], 300 );
  ```

  Printed result:

  ```text
  4.0000000000
  ```

- **Method:** DIPPR form 100, `A + B t + C t² + D t³ + E t⁴`.

### `dippr_101`

- **In plain words:** Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid.
- **Call:** `my $value = dippr_101($c, $t);` The twin `dippr_101_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | arrayref of 5 numbers | none | five coefficients `[A, B, C, D, E]` | finite |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). The property, in the unit of your coefficients. It is always above 0.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: dippr_101 -->

  ```perl example
  use Math::RiceMath::ChemProps qw(dippr_101);
  printf "%.10f\n", dippr_101( [ 50, -5000, -5, 1e-5, 2 ], 300 );
  ```

  Printed result:

  ```text
  303.2085825868
  ```

- **Method:** DIPPR form 101, `exp(A + B / t + C ln t + D t^E)`.

### `dippr_102`

- **In plain words:** Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature.
- **Call:** `my $value = dippr_102($c, $t);` The twin `dippr_102_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | arrayref of 4 numbers | none | four coefficients `[A, B, C, D]` | finite |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). The property, in the unit of your coefficients.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: dippr_102 -->

  ```perl example
  use Math::RiceMath::ChemProps qw(dippr_102);
  printf "%.10f\n", dippr_102( [ 1e-6, 0.5, 100, 0 ], 300 );
  ```

  Printed result:

  ```text
  0.0000129904
  ```

- **Method:** DIPPR form 102, `A t^B / (1 + C / t + D / t²)`.

### `dippr_104`

- **In plain words:** Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas.
- **Call:** `my $value = dippr_104($c, $t);` The twin `dippr_104_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | arrayref of 5 numbers | none | five coefficients `[A, B, C, D, E]` | finite |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). The property, in the unit of your coefficients.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: dippr_104 -->

  ```perl example
  use Math::RiceMath::ChemProps qw(dippr_104);
  printf "%.10f\n", dippr_104( [ 1, -100, 1e5, -1e7, 1e9 ], 300 );
  ```

  Printed result:

  ```text
  0.6703703704
  ```

- **Method:** DIPPR form 104, `A + B / t + C / t³ + D / t⁸ + E / t⁹`.

### `dippr_105`

- **In plain words:** Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit.
- **Call:** `my $value = dippr_105($c, $t);` The twin `dippr_105_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | arrayref of 4 numbers | none | four coefficients `[A, B, C, D]` | finite; `B` and `C` above 0 |
  | `t` | number | K | temperature in K | above 0, not above `C` |

- **Result:** A Perl number (a double). The property, in the unit of your coefficients.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A coefficient or `t` is not finite, `B` or `C` is 0 or less, `t` is 0 or less or above `C`, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: dippr_105 -->

  ```perl example
  use Math::RiceMath::ChemProps qw(dippr_105);
  printf "%.10f\n", dippr_105( [ 1, 0.3, 600, 0.28 ], 300 );
  ```

  Printed result:

  ```text
  8.9849772749
  ```

- **Method:** DIPPR form 105, `A / B^(1 + (1 - t / C)^D)`.

### `dippr_106`

- **In plain words:** Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension.
- **Call:** `my $value = dippr_106($c, $tc, $t);` The twin `dippr_106_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | arrayref of 5 numbers | none | five coefficients `[A, B, C, D, E]` | finite |
  | `tc` | number | K | critical temperature in K | finite, above 0 |
  | `t` | number | K | temperature in K | above 0, not above `tc` |

- **Result:** A Perl number (a double). The property, in the unit of your coefficients.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A coefficient, `tc` or `t` is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: dippr_106 -->

  ```perl example
  use Math::RiceMath::ChemProps qw(dippr_106);
  printf "%.10f\n", dippr_106( [ 1e5, 0.38, 0, 0, 0 ], 600, 300 );
  ```

  Printed result:

  ```text
  76843.7590644006
  ```

- **Method:** DIPPR form 106, `A (1 - tr)^(B + C tr + D tr² + E tr³)` with `tr = t / tc`.

### `dippr_107`

- **In plain words:** Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form.
- **Call:** `my $value = dippr_107($c, $t);` The twin `dippr_107_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | arrayref of 5 numbers | none | five coefficients `[A, B, C, D, E]` | finite; `C` and `E` above 0 |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). The property, in the unit of your coefficients.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A coefficient or `t` is not finite, `C` or `E` is 0 or less, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: dippr_107 -->

  ```perl example
  use Math::RiceMath::ChemProps qw(dippr_107);
  printf "%.10f\n", dippr_107( [ 3e4, 1e5, 1500, 5e4, 700 ], 300 );
  ```

  Printed result:

  ```text
  40503.5836364123
  ```

- **Method:** DIPPR form 107, with a `sinh` term and a `cosh` term.

### `eucken_conductivity`

- **In plain words:** Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity.
- **Call:** `my $value = eucken_conductivity($mw, $cv, $eta);` The twin `eucken_conductivity_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mw` | number | g/mol | molar mass in g/mol | above 0 |
  | `cv` | number | J/(mol K) | heat capacity at constant volume in J/(mol K) | above 0 |
  | `eta` | number | Pa s | viscosity in Pa s | above 0 |

- **Result:** A Perl number (a double). The thermal conductivity in W/(m K).
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, an input is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: eucken_conductivity -->

  ```perl example
  use Math::RiceMath::ChemProps qw(eucken_conductivity);
  printf "%.10f\n", eucken_conductivity( 28, 20.8, 1.8e-5 );
  ```

  Printed result:

  ```text
  0.0253977049
  ```

- **Method:** The Eucken relation, `k = eta (cv + 2.25 R) / M`.

### `eucken_modified_conductivity`

- **In plain words:** Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom.
- **Call:** `my $value = eucken_modified_conductivity($mw, $cv, $eta);` The twin `eucken_modified_conductivity_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mw` | number | g/mol | molar mass in g/mol | above 0 |
  | `cv` | number | J/(mol K) | heat capacity at constant volume in J/(mol K) | above 0 |
  | `eta` | number | Pa s | viscosity in Pa s | above 0 |

- **Result:** A Perl number (a double). The thermal conductivity in W/(m K).
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, an input is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: eucken_modified_conductivity -->

  ```perl example
  use Math::RiceMath::ChemProps qw(eucken_modified_conductivity);
  printf "%.10f\n", eucken_modified_conductivity( 28, 20.8, 1.8e-5 );
  ```

  Printed result:

  ```text
  0.0271109564
  ```

- **Method:** The modified Eucken relation, `k = eta (1.32 cv + 1.77 R) / M`.

### `group_sum`

- **In plain words:** Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds.
- **Call:** `my $value = group_sum($counts, $values);` The twin `group_sum_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `counts` | arrayref of numbers | none | how many groups of each kind | finite, not below 0; fractions are allowed |
  | `values` | arrayref of numbers | none | the amount of each kind | finite; the same length as `counts` |

- **Result:** A Perl number (a double). The sum of each count times its amount. An empty list gives 0.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A count is not finite or is below 0, the lists differ in length, a value is not finite, or the sum does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: group_sum -->

  ```perl example
  use Math::RiceMath::ChemProps qw(group_sum);
  printf "%.10f\n", group_sum( [ 2, 1 ], [ 10, 5 ] );
  ```

  Printed result:

  ```text
  25.0000000000
  ```

- **Method:** The sum of `counts[k] * values[k]`, added in order.

### `is_inchikey`

- **In plain words:** Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical.
- **Call:** `my $flag = is_inchikey($key);` The twin `is_inchikey_f32` takes the same arguments and gives the same result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `key` | text | none | the text to check | see meaning |

- **Result:** An integer: 1 when the text has the form of an InChIKey, 0 when it has not. It does not check that the chemical exists.
- **Errors:** None. The function gives 0 for a text of the wrong form.
- **Example:**

  <!-- example: is_inchikey -->

  ```perl example
  use Math::RiceMath::ChemProps qw(is_inchikey);
  print is_inchikey("AAAAAAAAAAAAAA-BBBBBBBBBB-N"), "\n";
  ```

  Printed result:

  ```text
  1
  ```

- **Method:** The function checks the length and the character classes of the three parts of the key.

### `joback_cp`

- **In plain words:** Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule.
- **Call:** `my $value = joback_cp($sums, $t);` The twin `joback_cp_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sums` | arrayref of 4 numbers | none | four Joback group sums for the heat-capacity terms | finite |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). The heat capacity in J/(mol K).
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A sum or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: joback_cp -->

  ```perl example
  use Math::RiceMath::ChemProps qw(joback_cp);
  printf "%.10f\n", joback_cp( [ 50, -0.1, 0.0005, -1e-6 ], 300 );
  ```

  Printed result:

  ```text
  33.4420000000
  ```

- **Method:** Joback: a polynomial of the third degree in the temperature.

### `joback_gf`

- **In plain words:** Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements.
- **Call:** `my $value = joback_gf($sum);` The twin `joback_gf_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | the Joback group sum for Gibbs energy | finite |

- **Result:** A Perl number (a double). The Gibbs energy of formation in J/mol. It can be negative.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `sum` is not finite, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: joback_gf -->

  ```perl example
  use Math::RiceMath::ChemProps qw(joback_gf);
  printf "%.10f\n", joback_gf( -30 );
  ```

  Printed result:

  ```text
  23880.0000000000
  ```

- **Method:** Joback: `(53.88 + sum) * 1e3`.

### `joback_hf`

- **In plain words:** Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements.
- **Call:** `my $value = joback_hf($sum);` The twin `joback_hf_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | the Joback group sum for enthalpy of formation | finite |

- **Result:** A Perl number (a double). The enthalpy of formation in J/mol. It can be negative.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `sum` is not finite, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: joback_hf -->

  ```perl example
  use Math::RiceMath::ChemProps qw(joback_hf);
  printf "%.10f\n", joback_hf( -50 );
  ```

  Printed result:

  ```text
  18290.0000000000
  ```

- **Method:** Joback: `(68.29 + sum) * 1e3`.

### `joback_hfus`

- **In plain words:** Estimates the heat that melts one mole of a solid at its melting point.
- **Call:** `my $value = joback_hfus($sum);` The twin `joback_hfus_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | the Joback group sum for enthalpy of fusion | finite |

- **Result:** A Perl number (a double). The enthalpy of fusion in J/mol.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `sum` is not finite, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: joback_hfus -->

  ```perl example
  use Math::RiceMath::ChemProps qw(joback_hfus);
  printf "%.10f\n", joback_hfus( 5 );
  ```

  Printed result:

  ```text
  4120.0000000000
  ```

- **Method:** Joback: `(-0.88 + sum) * 1e3`.

### `joback_hvap`

- **In plain words:** Estimates the heat that turns one mole of liquid into gas at the normal boiling point.
- **Call:** `my $value = joback_hvap($sum);` The twin `joback_hvap_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | the Joback group sum for enthalpy of vaporization | finite |

- **Result:** A Perl number (a double). The enthalpy of vaporization in J/mol.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `sum` is not finite, or the result is below 0 or does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: joback_hvap -->

  ```perl example
  use Math::RiceMath::ChemProps qw(joback_hvap);
  printf "%.10f\n", joback_hvap( 10 );
  ```

  Printed result:

  ```text
  25300.0000000000
  ```

- **Method:** Joback: `(15.30 + sum) * 1e3`.

### `joback_pc`

- **In plain words:** Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum.
- **Call:** `my $value = joback_pc($atoms, $sum);` The twin `joback_pc_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `atoms` | number | none | the number of atoms in the molecule | finite, above 0 |
  | `sum` | number | none | the Joback group sum for critical pressure | finite |

- **Result:** A Perl number (a double). The critical pressure in Pa.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `atoms` or `sum` is not finite, `atoms` is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: joback_pc -->

  ```perl example
  use Math::RiceMath::ChemProps qw(joback_pc);
  printf "%.10f\n", joback_pc( 10, 0.02 );
  ```

  Printed result:

  ```text
  6399999.9999999972
  ```

- **Method:** Joback: `1e5 / (0.113 + 0.0032 atoms - sum)²`.

### `joback_tb`

- **In plain words:** Estimates the normal boiling point of a chemical from the groups in its molecule.
- **Call:** `my $value = joback_tb($sum);` The twin `joback_tb_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | the Joback group sum for boiling point | finite |

- **Result:** A Perl number (a double). The normal boiling point in K.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `sum` is not finite, or the result is below 0 or does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: joback_tb -->

  ```perl example
  use Math::RiceMath::ChemProps qw(joback_tb);
  printf "%.10f\n", joback_tb( 100 );
  ```

  Printed result:

  ```text
  298.0000000000
  ```

- **Method:** Joback: `198 + sum`.

### `joback_tc`

- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its group sum.
- **Call:** `my $value = joback_tc($tb, $sum);` The twin `joback_tc_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tb` | number | K | normal boiling point in K | above 0 |
  | `sum` | number | none | the Joback group sum for critical temperature | finite |

- **Result:** A Perl number (a double). The critical temperature in K.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `tb` or `sum` is not finite, `tb` is 0 or less, or the result is below 0 or does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: joback_tc -->

  ```perl example
  use Math::RiceMath::ChemProps qw(joback_tc);
  printf "%.10f\n", joback_tc( 400, 0.5 );
  ```

  Printed result:

  ```text
  489.8958971219
  ```

- **Method:** Joback: `tb / (0.584 + 0.965 sum - sum²)`.

### `joback_tm`

- **In plain words:** Estimates the melting point of a chemical from the groups in its molecule.
- **Call:** `my $value = joback_tm($sum);` The twin `joback_tm_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | the Joback group sum for melting point | finite |

- **Result:** A Perl number (a double). The melting point in K.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `sum` is not finite, or the result is below 0 or does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: joback_tm -->

  ```perl example
  use Math::RiceMath::ChemProps qw(joback_tm);
  printf "%.10f\n", joback_tm( 50 );
  ```

  Printed result:

  ```text
  172.5000000000
  ```

- **Method:** Joback: `122.5 + sum`.

### `joback_vc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Call:** `my $value = joback_vc($sum);` The twin `joback_vc_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | the Joback group sum for critical volume | finite |

- **Result:** A Perl number (a double). The critical volume in m³/mol.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `sum` is not finite, or the result is below 0 or does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: joback_vc -->

  ```perl example
  use Math::RiceMath::ChemProps qw(joback_vc);
  printf "%.10f\n", joback_vc( 100 );
  ```

  Printed result:

  ```text
  0.0001175000
  ```

- **Method:** Joback: `(17.5 + sum) * 1e-6`.

### `joback_viscosity`

- **In plain words:** Estimates the viscosity of a liquid at a given temperature from the groups in its molecule.
- **Call:** `my $value = joback_viscosity($mw, $sums, $t);` The twin `joback_viscosity_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mw` | number | g/mol | molar mass in g/mol | above 0 |
  | `sums` | arrayref of 2 numbers | none | two Joback group sums for viscosity | finite |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). The viscosity in Pa s.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, `mw` or `t` is 0 or less, or the result is below 0 or does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: joback_viscosity -->

  ```perl example
  use Math::RiceMath::ChemProps qw(joback_viscosity);
  printf "%.10f\n", joback_viscosity( 100, [ 500, -2 ], 300 );
  ```

  Printed result:

  ```text
  0.0001333016
  ```

- **Method:** Joback: `mw * exp((s0 - 597.82) / t + s1 - 11.202)`.

### `lee_kesler_acentric`

- **In plain words:** Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature.
- **Call:** `my $value = lee_kesler_acentric($tc, $pc, $tb);` The twin `lee_kesler_acentric_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | critical temperature in K | above 0 |
  | `pc` | number | Pa | critical pressure in Pa | above 0 |
  | `tb` | number | K | normal boiling point in K | above 0, below `tc` |

- **Result:** A Perl number (a double). The acentric factor. It has no unit.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: lee_kesler_acentric -->

  ```perl example
  use Math::RiceMath::ChemProps qw(lee_kesler_acentric);
  printf "%.10f\n", lee_kesler_acentric( 600, 5e6, 400 );
  ```

  Printed result:

  ```text
  0.4385597652
  ```

- **Method:** The Lee-Kesler equation solved for the acentric factor at the normal boiling point.

### `lee_kesler_pressure`

- **In plain words:** Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers.
- **Call:** `my $value = lee_kesler_pressure($tc, $pc, $omega, $t);` The twin `lee_kesler_pressure_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | critical temperature in K | above 0 |
  | `pc` | number | Pa | critical pressure in Pa | above 0 |
  | `omega` | number | none | acentric factor | finite |
  | `t` | number | K | temperature in K | above 0, not above `tc` |

- **Result:** A Perl number (a double). The vapor pressure in Pa.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: lee_kesler_pressure -->

  ```perl example
  use Math::RiceMath::ChemProps qw(lee_kesler_pressure);
  printf "%.10f\n", lee_kesler_pressure( 600, 5e6, 0.25, 400 );
  ```

  Printed result:

  ```text
  171107.0204056975
  ```

- **Method:** The Lee-Kesler corresponding-states equation, with the reduced temperature and the acentric factor.

### `letsou_stiel_viscosity`

- **In plain words:** Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor.
- **Call:** `my $value = letsou_stiel_viscosity($tc, $pc, $omega, $mw, $t);` The twin `letsou_stiel_viscosity_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | critical temperature in K | above 0 |
  | `pc` | number | Pa | critical pressure in Pa | above 0 |
  | `omega` | number | none | acentric factor | finite |
  | `mw` | number | g/mol | molar mass in g/mol | above 0 |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). The viscosity in Pa s.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, `tc`, `pc`, `mw` or `t` is 0 or less, or the result is 0 or less (the temperature is above the range of the method). Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: letsou_stiel_viscosity -->

  ```perl example
  use Math::RiceMath::ChemProps qw(letsou_stiel_viscosity);
  printf "%.10f\n", letsou_stiel_viscosity( 600, 5e6, 0.25, 100, 300 );
  ```

  Printed result:

  ```text
  0.0004421438
  ```

- **Method:** The Letsou-Stiel correlation with the reduced temperature.

### `lydersen_pc`

- **In plain words:** Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum.
- **Call:** `my $value = lydersen_pc($mw, $sum);` The twin `lydersen_pc_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mw` | number | g/mol | molar mass in g/mol | above 0 |
  | `sum` | number | none | the Lydersen group sum | finite |

- **Result:** A Perl number (a double). The critical pressure in Pa.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, `mw` is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: lydersen_pc -->

  ```perl example
  use Math::RiceMath::ChemProps qw(lydersen_pc);
  printf "%.10f\n", lydersen_pc( 100, 5 );
  ```

  Printed result:

  ```text
  355331.8183731011
  ```

- **Method:** Lydersen: `101325 mw / (0.34 + sum)²`.

### `lydersen_tc`

- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum.
- **Call:** `my $value = lydersen_tc($tb, $sum);` The twin `lydersen_tc_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tb` | number | K | normal boiling point in K | above 0 |
  | `sum` | number | none | the Lydersen group sum | finite |

- **Result:** A Perl number (a double). The critical temperature in K.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, `tb` is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: lydersen_tc -->

  ```perl example
  use Math::RiceMath::ChemProps qw(lydersen_tc);
  printf "%.10f\n", lydersen_tc( 400, 1 );
  ```

  Printed result:

  ```text
  705.4673721340
  ```

- **Method:** Lydersen: `tb / (0.567 + sum - sum²)`.

### `lydersen_vc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Call:** `my $value = lydersen_vc($sum);` The twin `lydersen_vc_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | the Lydersen group sum | finite |

- **Result:** A Perl number (a double). The critical volume in m³/mol.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `sum` is not finite, or the result is 0 or less or does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: lydersen_vc -->

  ```perl example
  use Math::RiceMath::ChemProps qw(lydersen_vc);
  printf "%.10f\n", lydersen_vc( 100 );
  ```

  Printed result:

  ```text
  0.0001400000
  ```

- **Method:** Lydersen: `(40 + sum) * 1e-6`.

### `nasa7_cp_r`

- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range.
- **Call:** `my $value = nasa7_cp_r($a, $t);` The twin `nasa7_cp_r_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | arrayref of 7 numbers | none | seven coefficients | finite |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). `cp / R`. It has no unit.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: nasa7_cp_r -->

  ```perl example
  use Math::RiceMath::ChemProps qw(nasa7_cp_r);
  printf "%.10f\n", nasa7_cp_r( [ 3.5, 1e-3, 0, 0, 0, -1000, 2 ], 300 );
  ```

  Printed result:

  ```text
  3.8000000000
  ```

- **Method:** The NASA 7-term polynomial for heat capacity.

### `nasa7_h_rt`

- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries.
- **Call:** `my $value = nasa7_h_rt($a, $t);` The twin `nasa7_h_rt_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | arrayref of 7 numbers | none | seven coefficients | finite |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). `h / (R t)`. It has no unit.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: nasa7_h_rt -->

  ```perl example
  use Math::RiceMath::ChemProps qw(nasa7_h_rt);
  printf "%.10f\n", nasa7_h_rt( [ 3.5, 1e-3, 0, 0, 0, -1000, 2 ], 300 );
  ```

  Printed result:

  ```text
  0.3166666667
  ```

- **Method:** The NASA 7-term polynomial for enthalpy.

### `nasa7_s_r`

- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy.
- **Call:** `my $value = nasa7_s_r($a, $t);` The twin `nasa7_s_r_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | arrayref of 7 numbers | none | seven coefficients | finite |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). `s / R`. It has no unit.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: nasa7_s_r -->

  ```perl example
  use Math::RiceMath::ChemProps qw(nasa7_s_r);
  printf "%.10f\n", nasa7_s_r( [ 3.5, 1e-3, 0, 0, 0, -1000, 2 ], 300 );
  ```

  Printed result:

  ```text
  22.2632386613
  ```

- **Method:** The NASA 7-term polynomial for entropy.

### `nasa9_cp_r`

- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Call:** `my $value = nasa9_cp_r($a, $t);` The twin `nasa9_cp_r_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | arrayref of 9 numbers | none | nine coefficients | finite |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). `cp / R`. It has no unit.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: nasa9_cp_r -->

  ```perl example
  use Math::RiceMath::ChemProps qw(nasa9_cp_r);
  printf "%.10f\n", nasa9_cp_r( [ 0, 0, 3.5, 1e-3, 0, 0, 0, -1000, 2 ], 300 );
  ```

  Printed result:

  ```text
  3.8000000000
  ```

- **Method:** The NASA 9-term polynomial for heat capacity.

### `nasa9_h_rt`

- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers.
- **Call:** `my $value = nasa9_h_rt($a, $t);` The twin `nasa9_h_rt_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | arrayref of 9 numbers | none | nine coefficients | finite |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). `h / (R t)`. It has no unit.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: nasa9_h_rt -->

  ```perl example
  use Math::RiceMath::ChemProps qw(nasa9_h_rt);
  printf "%.10f\n", nasa9_h_rt( [ 0, 0, 3.5, 1e-3, 0, 0, 0, -1000, 2 ], 300 );
  ```

  Printed result:

  ```text
  0.3166666667
  ```

- **Method:** The NASA 9-term polynomial for enthalpy.

### `nasa9_s_r`

- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Call:** `my $value = nasa9_s_r($a, $t);` The twin `nasa9_s_r_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | arrayref of 9 numbers | none | nine coefficients | finite |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). `s / R`. It has no unit.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: nasa9_s_r -->

  ```perl example
  use Math::RiceMath::ChemProps qw(nasa9_s_r);
  printf "%.10f\n", nasa9_s_r( [ 0, 0, 3.5, 1e-3, 0, 0, 0, -1000, 2 ], 300 );
  ```

  Printed result:

  ```text
  22.2632386613
  ```

- **Method:** The NASA 9-term polynomial for entropy.

### `parse_record`

- **In plain words:** Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line.
- **Call:** `my $record = parse_record($line);` The twin `parse_record_f32` takes the same arguments and gives the same result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `line` | text | none | text with 8 fields separated by `;`: name, InChIKey, PubChem CID, property, form, `tmin`, `tmax` and the coefficients. InChIKey and CID may be empty. `tmin` must be above 0 and `tmax` above `tmin` | see meaning |

- **Result:** A `Math::RiceMath::ChemProps::FFI::Record` object. An empty line or a line that starts with `#` gives a blank object. Its fields are `present` (1 for a record, 0 for a blank object), `form` (a code from 0 to 11: Antoine, Wagner25, Wagner36, Dippr100, Dippr101, Dippr102, Dippr104, Dippr105, Dippr106, Dippr107, Nasa7, Shomate), `count` (how many coefficients), `tmin` and `tmax` (K), and `coefficients` (an arrayref of eight numbers). The object holds numbers only. It does not keep the text of the line or the name of the chemical.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: The line has not 8 fields, the name, InChIKey or CID is not valid, the form is not known, `tmin` or `tmax` is not a valid number in order, or the count of the coefficients is wrong for the form or one of them is not a finite number. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: parse_record -->

  ```perl example
  use Math::RiceMath::ChemProps qw(parse_record);
  my $record = parse_record("example;;;cp J/(mol K);dippr100;200;400;30 0.01 0 0 0");
  print join( q{ }, $record->present, $record->form, $record->count, $record->tmin, $record->tmax ), "\n";
  ```

  Printed result:

  ```text
  1 3 5 200 400
  ```

- **Method:** The function splits the line, checks each field in order and keeps the coefficients in the record.

### `pitzer_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor.
- **Call:** `my $value = pitzer_enthalpy($tc, $omega, $t);` The twin `pitzer_enthalpy_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | critical temperature in K | above 0 |
  | `omega` | number | none | acentric factor | finite |
  | `t` | number | K | temperature in K | above 0, not above `tc` |

- **Result:** A Perl number (a double). The enthalpy of vaporization in J/mol.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result is below 0. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: pitzer_enthalpy -->

  ```perl example
  use Math::RiceMath::ChemProps qw(pitzer_enthalpy);
  printf "%.10f\n", pitzer_enthalpy( 600, 0.25, 400 );
  ```

  Printed result:

  ```text
  32214.7298074546
  ```

- **Method:** The Pitzer corresponding-states equation.

### `rackett_volume`

- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid.
- **Call:** `my $value = rackett_volume($tc, $pc, $zra, $t);` The twin `rackett_volume_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | critical temperature in K | above 0 |
  | `pc` | number | Pa | critical pressure in Pa | above 0 |
  | `zra` | number | none | the Rackett factor | above 0, no unit |
  | `t` | number | K | temperature in K | above 0, not above `tc` |

- **Result:** A Perl number (a double). The molar volume in m³/mol.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, one is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: rackett_volume -->

  ```perl example
  use Math::RiceMath::ChemProps qw(rackett_volume);
  printf "%.10f\n", rackett_volume( 600, 5e6, 0.25, 300 );
  ```

  Printed result:

  ```text
  0.0000799953
  ```

- **Method:** The Spencer-Danner form of the Rackett equation.

### `rackett_volume_ref`

- **In plain words:** Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature.
- **Call:** `my $value = rackett_volume_ref($tc, $zra, $t_ref, $v_ref, $t);` The twin `rackett_volume_ref_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | critical temperature in K | above 0 |
  | `zra` | number | none | the Rackett factor | above 0 |
  | `t_ref` | number | K | the known temperature in K | above 0, not above `tc` |
  | `v_ref` | number | m³/mol | the volume at `t_ref` in m³/mol | above 0 |
  | `t` | number | K | new temperature in K | above 0, not above `tc` |

- **Result:** A Perl number (a double). The molar volume at `t` in m³/mol.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, one is 0 or less, `t_ref` or `t` is above `tc`, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: rackett_volume_ref -->

  ```perl example
  use Math::RiceMath::ChemProps qw(rackett_volume_ref);
  printf "%.10f\n", rackett_volume_ref( 600, 0.25, 300, 8e-5, 350 );
  ```

  Printed result:

  ```text
  0.0000847538
  ```

- **Method:** The Rackett equation, scaled by the known volume at the reference temperature.

### `record_eval`

- **In plain words:** Works out the property of a record at a temperature. It picks the right equation from the form of the record.
- **Call:** `my $value = record_eval($record, $t);` The twin `record_eval_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `record` | record object | none | a record from `parse_record` | see meaning |
  | `t` | number | K | temperature in K | above 0, from `tmin` to `tmax` of the record |

- **Result:** A Perl number (a double). The property, in the unit of the coefficients of the record.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: `t` is not finite, is 0 or less or is outside the range of the record, or the equation of the form fails. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: record_eval -->

  ```perl example
  use Math::RiceMath::ChemProps qw(parse_record record_eval);
  my $record = parse_record("example;;;cp J/(mol K);dippr100;200;400;30 0.01 0 0 0");
  printf "%.10f\n", record_eval( $record, 300 );
  ```

  Printed result:

  ```text
  33.0000000000
  ```

- **Method:** The function calls the function of the form of the record (Antoine, Wagner, DIPPR, NASA 7 or Shomate).

### `riedel_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point.
- **Call:** `my $value = riedel_enthalpy($tc, $pc, $tb);` The twin `riedel_enthalpy_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | critical temperature in K | above 0 |
  | `pc` | number | Pa | critical pressure in Pa | above 0 |
  | `tb` | number | K | normal boiling point in K | above 0, below `tc` |

- **Result:** A Perl number (a double). The enthalpy of vaporization at `tb` in J/mol.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: riedel_enthalpy -->

  ```perl example
  use Math::RiceMath::ChemProps qw(riedel_enthalpy);
  printf "%.10f\n", riedel_enthalpy( 600, 5e6, 400 );
  ```

  Printed result:

  ```text
  40018.4407894539
  ```

- **Method:** The Riedel equation.

### `sato_riedel_conductivity`

- **In plain words:** Estimates how well a liquid carries heat. You need its critical and boiling temperatures.
- **Call:** `my $value = sato_riedel_conductivity($tc, $tb, $mw, $t);` The twin `sato_riedel_conductivity_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | critical temperature in K | above 0 |
  | `tb` | number | K | normal boiling point in K | above 0, below `tc` |
  | `mw` | number | g/mol | molar mass in g/mol | above 0 |
  | `t` | number | K | temperature in K | above 0, not above `tc` |

- **Result:** A Perl number (a double). The thermal conductivity in W/(m K).
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, an input is 0 or less, `tb` is not below `tc`, `t` is above `tc`, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: sato_riedel_conductivity -->

  ```perl example
  use Math::RiceMath::ChemProps qw(sato_riedel_conductivity);
  printf "%.10f\n", sato_riedel_conductivity( 600, 400, 100, 300 );
  ```

  Printed result:

  ```text
  0.1372582448
  ```

- **Method:** The Sato-Riedel correlation.

### `shomate_cp`

- **In plain words:** Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers.
- **Call:** `my $value = shomate_cp($c, $t);` The twin `shomate_cp_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | arrayref of 8 numbers | none | eight coefficients `[A, B, C, D, E, F, G, H]` | finite |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). The heat capacity in J/(mol K).
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: shomate_cp -->

  ```perl example
  use Math::RiceMath::ChemProps qw(shomate_cp);
  printf "%.10f\n", shomate_cp( [ 25, 10, 2, -1, 0.1, -200, 200, -5 ], 300 );
  ```

  Printed result:

  ```text
  29.2641111111
  ```

- **Method:** The Shomate equation for heat capacity, with `t / 1000` as the variable.

### `shomate_enthalpy`

- **In plain words:** Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`.
- **Call:** `my $value = shomate_enthalpy($c, $t);` The twin `shomate_enthalpy_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | arrayref of 8 numbers | none | eight coefficients | finite |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). The enthalpy change from 298.15 K, in kJ/mol.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: shomate_enthalpy -->

  ```perl example
  use Math::RiceMath::ChemProps qw(shomate_enthalpy);
  printf "%.10f\n", shomate_enthalpy( [ 25, 10, 2, -1, 0.1, -200, 200, -5 ], 300 );
  ```

  Printed result:

  ```text
  -187.3673583333
  ```

- **Method:** The Shomate equation for enthalpy.

### `shomate_entropy`

- **In plain words:** Tells you the entropy of one mole of an ideal gas at the temperature `t`.
- **Call:** `my $value = shomate_entropy($c, $t);` The twin `shomate_entropy_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | arrayref of 8 numbers | none | eight coefficients | finite |
  | `t` | number | K | temperature in K | above 0 |

- **Result:** A Perl number (a double). The entropy in J/(mol K).
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: shomate_entropy -->

  ```perl example
  use Math::RiceMath::ChemProps qw(shomate_entropy);
  printf "%.10f\n", shomate_entropy( [ 25, 10, 2, -1, 0.1, -200, 200, -5 ], 300 );
  ```

  Printed result:

  ```text
  172.4261243363
  ```

- **Method:** The Shomate equation for entropy.

### `wagner36_pressure`

- **In plain words:** Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form.
- **Call:** `my $value = wagner36_pressure($coef, $tc, $pc, $t);` The twin `wagner36_pressure_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coef` | arrayref of 4 numbers | none | four Wagner numbers `[A, B, C, D]` | finite, no unit |
  | `tc` | number | K | critical temperature in K | finite, above 0 |
  | `pc` | number | none | critical pressure | finite, above 0 |
  | `t` | number | K | temperature in K | finite, above 0, not above `tc` |

- **Result:** A Perl number (a double). The vapor pressure, in the unit of `pc`.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: wagner36_pressure -->

  ```perl example
  use Math::RiceMath::ChemProps qw(wagner36_pressure);
  printf "%.10f\n", wagner36_pressure( [ -7.5, 1.5, -2.5, -3 ], 600, 5e6, 400 );
  ```

  Printed result:

  ```text
  156827.1376852588
  ```

- **Method:** The Wagner equation with the powers 1, 1.5, 3 and 6 of the distance from the critical point.

### `wagner_pressure`

- **In plain words:** Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit.
- **Call:** `my $value = wagner_pressure($coef, $tc, $pc, $t);` The twin `wagner_pressure_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coef` | arrayref of 4 numbers | none | four Wagner numbers `[A, B, C, D]` | finite, no unit |
  | `tc` | number | K | critical temperature in K | finite, above 0 |
  | `pc` | number | none | critical pressure | finite, above 0 |
  | `t` | number | K | temperature in K | finite, above 0, not above `tc` |

- **Result:** A Perl number (a double). The vapor pressure, in the unit of `pc`. At `t = tc` the result is `pc`.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: wagner_pressure -->

  ```perl example
  use Math::RiceMath::ChemProps qw(wagner_pressure);
  printf "%.10f\n", wagner_pressure( [ -7.5, 1.5, -2.5, -3 ], 600, 5e6, 400 );
  ```

  Printed result:

  ```text
  139927.5463573542
  ```

- **Method:** The Wagner equation with the powers 1, 1.5, 2.5 and 5 of the distance from the critical point.

### `watson_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature.
- **Call:** `my $value = watson_enthalpy($tc, $t_ref, $h_ref, $n, $t);` The twin `watson_enthalpy_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | critical temperature in K | above 0 |
  | `t_ref` | number | K | the known temperature in K | above 0, below `tc` |
  | `h_ref` | number | J/mol | the heat at `t_ref` in J/mol | above 0 |
  | `n` | number | none | the Watson exponent | above 0; 0.38 is common |
  | `t` | number | K | new temperature in K | above 0, not above `tc` |

- **Result:** A Perl number (a double). The enthalpy of vaporization at `t`, in the unit of `h_ref`.
- **Errors:** The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. Cause: An input is not finite, one is 0 or less, `t_ref` is not below `tc`, `t` is above `tc`, or the result is below 0. Correct the input that the error names in its `field`.
- **Example:**

  <!-- example: watson_enthalpy -->

  ```perl example
  use Math::RiceMath::ChemProps qw(watson_enthalpy);
  printf "%.10f\n", watson_enthalpy( 600, 350, 30000, 0.38, 400 );
  ```

  Printed result:

  ```text
  27561.0303778975
  ```

- **Method:** The Watson scaling law, `h = h_ref ((tc - t) / (tc - t_ref))^n`.

## Errors

A failed call throws an object. Its class is `Math::RiceMath::ChemProps::Error` or one of its subclasses, all in the namespace `Math::RiceMath::ChemProps::Error::`:

- `InvalidInput`: an input is wrong.
- `NoValue`: the inputs are valid but the result has no value, for example it does not fit the number type.
- `NullPointer`, `Panic` and `UnknownError`: faults of the C library. You should not see them.
- `LibraryNotFound`: no C library file was found.

Catch a call with `eval`. Save `$@` at once, because the next statement can change it. Then test it with `ref` and `isa` before you call a method:

```perl
my $value = eval { antoine_pressure( 4.5, 1500, -60, 60 ) };
my $error = $@;
if ( ref $error && $error->isa('Math::RiceMath::ChemProps::Error::InvalidInput') ) {
    print "Bad input: ", $error->field, "\n";
}
```

The error object has these methods:

- `status`: the full status code of the C call.
- `kind` and `kind_name`: the kind as a number and as a word, for example `invalid_input`.
- `position`: the zero-based position of the argument in the call, or -1 when there is none.
- `field`: the name of the input that is wrong, for example `t`.
- `reason`: a short text of what is wrong.
- `expected`, `found`, `index`, `expected_value` and `found_value`: always `undef` for now, because the C library does not set them.
- `message`: a readable text. The object gives the same text when you print it.

`LibraryNotFound` gives `kind_name` and `reason`. Its other fields are `undef`. The binding keeps no shared state of the last error. A wrong count of arguments or a wrong array length can also die with a plain text message, not an object.

## Number types

- Every number is a Perl number. The module passes it to the C library as a double (64 bits). Use a Perl built with double-precision numbers.
- Each function has a twin with the suffix `_f32`. The twin rounds each real input to a single-precision `float` (32 bits), computes, and returns the result as a Perl number. The Rust core computes in double precision and rounds the result to `float`.
- Arrays are array references of exactly the length that the function table gives.
- Text is encoded as UTF-8 before the call.
- `is_inchikey` returns the integer 1 or 0. `parse_record` returns an object that holds doubles.
- `record_eval_f32` rounds only the temperature and the result to `float`.

## Accuracy

The module has no formulas of its own. It calls the same Rust core as the other languages. The project compared the core with an independent check on test inputs. The report is [docs/validation-report.json](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/validation-report.json). A test of the Perl binding runs the same inputs through the module and compares each result with the result of the Rust core. The two give the same numbers, because both use the same function. A `_f32` twin has the error of single precision (about 1 part in 10 million) in its result.

### wagner_temperature

`wagner_temperature(coef, tc, pc, p, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `coef`: 4 finite coefficients; `tc`: a finite scalar; `pc`: a finite scalar; `p`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `wagner_temperature` | K |
| `wagner_temperature_f32` | same, with float inputs |

<!-- expansion-example: wagner_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(wagner_temperature);
printf "%.6f\n", wagner_temperature( [-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### wagner36_temperature

`wagner36_temperature(coef, tc, pc, p, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `coef`: 4 finite coefficients; `tc`: a finite scalar; `pc`: a finite scalar; `p`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `wagner36_temperature` | K |
| `wagner36_temperature_f32` | same, with float inputs |

<!-- expansion-example: wagner36_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(wagner36_temperature);
printf "%.6f\n", wagner36_temperature( [-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### dippr_100_temperature

`dippr_100_temperature(c, y, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `c`: 5 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `dippr_100_temperature` | K |
| `dippr_100_temperature_f32` | same, with float inputs |

<!-- expansion-example: dippr_100_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(dippr_100_temperature);
printf "%.6f\n", dippr_100_temperature( [2.0, 0.5, 0.0, 0.0, 0.0], 127.0, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### dippr_101_temperature

`dippr_101_temperature(c, y, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `c`: 5 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `dippr_101_temperature` | K |
| `dippr_101_temperature_f32` | same, with float inputs |

<!-- expansion-example: dippr_101_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(dippr_101_temperature);
printf "%.6f\n", dippr_101_temperature( [1.0, -100.0, 0.0, 0.0, 0.0], 1.8221188003905089, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### dippr_102_temperature

`dippr_102_temperature(c, y, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `c`: 4 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `dippr_102_temperature` | K |
| `dippr_102_temperature_f32` | same, with float inputs |

<!-- expansion-example: dippr_102_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(dippr_102_temperature);
printf "%.6f\n", dippr_102_temperature( [1.0, 1.0, 0.0, 0.0], 250.0, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### dippr_104_temperature

`dippr_104_temperature(c, y, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `c`: 5 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `dippr_104_temperature` | K |
| `dippr_104_temperature_f32` | same, with float inputs |

<!-- expansion-example: dippr_104_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(dippr_104_temperature);
printf "%.6f\n", dippr_104_temperature( [1.0, 100.0, 0.0, 0.0, 0.0], 1.4, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### dippr_105_temperature

`dippr_105_temperature(c, y, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `c`: 4 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `dippr_105_temperature` | K |
| `dippr_105_temperature_f32` | same, with float inputs |

<!-- expansion-example: dippr_105_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(dippr_105_temperature);
printf "%.6f\n", dippr_105_temperature( [1.0, 0.25, 600.0, 0.3], 13.008606632701007, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### dippr_106_temperature

`dippr_106_temperature(c, tc, y, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `c`: 5 finite coefficients; `tc`: a finite scalar; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `dippr_106_temperature` | K |
| `dippr_106_temperature_f32` | same, with float inputs |

<!-- expansion-example: dippr_106_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(dippr_106_temperature);
printf "%.6f\n", dippr_106_temperature( [0.5, 0.3, 0.0, 0.0, 0.0], 600.0, 0.4253486341099755, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### dippr_107_temperature

`dippr_107_temperature(c, y, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `c`: 5 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `dippr_107_temperature` | K |
| `dippr_107_temperature_f32` | same, with float inputs |

<!-- expansion-example: dippr_107_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(dippr_107_temperature);
printf "%.6f\n", dippr_107_temperature( [1.0, 100.0, 500.0, 0.0, 300.0], 31.408731935228438, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### kay_tc

`kay_tc(x, tc)`

Computes the mixture average. Inputs: `x`: a vector in component order; `tc`: a vector in component order. Vectors have the same nonzero length. Mole fractions are nonnegative and sum to 1 within `1e-9`. Critical temperatures and pressures are positive; acentric factors are finite. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `kay_tc` | K |
| `kay_tc_f32` | same, with float inputs |

<!-- expansion-example: kay_tc -->

```perl example
use Math::RiceMath::ChemProps qw(kay_tc);
printf "%.6f\n", kay_tc( [0.25, 0.75], [400.0, 520.0] );
```

Printed result:

```text
490.000000
```

### kay_pc

`kay_pc(x, pc)`

Computes the mixture average. Inputs: `x`: a vector in component order; `pc`: a vector in component order. Vectors have the same nonzero length. Mole fractions are nonnegative and sum to 1 within `1e-9`. Critical temperatures and pressures are positive; acentric factors are finite. Result: the caller pressure unit. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `kay_pc` | the caller pressure unit |
| `kay_pc_f32` | same, with float inputs |

<!-- expansion-example: kay_pc -->

```perl example
use Math::RiceMath::ChemProps qw(kay_pc);
printf "%.6f\n", kay_pc( [0.25, 0.75], [4000000.0, 3100000.0] );
```

Printed result:

```text
3325000.000000
```

### kay_omega

`kay_omega(x, omega)`

Computes the mixture average. Inputs: `x`: a vector in component order; `omega`: a vector in component order. Vectors have the same nonzero length. Mole fractions are nonnegative and sum to 1 within `1e-9`. Critical temperatures and pressures are positive; acentric factors are finite. Result: dimensionless. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `kay_omega` | dimensionless |
| `kay_omega_f32` | same, with float inputs |

<!-- expansion-example: kay_omega -->

```perl example
use Math::RiceMath::ChemProps qw(kay_omega);
printf "%.6f\n", kay_omega( [0.25, 0.75], [0.1, 0.3] );
```

Printed result:

```text
0.250000
```

### lorentz_sigma

`lorentz_sigma(sigma_i, sigma_j)`

Combines the parameters of two unlike molecules. Inputs: `sigma_i`: a finite scalar; `sigma_j`: a finite scalar. Diameters are positive and use the same unit. Result: the input length unit. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `lorentz_sigma` | the input length unit |
| `lorentz_sigma_f32` | same, with float inputs |

<!-- expansion-example: lorentz_sigma -->

```perl example
use Math::RiceMath::ChemProps qw(lorentz_sigma);
printf "%.6f\n", lorentz_sigma( 3.0, 4.0 );
```

Printed result:

```text
3.500000
```

### berthelot_epsilon

`berthelot_epsilon(eps_i, eps_j, k_ij)`

Combines the parameters of two unlike molecules. Inputs: `eps_i`: a finite scalar; `eps_j`: a finite scalar; `k_ij`: a finite scalar. Energies are nonnegative and use the same unit. The dimensionless `k_ij` is less than 1. Result: the input energy unit. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `berthelot_epsilon` | the input energy unit |
| `berthelot_epsilon_f32` | same, with float inputs |

<!-- expansion-example: berthelot_epsilon -->

```perl example
use Math::RiceMath::ChemProps qw(berthelot_epsilon);
printf "%.6f\n", berthelot_epsilon( 100.0, 400.0, 0.0 );
```

Printed result:

```text
200.000000
```


## Release notes

Newest first. This list holds only what a Perl user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-chem-props/blob/main/CHANGELOG.md).

- **Unreleased:** no change for a user after the last release.
- **Perl 0.1.1 (source distribution, no registry):** `Math::RiceMath::ChemProps` is in the `perl/` folder of the repository. It is not on CPAN. It has the 60 functions of this page, each with an `_f32` twin, the error classes, and a documented example.
- **Rust 0.1.1 (2026-12-08):** patch release of the core crate. The functions do not change.
- **Rust 0.1.0 (2026-12-07):** first release of the core crate. All the functions of this page come from it. The library holds no property data.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-chem-props/issues).

## Technical notes

This part is for people who maintain the binding.

### Why this route

FFI::Platypus calls the [C library](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md), which computes results in the Rust
core. The binding has no separate implementation of the correlations and needs
no Perl XS extension of its own. FFI::Platypus 2.00 or newer is the only runtime
dependency beyond Perl 5.20 and its core modules. Tests use Test2::V0.

### Build and library location

From the repository root, with those Perl dependencies already installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-chem-props-capi
perl -Iperl/lib perl/examples/example.pl
```

`-Iperl/lib` makes the checkout's module importable. On Linux the default library
is `target/release/libricemath_chem_props_capi.so`; on macOS it is
`target/release/libricemath_chem_props_capi.dylib`. The default is relative to the
module's checkout, not the working directory. For another library location, set
`RICEMATH_CHEM_PROPS_LIB` to an existing shared-library file before the first call:

```sh
RICEMATH_CHEM_PROPS_LIB="$PWD/target/release/libricemath_chem_props_capi.so" perl -Iperl/lib perl/examples/example.pl
```

If the environment path does not exist, the loader tries the checkout default.
If neither exists, the first library call throws `LibraryNotFound`. A library
that exists but cannot load, or lacks a symbol, can produce an FFI loader error.
A packaged installation still needs the separately built C library and usually
an explicit environment path. To build/install the Perl modules locally, use
`perl Makefile.PL`, `make`, and `make install` inside `perl/` with a suitable Perl
installation prefix. The distribution does not bundle the C library.

The C library is described in [the C page](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md). Codes and details of the C errors are in [C codes and details](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md#codes-and-details). Domains and the order of coefficients are in [the specifications](https://github.com/ricemath/ricemath-chem-props/blob/main/spec/).

### Lint and tests

Run `tools/gate.sh` from the repository root; successful completion ends with
`GATE GREEN`. Its Perl steps check every `.pm`, `.t`, `.pl`, and `Makefile.PL`
with `perl -c`, check module POD with `podchecker`, run `perlcritic` at severity 3
with `perl/.perlcriticrc` when available, and compare `perltidy -st` output with
each file using `perl/.perltidyrc` when available. A lint exception must use
`## no critic (Policy::Name) -- reason`, naming the precise policy and reason.

When FFI::Platypus and Test2::V0 are available, the gate builds the C library and
Rust fixture replay helper, sets `RICEMATH_CHEM_PROPS_LIB` and
`RICEMATH_CHEM_PROPS_RESULTS`, and runs `prove -I perl/lib -r perl/t`. When either
Perl dependency is missing, that prove step prints a reason and is skipped.
The existing replay tests compare generated fixtures against Rust results;
no expected property values are handwritten in fixtures.

For the documentation and packaging checks alone, after building the C library:

```sh
prove -I perl/lib perl/t/20-docs.t perl/t/21-dist.t
```

`20-docs.t` checks every optional export is in the API table, the Perl block below
is exactly the example script, and each output line matches the marked block.
A difference names the output line. `21-dist.t` copies `perl/` to a temporary
directory outside the checkout, runs `perl Makefile.PL`, `make distcheck`, and
`make dist`, and checks the manifest and resulting tarball. It cleans up the
copy and skips with a reason when `make` is unavailable. These checks publish
nothing and leave no build or archive files in `perl/`.

The page test `perl/t/20-docs.t` checks that every export is in the function table, that the full script is the block of this page, and that each output line matches. It also runs each block marked `perl example` and compares its output with the block after it. The Rust test `tests/perl_page_examples.rs` replays each example call through the Rust core and compares the result with the page.

Not in this language: batch_kernel, dippr_100_batch, nasa7_cp_r_batch, shomate_cp_batch (the batch functions of the Rust crate).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
