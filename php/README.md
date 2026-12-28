# chemprops, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-chem-props/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-chem-props/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-chem-props/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-chem-props/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-chem-props/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-chem-props/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-chem-props/blob/main/vb/README.md)

## What the library does

chemprops works out the properties of one pure chemical, such as how hard it pushes out of a liquid or how much heat it takes to warm it.
You bring the numbers of your chemical. The library does the maths and gives you the answer.
This PHP package calls the same C library as the other languages, so the answers are the same.
It uses the FFI extension of PHP. It needs PHP 8.2 or later and `ext-ffi`. It has no other package.

## Install

The package is not on Packagist. Build it from the source:

1. Copy the `php/` folder to your project, for example to `vendor-local/chem-props/`.
2. Build the C library: `cargo build --release -p ricemath-chem-props-capi`. The file is then in `target/release/`. Its name is `libricemath_chem_props_capi.so` (on macOS `libricemath_chem_props_capi.dylib`, on Windows `ricemath_chem_props_capi.dll`).
3. Tell PHP where the library file is. The package looks in this order: the environment variable `RICEMATH_CHEM_PROPS_LIB` (the full path of the file), the folder `php/lib/`, and then the system library path.
4. Use a Composer path repository in the `composer.json` of your project:

```json
{
    "repositories": [{ "type": "path", "url": "vendor-local/chem-props" }],
    "require": { "ricemath/chem-props": "*" }
}
```

Without Composer, `require 'php/src/autoload.php';` loads the classes.

When the library cannot be loaded, the error message names each file that was tried.

### The ffi.enable setting

The FFI extension works in the command line (`php`) when `ffi.enable` is `true` or `1`. On a web server the default is `preload`: FFI then works only in a file that PHP loads at start. Use one of these:

- Start the command line with `php -d ffi.enable=1 program.php`.
- On a web server, set `ffi.enable=preload` in `php.ini` and name a preload file in `opcache.preload`. The preload file requires `php/src/autoload.php`. The package loads the library with `FFI::cdef`, which is not allowed after the start when `ffi.enable` is `preload`. So for a web server set `ffi.enable=1` for the pool that runs the code, and keep that pool private.

## Example

This program is `php/tests/example.php`.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/../src/autoload.php';

use RiceMath\ChemProps\ChemProps;
use RiceMath\ChemProps\ChemPropsException;
use RiceMath\ChemProps\Measured;

$p = ChemProps::antoinePressure(4.0, 1200.0, -50.0, 300.0);
printf("pressure: %.6f Pa\n", $p);
$m = ChemProps::antoinePressureU(Measured::exact(4.0), Measured::exact(1200.0), Measured::exact(-50.0), new Measured(300.0, 0.5));
printf("same value: %s\n", $m->value === $p ? 'true' : 'false');
printf("has standard deviation: %s\n", $m->stdDev > 0.0 ? 'true' : 'false');
printf("note: %d\n", $m->note);
try {
    ChemProps::cgTc(-1.0);
} catch (ChemPropsException $e) {
    printf("%s\n", $e->getMessage());
}
```

It prints:

```
EXAMPLE-OUTPUT
```

## How to read an error

A call that the C library rejects throws `RiceMath\ChemProps\ChemPropsException`.
`$e->kind` is the enum `ErrorKind`: `InvalidInput` (an input is not valid), `NoValue` (the inputs are valid, but the result does not exist), `NullPointer`, `Panic` or `UnknownError`. The cases `LibraryNotFound` and `BadArray` come from the package itself.
`$e->field` is the name of the input that failed, `$e->reason` is a short text, and `$e->position` counts the inputs from 0.
`$e->expected`, `$e->found` and `$e->index` hold a number when the library gives one, and null when not. `$e->expectedValue` and `$e->foundValue` do the same for real numbers.
The program goes on after the exception. The library gives no status code as a number.
An array of the wrong length throws `InvalidArgumentException` before the C library is called.

## Numbers with a standard deviation

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows this call in each language.

A method with the ending `U` takes `Measured` values (a value and a standard deviation) and gives a `MeasuredResult`:
`value`, `stdDev`, `note` and `noteText`. A `note` of 0 means no warning. Look at `note` after every call, also when no exception came:
it can say that an input is near the limit of its range (`noteText` gives the text), or that the result is not available (`value` and `stdDev` are then NAN).
A method with the ending `Propagate` takes lists: the values `x`, the standard deviations `u`, and an optional correlation matrix `r` in row-major order (or null).
It gives a `Propagated` object with `result` (a `MeasuredResult`) and the `gradient` (a list of numbers).

## Types

- A PHP `float` is a C `double`. A method with the ending `F32` takes the same numbers as a C `float` (the f32 form).
- A list is a PHP array of numbers. A method that needs a fixed count (for example 5 coefficients) checks it.
- `parseRecord` gives a `Record`, or null for an empty line or a line that starts with `#`.
- Each call uses its own memory and keeps nothing after it.
- The names of the inputs are lowerCamelCase in PHP: `eps_k` is `$epsK`, `t_ref` is `$tRef`.
- `version()` gives the version text of the C library.

## Functions

Each line is one function. The `F32` form and the `U` and `Propagate` forms share its line.

<!-- functions:begin -->
| PHP methods | What it does | Inputs, with units | Result, with unit |
|---|---|---|---|
| `errorKind` | Returns the low-byte error kind, without units. | none | Returns the low-byte error kind, without units. |
| `errorKindName` | Returns a static zero-terminated error kind name, without units. | none | Returns a static zero-terminated error kind name, without units. |
| `version` | Returns the static zero-terminated crate version, without units. | none | Returns the static zero-terminated crate version, without units. |
| `isInchikey`, `isInchikeyF32` | Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical. | `key`: the text to check. | True when the text has the form of an InChIKey, false when it has not. It does not check that the chemical exists. |
| `cgTc`, `cgTcF32`, `cgTcU`, `cgTcUF32`, `cgTcPropagate`, `cgTcPropagateF32` | Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method. | `sum`: the group sum (finite, above 0). | The critical temperature in K. |
| `cgPc`, `cgPcF32`, `cgPcU`, `cgPcUF32`, `cgPcPropagate`, `cgPcPropagateF32` | Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method. | `sum`: the group sum (finite). | The critical pressure in Pa. |
| `cgVc`, `cgVcF32`, `cgVcU`, `cgVcUF32`, `cgVcPropagate`, `cgVcPropagateF32` | Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method. | `sum`: the group sum (finite). | The critical volume in m³/mol. |
| `cgTb`, `cgTbF32`, `cgTbU`, `cgTbUF32`, `cgTbPropagate`, `cgTbPropagateF32` | Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method. | `sum`: the group sum (finite, above 0). | The normal boiling point in K. |
| `cgTm`, `cgTmF32`, `cgTmU`, `cgTmUF32`, `cgTmPropagate`, `cgTmPropagateF32` | Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method. | `sum`: the group sum (finite, above 0). | The melting point in K. |
| `cgOmega`, `cgOmegaF32`, `cgOmegaU`, `cgOmegaUF32`, `cgOmegaPropagate`, `cgOmegaPropagateF32` | Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method. | `sum`: the group sum (finite, above 0). | The acentric factor. It has no unit. |
| `rackettVolume`, `rackettVolumeF32`, `rackettVolumeU`, `rackettVolumeUF32`, `rackettVolumePropagate`, `rackettVolumePropagateF32` | Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `zra`: the Rackett factor (above 0, no unit). `t`: temperature in K (above 0, not above `tc`). | The molar volume in m³/mol. |
| `rackettVolumeRef`, `rackettVolumeRefF32`, `rackettVolumeRefU`, `rackettVolumeRefUF32`, `rackettVolumeRefPropagate`, `rackettVolumeRefPropagateF32` | Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature. | `tc`: critical temperature in K (above 0). `zra`: the Rackett factor (above 0). `t_ref`: the known temperature in K (above 0, not above `tc`). `v_ref`: the volume at `t_ref` in m³/mol (above 0). `t`: new temperature in K (above 0, not above `tc`). | The molar volume at `t` in m³/mol. |
| `costaldVolume`, `costaldVolumeF32`, `costaldVolumeU`, `costaldVolumeUF32`, `costaldVolumePropagate`, `costaldVolumePropagateF32` | Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor. | `tc`: critical temperature in K (above 0). `v_star`: the characteristic volume in m³/mol (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0). The ratio `t / tc` must be from 0.25 to 0.95. | The molar volume in m³/mol. |
| `dippr100`, `dippr100F32` | Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature. | `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0). | The property, in the unit of your coefficients. |
| `dippr101`, `dippr101F32` | Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid. | `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0). | The property, in the unit of your coefficients. It is always above 0. |
| `dippr102`, `dippr102F32` | Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature. | `c`: four coefficients `[A, B, C, D]` (finite). `t`: temperature in K (above 0). | The property, in the unit of your coefficients. |
| `dippr104`, `dippr104F32` | Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas. | `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0). | The property, in the unit of your coefficients. |
| `dippr105`, `dippr105F32` | Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit. | `c`: four coefficients `[A, B, C, D]` (finite; `B` and `C` above 0). `t`: temperature in K (above 0, not above `C`). | The property, in the unit of your coefficients. |
| `dippr106`, `dippr106F32` | Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension. | `c`: five coefficients `[A, B, C, D, E]` (finite). `tc`: critical temperature in K (finite, above 0). `t`: temperature in K (above 0, not above `tc`). | The property, in the unit of your coefficients. |
| `dippr107`, `dippr107F32` | Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form. | `c`: five coefficients `[A, B, C, D, E]` (finite; `C` and `E` above 0). `t`: temperature in K (above 0). | The property, in the unit of your coefficients. |
| `groupSum`, `groupSumF32` | Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds. | `counts`: how many groups of each kind (finite, not below 0; fractions are allowed). `values`: the amount of each kind (finite; the same length as `counts`). | The sum of each count times its amount. An empty list gives 0. |
| `jobackTb`, `jobackTbF32`, `jobackTbU`, `jobackTbUF32`, `jobackTbPropagate`, `jobackTbPropagateF32` | Estimates the normal boiling point of a chemical from the groups in its molecule. | `sum`: the Joback group sum for boiling point (finite). | The normal boiling point in K. |
| `jobackTm`, `jobackTmF32`, `jobackTmU`, `jobackTmUF32`, `jobackTmPropagate`, `jobackTmPropagateF32` | Estimates the melting point of a chemical from the groups in its molecule. | `sum`: the Joback group sum for melting point (finite). | The melting point in K. |
| `jobackTc`, `jobackTcF32`, `jobackTcU`, `jobackTcUF32`, `jobackTcPropagate`, `jobackTcPropagateF32` | Estimates the critical temperature of a chemical. You need its boiling point and its group sum. | `tb`: normal boiling point in K (above 0). `sum`: the Joback group sum for critical temperature (finite). | The critical temperature in K. |
| `jobackPc`, `jobackPcF32`, `jobackPcU`, `jobackPcUF32`, `jobackPcPropagate`, `jobackPcPropagateF32` | Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum. | `atoms`: the number of atoms in the molecule (finite, above 0). `sum`: the Joback group sum for critical pressure (finite). | The critical pressure in Pa. |
| `jobackVc`, `jobackVcF32`, `jobackVcU`, `jobackVcUF32`, `jobackVcPropagate`, `jobackVcPropagateF32` | Estimates the volume of one mole of a chemical at its critical point. | `sum`: the Joback group sum for critical volume (finite). | The critical volume in m³/mol. |
| `jobackHf`, `jobackHfF32`, `jobackHfU`, `jobackHfUF32`, `jobackHfPropagate`, `jobackHfPropagateF32` | Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements. | `sum`: the Joback group sum for enthalpy of formation (finite). | The enthalpy of formation in J/mol. It can be negative. |
| `jobackGf`, `jobackGfF32`, `jobackGfU`, `jobackGfUF32`, `jobackGfPropagate`, `jobackGfPropagateF32` | Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements. | `sum`: the Joback group sum for Gibbs energy (finite). | The Gibbs energy of formation in J/mol. It can be negative. |
| `jobackHvap`, `jobackHvapF32`, `jobackHvapU`, `jobackHvapUF32`, `jobackHvapPropagate`, `jobackHvapPropagateF32` | Estimates the heat that turns one mole of liquid into gas at the normal boiling point. | `sum`: the Joback group sum for enthalpy of vaporization (finite). | The enthalpy of vaporization in J/mol. |
| `jobackHfus`, `jobackHfusF32`, `jobackHfusU`, `jobackHfusUF32`, `jobackHfusPropagate`, `jobackHfusPropagateF32` | Estimates the heat that melts one mole of a solid at its melting point. | `sum`: the Joback group sum for enthalpy of fusion (finite). | The enthalpy of fusion in J/mol. |
| `jobackCp`, `jobackCpF32` | Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule. | `sums`: four Joback group sums for the heat-capacity terms (finite). `t`: temperature in K (above 0). | The heat capacity in J/(mol K). |
| `jobackViscosity`, `jobackViscosityF32` | Estimates the viscosity of a liquid at a given temperature from the groups in its molecule. | `mw`: molar mass in g/mol (above 0). `sums`: two Joback group sums for viscosity (finite). `t`: temperature in K (above 0). | The viscosity in Pa s. |
| `lydersenTc`, `lydersenTcF32`, `lydersenTcU`, `lydersenTcUF32`, `lydersenTcPropagate`, `lydersenTcPropagateF32` | Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum. | `tb`: normal boiling point in K (above 0). `sum`: the Lydersen group sum (finite). | The critical temperature in K. |
| `lydersenPc`, `lydersenPcF32`, `lydersenPcU`, `lydersenPcUF32`, `lydersenPcPropagate`, `lydersenPcPropagateF32` | Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum. | `mw`: molar mass in g/mol (above 0). `sum`: the Lydersen group sum (finite). | The critical pressure in Pa. |
| `lydersenVc`, `lydersenVcF32`, `lydersenVcU`, `lydersenVcUF32`, `lydersenVcPropagate`, `lydersenVcPropagateF32` | Estimates the volume of one mole of a chemical at its critical point. | `sum`: the Lydersen group sum (finite). | The critical volume in m³/mol. |
| `nasa7CpR`, `nasa7CpRF32` | Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range. | `a`: seven coefficients (finite). `t`: temperature in K (above 0). | `cp / R`. It has no unit. |
| `nasa7HRt`, `nasa7HRtF32` | Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries. | `a`: seven coefficients (finite). `t`: temperature in K (above 0). | `h / (R t)`. It has no unit. |
| `nasa7SR`, `nasa7SRF32` | Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy. | `a`: seven coefficients (finite). `t`: temperature in K (above 0). | `s / R`. It has no unit. |
| `nasa9CpR`, `nasa9CpRF32` | Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers. | `a`: nine coefficients (finite). `t`: temperature in K (above 0). | `cp / R`. It has no unit. |
| `nasa9HRt`, `nasa9HRtF32` | Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers. | `a`: nine coefficients (finite). `t`: temperature in K (above 0). | `h / (R t)`. It has no unit. |
| `nasa9SR`, `nasa9SRF32` | Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers. | `a`: nine coefficients (finite). `t`: temperature in K (above 0). | `s / R`. It has no unit. |
| `shomateCp`, `shomateCpF32` | Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers. | `c`: eight coefficients `[A, B, C, D, E, F, G, H]` (finite). `t`: temperature in K (above 0). | The heat capacity in J/(mol K). |
| `shomateEnthalpy`, `shomateEnthalpyF32` | Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`. | `c`: eight coefficients (finite). `t`: temperature in K (above 0). | The enthalpy change from 298.15 K, in kJ/mol. |
| `shomateEntropy`, `shomateEntropyF32` | Tells you the entropy of one mole of an ideal gas at the temperature `t`. | `c`: eight coefficients (finite). `t`: temperature in K (above 0). | The entropy in J/(mol K). |
| `letsouStielViscosity`, `letsouStielViscosityF32`, `letsouStielViscosityU`, `letsouStielViscosityUF32`, `letsouStielViscosityPropagate`, `letsouStielViscosityPropagateF32` | Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0). | The viscosity in Pa s. |
| `chapmanEnskogViscosity`, `chapmanEnskogViscosityF32`, `chapmanEnskogViscosityU`, `chapmanEnskogViscosityUF32`, `chapmanEnskogViscosityPropagate`, `chapmanEnskogViscosityPropagateF32` | Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule. | `mw`: molar mass in g/mol (above 0). `sigma`: molecule diameter in angstrom (above 0). `eps_k`: energy ratio ε/k in K (above 0). `t`: temperature in K (above 0). | The viscosity in Pa s. |
| `satoRiedelConductivity`, `satoRiedelConductivityF32`, `satoRiedelConductivityU`, `satoRiedelConductivityUF32`, `satoRiedelConductivityPropagate`, `satoRiedelConductivityPropagateF32` | Estimates how well a liquid carries heat. You need its critical and boiling temperatures. | `tc`: critical temperature in K (above 0). `tb`: normal boiling point in K (above 0, below `tc`). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0, not above `tc`). | The thermal conductivity in W/(m K). |
| `euckenConductivity`, `euckenConductivityF32`, `euckenConductivityU`, `euckenConductivityUF32`, `euckenConductivityPropagate`, `euckenConductivityPropagateF32` | Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity. | `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0). | The thermal conductivity in W/(m K). |
| `euckenModifiedConductivity`, `euckenModifiedConductivityF32`, `euckenModifiedConductivityU`, `euckenModifiedConductivityUF32`, `euckenModifiedConductivityPropagate`, `euckenModifiedConductivityPropagateF32` | Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom. | `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0). | The thermal conductivity in W/(m K). |
| `antoinePressure`, `antoinePressureF32`, `antoinePressureU`, `antoinePressureUF32`, `antoinePressurePropagate`, `antoinePressurePropagateF32` | Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid. | `a`, `b`, `c`: the Antoine numbers (finite; their unit follows your source). `t`: the temperature, in the unit of your numbers (finite, and `t + c` must be above 0). | The vapor pressure, in the pressure unit of your numbers. |
| `antoineTemperature`, `antoineTemperatureF32`, `antoineTemperatureU`, `antoineTemperatureUF32`, `antoineTemperaturePropagate`, `antoineTemperaturePropagateF32` | Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers. | `a`, `b`, `c`: the Antoine numbers (finite). `p`: the pressure, in the unit of your numbers (finite, above 0). | The temperature, in the unit of your numbers. |
| `wagnerPressure`, `wagnerPressureF32` | Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit. | `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`). | The vapor pressure, in the unit of `pc`. At `t = tc` the result is `pc`. |
| `wagner36Pressure`, `wagner36PressureF32` | Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form. | `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`). | The vapor pressure, in the unit of `pc`. |
| `leeKeslerPressure`, `leeKeslerPressureF32`, `leeKeslerPressureU`, `leeKeslerPressureUF32`, `leeKeslerPressurePropagate`, `leeKeslerPressurePropagateF32` | Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`). | The vapor pressure in Pa. |
| `ambroseWaltonPressure`, `ambroseWaltonPressureF32`, `ambroseWaltonPressureU`, `ambroseWaltonPressureUF32`, `ambroseWaltonPressurePropagate`, `ambroseWaltonPressurePropagateF32` | Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`). | The vapor pressure in Pa. |
| `acentricFactor`, `acentricFactorF32`, `acentricFactorU`, `acentricFactorUF32`, `acentricFactorPropagate`, `acentricFactorPropagateF32` | Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature. | `pc`: critical pressure (above 0). `psat`: vapor pressure at `t = 0.7 tc`, in the same unit as `pc` (above 0). | The acentric factor. It has no unit. |
| `leeKeslerAcentric`, `leeKeslerAcentricF32`, `leeKeslerAcentricU`, `leeKeslerAcentricUF32`, `leeKeslerAcentricPropagate`, `leeKeslerAcentricPropagateF32` | Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`). | The acentric factor. It has no unit. |
| `watsonEnthalpy`, `watsonEnthalpyF32`, `watsonEnthalpyU`, `watsonEnthalpyUF32`, `watsonEnthalpyPropagate`, `watsonEnthalpyPropagateF32` | Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature. | `tc`: critical temperature in K (above 0). `t_ref`: the known temperature in K (above 0, below `tc`). `h_ref`: the heat at `t_ref` in J/mol (above 0). `n`: the Watson exponent (above 0; 0.38 is common). `t`: new temperature in K (above 0, not above `tc`). | The enthalpy of vaporization at `t`, in the unit of `h_ref`. |
| `pitzerEnthalpy`, `pitzerEnthalpyF32`, `pitzerEnthalpyU`, `pitzerEnthalpyUF32`, `pitzerEnthalpyPropagate`, `pitzerEnthalpyPropagateF32` | Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor. | `tc`: critical temperature in K (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`). | The enthalpy of vaporization in J/mol. |
| `riedelEnthalpy`, `riedelEnthalpyF32`, `riedelEnthalpyU`, `riedelEnthalpyUF32`, `riedelEnthalpyPropagate`, `riedelEnthalpyPropagateF32` | Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`). | The enthalpy of vaporization at `tb` in J/mol. |
| `chenEnthalpy`, `chenEnthalpyF32`, `chenEnthalpyU`, `chenEnthalpyUF32`, `chenEnthalpyPropagate`, `chenEnthalpyPropagateF32` | Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`). | The enthalpy of vaporization at `tb` in J/mol. |
| `parseRecord`, `parseRecordF32` | Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line. | `line`: text with 8 fields separated by `;`: name, InChIKey, PubChem CID, property, form, `tmin`, `tmax` and the coefficients. InChIKey and CID may be empty. `tmin` must be above 0 and `tmax` above `tmin`. | A record, or nothing for an empty line or a line that starts with `#`. |
| `recordEval`, `recordEvalF32`, `recordEvalU`, `recordEvalUF32`, `recordEvalPropagate`, `recordEvalPropagateF32` | Works out the property of a record at a temperature. It picks the right equation from the form of the record. | `record`: a record from `parse_record`. `t`: temperature in K (above 0, from `tmin` to `tmax` of the record). | The property, in the unit of the coefficients of the record. |
| `wagnerTemperature`, `wagnerTemperatureF32` | Gives the temperature at which the Wagner 2.5-5 vapor pressure equals `p`. It is the reverse of the forward function of the same name without `_temperature`. | `coef`, `tc`, `pc`: as for `wagner_pressure`. `p`: the pressure, in the unit of `pc` (above 0). `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi <= tc`). | The temperature in K. |
| `wagner36Temperature`, `wagner36TemperatureF32` | Gives the temperature at which the Wagner 3-6 vapor pressure equals `p`. It is the reverse of the forward function of the same name without `_temperature`. | The same as `wagner_temperature`, with the coefficients of a 3-6 fit. | The temperature in K. |
| `dippr100Temperature`, `dippr100TemperatureF32` | Gives the temperature at which DIPPR form 100 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. |
| `dippr101Temperature`, `dippr101TemperatureF32` | Gives the temperature at which DIPPR form 101 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. |
| `dippr102Temperature`, `dippr102TemperatureF32` | Gives the temperature at which DIPPR form 102 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 4 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. |
| `dippr104Temperature`, `dippr104TemperatureF32` | Gives the temperature at which DIPPR form 104 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. |
| `dippr105Temperature`, `dippr105TemperatureF32` | Gives the temperature at which DIPPR form 105 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 4 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. |
| `dippr106Temperature`, `dippr106TemperatureF32` | Gives the temperature at which DIPPR form 106 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 5 coefficients of the form. `tc`: the critical temperature in K (`t_hi <= tc`). `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. |
| `dippr107Temperature`, `dippr107TemperatureF32` | Gives the temperature at which DIPPR form 107 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. |
| `kayTc`, `kayTcF32` | The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components. | `x`: mole fractions (finite, at least 0, sum 1 within 1e-9). `tc` (K), `pc` (one pressure unit) or `omega`: one value for each component, in the order of `x`. | The mixture value in the unit of the inputs. |
| `kayPc`, `kayPcF32` | The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components. | `x`: mole fractions (finite, at least 0, sum 1 within 1e-9). `tc` (K), `pc` (one pressure unit) or `omega`: one value for each component, in the order of `x`. | The mixture value in the unit of the inputs. |
| `kayOmega`, `kayOmegaF32` | The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components. | `x`: mole fractions (finite, at least 0, sum 1 within 1e-9). `tc` (K), `pc` (one pressure unit) or `omega`: one value for each component, in the order of `x`. | The mixture value in the unit of the inputs. |
| `lorentzSigma`, `lorentzSigmaF32`, `lorentzSigmaU`, `lorentzSigmaUF32`, `lorentzSigmaPropagate`, `lorentzSigmaPropagateF32` | The collision diameter of an unlike pair: the mean of the two diameters. | `sigma_i`, `sigma_j`: diameters above 0. | `(sigma_i + sigma_j) / 2`. |
| `berthelotEpsilon`, `berthelotEpsilonF32`, `berthelotEpsilonU`, `berthelotEpsilonUF32`, `berthelotEpsilonPropagate`, `berthelotEpsilonPropagateF32` | The energy parameter of an unlike pair, with an interaction parameter that you choose. | `eps_i`, `eps_j`: energies at least 0. `k_ij`: finite and below 1 (0 gives the plain geometric mean). | `(1 - k_ij) * sqrt(eps_i * eps_j)`. |
| `noteText` | Returns a static zero-terminated text for the kind of a note, without units. | none | Returns a static zero-terminated text for the kind of a note, without units. |
<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
