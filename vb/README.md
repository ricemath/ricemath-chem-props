# chemprops, for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-chem-props/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-chem-props/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-chem-props/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-chem-props/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-chem-props/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-chem-props/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-chem-props/blob/main/vb/README.md)

## What the library does

chemprops works out the properties of one pure chemical, such as how hard it pushes out of a liquid or how much heat it takes to warm it.
You bring the numbers of your chemical. The library does the maths and gives you the answer.
This page is for VB.NET on .NET 10 or newer. A Visual Basic program calls the assembly `RiceMath.ChemProps` of the page [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md), which calls the same C library as the other languages, so the answers are the same.
VBA in Office is not covered. For Excel, read the page [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md).

## Install

```text
dotnet add package RiceMath.ChemProps --version 0.1.2
```

If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-chem-props-capi`. The file is then in `target/release/`.
2. Add a project reference to the C# assembly in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.ChemProps.csproj" />
</ItemGroup>
```

3. Set the environment variable `RICEMATH_CHEM_PROPS_LIB` to the full path of the C library file.

## Example

```vb
Imports RiceMath.ChemProps

Module Program
    Sub Main()
        Dim pressure As Double = ChemProps.AntoinePressure(4.5, 1500.0, -60.0, 300.0)
        Console.WriteLine(pressure.ToString("0.000000", System.Globalization.CultureInfo.InvariantCulture))
        Try
            ChemProps.AntoinePressure(Double.NaN, 1500.0, -60.0, 300.0)
        Catch e As ChempropsException
            Console.WriteLine($"{e.Kind} field={e.Field} position={e.Position}")
        End Try
        Dim result As Propagated = ChemProps.AntoinePressure(
            New Measured(4.5, 0.01), New Measured(1500.0, 5.0), Measured.Exact(-60.0), New Measured(300.0, 0.5))
        Console.WriteLine($"{result.Value.ToString("0.000000", System.Globalization.CultureInfo.InvariantCulture)} +/- {result.StdDev.ToString("0.000000", System.Globalization.CultureInfo.InvariantCulture)}")
    End Sub
End Module
```

<!-- expected output of the example -->
```text
0.017783
InvalidInput field=a position=0
0.017783 +/- 0.001086
```

## How to read an error

A method that the C library rejects throws `ChempropsException`.
`Kind` tells the kind: `InvalidInput` (an input is not valid), `NoValue` (the inputs are valid, but the result does not exist), `NullPointer`, `Panic` or `UnknownError`.
`Field` is the name of the input that failed, `Reason` is a short text, and `Position` counts the inputs from 0.
Use `Try` and `Catch e As ChempropsException`. The program goes on after the exception.

## Numbers with an uncertainty

If an input is a measured number, give each input as `New Measured(value, stdDev)`, in the order of the plain method.
`Measured.Exact(x)` is an input with no uncertainty. The method has the same name; its result is a `Propagated`.
`Value` has the same bits as the plain result. `StdDev` has the unit of the value; when all inputs are exact it is 0.
`Warnings` holds notes such as `near_limit: t`. A note is not a failure: the result is complete.
When a result is not available, `IsAvailable` is `False`, and `Value` and `StdDev` throw a `ChempropsException`.
A `stdDev` that is negative, infinite or not a number throws a `ChempropsException` with kind `InvalidInput` and field `std_dev`.

## Functions

Each function is a method of the class `ChemProps`. A `Single` argument gives the `Single` form of the same function.
An array argument is a `Double()` or a `Single()`.
The page [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) has the inputs, the result and the failures of each function.

| Function | What it does |
| --- | --- |
| IsInchikey | Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical. |
| CgTc | Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method. |
| CgPc | Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method. |
| CgVc | Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method. |
| CgTb | Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method. |
| CgTm | Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method. |
| CgOmega | Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method. |
| RackettVolume | Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid. |
| RackettVolumeRef | Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature. |
| CostaldVolume | Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor. |
| Dippr100 | Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature. |
| Dippr101 | Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid. |
| Dippr102 | Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature. |
| Dippr104 | Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas. |
| Dippr105 | Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit. |
| Dippr106 | Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension. |
| Dippr107 | Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form. |
| GroupSum | Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds. |
| JobackTb | Estimates the normal boiling point of a chemical from the groups in its molecule. |
| JobackTm | Estimates the melting point of a chemical from the groups in its molecule. |
| JobackTc | Estimates the critical temperature of a chemical. You need its boiling point and its group sum. |
| JobackPc | Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum. |
| JobackVc | Estimates the volume of one mole of a chemical at its critical point. |
| JobackHf | Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements. |
| JobackGf | Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements. |
| JobackHvap | Estimates the heat that turns one mole of liquid into gas at the normal boiling point. |
| JobackHfus | Estimates the heat that melts one mole of a solid at its melting point. |
| JobackCp | Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule. |
| JobackViscosity | Estimates the viscosity of a liquid at a given temperature from the groups in its molecule. |
| LydersenTc | Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum. |
| LydersenPc | Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum. |
| LydersenVc | Estimates the volume of one mole of a chemical at its critical point. |
| Nasa7CpR | Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range. |
| Nasa7HRt | Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries. |
| Nasa7SR | Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy. |
| Nasa9CpR | Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers. |
| Nasa9HRt | Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers. |
| Nasa9SR | Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers. |
| ShomateCp | Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers. |
| ShomateEnthalpy | Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`. |
| ShomateEntropy | Tells you the entropy of one mole of an ideal gas at the temperature `t`. |
| LetsouStielViscosity | Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor. |
| ChapmanEnskogViscosity | Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule. |
| SatoRiedelConductivity | Estimates how well a liquid carries heat. You need its critical and boiling temperatures. |
| EuckenConductivity | Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity. |
| EuckenModifiedConductivity | Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom. |
| AntoinePressure | Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid. |
| AntoineTemperature | Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers. |
| WagnerPressure | Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit. |
| Wagner36Pressure | Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form. |
| LeeKeslerPressure | Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers. |
| AmbroseWaltonPressure | Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does. |
| AcentricFactor | Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature. |
| LeeKeslerAcentric | Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature. |
| WatsonEnthalpy | Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature. |
| PitzerEnthalpy | Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor. |
| RiedelEnthalpy | Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point. |
| ChenEnthalpy | Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does. |
| ParseRecord | Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line. |
| RecordEval | Works out the property of a record at a temperature. It picks the right equation from the form of the record. |
| WagnerTemperature | Gives the temperature at which the Wagner 2.5-5 vapor pressure equals `p`. It is the reverse of the forward function of the same name without `_temperature`. |
| Wagner36Temperature | Gives the temperature at which the Wagner 3-6 vapor pressure equals `p`. It is the reverse of the forward function of the same name without `_temperature`. |
| Dippr100Temperature | Gives the temperature at which DIPPR form 100 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. |
| Dippr101Temperature | Gives the temperature at which DIPPR form 101 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. |
| Dippr102Temperature | Gives the temperature at which DIPPR form 102 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. |
| Dippr104Temperature | Gives the temperature at which DIPPR form 104 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. |
| Dippr105Temperature | Gives the temperature at which DIPPR form 105 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. |
| Dippr106Temperature | Gives the temperature at which DIPPR form 106 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. |
| Dippr107Temperature | Gives the temperature at which DIPPR form 107 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. |
| KayTc | The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components. |
| KayPc | The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components. |
| KayOmega | The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components. |
| LorentzSigma | The collision diameter of an unlike pair: the mean of the two diameters. |
| BerthelotEpsilon | The energy parameter of an unlike pair, with an interaction parameter that you choose. |

Not in this language: note_text, record_eval_propagate, record_eval_u, eucken_conductivity_propagate, eucken_conductivity_u, eucken_modified_conductivity_propagate, eucken_modified_conductivity_u, antoine_pressure_propagate, antoine_pressure_u, antoine_temperature_propagate, antoine_temperature_u, acentric_factor_propagate, acentric_factor_u, ambrose_walton_pressure_propagate, ambrose_walton_pressure_u, lee_kesler_acentric_propagate, lee_kesler_acentric_u, lee_kesler_pressure_propagate, lee_kesler_pressure_u, chen_enthalpy_propagate, chen_enthalpy_u, pitzer_enthalpy_propagate, pitzer_enthalpy_u, riedel_enthalpy_propagate, riedel_enthalpy_u, watson_enthalpy_propagate, watson_enthalpy_u, joback_vc_u, joback_vc_propagate, joback_hf_u, joback_hf_propagate, joback_gf_u, joback_gf_propagate, joback_hvap_u, joback_hvap_propagate, joback_hfus_u, joback_hfus_propagate, lydersen_tc_u, lydersen_tc_propagate, lydersen_pc_u, lydersen_pc_propagate, lydersen_vc_u, lydersen_vc_propagate, lorentz_sigma_u, lorentz_sigma_propagate, berthelot_epsilon_u, berthelot_epsilon_propagate, letsou_stiel_viscosity_u, letsou_stiel_viscosity_propagate, chapman_enskog_viscosity_u, chapman_enskog_viscosity_propagate, sato_riedel_conductivity_u, sato_riedel_conductivity_propagate, cg_tc_u, cg_tc_propagate, cg_pc_u, cg_pc_propagate, cg_vc_u, cg_vc_propagate, cg_tb_u, cg_tb_propagate, cg_tm_u, cg_tm_propagate, cg_omega_u, cg_omega_propagate, rackett_volume_u, rackett_volume_propagate, rackett_volume_ref_u, rackett_volume_ref_propagate, costald_volume_u, costald_volume_propagate, joback_tb_u, joback_tb_propagate, joback_tm_u, joback_tm_propagate, joback_tc_u, joback_tc_propagate, joback_pc_u, joback_pc_propagate, batch_kernel, dippr_100_batch, nasa7_cp_r_batch, shomate_cp_batch (the batch functions of the Rust crate).

The names ending in `_u` and `_propagate` have no Visual Basic method of that name. The `_u` call is the overload of the plain method with `Measured` arguments. The `_propagate` call is the method `<Name>Propagate`.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
