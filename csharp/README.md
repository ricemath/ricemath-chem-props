# chemprops, for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-chem-props/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-chem-props/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-chem-props/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-chem-props/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-chem-props/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-chem-props/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-chem-props/blob/main/vb/README.md)

## What the library does

chemprops works out the properties of one pure chemical, such as how hard it pushes out of a liquid or how much heat it takes to warm it.
You bring the numbers of your chemical. The library does the maths and gives you the answer.
This C# package, `RiceMath.ChemProps`, calls the same C library as the other languages, so the answers are the same.
It targets .NET 10 and later. It has no other package. F# and Visual Basic use the same assembly.

## Install

The package is built and tested by `csharp/pack.sh`. It is not on nuget.org today.
Until then, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-chem-props-capi`. The file is then in `target/release/`.
2. Build the project: `dotnet build csharp/src/RiceMath.ChemProps.csproj`.
3. Add the project: `dotnet add reference csharp/src/RiceMath.ChemProps.csproj`.
4. Set the environment variable `RICEMATH_CHEM_PROPS_LIB` to the full path of the C library file.

To use the package from a local folder, run `bash csharp/pack.sh` and add `target/csharp/pkg` as a package source.

When the package is on NuGet, this command installs it:

```text
dotnet add package RiceMath.ChemProps
```

The NuGet package has the C library in `runtimes/<rid>/native/` for these platforms:
linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64.
The platform win-arm64 is not built (the C archives and the release workflow do not build it),
so the package has no library for it. On win-arm64 build the library yourself and set the variable `RICEMATH_CHEM_PROPS_LIB`.
The loader finds the packaged library with no setting.

The program looks for the library in this order:
the environment variable `RICEMATH_CHEM_PROPS_LIB` (the full path of the file),
the folder `runtimes/<rid>/native` next to the assembly, and then the system library path.

When no way works, the error message names the variable `RICEMATH_CHEM_PROPS_LIB` and the file name that it looks for.

## Example

```csharp
using RiceMath.ChemProps;

// Vapor pressure from the three Antoine numbers of a liquid, at 300 K.
var pressure = ChemProps.AntoinePressure(4.5, 1500.0, -60.0, 300.0);
Console.WriteLine(pressure.ToString("0.000000", System.Globalization.CultureInfo.InvariantCulture));
```

<!-- expected output of the example -->
```text
0.017783
```

The same call in F#:

```fsharp
open RiceMath.ChemProps

let pressure = ChemProps.AntoinePressure(4.5, 1500.0, -60.0, 300.0)
printfn "%.6f" pressure
```

The same call in Visual Basic:

```vb
Imports RiceMath.ChemProps

Module Program
    Sub Main()
        Dim pressure As Double = ChemProps.AntoinePressure(4.5, 1500.0, -60.0, 300.0)
        Console.WriteLine(pressure.ToString("0.000000", System.Globalization.CultureInfo.InvariantCulture))
    End Sub
End Module
```

## How to read an error

A method that the C library rejects throws `ChempropsException`.
`Kind` is an enum: `InvalidInput` (an input is not valid), `NoValue` (the inputs are valid, but the result does not exist), `NullPointer`, `Panic` or `UnknownError`.
`Field` is the name of the input that failed, `Reason` is a short text, and `Position` counts the inputs from 0.
`Expected`, `Found` and `Index` hold a number when the library gives one. `ExpectedValue` and `FoundValue` do the same for real numbers.
The program goes on after the exception. The library gives no status code as a number.
A slice of the wrong length throws `ArgumentException` before the C library is called.

```csharp
try
{
    ChemProps.AntoinePressure(double.NaN, 1500.0, -60.0, 300.0);
}
catch (ChempropsException e)
{
    Console.WriteLine($"{e.Kind} field={e.Field} position={e.Position}");
}
```

<!-- expected output of the error example -->
```text
InvalidInput field=a position=0
```

## Numbers with an uncertainty

Plain calls do not change: same signature, same result, same speed, no new argument and no new package.
If an input is a measured number, give each input as `Measured(value, stdDev)`, in the order of the plain method.
`Measured.Exact(x)` is an input with no uncertainty. The method has the same name; its result is a `Propagated`.

```csharp
using RiceMath.ChemProps;

// Plain call.
var plain = ChemProps.AntoinePressure(4.5, 1500.0, -60.0, 300.0);
Console.WriteLine(plain.ToString("0.000000", System.Globalization.CultureInfo.InvariantCulture));

// The same call with a standard deviation for each input but c.
var result = ChemProps.AntoinePressure(
    new Measured(4.5, 0.01),
    new Measured(1500.0, 5.0),
    Measured.Exact(-60.0),
    new Measured(300.0, 0.5));
Console.WriteLine($"{result.Value:0.000000} +/- {result.StdDev:0.000000}");

// A warning: t is within 2 standard deviations of the end of its range.
var record = ChemProps.ParseRecord("example;;;p;antoine;250;450;5.0 1200.0 -40.0")!.Value;
var near = ChemProps.RecordEval(record, new Measured(449.0, 1.0));
Console.WriteLine(string.Join(", ", near.Warnings));
```

<!-- expected output of the uncertain example -->
```text
0.017783
0.017783 +/- 0.001086
near_limit: t
```

- `Value` has the same bits as the plain result. `StdDev` has the unit of the value. All inputs exact gives `StdDev` 0.
- `Gradient` holds the partial derivatives for each input. `Warnings` holds texts such as `near_limit: t`; `ToString` shows them. A warning is not a failure: the result is complete.
- When an output is not available (a jump, or a slope that is not finite), `IsAvailable` is `false` and `Value` and `StdDev` throw a `ChempropsException` with the reason.
- A `stdDev` that is negative, infinite or NaN throws a `ChempropsException` with kind `InvalidInput` and field `std_dev`.
- The lower-level method `<Name>Propagate(x, u, r)` takes spans of values and standard deviations and an optional row-major correlation matrix `r`. An empty `r` means independent inputs.

## Types

- `double` is the f64 form. A method with `float` arguments is the f32 form of the same function.
- A slice is a `ReadOnlySpan<double>` or a `ReadOnlySpan<float>`. A method that needs a fixed count (for example 5 coefficients) checks it.
- `ParseRecord` gives a `ChempropsRecord?`. It is `null` for an empty line or a line that starts with `#`. `ChempropsRecord` is a `readonly record struct`.
- No function of this library takes a callback, so no method takes a delegate.
- Each call uses its own memory and keeps nothing after it. All methods are safe to call from more than one thread.
- The names of the inputs below are lowerCamelCase in C#: `eps_k` is `epsK`, `t_ref` is `tRef`.
- The method names are PascalCase: `dippr_100` is `Dippr100`. `ChemProps.Version()` gives the version text of the C library.

## Functions without a C# method

- `rm_chemprops_error_kind`: it splits a numeric status code, and C# never gives out a status code. The exception holds the kind.
- `rm_chemprops_error_kind_name`: it names a numeric status code. Use `ChempropsException.Kind` instead.
- `rm_chemprops_is_inchikey_f32`: it gives the same answer as `IsInchikey` and has no float input, so it is the method `IsInchikeyF32`.
- `rm_chemprops_parse_record_f32`: it gives the same answer as `ParseRecord` and has no float input, so it is the method `ParseRecordF32`.

Not in this language: note_text, record_eval_propagate, record_eval_u, eucken_conductivity_propagate, eucken_conductivity_u, eucken_modified_conductivity_propagate, eucken_modified_conductivity_u, antoine_pressure_propagate, antoine_pressure_u, antoine_temperature_propagate, antoine_temperature_u, acentric_factor_propagate, acentric_factor_u, ambrose_walton_pressure_propagate, ambrose_walton_pressure_u, lee_kesler_acentric_propagate, lee_kesler_acentric_u, lee_kesler_pressure_propagate, lee_kesler_pressure_u, chen_enthalpy_propagate, chen_enthalpy_u, pitzer_enthalpy_propagate, pitzer_enthalpy_u, riedel_enthalpy_propagate, riedel_enthalpy_u, watson_enthalpy_propagate, watson_enthalpy_u, joback_vc_u, joback_vc_propagate, joback_hf_u, joback_hf_propagate, joback_gf_u, joback_gf_propagate, joback_hvap_u, joback_hvap_propagate, joback_hfus_u, joback_hfus_propagate, lydersen_tc_u, lydersen_tc_propagate, lydersen_pc_u, lydersen_pc_propagate, lydersen_vc_u, lydersen_vc_propagate, lorentz_sigma_u, lorentz_sigma_propagate, berthelot_epsilon_u, berthelot_epsilon_propagate, letsou_stiel_viscosity_u, letsou_stiel_viscosity_propagate, chapman_enskog_viscosity_u, chapman_enskog_viscosity_propagate, sato_riedel_conductivity_u, sato_riedel_conductivity_propagate, cg_tc_u, cg_tc_propagate, cg_pc_u, cg_pc_propagate, cg_vc_u, cg_vc_propagate, cg_tb_u, cg_tb_propagate, cg_tm_u, cg_tm_propagate, cg_omega_u, cg_omega_propagate, rackett_volume_u, rackett_volume_propagate, rackett_volume_ref_u, rackett_volume_ref_propagate, costald_volume_u, costald_volume_propagate, joback_tb_u, joback_tb_propagate, joback_tm_u, joback_tm_propagate, joback_tc_u, joback_tc_propagate, joback_pc_u, joback_pc_propagate, batch_kernel, dippr_100_batch, nasa7_cp_r_batch, shomate_cp_batch (the batch functions of the Rust crate).

The names ending in `_u` and `_propagate` in this line have no C# method of that name. The `_u` call is the overload of the plain method with `Measured` arguments. The `_propagate` call is the method `<Name>Propagate`; see the section Numbers with an uncertainty.

## Functions

### IsInchikey
`static bool IsInchikey(string key)`
- **In plain words:** Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical.
- **Inputs:** `key`: the text to check. **Result:** True when the text has the form of an InChIKey, false when it has not. It does not check that the chemical exists. **It fails when:** It never fails. It gives false for a text of the wrong form.

### CgTc
`static double CgTc(double sum)`
- **In plain words:** Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method.
- **Inputs:** `sum`: the group sum (finite, above 0). **Result:** The critical temperature in K. **It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

### CgPc
`static double CgPc(double sum)`
- **In plain words:** Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method.
- **Inputs:** `sum`: the group sum (finite). **Result:** The critical pressure in Pa. **It fails when:** `sum` is not finite, or the result is 0 or less or does not fit in the number type.

### CgVc
`static double CgVc(double sum)`
- **In plain words:** Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method.
- **Inputs:** `sum`: the group sum (finite). **Result:** The critical volume in m³/mol. **It fails when:** `sum` is not finite, or the result is 0 or less or does not fit in the number type.

### CgTb
`static double CgTb(double sum)`
- **In plain words:** Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method.
- **Inputs:** `sum`: the group sum (finite, above 0). **Result:** The normal boiling point in K. **It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

### CgTm
`static double CgTm(double sum)`
- **In plain words:** Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.
- **Inputs:** `sum`: the group sum (finite, above 0). **Result:** The melting point in K. **It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

### CgOmega
`static double CgOmega(double sum)`
- **In plain words:** Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.
- **Inputs:** `sum`: the group sum (finite, above 0). **Result:** The acentric factor. It has no unit. **It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

### RackettVolume
`static double RackettVolume(double tc, double pc, double zra, double t)`
- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid.
- **Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `zra`: the Rackett factor (above 0, no unit). `t`: temperature in K (above 0, not above `tc`). **Result:** The molar volume in m³/mol. **It fails when:** An input is not finite, one is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### RackettVolumeRef
`static double RackettVolumeRef(double tc, double zra, double tRef, double vRef, double t)`
- **In plain words:** Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature.
- **Inputs:** `tc`: critical temperature in K (above 0). `zra`: the Rackett factor (above 0). `t_ref`: the known temperature in K (above 0, not above `tc`). `v_ref`: the volume at `t_ref` in m³/mol (above 0). `t`: new temperature in K (above 0, not above `tc`). **Result:** The molar volume at `t` in m³/mol. **It fails when:** An input is not finite, one is 0 or less, `t_ref` or `t` is above `tc`, or the result does not fit in the number type.

### CostaldVolume
`static double CostaldVolume(double tc, double vStar, double omega, double t)`
- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor.
- **Inputs:** `tc`: critical temperature in K (above 0). `v_star`: the characteristic volume in m³/mol (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0). The ratio `t / tc` must be from 0.25 to 0.95. **Result:** The molar volume in m³/mol. **It fails when:** An input is not finite, `tc`, `v_star` or `t` is 0 or less, `t / tc` is outside 0.25 to 0.95, or the result does not fit in the number type.

### Dippr100
`static double Dippr100(ReadOnlySpan<double> c, double t)`
- **In plain words:** Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature.
- **Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0). **Result:** The property, in the unit of your coefficients. **It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### Dippr101
`static double Dippr101(ReadOnlySpan<double> c, double t)`
- **In plain words:** Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid.
- **Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0). **Result:** The property, in the unit of your coefficients. It is always above 0. **It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result is 0 or less or does not fit in the number type.

### Dippr102
`static double Dippr102(ReadOnlySpan<double> c, double t)`
- **In plain words:** Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature.
- **Inputs:** `c`: four coefficients `[A, B, C, D]` (finite). `t`: temperature in K (above 0). **Result:** The property, in the unit of your coefficients. **It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### Dippr104
`static double Dippr104(ReadOnlySpan<double> c, double t)`
- **In plain words:** Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas.
- **Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0). **Result:** The property, in the unit of your coefficients. **It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### Dippr105
`static double Dippr105(ReadOnlySpan<double> c, double t)`
- **In plain words:** Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit.
- **Inputs:** `c`: four coefficients `[A, B, C, D]` (finite; `B` and `C` above 0). `t`: temperature in K (above 0, not above `C`). **Result:** The property, in the unit of your coefficients. **It fails when:** A coefficient or `t` is not finite, `B` or `C` is 0 or less, `t` is 0 or less or above `C`, or the result does not fit in the number type.

### Dippr106
`static double Dippr106(ReadOnlySpan<double> c, double tc, double t)`
- **In plain words:** Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension.
- **Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `tc`: critical temperature in K (finite, above 0). `t`: temperature in K (above 0, not above `tc`). **Result:** The property, in the unit of your coefficients. **It fails when:** A coefficient, `tc` or `t` is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### Dippr107
`static double Dippr107(ReadOnlySpan<double> c, double t)`
- **In plain words:** Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form.
- **Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite; `C` and `E` above 0). `t`: temperature in K (above 0). **Result:** The property, in the unit of your coefficients. **It fails when:** A coefficient or `t` is not finite, `C` or `E` is 0 or less, `t` is 0 or less, or the result does not fit in the number type.

### GroupSum
`static double GroupSum(ReadOnlySpan<double> counts, ReadOnlySpan<double> values)`
- **In plain words:** Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds.
- **Inputs:** `counts`: how many groups of each kind (finite, not below 0; fractions are allowed). `values`: the amount of each kind (finite; the same length as `counts`). **Result:** The sum of each count times its amount. An empty list gives 0. **It fails when:** A count is not finite or is below 0, the lists differ in length, a value is not finite, or the sum does not fit in the number type.

### JobackTb
`static double JobackTb(double sum)`
- **In plain words:** Estimates the normal boiling point of a chemical from the groups in its molecule.
- **Inputs:** `sum`: the Joback group sum for boiling point (finite). **Result:** The normal boiling point in K. **It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

### JobackTm
`static double JobackTm(double sum)`
- **In plain words:** Estimates the melting point of a chemical from the groups in its molecule.
- **Inputs:** `sum`: the Joback group sum for melting point (finite). **Result:** The melting point in K. **It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

### JobackTc
`static double JobackTc(double tb, double sum)`
- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its group sum.
- **Inputs:** `tb`: normal boiling point in K (above 0). `sum`: the Joback group sum for critical temperature (finite). **Result:** The critical temperature in K. **It fails when:** `tb` or `sum` is not finite, `tb` is 0 or less, or the result is below 0 or does not fit in the number type.

### JobackPc
`static double JobackPc(double atoms, double sum)`
- **In plain words:** Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum.
- **Inputs:** `atoms`: the number of atoms in the molecule (finite, above 0). `sum`: the Joback group sum for critical pressure (finite). **Result:** The critical pressure in Pa. **It fails when:** `atoms` or `sum` is not finite, `atoms` is 0 or less, or the result does not fit in the number type.

### JobackVc
`static double JobackVc(double sum)`
- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Inputs:** `sum`: the Joback group sum for critical volume (finite). **Result:** The critical volume in m³/mol. **It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

### JobackHf
`static double JobackHf(double sum)`
- **In plain words:** Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements.
- **Inputs:** `sum`: the Joback group sum for enthalpy of formation (finite). **Result:** The enthalpy of formation in J/mol. It can be negative. **It fails when:** `sum` is not finite, or the result does not fit in the number type.

### JobackGf
`static double JobackGf(double sum)`
- **In plain words:** Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements.
- **Inputs:** `sum`: the Joback group sum for Gibbs energy (finite). **Result:** The Gibbs energy of formation in J/mol. It can be negative. **It fails when:** `sum` is not finite, or the result does not fit in the number type.

### JobackHvap
`static double JobackHvap(double sum)`
- **In plain words:** Estimates the heat that turns one mole of liquid into gas at the normal boiling point.
- **Inputs:** `sum`: the Joback group sum for enthalpy of vaporization (finite). **Result:** The enthalpy of vaporization in J/mol. **It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

### JobackHfus
`static double JobackHfus(double sum)`
- **In plain words:** Estimates the heat that melts one mole of a solid at its melting point.
- **Inputs:** `sum`: the Joback group sum for enthalpy of fusion (finite). **Result:** The enthalpy of fusion in J/mol. **It fails when:** `sum` is not finite, or the result does not fit in the number type.

### JobackCp
`static double JobackCp(ReadOnlySpan<double> sums, double t)`
- **In plain words:** Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule.
- **Inputs:** `sums`: four Joback group sums for the heat-capacity terms (finite). `t`: temperature in K (above 0). **Result:** The heat capacity in J/(mol K). **It fails when:** A sum or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### JobackViscosity
`static double JobackViscosity(double mw, ReadOnlySpan<double> sums, double t)`
- **In plain words:** Estimates the viscosity of a liquid at a given temperature from the groups in its molecule.
- **Inputs:** `mw`: molar mass in g/mol (above 0). `sums`: two Joback group sums for viscosity (finite). `t`: temperature in K (above 0). **Result:** The viscosity in Pa s. **It fails when:** An input is not finite, `mw` or `t` is 0 or less, or the result is below 0 or does not fit in the number type.

### LydersenTc
`static double LydersenTc(double tb, double sum)`
- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum.
- **Inputs:** `tb`: normal boiling point in K (above 0). `sum`: the Lydersen group sum (finite). **Result:** The critical temperature in K. **It fails when:** An input is not finite, `tb` is 0 or less, or the result is 0 or less or does not fit in the number type.

### LydersenPc
`static double LydersenPc(double mw, double sum)`
- **In plain words:** Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum.
- **Inputs:** `mw`: molar mass in g/mol (above 0). `sum`: the Lydersen group sum (finite). **Result:** The critical pressure in Pa. **It fails when:** An input is not finite, `mw` is 0 or less, or the result is 0 or less or does not fit in the number type.

### LydersenVc
`static double LydersenVc(double sum)`
- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Inputs:** `sum`: the Lydersen group sum (finite). **Result:** The critical volume in m³/mol. **It fails when:** `sum` is not finite, or the result is 0 or less or does not fit in the number type.

### Nasa7CpR
`static double Nasa7CpR(ReadOnlySpan<double> a, double t)`
- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range.
- **Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0). **Result:** `cp / R`. It has no unit. **It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### Nasa7HRt
`static double Nasa7HRt(ReadOnlySpan<double> a, double t)`
- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries.
- **Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0). **Result:** `h / (R t)`. It has no unit. **It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### Nasa7SR
`static double Nasa7SR(ReadOnlySpan<double> a, double t)`
- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy.
- **Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0). **Result:** `s / R`. It has no unit. **It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### Nasa9CpR
`static double Nasa9CpR(ReadOnlySpan<double> a, double t)`
- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0). **Result:** `cp / R`. It has no unit. **It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### Nasa9HRt
`static double Nasa9HRt(ReadOnlySpan<double> a, double t)`
- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers.
- **Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0). **Result:** `h / (R t)`. It has no unit. **It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### Nasa9SR
`static double Nasa9SR(ReadOnlySpan<double> a, double t)`
- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0). **Result:** `s / R`. It has no unit. **It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### ShomateCp
`static double ShomateCp(ReadOnlySpan<double> c, double t)`
- **In plain words:** Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers.
- **Inputs:** `c`: eight coefficients `[A, B, C, D, E, F, G, H]` (finite). `t`: temperature in K (above 0). **Result:** The heat capacity in J/(mol K). **It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### ShomateEnthalpy
`static double ShomateEnthalpy(ReadOnlySpan<double> c, double t)`
- **In plain words:** Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`.
- **Inputs:** `c`: eight coefficients (finite). `t`: temperature in K (above 0). **Result:** The enthalpy change from 298.15 K, in kJ/mol. **It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### ShomateEntropy
`static double ShomateEntropy(ReadOnlySpan<double> c, double t)`
- **In plain words:** Tells you the entropy of one mole of an ideal gas at the temperature `t`.
- **Inputs:** `c`: eight coefficients (finite). `t`: temperature in K (above 0). **Result:** The entropy in J/(mol K). **It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### LetsouStielViscosity
`static double LetsouStielViscosity(double tc, double pc, double omega, double mw, double t)`
- **In plain words:** Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor.
- **Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0). **Result:** The viscosity in Pa s. **It fails when:** An input is not finite, `tc`, `pc`, `mw` or `t` is 0 or less, or the result is 0 or less (the temperature is above the range of the method).

### ChapmanEnskogViscosity
`static double ChapmanEnskogViscosity(double mw, double sigma, double epsK, double t)`
- **In plain words:** Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule.
- **Inputs:** `mw`: molar mass in g/mol (above 0). `sigma`: molecule diameter in angstrom (above 0). `eps_k`: energy ratio ε/k in K (above 0). `t`: temperature in K (above 0). **Result:** The viscosity in Pa s. **It fails when:** An input is not finite, an input is 0 or less, or the result does not fit in the number type.

### SatoRiedelConductivity
`static double SatoRiedelConductivity(double tc, double tb, double mw, double t)`
- **In plain words:** Estimates how well a liquid carries heat. You need its critical and boiling temperatures.
- **Inputs:** `tc`: critical temperature in K (above 0). `tb`: normal boiling point in K (above 0, below `tc`). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0, not above `tc`). **Result:** The thermal conductivity in W/(m K). **It fails when:** An input is not finite, an input is 0 or less, `tb` is not below `tc`, `t` is above `tc`, or the result does not fit in the number type.

### EuckenConductivity
`static double EuckenConductivity(double mw, double cv, double eta)`
- **In plain words:** Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity.
- **Inputs:** `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0). **Result:** The thermal conductivity in W/(m K). **It fails when:** An input is not finite, an input is 0 or less, or the result does not fit in the number type.

### EuckenModifiedConductivity
`static double EuckenModifiedConductivity(double mw, double cv, double eta)`
- **In plain words:** Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom.
- **Inputs:** `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0). **Result:** The thermal conductivity in W/(m K). **It fails when:** An input is not finite, an input is 0 or less, or the result does not fit in the number type.

### AntoinePressure
`static double AntoinePressure(double a, double b, double c, double t)`
- **In plain words:** Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid.
- **Inputs:** `a`, `b`, `c`: the Antoine numbers (finite; their unit follows your source). `t`: the temperature, in the unit of your numbers (finite, and `t + c` must be above 0). **Result:** The vapor pressure, in the pressure unit of your numbers. **It fails when:** An input is not a finite number, `t + c` is 0 or less, or the result does not fit in the number type.

### AntoineTemperature
`static double AntoineTemperature(double a, double b, double c, double p)`
- **In plain words:** Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers.
- **Inputs:** `a`, `b`, `c`: the Antoine numbers (finite). `p`: the pressure, in the unit of your numbers (finite, above 0). **Result:** The temperature, in the unit of your numbers. **It fails when:** An input is not a finite number, `p` is 0 or less, or no temperature with `t + c` above 0 gives that pressure.

### WagnerPressure
`static double WagnerPressure(ReadOnlySpan<double> coef, double tc, double pc, double t)`
- **In plain words:** Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit.
- **Inputs:** `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`). **Result:** The vapor pressure, in the unit of `pc`. At `t = tc` the result is `pc`. **It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### Wagner36Pressure
`static double Wagner36Pressure(ReadOnlySpan<double> coef, double tc, double pc, double t)`
- **In plain words:** Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form.
- **Inputs:** `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`). **Result:** The vapor pressure, in the unit of `pc`. **It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### LeeKeslerPressure
`static double LeeKeslerPressure(double tc, double pc, double omega, double t)`
- **In plain words:** Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers.
- **Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`). **Result:** The vapor pressure in Pa. **It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### AmbroseWaltonPressure
`static double AmbroseWaltonPressure(double tc, double pc, double omega, double t)`
- **In plain words:** Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does.
- **Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`). **Result:** The vapor pressure in Pa. **It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### AcentricFactor
`static double AcentricFactor(double pc, double psat)`
- **In plain words:** Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature.
- **Inputs:** `pc`: critical pressure (above 0). `psat`: vapor pressure at `t = 0.7 tc`, in the same unit as `pc` (above 0). **Result:** The acentric factor. It has no unit. **It fails when:** `pc` or `psat` is not finite or is 0 or less.

### LeeKeslerAcentric
`static double LeeKeslerAcentric(double tc, double pc, double tb)`
- **In plain words:** Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature.
- **Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`). **Result:** The acentric factor. It has no unit. **It fails when:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result does not fit in the number type.

### WatsonEnthalpy
`static double WatsonEnthalpy(double tc, double tRef, double hRef, double n, double t)`
- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature.
- **Inputs:** `tc`: critical temperature in K (above 0). `t_ref`: the known temperature in K (above 0, below `tc`). `h_ref`: the heat at `t_ref` in J/mol (above 0). `n`: the Watson exponent (above 0; 0.38 is common). `t`: new temperature in K (above 0, not above `tc`). **Result:** The enthalpy of vaporization at `t`, in the unit of `h_ref`. **It fails when:** An input is not finite, one is 0 or less, `t_ref` is not below `tc`, `t` is above `tc`, or the result is below 0.

### PitzerEnthalpy
`static double PitzerEnthalpy(double tc, double omega, double t)`
- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor.
- **Inputs:** `tc`: critical temperature in K (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`). **Result:** The enthalpy of vaporization in J/mol. **It fails when:** An input is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result is below 0.

### RiedelEnthalpy
`static double RiedelEnthalpy(double tc, double pc, double tb)`
- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point.
- **Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`). **Result:** The enthalpy of vaporization at `tb` in J/mol. **It fails when:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0.

### ChenEnthalpy
`static double ChenEnthalpy(double tc, double pc, double tb)`
- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does.
- **Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`). **Result:** The enthalpy of vaporization at `tb` in J/mol. **It fails when:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0.

### ParseRecord
`static ChempropsRecord? ParseRecord(string line)`
- **In plain words:** Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line.
- **Inputs:** `line`: text with 8 fields separated by `;`: name, InChIKey, PubChem CID, property, form, `tmin`, `tmax` and the coefficients. InChIKey and CID may be empty. `tmin` must be above 0 and `tmax` above `tmin`. **Result:** A record, or nothing for an empty line or a line that starts with `#`. **It fails when:** The line has not 8 fields, the name, InChIKey or CID is not valid, the form is not known, `tmin` or `tmax` is not a valid number in order, or the count of the coefficients is wrong for the form or one of them is not a finite number.

### RecordEval
`static double RecordEval(ChempropsRecord record, double t)`
- **In plain words:** Works out the property of a record at a temperature. It picks the right equation from the form of the record.
- **Inputs:** `record`: a record from `parse_record`. `t`: temperature in K (above 0, from `tmin` to `tmax` of the record). **Result:** The property, in the unit of the coefficients of the record. **It fails when:** `t` is not finite, is 0 or less or is outside the range of the record, or the equation of the form fails.

### WagnerTemperature
`static double WagnerTemperature(ReadOnlySpan<double> coef, double tc, double pc, double p, double tLo, double tHi)`
- **In plain words:** Gives the temperature at which the Wagner 2.5-5 vapor pressure equals `p`. It is the reverse of the forward function of the same name without `_temperature`.
- **Inputs:** `coef`, `tc`, `pc`: as for `wagner_pressure`. `p`: the pressure, in the unit of `pc` (above 0). `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi <= tc`). **Result:** The temperature in K. **It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### Wagner36Temperature
`static double Wagner36Temperature(ReadOnlySpan<double> coef, double tc, double pc, double p, double tLo, double tHi)`
- **In plain words:** Gives the temperature at which the Wagner 3-6 vapor pressure equals `p`. It is the reverse of the forward function of the same name without `_temperature`.
- **Inputs:** The same as `wagner_temperature`, with the coefficients of a 3-6 fit. **Result:** The temperature in K. **It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### Dippr100Temperature
`static double Dippr100Temperature(ReadOnlySpan<double> c, double y, double tLo, double tHi)`
- **In plain words:** Gives the temperature at which DIPPR form 100 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.
- **Inputs:** `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). **Result:** The temperature in K. **It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### Dippr101Temperature
`static double Dippr101Temperature(ReadOnlySpan<double> c, double y, double tLo, double tHi)`
- **In plain words:** Gives the temperature at which DIPPR form 101 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.
- **Inputs:** `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). **Result:** The temperature in K. **It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### Dippr102Temperature
`static double Dippr102Temperature(ReadOnlySpan<double> c, double y, double tLo, double tHi)`
- **In plain words:** Gives the temperature at which DIPPR form 102 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.
- **Inputs:** `c`: your 4 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). **Result:** The temperature in K. **It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### Dippr104Temperature
`static double Dippr104Temperature(ReadOnlySpan<double> c, double y, double tLo, double tHi)`
- **In plain words:** Gives the temperature at which DIPPR form 104 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.
- **Inputs:** `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). **Result:** The temperature in K. **It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### Dippr105Temperature
`static double Dippr105Temperature(ReadOnlySpan<double> c, double y, double tLo, double tHi)`
- **In plain words:** Gives the temperature at which DIPPR form 105 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.
- **Inputs:** `c`: your 4 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). **Result:** The temperature in K. **It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### Dippr106Temperature
`static double Dippr106Temperature(ReadOnlySpan<double> c, double tc, double y, double tLo, double tHi)`
- **In plain words:** Gives the temperature at which DIPPR form 106 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.
- **Inputs:** `c`: your 5 coefficients of the form. `tc`: the critical temperature in K (`t_hi <= tc`). `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). **Result:** The temperature in K. **It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### Dippr107Temperature
`static double Dippr107Temperature(ReadOnlySpan<double> c, double y, double tLo, double tHi)`
- **In plain words:** Gives the temperature at which DIPPR form 107 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.
- **Inputs:** `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). **Result:** The temperature in K. **It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### KayTc
`static double KayTc(ReadOnlySpan<double> x, ReadOnlySpan<double> tc)`
- **In plain words:** The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components.
- **Inputs:** `x`: mole fractions (finite, at least 0, sum 1 within 1e-9). `tc` (K), `pc` (one pressure unit) or `omega`: one value for each component, in the order of `x`. **Result:** The mixture value in the unit of the inputs. **It fails when:** `x` is empty, differs in length, does not sum to 1, or an entry is not valid.

### KayPc
`static double KayPc(ReadOnlySpan<double> x, ReadOnlySpan<double> pc)`
- **In plain words:** The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components.
- **Inputs:** `x`: mole fractions (finite, at least 0, sum 1 within 1e-9). `tc` (K), `pc` (one pressure unit) or `omega`: one value for each component, in the order of `x`. **Result:** The mixture value in the unit of the inputs. **It fails when:** `x` is empty, differs in length, does not sum to 1, or an entry is not valid.

### KayOmega
`static double KayOmega(ReadOnlySpan<double> x, ReadOnlySpan<double> omega)`
- **In plain words:** The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components.
- **Inputs:** `x`: mole fractions (finite, at least 0, sum 1 within 1e-9). `tc` (K), `pc` (one pressure unit) or `omega`: one value for each component, in the order of `x`. **Result:** The mixture value in the unit of the inputs. **It fails when:** `x` is empty, differs in length, does not sum to 1, or an entry is not valid.

### LorentzSigma
`static double LorentzSigma(double sigmaI, double sigmaJ)`
- **In plain words:** The collision diameter of an unlike pair: the mean of the two diameters.
- **Inputs:** `sigma_i`, `sigma_j`: diameters above 0. **Result:** `(sigma_i + sigma_j) / 2`. **It fails when:** A diameter is not finite or not above 0.

### BerthelotEpsilon
`static double BerthelotEpsilon(double epsI, double epsJ, double kIj)`
- **In plain words:** The energy parameter of an unlike pair, with an interaction parameter that you choose.
- **Inputs:** `eps_i`, `eps_j`: energies at least 0. `k_ij`: finite and below 1 (0 gives the plain geometric mean). **Result:** `(1 - k_ij) * sqrt(eps_i * eps_j)`. **It fails when:** An input is not valid.

## Release notes

- 0.1.2: first release of the C# package. It has a method for every function of the C library, except those named above.

More: [https://github.com/ricemath/ricemath-chem-props/tree/main/csharp](https://github.com/ricemath/ricemath-chem-props/tree/main/csharp)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
