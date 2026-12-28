# chemprops, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-chem-props/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-chem-props/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-chem-props/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-chem-props/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-chem-props/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-chem-props/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-chem-props/blob/main/vb/README.md)

## What the library does

chemprops works out the properties of one pure chemical, such as how hard it pushes out of a liquid or how much heat it takes to warm it.
You bring the numbers of your chemical. The library does the maths and gives you the answer.
This Swift package calls the same C library as the other languages, so the answers are the same.
It is for Swift 6 on Linux. It has no other package. The parts for iPhone and Mac are not in this release.

## Install

The package is not in a package index. Build it from the source:

1. Build the C library: `cargo build --release -p ricemath-chem-props-capi`. The file `libricemath_chem_props_capi.so` is then in `target/release/`.
2. Add the `swift/` folder of this repository as a path dependency in your `Package.swift`:

```swift
dependencies: [
    .package(path: "../ricemath-chem-props/swift")
],
targets: [
    .executableTarget(
        name: "MyProgram",
        dependencies: [.product(name: "RiceMathChemProps", package: "swift")])
]
```

3. Tell the linker where the C library is. Use `swift build -Xlinker -L/path/to/target/release -Xlinker -rpath -Xlinker /path/to/target/release`.

Then write `import RiceMathChemProps` in your code.

## Example

This program works out a vapor pressure, shows an error, and uses a number with a standard deviation.

```swift
import Foundation
import RiceMathChemProps

// A vapor pressure from three Antoine numbers, in the pressure unit of the numbers.
let pressure = try antoinePressure(4.0, 1200.0, -50.0, 300.0)
print(String(format: "%.6f", pressure))

// A wrong input throws an error that names the input.
do {
    _ = try antoinePressure(4.0, 1200.0, -50.0, Double.nan)
} catch let error as ChempropsError {
    print("\(error.kind) \(error.field)")
}

// The same call with a standard deviation on the temperature.
let result = try antoinePressure(
    Measured(4.0, stdDev: 0.0), Measured(1200.0, stdDev: 0.0),
    Measured(-50.0, stdDev: 0.0), Measured(300.0, stdDev: 1.0))
print(String(format: "%.6f %.6f", result.value, result.stdDev))
print(result.noteText ?? "no note")
```

The output is:

```text
0.158489
invalidInput t
0.158489 0.007007
no note
```

## How to read an error

A function that the C library rejects throws a `ChempropsError`.
`kind` is an enum: `.invalidInput` (an input is not valid), `.noValue` (the inputs are valid, but the result does not exist), `.nullPointer`, `.panic` or `.unknownError`.
`field` is the name of the input that failed, `reason` is a short text, and `position` counts the inputs from 0.
`expected`, `found` and `index` hold a number when the library gives one. `expectedValue` and `foundValue` do the same for real numbers.
The program goes on after the error. The library gives no status code as a number.
An array of the wrong length throws `.invalidInput` before the C library is called.

## How to read a result with a standard deviation

A call with `Measured` inputs gives a `MeasuredResult`. A `Measured` input has a `value` and a `stdDev`.
The result has `value`, `stdDev` and `note`.
Look at `note` after each call, also when the call succeeds. `note` is 0 when there is nothing to report.
`noteKind` is 1 when an input interval of two standard deviations leaves the range of the function. `noteKind` is 2 when the result is not available: then `value` and `stdDev` are `nan`.
`noteText` is the text of the note, and `notePosition` is the position of the input that the note names.
A function with the name `...Propagate` takes arrays `x` (values) and `u` (standard deviations) and an optional correlation matrix `r` in row order. It gives a `Propagated` with `result` and `gradient`.

## Types

- `Double` is the f64 form. A function with `Float` arguments is the f32 form of the same function.
- A slice is a `[Double]` or a `[Float]`. A function that needs a fixed count (for example 5 coefficients) checks it.
- `parseRecord` gives a `ChempropsRecord?`. It is nil for an empty line or a line that starts with `#`.
- `isInchikeyF32` and `parseRecordF32` call the f32 form of the C function. The answer is the same.
- All result types are `Sendable`. Each call uses its own memory and keeps nothing after it, so all functions are safe to call from more than one thread.
- The names of the inputs are lowerCamelCase in Swift: `eps_k` is `epsK`, `t_ref` is `tRef`.
- `chempropsVersion()` gives the version text of the C library. `errorKind`, `errorKindName` and `noteText` split and name the numeric codes of the C library.

## Functions

Each line has the Swift name, what the function does, the inputs with their units, and the result with its unit.
The `Float` form and the `Measured` form of a function share its line.

<!-- functions-table:start -->
| Swift function | What it does | Inputs | Result | Forms |
|---|---|---|---|---|
| `errorKind` | Returns the low-byte error kind, without units. | See the C header. | See the C header. | Double |
| `errorKindName` | Returns a static zero-terminated error kind name, without units. | See the C header. | See the C header. | Double |
| `version` | Returns the static zero-terminated crate version, without units. | See the C header. | See the C header. | Double |
| `isInchikey` | Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical. | `key`: the text to check. | True when the text has the form of an InChIKey, false when it has not. It does not check that the chemical exists. | Double, Float |
| `cgTc` | Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method. | `sum`: the group sum (finite, above 0). | The critical temperature in K. | Double, Float, `Measured`, `cgTcPropagate` |
| `cgPc` | Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method. | `sum`: the group sum (finite). | The critical pressure in Pa. | Double, Float, `Measured`, `cgPcPropagate` |
| `cgVc` | Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method. | `sum`: the group sum (finite). | The critical volume in m³/mol. | Double, Float, `Measured`, `cgVcPropagate` |
| `cgTb` | Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method. | `sum`: the group sum (finite, above 0). | The normal boiling point in K. | Double, Float, `Measured`, `cgTbPropagate` |
| `cgTm` | Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method. | `sum`: the group sum (finite, above 0). | The melting point in K. | Double, Float, `Measured`, `cgTmPropagate` |
| `cgOmega` | Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method. | `sum`: the group sum (finite, above 0). | The acentric factor. It has no unit. | Double, Float, `Measured`, `cgOmegaPropagate` |
| `rackettVolume` | Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `zra`: the Rackett factor (above 0, no unit). `t`: temperature in K (above 0, not above `tc`). | The molar volume in m³/mol. | Double, Float, `Measured`, `rackettVolumePropagate` |
| `rackettVolumeRef` | Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature. | `tc`: critical temperature in K (above 0). `zra`: the Rackett factor (above 0). `t_ref`: the known temperature in K (above 0, not above `tc`). `v_ref`: the volume at `t_ref` in m³/mol (above 0). `t`: new temperature in K (above 0, not above `tc`). | The molar volume at `t` in m³/mol. | Double, Float, `Measured`, `rackettVolumeRefPropagate` |
| `costaldVolume` | Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor. | `tc`: critical temperature in K (above 0). `v_star`: the characteristic volume in m³/mol (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0). The ratio `t / tc` must be from 0.25 to 0.95. | The molar volume in m³/mol. | Double, Float, `Measured`, `costaldVolumePropagate` |
| `dippr100` | Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature. | `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0). | The property, in the unit of your coefficients. | Double, Float |
| `dippr101` | Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid. | `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0). | The property, in the unit of your coefficients. It is always above 0. | Double, Float |
| `dippr102` | Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature. | `c`: four coefficients `[A, B, C, D]` (finite). `t`: temperature in K (above 0). | The property, in the unit of your coefficients. | Double, Float |
| `dippr104` | Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas. | `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0). | The property, in the unit of your coefficients. | Double, Float |
| `dippr105` | Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit. | `c`: four coefficients `[A, B, C, D]` (finite; `B` and `C` above 0). `t`: temperature in K (above 0, not above `C`). | The property, in the unit of your coefficients. | Double, Float |
| `dippr106` | Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension. | `c`: five coefficients `[A, B, C, D, E]` (finite). `tc`: critical temperature in K (finite, above 0). `t`: temperature in K (above 0, not above `tc`). | The property, in the unit of your coefficients. | Double, Float |
| `dippr107` | Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form. | `c`: five coefficients `[A, B, C, D, E]` (finite; `C` and `E` above 0). `t`: temperature in K (above 0). | The property, in the unit of your coefficients. | Double, Float |
| `groupSum` | Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds. | `counts`: how many groups of each kind (finite, not below 0; fractions are allowed). `values`: the amount of each kind (finite; the same length as `counts`). | The sum of each count times its amount. An empty list gives 0. | Double, Float |
| `jobackTb` | Estimates the normal boiling point of a chemical from the groups in its molecule. | `sum`: the Joback group sum for boiling point (finite). | The normal boiling point in K. | Double, Float, `Measured`, `jobackTbPropagate` |
| `jobackTm` | Estimates the melting point of a chemical from the groups in its molecule. | `sum`: the Joback group sum for melting point (finite). | The melting point in K. | Double, Float, `Measured`, `jobackTmPropagate` |
| `jobackTc` | Estimates the critical temperature of a chemical. You need its boiling point and its group sum. | `tb`: normal boiling point in K (above 0). `sum`: the Joback group sum for critical temperature (finite). | The critical temperature in K. | Double, Float, `Measured`, `jobackTcPropagate` |
| `jobackPc` | Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum. | `atoms`: the number of atoms in the molecule (finite, above 0). `sum`: the Joback group sum for critical pressure (finite). | The critical pressure in Pa. | Double, Float, `Measured`, `jobackPcPropagate` |
| `jobackVc` | Estimates the volume of one mole of a chemical at its critical point. | `sum`: the Joback group sum for critical volume (finite). | The critical volume in m³/mol. | Double, Float, `Measured`, `jobackVcPropagate` |
| `jobackHf` | Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements. | `sum`: the Joback group sum for enthalpy of formation (finite). | The enthalpy of formation in J/mol. It can be negative. | Double, Float, `Measured`, `jobackHfPropagate` |
| `jobackGf` | Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements. | `sum`: the Joback group sum for Gibbs energy (finite). | The Gibbs energy of formation in J/mol. It can be negative. | Double, Float, `Measured`, `jobackGfPropagate` |
| `jobackHvap` | Estimates the heat that turns one mole of liquid into gas at the normal boiling point. | `sum`: the Joback group sum for enthalpy of vaporization (finite). | The enthalpy of vaporization in J/mol. | Double, Float, `Measured`, `jobackHvapPropagate` |
| `jobackHfus` | Estimates the heat that melts one mole of a solid at its melting point. | `sum`: the Joback group sum for enthalpy of fusion (finite). | The enthalpy of fusion in J/mol. | Double, Float, `Measured`, `jobackHfusPropagate` |
| `jobackCp` | Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule. | `sums`: four Joback group sums for the heat-capacity terms (finite). `t`: temperature in K (above 0). | The heat capacity in J/(mol K). | Double, Float |
| `jobackViscosity` | Estimates the viscosity of a liquid at a given temperature from the groups in its molecule. | `mw`: molar mass in g/mol (above 0). `sums`: two Joback group sums for viscosity (finite). `t`: temperature in K (above 0). | The viscosity in Pa s. | Double, Float |
| `lydersenTc` | Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum. | `tb`: normal boiling point in K (above 0). `sum`: the Lydersen group sum (finite). | The critical temperature in K. | Double, Float, `Measured`, `lydersenTcPropagate` |
| `lydersenPc` | Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum. | `mw`: molar mass in g/mol (above 0). `sum`: the Lydersen group sum (finite). | The critical pressure in Pa. | Double, Float, `Measured`, `lydersenPcPropagate` |
| `lydersenVc` | Estimates the volume of one mole of a chemical at its critical point. | `sum`: the Lydersen group sum (finite). | The critical volume in m³/mol. | Double, Float, `Measured`, `lydersenVcPropagate` |
| `nasa7CpR` | Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range. | `a`: seven coefficients (finite). `t`: temperature in K (above 0). | `cp / R`. It has no unit. | Double, Float |
| `nasa7HRt` | Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries. | `a`: seven coefficients (finite). `t`: temperature in K (above 0). | `h / (R t)`. It has no unit. | Double, Float |
| `nasa7SR` | Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy. | `a`: seven coefficients (finite). `t`: temperature in K (above 0). | `s / R`. It has no unit. | Double, Float |
| `nasa9CpR` | Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers. | `a`: nine coefficients (finite). `t`: temperature in K (above 0). | `cp / R`. It has no unit. | Double, Float |
| `nasa9HRt` | Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers. | `a`: nine coefficients (finite). `t`: temperature in K (above 0). | `h / (R t)`. It has no unit. | Double, Float |
| `nasa9SR` | Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers. | `a`: nine coefficients (finite). `t`: temperature in K (above 0). | `s / R`. It has no unit. | Double, Float |
| `shomateCp` | Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers. | `c`: eight coefficients `[A, B, C, D, E, F, G, H]` (finite). `t`: temperature in K (above 0). | The heat capacity in J/(mol K). | Double, Float |
| `shomateEnthalpy` | Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`. | `c`: eight coefficients (finite). `t`: temperature in K (above 0). | The enthalpy change from 298.15 K, in kJ/mol. | Double, Float |
| `shomateEntropy` | Tells you the entropy of one mole of an ideal gas at the temperature `t`. | `c`: eight coefficients (finite). `t`: temperature in K (above 0). | The entropy in J/(mol K). | Double, Float |
| `letsouStielViscosity` | Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0). | The viscosity in Pa s. | Double, Float, `Measured`, `letsouStielViscosityPropagate` |
| `chapmanEnskogViscosity` | Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule. | `mw`: molar mass in g/mol (above 0). `sigma`: molecule diameter in angstrom (above 0). `eps_k`: energy ratio ε/k in K (above 0). `t`: temperature in K (above 0). | The viscosity in Pa s. | Double, Float, `Measured`, `chapmanEnskogViscosityPropagate` |
| `satoRiedelConductivity` | Estimates how well a liquid carries heat. You need its critical and boiling temperatures. | `tc`: critical temperature in K (above 0). `tb`: normal boiling point in K (above 0, below `tc`). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0, not above `tc`). | The thermal conductivity in W/(m K). | Double, Float, `Measured`, `satoRiedelConductivityPropagate` |
| `euckenConductivity` | Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity. | `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0). | The thermal conductivity in W/(m K). | Double, Float, `Measured`, `euckenConductivityPropagate` |
| `euckenModifiedConductivity` | Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom. | `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0). | The thermal conductivity in W/(m K). | Double, Float, `Measured`, `euckenModifiedConductivityPropagate` |
| `antoinePressure` | Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid. | `a`, `b`, `c`: the Antoine numbers (finite; their unit follows your source). `t`: the temperature, in the unit of your numbers (finite, and `t + c` must be above 0). | The vapor pressure, in the pressure unit of your numbers. | Double, Float, `Measured`, `antoinePressurePropagate` |
| `antoineTemperature` | Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers. | `a`, `b`, `c`: the Antoine numbers (finite). `p`: the pressure, in the unit of your numbers (finite, above 0). | The temperature, in the unit of your numbers. | Double, Float, `Measured`, `antoineTemperaturePropagate` |
| `wagnerPressure` | Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit. | `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`). | The vapor pressure, in the unit of `pc`. At `t = tc` the result is `pc`. | Double, Float |
| `wagner36Pressure` | Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form. | `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`). | The vapor pressure, in the unit of `pc`. | Double, Float |
| `leeKeslerPressure` | Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`). | The vapor pressure in Pa. | Double, Float, `Measured`, `leeKeslerPressurePropagate` |
| `ambroseWaltonPressure` | Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`). | The vapor pressure in Pa. | Double, Float, `Measured`, `ambroseWaltonPressurePropagate` |
| `acentricFactor` | Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature. | `pc`: critical pressure (above 0). `psat`: vapor pressure at `t = 0.7 tc`, in the same unit as `pc` (above 0). | The acentric factor. It has no unit. | Double, Float, `Measured`, `acentricFactorPropagate` |
| `leeKeslerAcentric` | Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`). | The acentric factor. It has no unit. | Double, Float, `Measured`, `leeKeslerAcentricPropagate` |
| `watsonEnthalpy` | Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature. | `tc`: critical temperature in K (above 0). `t_ref`: the known temperature in K (above 0, below `tc`). `h_ref`: the heat at `t_ref` in J/mol (above 0). `n`: the Watson exponent (above 0; 0.38 is common). `t`: new temperature in K (above 0, not above `tc`). | The enthalpy of vaporization at `t`, in the unit of `h_ref`. | Double, Float, `Measured`, `watsonEnthalpyPropagate` |
| `pitzerEnthalpy` | Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor. | `tc`: critical temperature in K (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`). | The enthalpy of vaporization in J/mol. | Double, Float, `Measured`, `pitzerEnthalpyPropagate` |
| `riedelEnthalpy` | Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`). | The enthalpy of vaporization at `tb` in J/mol. | Double, Float, `Measured`, `riedelEnthalpyPropagate` |
| `chenEnthalpy` | Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`). | The enthalpy of vaporization at `tb` in J/mol. | Double, Float, `Measured`, `chenEnthalpyPropagate` |
| `parseRecord` | Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line. | `line`: text with 8 fields separated by `;`: name, InChIKey, PubChem CID, property, form, `tmin`, `tmax` and the coefficients. InChIKey and CID may be empty. `tmin` must be above 0 and `tmax` above `tmin`. | A record, or nothing for an empty line or a line that starts with `#`. | Double, Float |
| `recordEval` | Works out the property of a record at a temperature. It picks the right equation from the form of the record. | `record`: a record from `parse_record`. `t`: temperature in K (above 0, from `tmin` to `tmax` of the record). | The property, in the unit of the coefficients of the record. | Double, Float, `Measured`, `recordEvalPropagate` |
| `wagnerTemperature` | Gives the temperature at which the Wagner 2.5-5 vapor pressure equals `p`. It is the reverse of the forward function of the same name without `_temperature`. | `coef`, `tc`, `pc`: as for `wagner_pressure`. `p`: the pressure, in the unit of `pc` (above 0). `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi <= tc`). | The temperature in K. | Double, Float |
| `wagner36Temperature` | Gives the temperature at which the Wagner 3-6 vapor pressure equals `p`. It is the reverse of the forward function of the same name without `_temperature`. | The same as `wagner_temperature`, with the coefficients of a 3-6 fit. | The temperature in K. | Double, Float |
| `dippr100Temperature` | Gives the temperature at which DIPPR form 100 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. | Double, Float |
| `dippr101Temperature` | Gives the temperature at which DIPPR form 101 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. | Double, Float |
| `dippr102Temperature` | Gives the temperature at which DIPPR form 102 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 4 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. | Double, Float |
| `dippr104Temperature` | Gives the temperature at which DIPPR form 104 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. | Double, Float |
| `dippr105Temperature` | Gives the temperature at which DIPPR form 105 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 4 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. | Double, Float |
| `dippr106Temperature` | Gives the temperature at which DIPPR form 106 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 5 coefficients of the form. `tc`: the critical temperature in K (`t_hi <= tc`). `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. | Double, Float |
| `dippr107Temperature` | Gives the temperature at which DIPPR form 107 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. | Double, Float |
| `kayTc` | The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components. | `x`: mole fractions (finite, at least 0, sum 1 within 1e-9). `tc` (K), `pc` (one pressure unit) or `omega`: one value for each component, in the order of `x`. | The mixture value in the unit of the inputs. | Double, Float |
| `kayPc` | The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components. | `x`: mole fractions (finite, at least 0, sum 1 within 1e-9). `tc` (K), `pc` (one pressure unit) or `omega`: one value for each component, in the order of `x`. | The mixture value in the unit of the inputs. | Double, Float |
| `kayOmega` | The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components. | `x`: mole fractions (finite, at least 0, sum 1 within 1e-9). `tc` (K), `pc` (one pressure unit) or `omega`: one value for each component, in the order of `x`. | The mixture value in the unit of the inputs. | Double, Float |
| `lorentzSigma` | The collision diameter of an unlike pair: the mean of the two diameters. | `sigma_i`, `sigma_j`: diameters above 0. | `(sigma_i + sigma_j) / 2`. | Double, Float, `Measured`, `lorentzSigmaPropagate` |
| `berthelotEpsilon` | The energy parameter of an unlike pair, with an interaction parameter that you choose. | `eps_i`, `eps_j`: energies at least 0. `k_ij`: finite and below 1 (0 gives the plain geometric mean). | `(1 - k_ij) * sqrt(eps_i * eps_j)`. | Double, Float, `Measured`, `berthelotEpsilonPropagate` |
| `noteText` | Returns a static zero-terminated text for the kind of a note, without units. | See the C header. | See the C header. | Double |

Not in this language: Compound::new, acentric_factor_propagate, acentric_factor_u, ambrose_walton_pressure_propagate, ambrose_walton_pressure_u, antoine_pressure_propagate, antoine_pressure_u, antoine_temperature_propagate, antoine_temperature_u, batch_kernel, berthelot_epsilon_propagate, berthelot_epsilon_u, cg_omega_propagate, cg_omega_u, cg_pc_propagate, cg_pc_u, cg_tb_propagate, cg_tb_u, cg_tc_propagate, cg_tc_u, cg_tm_propagate, cg_tm_u, cg_vc_propagate, cg_vc_u, chapman_enskog_viscosity_propagate, chapman_enskog_viscosity_u, chen_enthalpy_propagate, chen_enthalpy_u, costald_volume_propagate, costald_volume_u, dippr_100_batch, eucken_conductivity_propagate, eucken_conductivity_u, eucken_modified_conductivity_propagate, eucken_modified_conductivity_u, joback_gf_propagate, joback_gf_u, joback_hf_propagate, joback_hf_u, joback_hfus_propagate, joback_hfus_u, joback_hvap_propagate, joback_hvap_u, joback_pc_propagate, joback_pc_u, joback_tb_propagate, joback_tb_u, joback_tc_propagate, joback_tc_u, joback_tm_propagate, joback_tm_u, joback_vc_propagate, joback_vc_u, lee_kesler_acentric_propagate, lee_kesler_acentric_u, lee_kesler_pressure_propagate, lee_kesler_pressure_u, letsou_stiel_viscosity_propagate, letsou_stiel_viscosity_u, lorentz_sigma_propagate, lorentz_sigma_u, lydersen_pc_propagate, lydersen_pc_u, lydersen_tc_propagate, lydersen_tc_u, lydersen_vc_propagate, lydersen_vc_u, nasa7_cp_r_batch, pitzer_enthalpy_propagate, pitzer_enthalpy_u, rackett_volume_propagate, rackett_volume_ref_propagate, rackett_volume_ref_u, rackett_volume_u, record_eval_propagate, record_eval_u, riedel_enthalpy_propagate, riedel_enthalpy_u, sato_riedel_conductivity_propagate, sato_riedel_conductivity_u, shomate_cp_batch, watson_enthalpy_propagate, watson_enthalpy_u.
<!-- functions-table:end -->

## Release notes

This is the first release of the Swift package. It is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
