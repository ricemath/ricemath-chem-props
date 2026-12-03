# Perl binding

## Status

`Math::RiceMath::ChemProps` version 0.1.0 is a local source distribution in
`perl/`. It is not on CPAN. It embeds no property data: coefficients and group
contributions are caller inputs. The example inputs below are invented and
describe no fluid.

## Why this route

FFI::Platypus calls the [C library](c-api.md), which computes results in the Rust
core. The binding has no separate implementation of the correlations and needs
no Perl XS extension of its own. FFI::Platypus 2.00 or newer is the only runtime
dependency beyond Perl 5.20 and its core modules. Tests use Test2::V0.

## Setup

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

## API

Import only the functions needed with `use Math::RiceMath::ChemProps qw(...)`;
there are no default exports. Arguments are positional in the order below.
Array arguments are array references of exactly the indicated length. The two
`group_sum` arrays have equal lengths, may be empty, and have nonnegative counts.
Text is encoded as UTF-8 before calling C.

Each row explicitly names the double function and its `_f32` twin. Both return
Perl numbers; the twin converts real inputs to C float and returns the float
result as a Perl number. The Rust core computes in f64 before rounding its
result. Use a Perl built with double-precision numeric support for this API.
See [the specifications](../spec/) for full domains and coefficient order.
Temperatures are K, pressures Pa, molar volumes m³/mol, molar mass g/mol,
viscosity Pa s, and conductivity W/(m K). Antoine and DIPPR units follow caller
coefficients. NASA ratios are dimensionless. Shomate enthalpy is kJ/mol, heat
capacity and entropy J/(mol K). Chapman-Enskog uses sigma in angstrom and eps_k
in K. Group sums use the contribution units of their respective methods.

| Functions | Arguments in order | Result |
|---|---|---|
| `acentric_factor`, `acentric_factor_f32` | `$pc`, `$psat` | number: Acentric factor (unitless) |
| `ambrose_walton_pressure`, `ambrose_walton_pressure_f32` | `$tc`, `$pc`, `$omega`, `$t` | number: Vapor pressure (Pa) (Ambrose-Walton) |
| `antoine_pressure`, `antoine_pressure_f32` | `$a`, `$b`, `$c`, `$t` | number: Vapor pressure (coefficient pressure units) (Antoine) |
| `antoine_temperature`, `antoine_temperature_f32` | `$a`, `$b`, `$c`, `$p` | number: Saturation temperature (coefficient temperature units) (Antoine) |
| `cg_omega`, `cg_omega_f32` | `$sum` | number: Acentric factor (unitless) (Constantinou-Gani-O'Connell) |
| `cg_pc`, `cg_pc_f32` | `$sum` | number: Critical pressure (Pa) (Constantinou-Gani) |
| `cg_tb`, `cg_tb_f32` | `$sum` | number: Normal boiling temperature (K) (Constantinou-Gani) |
| `cg_tc`, `cg_tc_f32` | `$sum` | number: Critical temperature (K) (Constantinou-Gani) |
| `cg_tm`, `cg_tm_f32` | `$sum` | number: Melting temperature (K) (Constantinou-Gani) |
| `cg_vc`, `cg_vc_f32` | `$sum` | number: Critical molar volume (m³/mol) (Constantinou-Gani) |
| `chapman_enskog_viscosity`, `chapman_enskog_viscosity_f32` | `$mw`, `$sigma`, `$eps_k`, `$t` | number: Gas viscosity (Pa s) (Chapman-Enskog/Neufeld) |
| `chen_enthalpy`, `chen_enthalpy_f32` | `$tc`, `$pc`, `$tb` | number: Enthalpy of vaporization (J/mol) (Chen) |
| `costald_volume`, `costald_volume_f32` | `$tc`, `$v_star`, `$omega`, `$t` | number: Saturated liquid molar volume (m³/mol) (COSTALD) |
| `dippr_100`, `dippr_100_f32` | `$c` (arrayref, 5), `$t` | number: Property (coefficient units) (DIPPR 100) |
| `dippr_101`, `dippr_101_f32` | `$c` (arrayref, 5), `$t` | number: Property (coefficient units) (DIPPR 101) |
| `dippr_102`, `dippr_102_f32` | `$c` (arrayref, 4), `$t` | number: Property (coefficient units) (DIPPR 102) |
| `dippr_104`, `dippr_104_f32` | `$c` (arrayref, 5), `$t` | number: Property (coefficient units) (DIPPR 104) |
| `dippr_105`, `dippr_105_f32` | `$c` (arrayref, 4), `$t` | number: Density (coefficient units) (DIPPR 105) |
| `dippr_106`, `dippr_106_f32` | `$c` (arrayref, 5), `$tc`, `$t` | number: Property (coefficient units) (DIPPR 106) |
| `dippr_107`, `dippr_107_f32` | `$c` (arrayref, 5), `$t` | number: Heat capacity (coefficient units) (DIPPR 107) |
| `eucken_conductivity`, `eucken_conductivity_f32` | `$mw`, `$cv`, `$eta` | number: Gas thermal conductivity (W/(m K)) (Eucken) |
| `eucken_modified_conductivity`, `eucken_modified_conductivity_f32` | `$mw`, `$cv`, `$eta` | number: Gas thermal conductivity (W/(m K)) (Modified Eucken) |
| `group_sum`, `group_sum_f32` | `$counts` (arrayref), `$values` (arrayref) | number: Weighted contribution sum (contribution units) |
| `is_inchikey`, `is_inchikey_f32` | `$key` (text) | integer boolean, 0 or 1 (format check only) |
| `joback_cp`, `joback_cp_f32` | `$sums` (arrayref, 4), `$t` | number: Ideal-gas heat capacity (J/(mol K)) (Joback) |
| `joback_gf`, `joback_gf_f32` | `$sum` | number: Gibbs energy of formation (J/mol) (Joback) |
| `joback_hf`, `joback_hf_f32` | `$sum` | number: Enthalpy of formation (J/mol) (Joback) |
| `joback_hfus`, `joback_hfus_f32` | `$sum` | number: Enthalpy of fusion (J/mol) (Joback) |
| `joback_hvap`, `joback_hvap_f32` | `$sum` | number: Enthalpy of vaporization (J/mol) (Joback) |
| `joback_pc`, `joback_pc_f32` | `$atoms`, `$sum` | number: Critical pressure (Pa) (Joback) |
| `joback_tb`, `joback_tb_f32` | `$sum` | number: Normal boiling temperature (K) (Joback) |
| `joback_tc`, `joback_tc_f32` | `$tb`, `$sum` | number: Critical temperature (K) (Joback) |
| `joback_tm`, `joback_tm_f32` | `$sum` | number: Melting temperature (K) (Joback) |
| `joback_vc`, `joback_vc_f32` | `$sum` | number: Critical molar volume (m³/mol) (Joback) |
| `joback_viscosity`, `joback_viscosity_f32` | `$mw`, `$sums` (arrayref, 2), `$t` | number: Liquid viscosity (Pa s) (Joback) |
| `lee_kesler_acentric`, `lee_kesler_acentric_f32` | `$tc`, `$pc`, `$tb` | number: Acentric factor (unitless) (Lee-Kesler) |
| `lee_kesler_pressure`, `lee_kesler_pressure_f32` | `$tc`, `$pc`, `$omega`, `$t` | number: Vapor pressure (Pa) (Lee-Kesler) |
| `letsou_stiel_viscosity`, `letsou_stiel_viscosity_f32` | `$tc`, `$pc`, `$omega`, `$mw`, `$t` | number: Liquid viscosity (Pa s) (Letsou-Stiel) |
| `lydersen_pc`, `lydersen_pc_f32` | `$mw`, `$sum` | number: Critical pressure (Pa) (Lydersen) |
| `lydersen_tc`, `lydersen_tc_f32` | `$tb`, `$sum` | number: Critical temperature (K) (Lydersen) |
| `lydersen_vc`, `lydersen_vc_f32` | `$sum` | number: Critical molar volume (m³/mol) (Lydersen) |
| `nasa7_cp_r`, `nasa7_cp_r_f32` | `$a` (arrayref, 7), `$t` | number: Heat capacity / R (unitless) (NASA 7-term) |
| `nasa7_h_rt`, `nasa7_h_rt_f32` | `$a` (arrayref, 7), `$t` | number: Enthalpy / (R T) (unitless) (NASA 7-term) |
| `nasa7_s_r`, `nasa7_s_r_f32` | `$a` (arrayref, 7), `$t` | number: Entropy / R (unitless) (NASA 7-term) |
| `nasa9_cp_r`, `nasa9_cp_r_f32` | `$a` (arrayref, 9), `$t` | number: Heat capacity / R (unitless) (NASA 9-term) |
| `nasa9_h_rt`, `nasa9_h_rt_f32` | `$a` (arrayref, 9), `$t` | number: Enthalpy / (R T) (unitless) (NASA 9-term) |
| `nasa9_s_r`, `nasa9_s_r_f32` | `$a` (arrayref, 9), `$t` | number: Entropy / R (unitless) (NASA 9-term) |
| `parse_record`, `parse_record_f32` | `$line` (text) | owned numeric record object (including absent records) |
| `pitzer_enthalpy`, `pitzer_enthalpy_f32` | `$tc`, `$omega`, `$t` | number: Enthalpy of vaporization (J/mol) (Pitzer) |
| `rackett_volume`, `rackett_volume_f32` | `$tc`, `$pc`, `$zra`, `$t` | number: Saturated liquid molar volume (m³/mol) (Rackett) |
| `rackett_volume_ref`, `rackett_volume_ref_f32` | `$tc`, `$zra`, `$t_ref`, `$v_ref`, `$t` | number: Saturated liquid molar volume (m³/mol) (Rackett) |
| `record_eval`, `record_eval_f32` | `$record` (record), `$t` | number: property in the record coefficient units |
| `riedel_enthalpy`, `riedel_enthalpy_f32` | `$tc`, `$pc`, `$tb` | number: Enthalpy of vaporization (J/mol) (Riedel) |
| `sato_riedel_conductivity`, `sato_riedel_conductivity_f32` | `$tc`, `$tb`, `$mw`, `$t` | number: Liquid thermal conductivity (W/(m K)) (Sato-Riedel) |
| `shomate_cp`, `shomate_cp_f32` | `$c` (arrayref, 8), `$t` | number: Heat capacity (J/(mol K)) (Shomate) |
| `shomate_enthalpy`, `shomate_enthalpy_f32` | `$c` (arrayref, 8), `$t` | number: H − H(298.15 K) (kJ/mol) (Shomate) |
| `shomate_entropy`, `shomate_entropy_f32` | `$c` (arrayref, 8), `$t` | number: Entropy (J/(mol K)) (Shomate) |
| `wagner36_pressure`, `wagner36_pressure_f32` | `$coef` (arrayref, 4), `$tc`, `$pc`, `$t` | number: Vapor pressure (Pa) (Wagner 3-6) |
| `wagner_pressure`, `wagner_pressure_f32` | `$coef` (arrayref, 4), `$tc`, `$pc`, `$t` | number: Vapor pressure (Pa) (Wagner 2.5-5) |
| `watson_enthalpy`, `watson_enthalpy_f32` | `$tc`, `$t_ref`, `$h_ref`, `$n`, `$t` | number: Enthalpy of vaporization (reference enthalpy units) (Watson) |

`parse_record` takes one semicolon-separated line in the [loader format](guide/load-and-evaluate-caller-coefficients.md).
It returns a `Math::RiceMath::ChemProps::FFI::Record` with accessors `present`,
`form`, `count`, `tmin`, `tmax`, and `coefficients` (an arrayref of eight doubles).
A blank or comment line returns a zeroed object with `present == 0`;
`record_eval` requires `present == 1` and a temperature within the record bounds.
The object owns its numeric fields; it does not keep the source text or compound
identity. Form codes 0 through 11 mean Antoine, Wagner25, Wagner36, Dippr100,
Dippr101, Dippr102, Dippr104, Dippr105, Dippr106, Dippr107, Nasa7, and Shomate.
Both parser twins store double coefficients and bounds; `record_eval_f32` rounds
only its temperature input and numerical result to float.

## Errors

A nonzero C status throws an object derived from
`Math::RiceMath::ChemProps::Error`. Catch calls with `eval`, save `$@` immediately,
and use `ref` and `->isa` before using object methods, as in the example.
Subclasses are `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`,
and `LibraryNotFound`, each under that base namespace. Wrong argument counts,
wrong array lengths, and other Perl-side argument-shape errors can instead die
with plain text.

C errors expose `status` (full code), `kind`, `kind_name`, `position` (zero-based
C parameter position, or -1 when absent), `field`, and `reason`. The numeric
accessors `expected`, `found`, `index`, `expected_value`, and `found_value` return
`undef` when unset in the C detail. The current C boundary leaves those numeric
fields unset. `LibraryNotFound` supplies `kind_name` and `reason`; its other
fields are unset. `message` and stringification give a readable message. The
binding keeps no shared last-error state. See [C codes and details](c-api.md#codes-and-details).

## Lint and tests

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

## Example

Run `perl -Iperl/lib perl/examples/example.pl` from the repository root.
The following block is the complete script, including the caught input error.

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
