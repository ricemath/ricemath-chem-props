# chemprops, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/chem-props.svg)](https://pkg.go.dev/ricemath.com/chem-props)

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-chem-props/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-chem-props/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-chem-props/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#vb)

This library works out the properties of one pure chemical, such as how hard it pushes out of a liquid or how much heat it takes to warm it.
A process engineer needs these numbers to size a pump, a boiler or a distillation column.
A student needs them to check a hand calculation.
The library does not hold a table of chemicals. You bring your own numbers for the chemical, and the library does the maths.
For example, you know the three Antoine numbers of a liquid and its temperature. You call `antoine_pressure`, and it tells you the pressure of the vapor above the liquid at that temperature.
The library has the same functions in many languages, and the answers are the same.

The Go package is `ricemath.com/chem-props`. Its import name is `chemprops`. It has no other module and no cgo. It is a port of the Rust crate `ricemath-chem-props`.

## Install

Install the Go module with `go get ricemath.com/chem-props@v0.1.2`. To build it from a checkout of the repository instead:

```sh
git clone https://github.com/ricemath/ricemath-chem-props.git
cd ricemath-chem-props/go
go build ./...
go test ./...
```

To use the package in your own program, make a Go workspace file next to your module. Run `go work init . ./ricemath-chem-props/go` there, with the checkout inside your folder.

- **Go version:** 1.24 or newer.
- **Platforms:** the package is pure Go, with the standard library only. It builds for linux/amd64, linux/arm64, linux/s390x, darwin/arm64, windows/amd64 and js/wasm.
- **Import line:**

```go
import chemprops "ricemath.com/chem-props"
```

## Quick start

A complete program that checks the form of a key:

```go
package main

import (
	"fmt"

	chemprops "ricemath.com/chem-props"
)

func main() {
	fmt.Printf("valid key: %t\n", chemprops.IsInchikey("AAAAAAAAAAAAAA-BBBBBBBBBB-N"))
}
```

```text
valid key: true
```

A complete program that gets a number from a function:

```go
package main

import (
	"fmt"

	chemprops "ricemath.com/chem-props"
)

func main() {
	pressure, err := chemprops.AntoinePressure(10.2, 1600.0, -50.0, 350.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("value: %.10g\n", pressure)
}
```

```text
value: 73564.22545
```

A complete program that shows an error and tests it with `errors.Is` and `errors.As`:

```go
package main

import (
	"errors"
	"fmt"
	"math"

	chemprops "ricemath.com/chem-props"
)

func main() {
	_, err := chemprops.AntoinePressure(math.NaN(), 1500.0, -60.0, 200.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, chemprops.ErrInvalidInput))
	var invalid *chemprops.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("argument: %s; reason: %s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("error: %v\n", err)
}
```

```text
invalid input: true
argument: a; reason: must be finite
error: invalid input a: must be finite
```

## Functions

Each name links to its section. All numerical functions are generic over `T Float`.

| Function | What it does |
|---|---|
| [`AntoinePressure`](#antoinepressure) | Tells you the vapor pressure of a liquid at a given temperature. |
| [`AntoineTemperature`](#antoinetemperature) | Tells you at which temperature a liquid has a given vapor pressure. |
| [`WagnerPressure`](#wagnerpressure) | Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. |
| [`Wagner36Pressure`](#wagner36pressure) | Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. |
| [`LeeKeslerPressure`](#leekeslerpressure) | Gives a rough vapor pressure when you know only the critical point and the acentric factor. |
| [`AmbroseWaltonPressure`](#ambrosewaltonpressure) | Gives a rough vapor pressure from the critical point and the acentric factor. |
| [`AcentricFactor`](#acentricfactor) | Tells you the acentric factor of a chemical. |
| [`LeeKeslerAcentric`](#leekesleracentric) | Estimates the acentric factor when you know the critical point and the normal boiling point. |
| [`RackettVolume`](#rackettvolume) | Tells you the volume of one mole of a liquid at a given temperature. |
| [`RackettVolumeRef`](#rackettvolumeref) | Tells you the volume of one mole of a liquid at a new temperature. |
| [`CostaldVolume`](#costaldvolume) | Tells you the volume of one mole of a liquid at a given temperature. |
| [`WatsonEnthalpy`](#watsonenthalpy) | Tells you the heat that turns one mole of liquid into gas at a new temperature. |
| [`PitzerEnthalpy`](#pitzerenthalpy) | Tells you the heat that turns one mole of liquid into gas at a given temperature. |
| [`RiedelEnthalpy`](#riedelenthalpy) | Tells you the heat that turns one mole of liquid into gas at the normal boiling point. |
| [`ChenEnthalpy`](#chenenthalpy) | Tells you the heat that turns one mole of liquid into gas at the normal boiling point. |
| [`Dippr100`](#dippr100) | Works out a property at a temperature from a polynomial. |
| [`Dippr101`](#dippr101) | Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid. |
| [`Dippr102`](#dippr102) | Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature. |
| [`Dippr104`](#dippr104) | Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas. |
| [`Dippr105`](#dippr105) | Works out the density of a liquid at a given temperature. |
| [`Dippr106`](#dippr106) | Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension. |
| [`Dippr107`](#dippr107) | Works out the heat capacity of an ideal gas at a given temperature. |
| [`WagnerTemperature`](#wagnertemperature) | Tells you at which temperature a liquid has a given vapor pressure, from its critical point and four Wagner numbers. |
| [`Wagner36Temperature`](#wagner36temperature) | Tells you at which temperature a liquid has a given vapor pressure, from the critical point and four Wagner numbers of the second form. |
| [`Dippr100Temperature`](#dippr100temperature) | Tells you at which temperature DIPPR form 100 gives a property value. It is the reverse of `Dippr100`. |
| [`Dippr101Temperature`](#dippr101temperature) | Tells you at which temperature DIPPR form 101 gives a property value. It is the reverse of `Dippr101`. |
| [`Dippr102Temperature`](#dippr102temperature) | Tells you at which temperature DIPPR form 102 gives a property value. It is the reverse of `Dippr102`. |
| [`Dippr104Temperature`](#dippr104temperature) | Tells you at which temperature DIPPR form 104 gives a property value. It is the reverse of `Dippr104`. |
| [`Dippr105Temperature`](#dippr105temperature) | Tells you at which temperature DIPPR form 105 gives a property value. It is the reverse of `Dippr105`. |
| [`Dippr106Temperature`](#dippr106temperature) | Tells you at which temperature DIPPR form 106 gives a property value. It is the reverse of `Dippr106`. |
| [`Dippr107Temperature`](#dippr107temperature) | Tells you at which temperature DIPPR form 107 gives a property value. It is the reverse of `Dippr107`. |
| [`KayTc`](#kaytc) | Tells you the pseudo-critical temperature of a mixture by Kay's rule. |
| [`KayPc`](#kaypc) | Tells you the pseudo-critical pressure of a mixture by Kay's rule. |
| [`KayOmega`](#kayomega) | Tells you the acentric factor of a mixture by Kay's rule. |
| [`LorentzSigma`](#lorentzsigma) | Tells you the collision diameter of a pair of unlike molecules by the Lorentz rule. |
| [`BerthelotEpsilon`](#berthelotepsilon) | Tells you the energy parameter of a pair of unlike molecules by the Berthelot rule. |
| [`Nasa7CpR`](#nasa7cpr) | Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. |
| [`Nasa7HRt`](#nasa7hrt) | Tells you the enthalpy of an ideal gas, as a ratio to `R t`. |
| [`Nasa7SR`](#nasa7sr) | Tells you the entropy of an ideal gas, as a ratio to the gas constant. |
| [`Nasa9CpR`](#nasa9cpr) | Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. |
| [`Nasa9HRt`](#nasa9hrt) | Tells you the enthalpy of an ideal gas, as a ratio to `R t`. |
| [`Nasa9SR`](#nasa9sr) | Tells you the entropy of an ideal gas, as a ratio to the gas constant. |
| [`ShomateCp`](#shomatecp) | Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. |
| [`ShomateEnthalpy`](#shomateenthalpy) | Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`. |
| [`ShomateEntropy`](#shomateentropy) | Tells you the entropy of one mole of an ideal gas at the temperature `t`. |
| [`LetsouStielViscosity`](#letsoustielviscosity) | Estimates the viscosity of a liquid at a high temperature. |
| [`ChapmanEnskogViscosity`](#chapmanenskogviscosity) | Estimates the viscosity of a dilute gas at a given temperature. |
| [`SatoRiedelConductivity`](#satoriedelconductivity) | Estimates how well a liquid carries heat. |
| [`EuckenConductivity`](#euckenconductivity) | Estimates how well a dilute gas carries heat. |
| [`EuckenModifiedConductivity`](#euckenmodifiedconductivity) | Estimates how well a dilute gas carries heat. |
| [`GroupSum`](#groupsum) | Adds up the parts of a molecule. |
| [`JobackTb`](#jobacktb) | Estimates the normal boiling point of a chemical from the groups in its molecule. |
| [`JobackTm`](#jobacktm) | Estimates the melting point of a chemical from the groups in its molecule. |
| [`JobackTc`](#jobacktc) | Estimates the critical temperature of a chemical. |
| [`JobackPc`](#jobackpc) | Estimates the critical pressure of a chemical. |
| [`JobackVc`](#jobackvc) | Estimates the volume of one mole of a chemical at its critical point. |
| [`JobackHf`](#jobackhf) | Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements. |
| [`JobackGf`](#jobackgf) | Estimates the Gibbs energy of formation of an ideal gas. |
| [`JobackHvap`](#jobackhvap) | Estimates the heat that turns one mole of liquid into gas at the normal boiling point. |
| [`JobackHfus`](#jobackhfus) | Estimates the heat that melts one mole of a solid at its melting point. |
| [`JobackCp`](#jobackcp) | Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule. |
| [`JobackViscosity`](#jobackviscosity) | Estimates the viscosity of a liquid at a given temperature from the groups in its molecule. |
| [`LydersenTc`](#lydersentc) | Estimates the critical temperature of a chemical. |
| [`LydersenPc`](#lydersenpc) | Estimates the critical pressure of a chemical. |
| [`LydersenVc`](#lydersenvc) | Estimates the volume of one mole of a chemical at its critical point. |
| [`CgTc`](#cgtc) | Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method. |
| [`CgPc`](#cgpc) | Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method. |
| [`CgVc`](#cgvc) | Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method. |
| [`CgTb`](#cgtb) | Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method. |
| [`CgTm`](#cgtm) | Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method. |
| [`CgOmega`](#cgomega) | Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method. |
| [`ParseRecord`](#parserecord) | Reads one line of text with the coefficients of one chemical and one property. |
| [`RecordEval`](#recordeval) | Works out the property of a record at a temperature. |
| [`IsInchikey`](#isinchikey) | Tells you if a text has the form of an InChIKey. |
| [`NewCompound`](#newcompound) | Makes a checked key for a chemical from its name and, if you have them, its InChIKey and PubChem CID. |
| [`CgTcU`](#cgtcu) | Gives the critical temperature from the Constantinou-Gani group sum with its standard deviation (measured numbers form). |
| [`CgTcPropagate`](#cgtcpropagate) | Gives the critical temperature from the Constantinou-Gani group sum with its standard deviation (slices and correlation form). |
| [`CgPcU`](#cgpcu) | Gives the critical pressure from the Constantinou-Gani group sum with its standard deviation (measured numbers form). |
| [`CgPcPropagate`](#cgpcpropagate) | Gives the critical pressure from the Constantinou-Gani group sum with its standard deviation (slices and correlation form). |
| [`CgVcU`](#cgvcu) | Gives the critical volume from the Constantinou-Gani group sum with its standard deviation (measured numbers form). |
| [`CgVcPropagate`](#cgvcpropagate) | Gives the critical volume from the Constantinou-Gani group sum with its standard deviation (slices and correlation form). |
| [`CgTbU`](#cgtbu) | Gives the normal boiling point from the Constantinou-Gani group sum with its standard deviation (measured numbers form). |
| [`CgTbPropagate`](#cgtbpropagate) | Gives the normal boiling point from the Constantinou-Gani group sum with its standard deviation (slices and correlation form). |
| [`CgTmU`](#cgtmu) | Gives the melting point from the Constantinou-Gani group sum with its standard deviation (measured numbers form). |
| [`CgTmPropagate`](#cgtmpropagate) | Gives the melting point from the Constantinou-Gani group sum with its standard deviation (slices and correlation form). |
| [`CgOmegaU`](#cgomegau) | Gives the acentric factor from the Constantinou-Gani group sum with its standard deviation (measured numbers form). |
| [`CgOmegaPropagate`](#cgomegapropagate) | Gives the acentric factor from the Constantinou-Gani group sum with its standard deviation (slices and correlation form). |
| [`RackettVolumeU`](#rackettvolumeu) | Gives the liquid molar volume from the critical point and the Rackett factor with its standard deviation (measured numbers form). |
| [`RackettVolumePropagate`](#rackettvolumepropagate) | Gives the liquid molar volume from the critical point and the Rackett factor with its standard deviation (slices and correlation form). |
| [`RackettVolumeRefU`](#rackettvolumerefu) | Gives the liquid molar volume at a new temperature from one known volume with its standard deviation (measured numbers form). |
| [`RackettVolumeRefPropagate`](#rackettvolumerefpropagate) | Gives the liquid molar volume at a new temperature from one known volume with its standard deviation (slices and correlation form). |
| [`CostaldVolumeU`](#costaldvolumeu) | Gives the liquid molar volume from the COSTALD method with its standard deviation (measured numbers form). |
| [`CostaldVolumePropagate`](#costaldvolumepropagate) | Gives the liquid molar volume from the COSTALD method with its standard deviation (slices and correlation form). |
| [`JobackTbU`](#jobacktbu) | Gives the normal boiling point from the Joback group sum with its standard deviation (measured numbers form). |
| [`JobackTbPropagate`](#jobacktbpropagate) | Gives the normal boiling point from the Joback group sum with its standard deviation (slices and correlation form). |
| [`JobackTmU`](#jobacktmu) | Gives the melting point from the Joback group sum with its standard deviation (measured numbers form). |
| [`JobackTmPropagate`](#jobacktmpropagate) | Gives the melting point from the Joback group sum with its standard deviation (slices and correlation form). |
| [`JobackTcU`](#jobacktcu) | Gives the critical temperature from the boiling point and the Joback group sum with its standard deviation (measured numbers form). |
| [`JobackTcPropagate`](#jobacktcpropagate) | Gives the critical temperature from the boiling point and the Joback group sum with its standard deviation (slices and correlation form). |
| [`JobackPcU`](#jobackpcu) | Gives the critical pressure from the atom count and the Joback group sum with its standard deviation (measured numbers form). |
| [`JobackPcPropagate`](#jobackpcpropagate) | Gives the critical pressure from the atom count and the Joback group sum with its standard deviation (slices and correlation form). |
| [`JobackVcU`](#jobackvcu) | Gives the critical volume from the Joback group sum with its standard deviation (measured numbers form). |
| [`JobackVcPropagate`](#jobackvcpropagate) | Gives the critical volume from the Joback group sum with its standard deviation (slices and correlation form). |
| [`JobackHfU`](#jobackhfu) | Gives the enthalpy of formation from the Joback group sum with its standard deviation (measured numbers form). |
| [`JobackHfPropagate`](#jobackhfpropagate) | Gives the enthalpy of formation from the Joback group sum with its standard deviation (slices and correlation form). |
| [`JobackGfU`](#jobackgfu) | Gives the Gibbs energy of formation from the Joback group sum with its standard deviation (measured numbers form). |
| [`JobackGfPropagate`](#jobackgfpropagate) | Gives the Gibbs energy of formation from the Joback group sum with its standard deviation (slices and correlation form). |
| [`JobackHvapU`](#jobackhvapu) | Gives the enthalpy of vaporization from the Joback group sum with its standard deviation (measured numbers form). |
| [`JobackHvapPropagate`](#jobackhvappropagate) | Gives the enthalpy of vaporization from the Joback group sum with its standard deviation (slices and correlation form). |
| [`JobackHfusU`](#jobackhfusu) | Gives the enthalpy of fusion from the Joback group sum with its standard deviation (measured numbers form). |
| [`JobackHfusPropagate`](#jobackhfuspropagate) | Gives the enthalpy of fusion from the Joback group sum with its standard deviation (slices and correlation form). |
| [`RecordEvalU`](#recordevalu) | Gives the a record value at a temperature with its standard deviation (measured numbers form). |
| [`RecordEvalPropagate`](#recordevalpropagate) | Gives the a record value at a temperature with its standard deviation (slices and correlation form). |
| [`LydersenTcU`](#lydersentcu) | Gives the critical temperature from the boiling point and the Lydersen group sum with its standard deviation (measured numbers form). |
| [`LydersenTcPropagate`](#lydersentcpropagate) | Gives the critical temperature from the boiling point and the Lydersen group sum with its standard deviation (slices and correlation form). |
| [`LydersenPcU`](#lydersenpcu) | Gives the critical pressure with its standard deviation (measured numbers form). |
| [`LydersenPcPropagate`](#lydersenpcpropagate) | Gives the critical pressure with its standard deviation (slices and correlation form). |
| [`LydersenVcU`](#lydersenvcu) | Gives the critical volume with its standard deviation (measured numbers form). |
| [`LydersenVcPropagate`](#lydersenvcpropagate) | Gives the critical volume with its standard deviation (slices and correlation form). |
| [`LorentzSigmaU`](#lorentzsigmau) | Gives the mean of the two diameters, with its standard deviation (measured numbers form). |
| [`LorentzSigmaPropagate`](#lorentzsigmapropagate) | Gives the mean of the two diameters, with its standard deviation (slices and correlation form). |
| [`BerthelotEpsilonU`](#berthelotepsilonu) | Gives the combined energy parameter, with its standard deviation (measured numbers form). |
| [`BerthelotEpsilonPropagate`](#berthelotepsilonpropagate) | Gives the combined energy parameter, with its standard deviation (slices and correlation form). |
| [`LetsouStielViscosityU`](#letsoustielviscosityu) | Gives the viscosity with its standard deviation (measured numbers form). |
| [`LetsouStielViscosityPropagate`](#letsoustielviscositypropagate) | Gives the viscosity with its standard deviation (slices and correlation form). |
| [`ChapmanEnskogViscosityU`](#chapmanenskogviscosityu) | Gives the viscosity with its standard deviation (measured numbers form). |
| [`ChapmanEnskogViscosityPropagate`](#chapmanenskogviscositypropagate) | Gives the viscosity with its standard deviation (slices and correlation form). |
| [`SatoRiedelConductivityU`](#satoriedelconductivityu) | Gives the thermal conductivity with its standard deviation (measured numbers form). |
| [`SatoRiedelConductivityPropagate`](#satoriedelconductivitypropagate) | Gives the thermal conductivity with its standard deviation (slices and correlation form). |
| [`EuckenConductivityU`](#euckenconductivityu) | Gives the thermal conductivity with its standard deviation (measured numbers form). |
| [`EuckenConductivityPropagate`](#euckenconductivitypropagate) | Gives the thermal conductivity with its standard deviation (slices and correlation form). |
| [`EuckenModifiedConductivityU`](#euckenmodifiedconductivityu) | Gives the thermal conductivity with its standard deviation (measured numbers form). |
| [`EuckenModifiedConductivityPropagate`](#euckenmodifiedconductivitypropagate) | Gives the thermal conductivity with its standard deviation (slices and correlation form). |
| [`AntoinePressureU`](#antoinepressureu) | Gives the vapor pressure, with its standard deviation (measured numbers form). |
| [`AntoinePressurePropagate`](#antoinepressurepropagate) | Gives the vapor pressure, with its standard deviation (slices and correlation form). |
| [`AntoineTemperatureU`](#antoinetemperatureu) | Gives the temperature, with its standard deviation (measured numbers form). |
| [`AntoineTemperaturePropagate`](#antoinetemperaturepropagate) | Gives the temperature, with its standard deviation (slices and correlation form). |
| [`LeeKeslerPressureU`](#leekeslerpressureu) | Gives the vapor pressure with its standard deviation (measured numbers form). |
| [`LeeKeslerPressurePropagate`](#leekeslerpressurepropagate) | Gives the vapor pressure with its standard deviation (slices and correlation form). |
| [`AmbroseWaltonPressureU`](#ambrosewaltonpressureu) | Gives the vapor pressure with its standard deviation (measured numbers form). |
| [`AmbroseWaltonPressurePropagate`](#ambrosewaltonpressurepropagate) | Gives the vapor pressure with its standard deviation (slices and correlation form). |
| [`AcentricFactorU`](#acentricfactoru) | Gives the acentric factor with its standard deviation (measured numbers form). |
| [`AcentricFactorPropagate`](#acentricfactorpropagate) | Gives the acentric factor with its standard deviation (slices and correlation form). |
| [`LeeKeslerAcentricU`](#leekesleracentricu) | Gives the acentric factor with its standard deviation (measured numbers form). |
| [`LeeKeslerAcentricPropagate`](#leekesleracentricpropagate) | Gives the acentric factor with its standard deviation (slices and correlation form). |
| [`WatsonEnthalpyU`](#watsonenthalpyu) | Gives the enthalpy of vaporization at `t`, with its standard deviation (measured numbers form). |
| [`WatsonEnthalpyPropagate`](#watsonenthalpypropagate) | Gives the enthalpy of vaporization at `t`, with its standard deviation (slices and correlation form). |
| [`PitzerEnthalpyU`](#pitzerenthalpyu) | Gives the enthalpy of vaporization with its standard deviation (measured numbers form). |
| [`PitzerEnthalpyPropagate`](#pitzerenthalpypropagate) | Gives the enthalpy of vaporization with its standard deviation (slices and correlation form). |
| [`RiedelEnthalpyU`](#riedelenthalpyu) | Gives the enthalpy of vaporization at `tb` with its standard deviation (measured numbers form). |
| [`RiedelEnthalpyPropagate`](#riedelenthalpypropagate) | Gives the enthalpy of vaporization at `tb` with its standard deviation (slices and correlation form). |
| [`ChenEnthalpyU`](#chenenthalpyu) | Gives the enthalpy of vaporization at `tb` with its standard deviation (measured numbers form). |
| [`ChenEnthalpyPropagate`](#chenenthalpypropagate) | Gives the enthalpy of vaporization at `tb` with its standard deviation (slices and correlation form). |

### `AntoinePressure`

- **In plain words:** Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid.
- **Call:** `func AntoinePressure[T Float](a, b, c, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | your unit | the Antoine numbers. | finite; their unit follows your source |
| `b` | `T` | your unit | the Antoine numbers. | finite; their unit follows your source |
| `c` | `T` | your unit | the Antoine numbers. | finite; their unit follows your source |
| `t` | `T` | your unit | the temperature, in the unit of your numbers. | finite, and `t + c` must be above 0 |

- **Result:** `T`. The vapor pressure, in the pressure unit of your numbers.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not a finite number, `t + c` is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.AntoinePressure(10.2, 1600.0, -50.0, 350.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 73564.22545
```

- **Method:** The base-10 Antoine equation, `log10(p) = a - b / (t + c)`.

### `AntoineTemperature`

- **In plain words:** Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers.
- **Call:** `func AntoineTemperature[T Float](a, b, c, p T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | your unit | the Antoine numbers. | finite |
| `b` | `T` | your unit | the Antoine numbers. | finite |
| `c` | `T` | your unit | the Antoine numbers. | finite |
| `p` | `T` | your unit | the pressure, in the unit of your numbers. | finite, above 0 |

- **Result:** `T`. The temperature, in the unit of your numbers.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not a finite number, `p` is 0 or less, or no temperature with `t + c` above 0 gives that pressure.
- **Example:**

```go
value, err := chemprops.AntoineTemperature(10.2, 1600.0, -50.0, 101325.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 358.0309411
```

- **Method:** The Antoine equation solved for the temperature, `t = b / (a - log10(p)) - c`.

### `WagnerPressure`

- **In plain words:** Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit.
- **Call:** `func WagnerPressure[T Float](coef [4]T, tc, pc, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coef` | `[4]T` | none | four Wagner numbers `[A, B, C, D]`. | finite, no unit |
| `tc` | `T` | K | critical temperature in K. | finite, above 0 |
| `pc` | `T` | your unit | critical pressure. | finite, above 0 |
| `t` | `T` | K | temperature in K. | finite, above 0, not above `tc` |

- **Result:** `T`. The vapor pressure, in the unit of `pc`. At `t = tc` the result is `pc`.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.WagnerPressure([4]float64{-7.5, 1.5, -2.5, -3.0}, 500.0, 4.0e6, 400.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 685160.4463
```

- **Method:** The Wagner equation with the powers 1, 1.5, 2.5 and 5 of the distance from the critical point.

### `Wagner36Pressure`

- **In plain words:** Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form.
- **Call:** `func Wagner36Pressure[T Float](coef [4]T, tc, pc, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coef` | `[4]T` | none | four Wagner numbers `[A, B, C, D]`. | finite, no unit |
| `tc` | `T` | K | critical temperature in K. | finite, above 0 |
| `pc` | `T` | your unit | critical pressure. | finite, above 0 |
| `t` | `T` | K | temperature in K. | finite, above 0, not above `tc` |

- **Result:** `T`. The vapor pressure, in the unit of `pc`.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.Wagner36Pressure([4]float64{-7.5, 1.5, -2.5, -3.0}, 500.0, 4.0e6, 400.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 707342.3221
```

- **Method:** The Wagner equation with the powers 1, 1.5, 3 and 6 of the distance from the critical point.

### `LeeKeslerPressure`

- **In plain words:** Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers.
- **Call:** `func LeeKeslerPressure[T Float](tc, pc, omega, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `T` | K | critical temperature in K. | above 0 |
| `pc` | `T` | Pa | critical pressure in Pa. | above 0 |
| `omega` | `T` | none | acentric factor. | finite |
| `t` | `T` | K | temperature in K. | above 0, not above `tc` |

- **Result:** `T`. The vapor pressure in Pa.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.LeeKeslerPressure(500.0, 4.0e6, 0.3, 400.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 707255.2984
```

- **Method:** The Lee-Kesler corresponding-states equation, with the reduced temperature and the acentric factor.

### `AmbroseWaltonPressure`

- **In plain words:** Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does.
- **Call:** `func AmbroseWaltonPressure[T Float](tc, pc, omega, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `T` | K | critical temperature in K. | above 0 |
| `pc` | `T` | Pa | critical pressure in Pa. | above 0 |
| `omega` | `T` | none | acentric factor. | finite |
| `t` | `T` | K | temperature in K. | above 0, not above `tc` |

- **Result:** `T`. The vapor pressure in Pa.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.AmbroseWaltonPressure(500.0, 4.0e6, 0.3, 400.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 702897.3108
```

- **Method:** The Ambrose-Walton corresponding-states equation.

### `AcentricFactor`

- **In plain words:** Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature.
- **Call:** `func AcentricFactor[T Float](pc, psat T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pc` | `T` | your unit | critical pressure. | above 0 |
| `psat` | `T` | unit of `pc` | vapor pressure at `t = 0.7 tc`, in the same unit as `pc`. | above 0 |

- **Result:** `T`. The acentric factor. It has no unit.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `pc` or `psat` is not finite or is 0 or less.
- **Example:**

```go
value, err := chemprops.AcentricFactor(4.0e6, 3.0e5)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 0.1249387366
```

- **Method:** The definition, `omega = -log10(psat / pc) - 1`.

### `LeeKeslerAcentric`

- **In plain words:** Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature.
- **Call:** `func LeeKeslerAcentric[T Float](tc, pc, tb T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `T` | K | critical temperature in K. | above 0 |
| `pc` | `T` | Pa | critical pressure in Pa. | above 0 |
| `tb` | `T` | K | normal boiling point in K. | above 0, below `tc` |

- **Result:** `T`. The acentric factor. It has no unit.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.LeeKeslerAcentric(500.0, 4.0e6, 350.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 0.5963733871
```

- **Method:** The Lee-Kesler equation solved for the acentric factor at the normal boiling point.

### `RackettVolume`

- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid.
- **Call:** `func RackettVolume[T Float](tc, pc, zra, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `T` | K | critical temperature in K. | above 0 |
| `pc` | `T` | Pa | critical pressure in Pa. | above 0 |
| `zra` | `T` | none | the Rackett factor. | above 0, no unit |
| `t` | `T` | K | temperature in K. | above 0, not above `tc` |

- **Result:** `T`. The molar volume in m³/mol.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, one is 0 or less, `t` is above `tc`, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.RackettVolume(500.0, 4.0e6, 0.27, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 0.0001024347774
```

- **Method:** The Spencer-Danner form of the Rackett equation.

### `RackettVolumeRef`

- **In plain words:** Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature.
- **Call:** `func RackettVolumeRef[T Float](tc, zra, tRef, vRef, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `T` | K | critical temperature in K. | above 0 |
| `zra` | `T` | none | the Rackett factor. | above 0 |
| `tRef` | `T` | K | the known temperature in K. | above 0, not above `tc` |
| `vRef` | `T` | m³/mol | the volume at `t_ref` in m³/mol. | above 0 |
| `t` | `T` | K | new temperature in K. | above 0, not above `tc` |

- **Result:** `T`. The molar volume at `t` in m³/mol.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, one is 0 or less, `t_ref` or `t` is above `tc`, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.RackettVolumeRef(500.0, 0.27, 300.0, 1.0e-4, 350.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 0.0001082766286
```

- **Method:** The Rackett equation, scaled by the known volume at the reference temperature.

### `CostaldVolume`

- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor.
- **Call:** `func CostaldVolume[T Float](tc, vStar, omega, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `T` | K | critical temperature in K. | above 0 |
| `vStar` | `T` | m³/mol | the characteristic volume in m³/mol. | above 0 |
| `omega` | `T` | none | acentric factor. | finite |
| `t` | `T` | K | temperature in K. The ratio `t / tc` must be from 0.25 to 0.95. | above 0 |

- **Result:** `T`. The molar volume in m³/mol.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, `tc`, `v_star` or `t` is 0 or less, `t / tc` is outside 0.25 to 0.95, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.CostaldVolume(500.0, 1.5e-4, 0.3, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 5.395238556e-05
```

- **Method:** The COSTALD equation of Hankinson and Thomson.

### `WatsonEnthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature.
- **Call:** `func WatsonEnthalpy[T Float](tc, tRef, hRef, n, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `T` | K | critical temperature in K. | above 0 |
| `tRef` | `T` | K | the known temperature in K. | above 0, below `tc` |
| `hRef` | `T` | J/mol | the heat at `t_ref` in J/mol. | above 0 |
| `n` | `T` | none | the Watson exponent. | above 0; 0.38 is common |
| `t` | `T` | K | new temperature in K. | above 0, not above `tc` |

- **Result:** `T`. The enthalpy of vaporization at `t`, in the unit of `h_ref`.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, one is 0 or less, `t_ref` is not below `tc`, `t` is above `tc`, or the result is below 0.
- **Example:**

```go
value, err := chemprops.WatsonEnthalpy(500.0, 350.0, 3.0e4, 0.38, 400.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 25716.18707
```

- **Method:** The Watson scaling law, `h = h_ref ((tc - t) / (tc - t_ref))^n`.

### `PitzerEnthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor.
- **Call:** `func PitzerEnthalpy[T Float](tc, omega, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `T` | K | critical temperature in K. | above 0 |
| `omega` | `T` | none | acentric factor. | finite |
| `t` | `T` | K | temperature in K. | above 0, not above `tc` |

- **Result:** `T`. The enthalpy of vaporization in J/mol.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result is below 0.
- **Example:**

```go
value, err := chemprops.PitzerEnthalpy(500.0, 0.3, 400.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 23205.08496
```

- **Method:** The Pitzer corresponding-states equation.

### `RiedelEnthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point.
- **Call:** `func RiedelEnthalpy[T Float](tc, pc, tb T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `T` | K | critical temperature in K. | above 0 |
| `pc` | `T` | Pa | critical pressure in Pa. | above 0 |
| `tb` | `T` | K | normal boiling point in K. | above 0, below `tc` |

- **Result:** `T`. The enthalpy of vaporization at `tb` in J/mol.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0.
- **Example:**

```go
value, err := chemprops.RiedelEnthalpy(500.0, 4.0e6, 350.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 37005.05894
```

- **Method:** The Riedel equation.

### `ChenEnthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does.
- **Call:** `func ChenEnthalpy[T Float](tc, pc, tb T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `T` | K | critical temperature in K. | above 0 |
| `pc` | `T` | Pa | critical pressure in Pa. | above 0 |
| `tb` | `T` | K | normal boiling point in K. | above 0, below `tc` |

- **Result:** `T`. The enthalpy of vaporization at `tb` in J/mol.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0.
- **Example:**

```go
value, err := chemprops.ChenEnthalpy(500.0, 4.0e6, 350.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 35886.62834
```

- **Method:** The Chen equation.

### `Dippr100`

- **In plain words:** Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature.
- **Call:** `func Dippr100[T Float](c [5]T, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[5]T` | your unit | five coefficients `[A, B, C, D, E]`. | finite |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. The property, in the unit of your coefficients.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.Dippr100([5]float64{1.0, 0.01, 1.0e-5, 0.0, 0.0}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 4.9
```

- **Method:** DIPPR form 100, `A + B t + C t² + D t³ + E t⁴`.

### `Dippr101`

- **In plain words:** Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid.
- **Call:** `func Dippr101[T Float](c [5]T, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[5]T` | your unit | five coefficients `[A, B, C, D, E]`. | finite |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. The property, in the unit of your coefficients. It is always above 0.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A coefficient or `t` is not finite, `t` is 0 or less, or the result is 0 or less or does not fit in the number type.
- **Example:**

```go
value, err := chemprops.Dippr101([5]float64{50.0, -2000.0, -5.0, 1.0e-5, 2.0}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 6678613.473
```

- **Method:** DIPPR form 101, `exp(A + B / t + C ln t + D t^E)`.

### `Dippr102`

- **In plain words:** Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature.
- **Call:** `func Dippr102[T Float](c [4]T, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[4]T` | your unit | four coefficients `[A, B, C, D]`. | finite |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. The property, in the unit of your coefficients.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.Dippr102([4]float64{1.0e-6, 0.9, 100.0, 0.0}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 0.0001271951034
```

- **Method:** DIPPR form 102, `A t^B / (1 + C / t + D / t²)`.

### `Dippr104`

- **In plain words:** Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas.
- **Call:** `func Dippr104[T Float](c [5]T, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[5]T` | your unit | five coefficients `[A, B, C, D, E]`. | finite |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. The property, in the unit of your coefficients.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.Dippr104([5]float64{0.1, -10.0, 1.0e5, -1.0e12, 1.0e14}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 0.07037036021
```

- **Method:** DIPPR form 104, `A + B / t + C / t³ + D / t⁸ + E / t⁹`.

### `Dippr105`

- **In plain words:** Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit.
- **Call:** `func Dippr105[T Float](c [4]T, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[4]T` | your unit | four coefficients `[A, B, C, D]`. | finite; `B` and `C` above 0 |
| `t` | `T` | K | temperature in K. | above 0, not above `C` |

- **Result:** `T`. The property, in the unit of your coefficients.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A coefficient or `t` is not finite, `B` or `C` is 0 or less, `t` is 0 or less or above `C`, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.Dippr105([4]float64{2000.0, 0.27, 500.0, 0.28}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 20399.7264
```

- **Method:** DIPPR form 105, `A / B^(1 + (1 - t / C)^D)`.

### `Dippr106`

- **In plain words:** Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension.
- **Call:** `func Dippr106[T Float](c [5]T, tc, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[5]T` | your unit | five coefficients `[A, B, C, D, E]`. | finite |
| `tc` | `T` | K | critical temperature in K. | finite, above 0 |
| `t` | `T` | K | temperature in K. | above 0, not above `tc` |

- **Result:** `T`. The property, in the unit of your coefficients.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A coefficient, `tc` or `t` is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.Dippr106([5]float64{5.0e7, 0.38, 0.0, 0.0, 0.0}, 500.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 35298219.63
```

- **Method:** DIPPR form 106, `A (1 - tr)^(B + C tr + D tr² + E tr³)` with `tr = t / tc`.

### `Dippr107`

- **In plain words:** Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form.
- **Call:** `func Dippr107[T Float](c [5]T, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[5]T` | your unit | five coefficients `[A, B, C, D, E]`. | finite; `C` and `E` above 0 |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. The property, in the unit of your coefficients.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A coefficient or `t` is not finite, `C` or `E` is 0 or less, `t` is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.Dippr107([5]float64{3.0e4, 1.0e5, 1500.0, 5.0e4, 700.0}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 40503.58364
```

- **Method:** DIPPR form 107, with a `sinh` term and a `cosh` term.

### `WagnerTemperature`

- **In plain words:** Tells you at which temperature a liquid has a given vapor pressure, from its critical point and four Wagner numbers.
- **Call:** `func WagnerTemperature[T Float](coef [4]T, tc, pc, p, tLo, tHi T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coef` | `[4]T` | your unit | the four Wagner numbers. | finite |
| `tc` | `T` | K | the critical temperature. | finite, above 0 |
| `pc` | `T` | your unit | the critical pressure. | finite, above 0 |
| `p` | `T` | your unit | the pressure, in the unit of `pc`. | finite, above 0 |
| `tLo` | `T` | K | the low end of the search range. | above 0 |
| `tHi` | `T` | K | the high end of the search range. | above `tLo`, not above `tc` |

- **Result:** `T`. The temperature in K at which `WagnerPressure` gives `p`.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is out of its limits, the form is not strictly monotone on the range, or the value is outside the range of the form: change the search range.
- **Example:**

```go
value, err := chemprops.WagnerTemperature([4]float64{-7.8, 1.6, -2.1, -2.9}, 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 250
```

- **Method:** bisection of `WagnerPressure`, after a check on a grid of 64 intervals that the pressure is strictly monotone in the temperature on the range.

### `Wagner36Temperature`

- **In plain words:** Tells you at which temperature a liquid has a given vapor pressure, from the critical point and four Wagner numbers of the second form.
- **Call:** `func Wagner36Temperature[T Float](coef [4]T, tc, pc, p, tLo, tHi T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coef` | `[4]T` | your unit | the four Wagner numbers. | finite |
| `tc` | `T` | K | the critical temperature. | finite, above 0 |
| `pc` | `T` | your unit | the critical pressure. | finite, above 0 |
| `p` | `T` | your unit | the pressure, in the unit of `pc`. | finite, above 0 |
| `tLo` | `T` | K | the low end of the search range. | above 0 |
| `tHi` | `T` | K | the high end of the search range. | above `tLo`, not above `tc` |

- **Result:** `T`. The temperature in K at which `Wagner36Pressure` gives `p`.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is out of its limits, the form is not strictly monotone on the range, or the value is outside the range of the form: change the search range.
- **Example:**

```go
value, err := chemprops.Wagner36Temperature([4]float64{-7.8, 1.6, -2.1, -2.9}, 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 250
```

- **Method:** bisection of `Wagner36Pressure`, after a check on a grid of 64 intervals that the pressure is strictly monotone in the temperature on the range.

### `Dippr100Temperature`

- **In plain words:** Tells you at which temperature DIPPR form 100 gives a property value. It is the reverse of `Dippr100`.
- **Call:** `func Dippr100Temperature[T Float](c [5]T, y, tLo, tHi T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[5]T` | your unit | the DIPPR 100 coefficients. | finite |
| `y` | `T` | your unit | the property value to find the temperature for. | finite |
| `tLo` | `T` | K | the low end of the search range. | above 0 |
| `tHi` | `T` | K | the high end of the search range. | above `tLo` |

- **Result:** `T`. The temperature in K at which `Dippr100` gives `y`.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is out of its limits, the form is not strictly monotone on the range, or the value is outside the range of the form: change the search range.
- **Example:**

```go
value, err := chemprops.Dippr100Temperature([5]float64{2.0, 0.5, 0.0, 0.0, 0.0}, 127.0, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 250
```

- **Method:** bisection of DIPPR form 100, after a check on a grid of 64 intervals that the form is strictly monotone on the range.

### `Dippr101Temperature`

- **In plain words:** Tells you at which temperature DIPPR form 101 gives a property value. It is the reverse of `Dippr101`.
- **Call:** `func Dippr101Temperature[T Float](c [5]T, y, tLo, tHi T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[5]T` | your unit | the DIPPR 101 coefficients. | finite |
| `y` | `T` | your unit | the property value to find the temperature for. | finite |
| `tLo` | `T` | K | the low end of the search range. | above 0 |
| `tHi` | `T` | K | the high end of the search range. | above `tLo` |

- **Result:** `T`. The temperature in K at which `Dippr101` gives `y`.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is out of its limits, the form is not strictly monotone on the range, or the value is outside the range of the form: change the search range.
- **Example:**

```go
value, err := chemprops.Dippr101Temperature([5]float64{1.0, -100.0, 0.0, 0.0, 0.0}, 1.8221188003905089, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 250
```

- **Method:** bisection of DIPPR form 101, after a check on a grid of 64 intervals that the form is strictly monotone on the range.

### `Dippr102Temperature`

- **In plain words:** Tells you at which temperature DIPPR form 102 gives a property value. It is the reverse of `Dippr102`.
- **Call:** `func Dippr102Temperature[T Float](c [4]T, y, tLo, tHi T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[4]T` | your unit | the DIPPR 102 coefficients. | finite |
| `y` | `T` | your unit | the property value to find the temperature for. | finite |
| `tLo` | `T` | K | the low end of the search range. | above 0 |
| `tHi` | `T` | K | the high end of the search range. | above `tLo` |

- **Result:** `T`. The temperature in K at which `Dippr102` gives `y`.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is out of its limits, the form is not strictly monotone on the range, or the value is outside the range of the form: change the search range.
- **Example:**

```go
value, err := chemprops.Dippr102Temperature([4]float64{1.0, 1.0, 0.0, 0.0}, 250.0, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 250
```

- **Method:** bisection of DIPPR form 102, after a check on a grid of 64 intervals that the form is strictly monotone on the range.

### `Dippr104Temperature`

- **In plain words:** Tells you at which temperature DIPPR form 104 gives a property value. It is the reverse of `Dippr104`.
- **Call:** `func Dippr104Temperature[T Float](c [5]T, y, tLo, tHi T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[5]T` | your unit | the DIPPR 104 coefficients. | finite |
| `y` | `T` | your unit | the property value to find the temperature for. | finite |
| `tLo` | `T` | K | the low end of the search range. | above 0 |
| `tHi` | `T` | K | the high end of the search range. | above `tLo` |

- **Result:** `T`. The temperature in K at which `Dippr104` gives `y`.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is out of its limits, the form is not strictly monotone on the range, or the value is outside the range of the form: change the search range.
- **Example:**

```go
value, err := chemprops.Dippr104Temperature([5]float64{1.0, 100.0, 0.0, 0.0, 0.0}, 1.4, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 250
```

- **Method:** bisection of DIPPR form 104, after a check on a grid of 64 intervals that the form is strictly monotone on the range.

### `Dippr105Temperature`

- **In plain words:** Tells you at which temperature DIPPR form 105 gives a property value. It is the reverse of `Dippr105`.
- **Call:** `func Dippr105Temperature[T Float](c [4]T, y, tLo, tHi T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[4]T` | your unit | the DIPPR 105 coefficients. | finite |
| `y` | `T` | your unit | the property value to find the temperature for. | finite |
| `tLo` | `T` | K | the low end of the search range. | above 0 |
| `tHi` | `T` | K | the high end of the search range. | above `tLo` |

- **Result:** `T`. The temperature in K at which `Dippr105` gives `y`.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is out of its limits, the form is not strictly monotone on the range, or the value is outside the range of the form: change the search range.
- **Example:**

```go
value, err := chemprops.Dippr105Temperature([4]float64{1.0, 0.25, 600.0, 0.3}, 13.008606632701007, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 250
```

- **Method:** bisection of DIPPR form 105, after a check on a grid of 64 intervals that the form is strictly monotone on the range.

### `Dippr106Temperature`

- **In plain words:** Tells you at which temperature DIPPR form 106 gives a property value. It is the reverse of `Dippr106`.
- **Call:** `func Dippr106Temperature[T Float](c [5]T, tc, y, tLo, tHi T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[5]T` | your unit | the DIPPR 106 coefficients. | finite |
| `tc` | `T` | K | the critical temperature. | finite, above 0 |
| `y` | `T` | your unit | the property value to find the temperature for. | finite |
| `tLo` | `T` | K | the low end of the search range. | above 0 |
| `tHi` | `T` | K | the high end of the search range. | above `tLo`, not above `tc` |

- **Result:** `T`. The temperature in K at which `Dippr106` gives `y`.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is out of its limits, the form is not strictly monotone on the range, or the value is outside the range of the form: change the search range.
- **Example:**

```go
value, err := chemprops.Dippr106Temperature([5]float64{0.5, 0.3, 0.0, 0.0, 0.0}, 600.0, 0.4253486341099755, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 250
```

- **Method:** bisection of DIPPR form 106, after a check on a grid of 64 intervals that the form is strictly monotone on the range.

### `Dippr107Temperature`

- **In plain words:** Tells you at which temperature DIPPR form 107 gives a property value. It is the reverse of `Dippr107`.
- **Call:** `func Dippr107Temperature[T Float](c [5]T, y, tLo, tHi T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[5]T` | your unit | the DIPPR 107 coefficients. | finite |
| `y` | `T` | your unit | the property value to find the temperature for. | finite |
| `tLo` | `T` | K | the low end of the search range. | above 0 |
| `tHi` | `T` | K | the high end of the search range. | above `tLo` |

- **Result:** `T`. The temperature in K at which `Dippr107` gives `y`.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is out of its limits, the form is not strictly monotone on the range, or the value is outside the range of the form: change the search range.
- **Example:**

```go
value, err := chemprops.Dippr107Temperature([5]float64{1.0, 100.0, 500.0, 0.0, 300.0}, 31.408731935228438, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 250
```

- **Method:** bisection of DIPPR form 107, after a check on a grid of 64 intervals that the form is strictly monotone on the range.

### `KayTc`

- **In plain words:** Tells you the pseudo-critical temperature of a mixture by Kay's rule.
- **Call:** `func KayTc[T Float](x, tc []T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | none | the mole fractions. | each at least 0, sum 1, same length as `tc` |
| `tc` | `[]T` | K | the critical temperatures. | finite, above 0 |

- **Result:** `T`. The mixture value, in the unit of `tc`.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is out of its limits: check the table and that the mole fractions sum to 1.
- **Example:**

```go
value, err := chemprops.KayTc([]float64{0.5, 0.25, 0.25}, []float64{400.0, 520.0, 610.0})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 482.5
```

- **Method:** the mole-fraction average, `sum(x[i]*tc[i])`.

### `KayPc`

- **In plain words:** Tells you the pseudo-critical pressure of a mixture by Kay's rule.
- **Call:** `func KayPc[T Float](x, pc []T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | none | the mole fractions. | each at least 0, sum 1, same length as `pc` |
| `pc` | `[]T` | your unit | the critical pressures. | finite, above 0 |

- **Result:** `T`. The mixture value, in the unit of `pc`.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is out of its limits: check the table and that the mole fractions sum to 1.
- **Example:**

```go
value, err := chemprops.KayPc([]float64{0.5, 0.25, 0.25}, []float64{4000000.0, 3100000.0, 5500000.0})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 4150000
```

- **Method:** the mole-fraction average, `sum(x[i]*pc[i])`.

### `KayOmega`

- **In plain words:** Tells you the acentric factor of a mixture by Kay's rule.
- **Call:** `func KayOmega[T Float](x, omega []T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | none | the mole fractions. | each at least 0, sum 1, same length as `omega` |
| `omega` | `[]T` | none | the acentric factors. | finite |

- **Result:** `T`. The mixture value, in the unit of `omega`.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is out of its limits: check the table and that the mole fractions sum to 1.
- **Example:**

```go
value, err := chemprops.KayOmega([]float64{0.25, 0.75}, []float64{0.2, 0.4})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 0.35
```

- **Method:** the mole-fraction average, `sum(x[i]*omega[i])`.

### `LorentzSigma`

- **In plain words:** Tells you the collision diameter of a pair of unlike molecules by the Lorentz rule.
- **Call:** `func LorentzSigma[T Float](sigmaI, sigmaJ T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigmaI` | `T` | your unit | the diameter of molecule i. | finite, above 0 |
| `sigmaJ` | `T` | your unit | the diameter of molecule j. | finite, above 0 |

- **Result:** `T`. The mean of the two diameters, in your unit.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is out of its limits: check the table.
- **Example:**

```go
value, err := chemprops.LorentzSigma(3.4, 4.2)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 3.8
```

- **Method:** the arithmetic mean, `(sigma_i + sigma_j) / 2`.

### `BerthelotEpsilon`

- **In plain words:** Tells you the energy parameter of a pair of unlike molecules by the Berthelot rule.
- **Call:** `func BerthelotEpsilon[T Float](epsI, epsJ, kIJ T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `epsI` | `T` | your unit | the energy parameter of molecule i. | finite, at least 0 |
| `epsJ` | `T` | your unit | the energy parameter of molecule j. | finite, at least 0 |
| `kIJ` | `T` | none | the interaction parameter. | finite, below 1 |

- **Result:** `T`. The combined energy parameter, in your unit.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is out of its limits: check the table.
- **Example:**

```go
value, err := chemprops.BerthelotEpsilon(100.0, 144.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 108
```

- **Method:** `(1 - k_ij) * sqrt(eps_i * eps_j)`.

### `Nasa7CpR`

- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range.
- **Call:** `func Nasa7CpR[T Float](a [7]T, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[7]T` | your unit | seven coefficients. | finite |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. `cp / R`. It has no unit.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.Nasa7CpR([7]float64{3.5, 1.2e-3, -4.0e-6, 6.5e-9, -2.9e-12, -14000.0, 3.1}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 3.65201
```

- **Method:** The NASA 7-term polynomial for heat capacity.

### `Nasa7HRt`

- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries.
- **Call:** `func Nasa7HRt[T Float](a [7]T, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[7]T` | your unit | seven coefficients. | finite |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. `h / (R t)`. It has no unit.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.Nasa7HRt([7]float64{3.5, 1.2e-3, -4.0e-6, 6.5e-9, -2.9e-12, -14000.0, 3.1}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: -43.06748967
```

- **Method:** The NASA 7-term polynomial for enthalpy.

### `Nasa7SR`

- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy.
- **Call:** `func Nasa7SR[T Float](a [7]T, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[7]T` | your unit | seven coefficients. | finite |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. `s / R`. It has no unit.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.Nasa7SR([7]float64{3.5, 1.2e-3, -4.0e-6, 6.5e-9, -2.9e-12, -14000.0, 3.1}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 23.29586616
```

- **Method:** The NASA 7-term polynomial for entropy.

### `Nasa9CpR`

- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Call:** `func Nasa9CpR[T Float](a [9]T, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[9]T` | your unit | nine coefficients. | finite |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. `cp / R`. It has no unit.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.Nasa9CpR([9]float64{1.0e5, -500.0, 5.0, -1.0e-3, 1.0e-5, -1.0e-8, 1.0e-12, -10000.0, -20.0}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 4.782544444
```

- **Method:** The NASA 9-term polynomial for heat capacity.

### `Nasa9HRt`

- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers.
- **Call:** `func Nasa9HRt[T Float](a [9]T, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[9]T` | your unit | nine coefficients. | finite |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. `h / (R t)`. It has no unit.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.Nasa9HRt([9]float64{1.0e5, -500.0, 5.0, -1.0e-3, 1.0e-5, -1.0e-8, 1.0e-12, -10000.0, -20.0}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: -38.86662857
```

- **Method:** The NASA 9-term polynomial for enthalpy.

### `Nasa9SR`

- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Call:** `func Nasa9SR[T Float](a [9]T, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[9]T` | your unit | nine coefficients. | finite |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. `s / R`. It has no unit.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.Nasa9SR([9]float64{1.0e5, -500.0, 5.0, -1.0e-3, 1.0e-5, -1.0e-8, 1.0e-12, -10000.0, -20.0}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 9.692048484
```

- **Method:** The NASA 9-term polynomial for entropy.

### `ShomateCp`

- **In plain words:** Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers.
- **Call:** `func ShomateCp[T Float](c [8]T, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[8]T` | your unit | eight coefficients `[A, B, C, D, E, F, G, H]`. | finite |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. The heat capacity in J/(mol K).
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.ShomateCp([8]float64{25.0, 50.0, -10.0, 1.0, -0.1, -250.0, 200.0, -240.0}, 500.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 47.225
```

- **Method:** The Shomate equation for heat capacity, with `t / 1000` as the variable.

### `ShomateEnthalpy`

- **In plain words:** Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`.
- **Call:** `func ShomateEnthalpy[T Float](c [8]T, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[8]T` | your unit | eight coefficients. | finite |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. The enthalpy change from 298.15 K, in kJ/mol.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.ShomateEnthalpy([8]float64{25.0, 50.0, -10.0, 1.0, -0.1, -250.0, 200.0, -240.0}, 500.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 8.548958333
```

- **Method:** The Shomate equation for enthalpy.

### `ShomateEntropy`

- **In plain words:** Tells you the entropy of one mole of an ideal gas at the temperature `t`.
- **Call:** `func ShomateEntropy[T Float](c [8]T, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[8]T` | your unit | eight coefficients. | finite |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. The entropy in J/(mol K).
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.ShomateEntropy([8]float64{25.0, 50.0, -10.0, 1.0, -0.1, -250.0, 200.0, -240.0}, 500.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 206.6629872
```

- **Method:** The Shomate equation for entropy.

### `LetsouStielViscosity`

- **In plain words:** Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor.
- **Call:** `func LetsouStielViscosity[T Float](tc, pc, omega, mw, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `T` | K | critical temperature in K. | above 0 |
| `pc` | `T` | Pa | critical pressure in Pa. | above 0 |
| `omega` | `T` | none | acentric factor. | finite |
| `mw` | `T` | g/mol | molar mass in g/mol. | above 0 |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. The viscosity in Pa s.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, `tc`, `pc`, `mw` or `t` is 0 or less, or the result is 0 or less (the temperature is above the range of the method).
- **Example:**

```go
value, err := chemprops.LetsouStielViscosity(500.0, 4.0e6, 0.3, 100.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 0.0003164000221
```

- **Method:** The Letsou-Stiel correlation with the reduced temperature.

### `ChapmanEnskogViscosity`

- **In plain words:** Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule.
- **Call:** `func ChapmanEnskogViscosity[T Float](mw, sigma, epsK, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `T` | g/mol | molar mass in g/mol. | above 0 |
| `sigma` | `T` | angstrom | molecule diameter in angstrom. | above 0 |
| `epsK` | `T` | K | energy ratio ε/k in K. | above 0 |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. The viscosity in Pa s.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, an input is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.ChapmanEnskogViscosity(28.0, 3.7, 90.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 1.766459385e-05
```

- **Method:** The Chapman-Enskog equation with the collision integral of Neufeld.

### `SatoRiedelConductivity`

- **In plain words:** Estimates how well a liquid carries heat. You need its critical and boiling temperatures.
- **Call:** `func SatoRiedelConductivity[T Float](tc, tb, mw, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `T` | K | critical temperature in K. | above 0 |
| `tb` | `T` | K | normal boiling point in K. | above 0, below `tc` |
| `mw` | `T` | g/mol | molar mass in g/mol. | above 0 |
| `t` | `T` | K | temperature in K. | above 0, not above `tc` |

- **Result:** `T`. The thermal conductivity in W/(m K).
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, an input is 0 or less, `tb` is not below `tc`, `t` is above `tc`, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.SatoRiedelConductivity(500.0, 350.0, 100.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 0.1285819542
```

- **Method:** The Sato-Riedel correlation.

### `EuckenConductivity`

- **In plain words:** Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity.
- **Call:** `func EuckenConductivity[T Float](mw, cv, eta T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `T` | g/mol | molar mass in g/mol. | above 0 |
| `cv` | `T` | your unit | heat capacity at constant volume in J/ (above 0). | mol K |
| `eta` | `T` | Pa | viscosity in Pa s. | above 0 |

- **Result:** `T`. The thermal conductivity in W/(m K).
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, an input is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.EuckenConductivity(28.0, 20.8, 1.8e-5)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 0.02539770486
```

- **Method:** The Eucken relation, `k = eta (cv + 2.25 R) / M`.

### `EuckenModifiedConductivity`

- **In plain words:** Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom.
- **Call:** `func EuckenModifiedConductivity[T Float](mw, cv, eta T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `T` | g/mol | molar mass in g/mol. | above 0 |
| `cv` | `T` | your unit | heat capacity at constant volume in J/ (above 0). | mol K |
| `eta` | `T` | Pa | viscosity in Pa s. | above 0 |

- **Result:** `T`. The thermal conductivity in W/(m K).
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, an input is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.EuckenModifiedConductivity(28.0, 20.8, 1.8e-5)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 0.02711095639
```

- **Method:** The modified Eucken relation, `k = eta (1.32 cv + 1.77 R) / M`.

### `GroupSum`

- **In plain words:** Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds.
- **Call:** `func GroupSum[T Float](counts, values []T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `counts` | `[]T` | none | how many groups of each kind. | finite, not below 0; fractions are allowed |
| `values` | `[]T` | your unit | the amount of each kind. | finite; the same length as `counts` |

- **Result:** `T`. The sum of each count times its amount. An empty list gives 0.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A count is not finite or is below 0, the lists differ in length, a value is not finite, or the sum does not fit in the number type.
- **Example:**

```go
value, err := chemprops.GroupSum([]float64{2.0, 1.0}, []float64{0.0141, 0.0189})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 0.0471
```

- **Method:** The sum of `counts[k] * values[k]`, added in order.

### `JobackTb`

- **In plain words:** Estimates the normal boiling point of a chemical from the groups in its molecule.
- **Call:** `func JobackTb[T Float](sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `T` | your unit | the Joback group sum for boiling point. | finite |

- **Result:** `T`. The normal boiling point in K.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `sum` is not finite, or the result is below 0 or does not fit in the number type.
- **Example:**

```go
value, err := chemprops.JobackTb(150.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 348
```

- **Method:** Joback: `198 + sum`.

### `JobackTm`

- **In plain words:** Estimates the melting point of a chemical from the groups in its molecule.
- **Call:** `func JobackTm[T Float](sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `T` | your unit | the Joback group sum for melting point. | finite |

- **Result:** `T`. The melting point in K.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `sum` is not finite, or the result is below 0 or does not fit in the number type.
- **Example:**

```go
value, err := chemprops.JobackTm(100.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 222.5
```

- **Method:** Joback: `122.5 + sum`.

### `JobackTc`

- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its group sum.
- **Call:** `func JobackTc[T Float](tb, sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tb` | `T` | K | normal boiling point in K. | above 0 |
| `sum` | `T` | your unit | the Joback group sum for critical temperature. | finite |

- **Result:** `T`. The critical temperature in K.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `tb` or `sum` is not finite, `tb` is 0 or less, or the result is below 0 or does not fit in the number type.
- **Example:**

```go
value, err := chemprops.JobackTc(350.0, 0.4)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 432.0987654
```

- **Method:** Joback: `tb / (0.584 + 0.965 sum - sum²)`.

### `JobackPc`

- **In plain words:** Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum.
- **Call:** `func JobackPc[T Float](atoms, sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `atoms` | `T` | none | the number of atoms in the molecule. | finite, above 0 |
| `sum` | `T` | your unit | the Joback group sum for critical pressure. | finite |

- **Result:** `T`. The critical pressure in Pa.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `atoms` or `sum` is not finite, `atoms` is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.JobackPc(20.0, 0.15)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 137174211.2
```

- **Method:** Joback: `1e5 / (0.113 + 0.0032 atoms - sum)²`.

### `JobackVc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Call:** `func JobackVc[T Float](sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `T` | your unit | the Joback group sum for critical volume. | finite |

- **Result:** `T`. The critical volume in m³/mol.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `sum` is not finite, or the result is below 0 or does not fit in the number type.
- **Example:**

```go
value, err := chemprops.JobackVc(200.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 0.0002175
```

- **Method:** Joback: `(17.5 + sum) * 1e-6`.

### `JobackHf`

- **In plain words:** Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements.
- **Call:** `func JobackHf[T Float](sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `T` | your unit | the Joback group sum for enthalpy of formation. | finite |

- **Result:** `T`. The enthalpy of formation in J/mol. It can be negative.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `sum` is not finite, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.JobackHf(30.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 98290
```

- **Method:** Joback: `(68.29 + sum) * 1e3`.

### `JobackGf`

- **In plain words:** Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements.
- **Call:** `func JobackGf[T Float](sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `T` | your unit | the Joback group sum for Gibbs energy. | finite |

- **Result:** `T`. The Gibbs energy of formation in J/mol. It can be negative.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `sum` is not finite, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.JobackGf(20.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 73880
```

- **Method:** Joback: `(53.88 + sum) * 1e3`.

### `JobackHvap`

- **In plain words:** Estimates the heat that turns one mole of liquid into gas at the normal boiling point.
- **Call:** `func JobackHvap[T Float](sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `T` | your unit | the Joback group sum for enthalpy of vaporization. | finite |

- **Result:** `T`. The enthalpy of vaporization in J/mol.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `sum` is not finite, or the result is below 0 or does not fit in the number type.
- **Example:**

```go
value, err := chemprops.JobackHvap(25.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 40300
```

- **Method:** Joback: `(15.30 + sum) * 1e3`.

### `JobackHfus`

- **In plain words:** Estimates the heat that melts one mole of a solid at its melting point.
- **Call:** `func JobackHfus[T Float](sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `T` | your unit | the Joback group sum for enthalpy of fusion. | finite |

- **Result:** `T`. The enthalpy of fusion in J/mol.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `sum` is not finite, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.JobackHfus(10.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 9120
```

- **Method:** Joback: `(-0.88 + sum) * 1e3`.

### `JobackCp`

- **In plain words:** Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule.
- **Call:** `func JobackCp[T Float](sums [4]T, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sums` | `[4]T` | your unit | four Joback group sums for the heat-capacity terms. | finite |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. The heat capacity in J/(mol K).
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: A sum or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
- **Example:**

```go
value, err := chemprops.JobackCp([4]float64{50.0, 0.1, -1.0e-4, 1.0e-7}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 69.142
```

- **Method:** Joback: a polynomial of the third degree in the temperature.

### `JobackViscosity`

- **In plain words:** Estimates the viscosity of a liquid at a given temperature from the groups in its molecule.
- **Call:** `func JobackViscosity[T Float](mw T, sums [2]T, t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `T` | g/mol | molar mass in g/mol. | above 0 |
| `sums` | `[2]T` | your unit | two Joback group sums for viscosity. | finite |
| `t` | `T` | K | temperature in K. | above 0 |

- **Result:** `T`. The viscosity in Pa s.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, `mw` or `t` is 0 or less, or the result is below 0 or does not fit in the number type.
- **Example:**

```go
value, err := chemprops.JobackViscosity(100.0, [2]float64{800.0, 5.0}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 0.3973664085
```

- **Method:** Joback: `mw * exp((s0 - 597.82) / t + s1 - 11.202)`.

### `LydersenTc`

- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum.
- **Call:** `func LydersenTc[T Float](tb, sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tb` | `T` | K | normal boiling point in K. | above 0 |
| `sum` | `T` | your unit | the Lydersen group sum. | finite |

- **Result:** `T`. The critical temperature in K.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, `tb` is 0 or less, or the result is 0 or less or does not fit in the number type.
- **Example:**

```go
value, err := chemprops.LydersenTc(350.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 450.4504505
```

- **Method:** Lydersen: `tb / (0.567 + sum - sum²)`.

### `LydersenPc`

- **In plain words:** Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum.
- **Call:** `func LydersenPc[T Float](mw, sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `T` | g/mol | molar mass in g/mol. | above 0 |
| `sum` | `T` | your unit | the Lydersen group sum. | finite |

- **Result:** `T`. The critical pressure in Pa.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: An input is not finite, `mw` is 0 or less, or the result is 0 or less or does not fit in the number type.
- **Example:**

```go
value, err := chemprops.LydersenPc(100.0, 0.7)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 9368065.828
```

- **Method:** Lydersen: `101325 mw / (0.34 + sum)²`.

### `LydersenVc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Call:** `func LydersenVc[T Float](sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `T` | your unit | the Lydersen group sum. | finite |

- **Result:** `T`. The critical volume in m³/mol.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `sum` is not finite, or the result is 0 or less or does not fit in the number type.
- **Example:**

```go
value, err := chemprops.LydersenVc(200.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 0.00024
```

- **Method:** Lydersen: `(40 + sum) * 1e-6`.

### `CgTc`

- **In plain words:** Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `func CgTc[T Float](sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `T` | your unit | the group sum. | finite, above 0 |

- **Result:** `T`. The critical temperature in K.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.
- **Example:**

```go
value, err := chemprops.CgTc(20.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 542.6109952
```

- **Method:** Constantinou-Gani: `181.128 ln(sum)`.

### `CgPc`

- **In plain words:** Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `func CgPc[T Float](sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `T` | your unit | the group sum. | finite |

- **Result:** `T`. The critical pressure in Pa.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `sum` is not finite, or the result is 0 or less or does not fit in the number type.
- **Example:**

```go
value, err := chemprops.CgPc(10.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 138030.2533
```

- **Method:** Constantinou-Gani: `(1 / (sum + 0.10022)² + 1.3705) * 1e5`.

### `CgVc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method.
- **Call:** `func CgVc[T Float](sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `T` | your unit | the group sum. | finite |

- **Result:** `T`. The critical volume in m³/mol.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `sum` is not finite, or the result is 0 or less or does not fit in the number type.
- **Example:**

```go
value, err := chemprops.CgVc(5.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 0.00499565
```

- **Method:** Constantinou-Gani: `(sum - 0.00435) * 1e-3`.

### `CgTb`

- **In plain words:** Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `func CgTb[T Float](sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `T` | your unit | the group sum. | finite, above 0 |

- **Result:** `T`. The normal boiling point in K.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.
- **Example:**

```go
value, err := chemprops.CgTb(10.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 470.553987
```

- **Method:** Constantinou-Gani: `204.359 ln(sum)`.

### `CgTm`

- **In plain words:** Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `func CgTm[T Float](sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `T` | your unit | the group sum. | finite, above 0 |

- **Result:** `T`. The melting point in K.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.
- **Example:**

```go
value, err := chemprops.CgTm(10.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 235.8422781
```

- **Method:** Constantinou-Gani: `102.425 ln(sum)`.

### `CgOmega`

- **In plain words:** Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `func CgOmega[T Float](sum T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `T` | your unit | the group sum. | finite, above 0 |

- **Result:** `T`. The acentric factor. It has no unit.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.
- **Example:**

```go
value, err := chemprops.CgOmega(5.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 1.332173186
```

- **Method:** Constantinou-Gani: `0.4085 ln(sum + 1.1507)^(1 / 0.5050)`.

### `ParseRecord`

- **In plain words:** Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line.
- **Call:** `func ParseRecord[T Float](line string) (*Record[T], error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line` | `string` | none | text with 8 fields separated by `;`: name, InChIKey, PubChem CID, property, form, `tmin`, `tmax` and the coefficients. | InChIKey and CID may be empty. `tmin` must be above 0 and `tmax` above `tmin`. |

- **Result:** `*Record[T]` (nil for an empty line or a comment line). `Record` has the fields `Compound`, `Property`, `Form`, `Tmin`, `Tmax`, `Coefficients` and `Count`.. A record, or nothing for an empty line or a line that starts with `#`.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: The line has not 8 fields, the name, InChIKey or CID is not valid, the form is not known, `tmin` or `tmax` is not a valid number in order, or the count of the coefficients is wrong for the form or one of them is not a finite number.
- **Example:**

```go
record, err := chemprops.ParseRecord[float64]("example;;;vapor_pressure;antoine;270;350;10.2 1600.0 -50.0")
if err != nil {
	panic(err)
}
fmt.Println(record.Compound.Name(), record.Property, record.Form, record.Tmin, record.Tmax)
```

```text
example vapor_pressure antoine 270 350
```

- **Method:** The function splits the line, checks each field in order and keeps the coefficients in the record.

### `RecordEval`

- **In plain words:** Works out the property of a record at a temperature. It picks the right equation from the form of the record.
- **Call:** `func RecordEval[T Float](record *Record[T], t T) (T, error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `record` | `*Record[T]` | none | a record from `parse_record`. | - |
| `t` | `T` | K | temperature in K. | above 0, from `tmin` to `tmax` of the record |

- **Result:** `T`. The property, in the unit of the coefficients of the record.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: `t` is not finite, is 0 or less or is outside the range of the record, or the equation of the form fails.
- **Example:**

```go
record, err := chemprops.ParseRecord[float64]("example;;;vapor_pressure;antoine;270;350;10.2 1600.0 -50.0")
if err != nil {
	panic(err)
}
value, err := chemprops.RecordEval(record, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
```

```text
value: 6309.573445
```

- **Method:** The function calls the function of the form of the record (Antoine, Wagner, DIPPR, NASA 7 or Shomate).

### `IsInchikey`

- **In plain words:** Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical.
- **Call:** `func IsInchikey(key string) bool`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `key` | `string` | none | the text to check. | - |

- **Result:** `bool`. True when the text has the form of an InChIKey, false when it has not. It does not check that the chemical exists.
- **Errors:** This function returns no error. It returns false for a text of the wrong form.
- **Example:**

```go
fmt.Println(chemprops.IsInchikey("AAAAAAAAAAAAAA-BBBBBBBBBB-N"))
fmt.Println(chemprops.IsInchikey("not a key"))
```

```text
true
false
```

- **Method:** The function checks the length and the character classes of the three parts of the key.

### `NewCompound`

- **In plain words:** Makes a checked key for a chemical from its name and, if you have them, its InChIKey and PubChem CID. Use it to label your records.
- **Call:** `func NewCompound[T Float](name string, inchikey *string, cid *uint64) (Compound[T], error)`. With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. With `float64` arguments, `T` is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | `string` | none | the name of the chemical. | not empty, not only white space |
| `inchikey` | `*string` | none | an InChIKey or nothing. | must pass `is_inchikey` |
| `cid` | `*uint64` | none | a PubChem CID or nothing. | above 0 |

- **Result:** `Compound[T]`. Its methods are `Name() string`, `Inchikey() (string, bool)` and `Cid() (uint64, bool)`. The `bool` is false when the identifier is absent.. A key that holds the name and the identifiers.
- **Errors:** The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. Cause and correction: The name is empty, the InChIKey has the wrong form, or the CID is 0.
- **Example:**

```go
key := "AAAAAAAAAAAAAA-BBBBBBBBBB-N"
cid := uint64(1)
compound, err := chemprops.NewCompound[float64]("example", &key, &cid)
if err != nil {
	panic(err)
}
inchikey, _ := compound.Inchikey()
number, _ := compound.Cid()
fmt.Println(compound.Name(), inchikey, number)
```

```text
example AAAAAAAAAAAAAA-BBBBBBBBBB-N 1
```

- **Method:** The function checks the name, then the InChIKey, then the CID, and keeps them without a copy.

### `CgTcU`

- **In plain words:** Tells you the critical temperature from the Constantinou-Gani group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `CgTc`.
- **Call:** `func CgTcU(sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `CgTc`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `Measured` | none | the sum of the group contributions. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |

- **Result:** `Result`. `Value` is the plain result of `CgTc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `CgTc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.CgTcU(chemprops.Measured{Value: 2, StdDev: 0.1})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 125.5483625
std dev: 9.056
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `CgTcPropagate`

- **In plain words:** Tells you the critical temperature from the Constantinou-Gani group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `CgTc`.
- **Call:** `func CgTcPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `CgTc`: sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `CgTc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `CgTc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.CgTcPropagate([]float64{2}, []float64{0.1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 125.5483625
std dev: 9.056
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `CgPcU`

- **In plain words:** Tells you the critical pressure from the Constantinou-Gani group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `CgPc`.
- **Call:** `func CgPcU(sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `CgPc`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `Measured` | none | the sum of the group contributions. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite, not -0.10022 |

- **Result:** `Result`. `Value` is the plain result of `CgPc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `CgPc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.CgPcU(chemprops.Measured{Value: 2, StdDev: 0.1})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 159720.9866
std dev: 2159
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `CgPcPropagate`

- **In plain words:** Tells you the critical pressure from the Constantinou-Gani group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `CgPc`.
- **Call:** `func CgPcPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `CgPc`: sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `CgPc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `CgPc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.CgPcPropagate([]float64{2}, []float64{0.1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 159720.9866
std dev: 2159
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `CgVcU`

- **In plain words:** Tells you the critical volume from the Constantinou-Gani group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `CgVc`.
- **Call:** `func CgVcU(sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `CgVc`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `Measured` | none | the sum of the group contributions. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite |

- **Result:** `Result`. `Value` is the plain result of `CgVc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `CgVc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.CgVcU(chemprops.Measured{Value: 2, StdDev: 0.1})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.00199565
std dev: 0.0001
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `CgVcPropagate`

- **In plain words:** Tells you the critical volume from the Constantinou-Gani group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `CgVc`.
- **Call:** `func CgVcPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `CgVc`: sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `CgVc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `CgVc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.CgVcPropagate([]float64{2}, []float64{0.1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.00199565
std dev: 0.0001
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `CgTbU`

- **In plain words:** Tells you the normal boiling point from the Constantinou-Gani group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `CgTb`.
- **Call:** `func CgTbU(sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `CgTb`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `Measured` | none | the sum of the group contributions. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |

- **Result:** `Result`. `Value` is the plain result of `CgTb` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `CgTb` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.CgTbU(chemprops.Measured{Value: 2, StdDev: 0.1})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 141.6508647
std dev: 10.22
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `CgTbPropagate`

- **In plain words:** Tells you the normal boiling point from the Constantinou-Gani group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `CgTb`.
- **Call:** `func CgTbPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `CgTb`: sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `CgTb` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `CgTb` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.CgTbPropagate([]float64{2}, []float64{0.1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 141.6508647
std dev: 10.22
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `CgTmU`

- **In plain words:** Tells you the melting point from the Constantinou-Gani group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `CgTm`.
- **Call:** `func CgTmU(sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `CgTm`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `Measured` | none | the sum of the group contributions. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |

- **Result:** `Result`. `Value` is the plain result of `CgTm` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `CgTm` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.CgTmU(chemprops.Measured{Value: 2, StdDev: 0.1})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 70.99559997
std dev: 5.121
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `CgTmPropagate`

- **In plain words:** Tells you the melting point from the Constantinou-Gani group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `CgTm`.
- **Call:** `func CgTmPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `CgTm`: sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `CgTm` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `CgTm` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.CgTmPropagate([]float64{2}, []float64{0.1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 70.99559997
std dev: 5.121
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `CgOmegaU`

- **In plain words:** Tells you the acentric factor from the Constantinou-Gani group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `CgOmega`.
- **Call:** `func CgOmegaU(sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `CgOmega`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `Measured` | none | the sum of the group contributions. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |

- **Result:** `Result`. `Value` is the plain result of `CgOmega` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `CgOmega` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.CgOmegaU(chemprops.Measured{Value: 2, StdDev: 0.1})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.5365468398
std dev: 0.02938
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `CgOmegaPropagate`

- **In plain words:** Tells you the acentric factor from the Constantinou-Gani group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `CgOmega`.
- **Call:** `func CgOmegaPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `CgOmega`: sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `CgOmega` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `CgOmega` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.CgOmegaPropagate([]float64{2}, []float64{0.1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.5365468398
std dev: 0.02938
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `RackettVolumeU`

- **In plain words:** Tells you the liquid molar volume from the critical point and the Rackett factor and how far it can be wrong, from the standard deviations of the inputs. Plain function: `RackettVolume`.
- **Call:** `func RackettVolumeU(tc, pc, zra, t Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `RackettVolume`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `Measured` | K | critical temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `pc` | `Measured` | Pa | critical pressure in Pa. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `zra` | `Measured` | none | the Rackett factor. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `t` | `Measured` | K | temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0, not above `tc` |

- **Result:** `Result`. `Value` is the plain result of `RackettVolume` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `RackettVolume` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.RackettVolumeU(chemprops.Measured{Value: 500, StdDev: 2}, chemprops.Measured{Value: 4e+06, StdDev: 40000}, chemprops.Measured{Value: 0.27, StdDev: 0.002}, chemprops.Measured{Value: 300, StdDev: 2})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.0001024347774
std dev: 1.73e-06
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `RackettVolumePropagate`

- **In plain words:** Tells you the liquid molar volume from the critical point and the Rackett factor and how far it can be wrong, from the standard deviations of the inputs. Plain function: `RackettVolume`.
- **Call:** `func RackettVolumePropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `RackettVolume`: tc, pc, zra, t. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `RackettVolume` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `RackettVolume` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.RackettVolumePropagate([]float64{500, 4e+06, 0.27, 300}, []float64{2, 40000, 0.002, 2}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.0001024347774
std dev: 1.73e-06
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `RackettVolumeRefU`

- **In plain words:** Tells you the liquid molar volume at a new temperature from one known volume and how far it can be wrong, from the standard deviations of the inputs. Plain function: `RackettVolumeRef`.
- **Call:** `func RackettVolumeRefU(tc, zra, tRef, vRef, t Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `RackettVolumeRef`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `Measured` | K | critical temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `zra` | `Measured` | none | the Rackett factor. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `tRef` | `Measured` | K | reference temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0, not above `tc` |
| `vRef` | `Measured` | m³/mol | reference molar volume. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `t` | `Measured` | K | temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0, not above `tc` |

- **Result:** `Result`. `Value` is the plain result of `RackettVolumeRef` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `RackettVolumeRef` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.RackettVolumeRefU(chemprops.Measured{Value: 500, StdDev: 1}, chemprops.Measured{Value: 0.27, StdDev: 0.002}, chemprops.Measured{Value: 290, StdDev: 0.5}, chemprops.Measured{Value: 0.0001, StdDev: 1e-06}, chemprops.Measured{Value: 300, StdDev: 1})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.0001014246998
std dev: 1.027e-06
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `RackettVolumeRefPropagate`

- **In plain words:** Tells you the liquid molar volume at a new temperature from one known volume and how far it can be wrong, from the standard deviations of the inputs. Plain function: `RackettVolumeRef`.
- **Call:** `func RackettVolumeRefPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `RackettVolumeRef`: tc, zra, tRef, vRef, t. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `RackettVolumeRef` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `RackettVolumeRef` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.RackettVolumeRefPropagate([]float64{500, 0.27, 290, 0.0001, 300}, []float64{1, 0.002, 0.5, 1e-06, 1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.0001014246998
std dev: 1.027e-06
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `CostaldVolumeU`

- **In plain words:** Tells you the liquid molar volume from the COSTALD method and how far it can be wrong, from the standard deviations of the inputs. Plain function: `CostaldVolume`.
- **Call:** `func CostaldVolumeU(tc, vStar, omega, t Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `CostaldVolume`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `Measured` | K | critical temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `vStar` | `Measured` | m³/mol | the characteristic volume. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `omega` | `Measured` | none | the acentric factor. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite |
| `t` | `Measured` | K | temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0, with t/tc from 0.25 to 0.95 |

- **Result:** `Result`. `Value` is the plain result of `CostaldVolume` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `CostaldVolume` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.CostaldVolumeU(chemprops.Measured{Value: 500, StdDev: 1}, chemprops.Measured{Value: 0.0001, StdDev: 1e-06}, chemprops.Measured{Value: 0.3, StdDev: 0.01}, chemprops.Measured{Value: 300, StdDev: 1})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 3.596825704e-05
std dev: 3.75e-07
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `CostaldVolumePropagate`

- **In plain words:** Tells you the liquid molar volume from the COSTALD method and how far it can be wrong, from the standard deviations of the inputs. Plain function: `CostaldVolume`.
- **Call:** `func CostaldVolumePropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `CostaldVolume`: tc, vStar, omega, t. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `CostaldVolume` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `CostaldVolume` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.CostaldVolumePropagate([]float64{500, 0.0001, 0.3, 300}, []float64{1, 1e-06, 0.01, 1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 3.596825704e-05
std dev: 3.75e-07
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackTbU`

- **In plain words:** Tells you the normal boiling point from the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackTb`.
- **Call:** `func JobackTbU(sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `JobackTb`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `Measured` | none | the sum of the group contributions. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite, at least the lower limit of the method |

- **Result:** `Result`. `Value` is the plain result of `JobackTb` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackTb` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.JobackTbU(chemprops.Measured{Value: 3, StdDev: 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 201
std dev: 0.5
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackTbPropagate`

- **In plain words:** Tells you the normal boiling point from the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackTb`.
- **Call:** `func JobackTbPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `JobackTb`: sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `JobackTb` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackTb` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.JobackTbPropagate([]float64{3}, []float64{0.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 201
std dev: 0.5
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackTmU`

- **In plain words:** Tells you the melting point from the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackTm`.
- **Call:** `func JobackTmU(sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `JobackTm`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `Measured` | none | the sum of the group contributions. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite, at least the lower limit of the method |

- **Result:** `Result`. `Value` is the plain result of `JobackTm` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackTm` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.JobackTmU(chemprops.Measured{Value: 3, StdDev: 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 125.5
std dev: 0.5
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackTmPropagate`

- **In plain words:** Tells you the melting point from the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackTm`.
- **Call:** `func JobackTmPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `JobackTm`: sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `JobackTm` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackTm` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.JobackTmPropagate([]float64{3}, []float64{0.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 125.5
std dev: 0.5
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackTcU`

- **In plain words:** Tells you the critical temperature from the boiling point and the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackTc`.
- **Call:** `func JobackTcU(tb, sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `JobackTc`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tb` | `Measured` | K | normal boiling point in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `sum` | `Measured` | none | the sum of the group contributions. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite |

- **Result:** `Result`. `Value` is the plain result of `JobackTc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackTc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.JobackTcU(chemprops.Measured{Value: 400, StdDev: 2}, chemprops.Measured{Value: 0.3, StdDev: 0.01})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 510.5296745
std dev: 3.489
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackTcPropagate`

- **In plain words:** Tells you the critical temperature from the boiling point and the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackTc`.
- **Call:** `func JobackTcPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `JobackTc`: tb, sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `JobackTc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackTc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.JobackTcPropagate([]float64{400, 0.3}, []float64{2, 0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 510.5296745
std dev: 3.489
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackPcU`

- **In plain words:** Tells you the critical pressure from the atom count and the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackPc`.
- **Call:** `func JobackPcU(atoms, sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `JobackPc`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `atoms` | `Measured` | none | the number of atoms. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `sum` | `Measured` | none | the sum of the group contributions. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite |

- **Result:** `Result`. `Value` is the plain result of `JobackPc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackPc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.JobackPcU(chemprops.Measured{Value: 30, StdDev: 0.1}, chemprops.Measured{Value: 0.1, StdDev: 0.005})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 8416799.933
std dev: 7.738e+05
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackPcPropagate`

- **In plain words:** Tells you the critical pressure from the atom count and the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackPc`.
- **Call:** `func JobackPcPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `JobackPc`: atoms, sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `JobackPc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackPc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.JobackPcPropagate([]float64{30, 0.1}, []float64{0.1, 0.005}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 8416799.933
std dev: 7.738e+05
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackVcU`

- **In plain words:** Tells you the critical volume from the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackVc`.
- **Call:** `func JobackVcU(sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `JobackVc`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `Measured` | none | the sum of the group contributions. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite, at least the lower limit of the method |

- **Result:** `Result`. `Value` is the plain result of `JobackVc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackVc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.JobackVcU(chemprops.Measured{Value: 3, StdDev: 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 2.05e-05
std dev: 5e-07
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackVcPropagate`

- **In plain words:** Tells you the critical volume from the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackVc`.
- **Call:** `func JobackVcPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `JobackVc`: sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `JobackVc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackVc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.JobackVcPropagate([]float64{3}, []float64{0.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 2.05e-05
std dev: 5e-07
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackHfU`

- **In plain words:** Tells you the enthalpy of formation from the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackHf`.
- **Call:** `func JobackHfU(sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `JobackHf`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `Measured` | none | the sum of the group contributions. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite, at least the lower limit of the method |

- **Result:** `Result`. `Value` is the plain result of `JobackHf` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackHf` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.JobackHfU(chemprops.Measured{Value: 3, StdDev: 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 71290
std dev: 500
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackHfPropagate`

- **In plain words:** Tells you the enthalpy of formation from the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackHf`.
- **Call:** `func JobackHfPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `JobackHf`: sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `JobackHf` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackHf` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.JobackHfPropagate([]float64{3}, []float64{0.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 71290
std dev: 500
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackGfU`

- **In plain words:** Tells you the Gibbs energy of formation from the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackGf`.
- **Call:** `func JobackGfU(sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `JobackGf`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `Measured` | none | the sum of the group contributions. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite, at least the lower limit of the method |

- **Result:** `Result`. `Value` is the plain result of `JobackGf` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackGf` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.JobackGfU(chemprops.Measured{Value: 3, StdDev: 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 56880
std dev: 500
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackGfPropagate`

- **In plain words:** Tells you the Gibbs energy of formation from the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackGf`.
- **Call:** `func JobackGfPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `JobackGf`: sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `JobackGf` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackGf` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.JobackGfPropagate([]float64{3}, []float64{0.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 56880
std dev: 500
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackHvapU`

- **In plain words:** Tells you the enthalpy of vaporization from the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackHvap`.
- **Call:** `func JobackHvapU(sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `JobackHvap`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `Measured` | none | the sum of the group contributions. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite, at least the lower limit of the method |

- **Result:** `Result`. `Value` is the plain result of `JobackHvap` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackHvap` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.JobackHvapU(chemprops.Measured{Value: 3, StdDev: 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 18300
std dev: 500
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackHvapPropagate`

- **In plain words:** Tells you the enthalpy of vaporization from the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackHvap`.
- **Call:** `func JobackHvapPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `JobackHvap`: sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `JobackHvap` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackHvap` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.JobackHvapPropagate([]float64{3}, []float64{0.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 18300
std dev: 500
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackHfusU`

- **In plain words:** Tells you the enthalpy of fusion from the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackHfus`.
- **Call:** `func JobackHfusU(sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `JobackHfus`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `Measured` | none | the sum of the group contributions. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite, at least the lower limit of the method |

- **Result:** `Result`. `Value` is the plain result of `JobackHfus` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackHfus` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.JobackHfusU(chemprops.Measured{Value: 3, StdDev: 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 2120
std dev: 500
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `JobackHfusPropagate`

- **In plain words:** Tells you the enthalpy of fusion from the Joback group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `JobackHfus`.
- **Call:** `func JobackHfusPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `JobackHfus`: sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `JobackHfus` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `JobackHfus` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.JobackHfusPropagate([]float64{3}, []float64{0.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 2120
std dev: 500
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `RecordEvalU`

- **In plain words:** Tells you the a record value at a temperature and how far it can be wrong, from the standard deviations of the inputs. Plain function: `RecordEval`.
- **Call:** `func RecordEvalU[T Float](record *Record[T], t Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `RecordEval`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `Measured` | K | temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | inside the range of the record |

- **Result:** `Result`. `Value` is the plain result of `RecordEval` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `RecordEval` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
record, err := chemprops.ParseRecord[float64]("example;;;p;dippr100;200;800;2 0.5 1e-3 1e-6 1e-9")
if err != nil {
	panic(err)
}
result, err := chemprops.RecordEvalU(record, chemprops.Measured{Value: 300, StdDev: 3})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 277.1
std dev: 4.434
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `RecordEvalPropagate`

- **In plain words:** Tells you the a record value at a temperature and how far it can be wrong, from the standard deviations of the inputs. Plain function: `RecordEval`.
- **Call:** `func RecordEvalPropagate[T Float](record *Record[T], x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `RecordEval`: t. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `RecordEval` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `RecordEval` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
record, err := chemprops.ParseRecord[float64]("example;;;p;dippr100;200;800;2 0.5 1e-3 1e-6 1e-9")
if err != nil {
	panic(err)
}
result, err := chemprops.RecordEvalPropagate(record, []float64{300}, []float64{3}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 277.1
std dev: 4.434
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `LydersenTcU`

- **In plain words:** Tells you the critical temperature from the boiling point and the Lydersen group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `LydersenTc`.
- **Call:** `func LydersenTcU(tb, sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `LydersenTc`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tb` | `Measured` | K | normal boiling point in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `sum` | `Measured` | none | the sum of the group contributions. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite |

- **Result:** `Result`. `Value` is the plain result of `LydersenTc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `LydersenTc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.LydersenTcU(chemprops.Measured{Value: 300, StdDev: 2}, chemprops.Measured{Value: 0.25, StdDev: 0.01})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 397.6143141
std dev: 3.738
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `LydersenTcPropagate`

- **In plain words:** Tells you the critical temperature from the boiling point and the Lydersen group sum and how far it can be wrong, from the standard deviations of the inputs. Plain function: `LydersenTc`.
- **Call:** `func LydersenTcPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `LydersenTc`: tb, sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `LydersenTc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `LydersenTc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.LydersenTcPropagate([]float64{300, 0.25}, []float64{2, 0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 397.6143141
std dev: 3.738
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `LydersenPcU`

- **In plain words:** Tells you the critical pressure and how far it can be wrong, from the standard deviations of the inputs. Plain function: `LydersenPc`.
- **Call:** `func LydersenPcU(mw, sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `LydersenPc`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `Measured` | g/mol | molar mass in g/mol. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `sum` | `Measured` | your unit | the Lydersen group sum. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite |

- **Result:** `Result`. `Value` is the plain result of `LydersenPc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `LydersenPc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.LydersenPcU(chemprops.Measured{Value: 100, StdDev: 1}, chemprops.Measured{Value: 0.7, StdDev: 0.007})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 9368065.828
std dev: 1.571e+05
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `LydersenPcPropagate`

- **In plain words:** Tells you the critical pressure and how far it can be wrong, from the standard deviations of the inputs. Plain function: `LydersenPc`.
- **Call:** `func LydersenPcPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `LydersenPc`: mw, sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `LydersenPc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `LydersenPc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.LydersenPcPropagate([]float64{100, 0.7}, []float64{1, 0.007}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 9368065.828
std dev: 1.571e+05
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `LydersenVcU`

- **In plain words:** Tells you the critical volume and how far it can be wrong, from the standard deviations of the inputs. Plain function: `LydersenVc`.
- **Call:** `func LydersenVcU(sum Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `LydersenVc`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sum` | `Measured` | your unit | the Lydersen group sum. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite |

- **Result:** `Result`. `Value` is the plain result of `LydersenVc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `LydersenVc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.LydersenVcU(chemprops.Measured{Value: 200, StdDev: 2})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.00024
std dev: 2e-06
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `LydersenVcPropagate`

- **In plain words:** Tells you the critical volume and how far it can be wrong, from the standard deviations of the inputs. Plain function: `LydersenVc`.
- **Call:** `func LydersenVcPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `LydersenVc`: sum. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `LydersenVc` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `LydersenVc` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.LydersenVcPropagate([]float64{200}, []float64{2}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.00024
std dev: 2e-06
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `LorentzSigmaU`

- **In plain words:** Tells you the mean of the two diameters, and how far it can be wrong, from the standard deviations of the inputs. Plain function: `LorentzSigma`.
- **Call:** `func LorentzSigmaU(sigmaI, sigmaJ Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `LorentzSigma`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigmaI` | `Measured` | your unit | the diameter of molecule i. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite, above 0 |
| `sigmaJ` | `Measured` | your unit | the diameter of molecule j. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite, above 0 |

- **Result:** `Result`. `Value` is the plain result of `LorentzSigma` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `LorentzSigma` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.LorentzSigmaU(chemprops.Measured{Value: 3.4, StdDev: 0.034}, chemprops.Measured{Value: 4.2, StdDev: 0.042})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 3.8
std dev: 0.02702
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `LorentzSigmaPropagate`

- **In plain words:** Tells you the mean of the two diameters, and how far it can be wrong, from the standard deviations of the inputs. Plain function: `LorentzSigma`.
- **Call:** `func LorentzSigmaPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `LorentzSigma`: sigmaI, sigmaJ. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `LorentzSigma` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `LorentzSigma` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.LorentzSigmaPropagate([]float64{3.4, 4.2}, []float64{0.034, 0.042}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 3.8
std dev: 0.02702
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `BerthelotEpsilonU`

- **In plain words:** Tells you the combined energy parameter, and how far it can be wrong, from the standard deviations of the inputs. Plain function: `BerthelotEpsilon`.
- **Call:** `func BerthelotEpsilonU(epsI, epsJ, kIJ Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `BerthelotEpsilon`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `epsI` | `Measured` | your unit | the energy parameter of molecule i. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite, at least 0 |
| `epsJ` | `Measured` | your unit | the energy parameter of molecule j. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite, at least 0 |
| `kIJ` | `Measured` | none | the interaction parameter. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite, below 1 |

- **Result:** `Result`. `Value` is the plain result of `BerthelotEpsilon` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `BerthelotEpsilon` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.BerthelotEpsilonU(chemprops.Measured{Value: 100, StdDev: 1}, chemprops.Measured{Value: 144, StdDev: 1.4}, chemprops.Measured{Value: 0.1, StdDev: 0.001})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 108
std dev: 0.7626
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `BerthelotEpsilonPropagate`

- **In plain words:** Tells you the combined energy parameter, and how far it can be wrong, from the standard deviations of the inputs. Plain function: `BerthelotEpsilon`.
- **Call:** `func BerthelotEpsilonPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `BerthelotEpsilon`: epsI, epsJ, kIJ. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `BerthelotEpsilon` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `BerthelotEpsilon` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.BerthelotEpsilonPropagate([]float64{100, 144, 0.1}, []float64{1, 1.4, 0.001}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 108
std dev: 0.7626
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `LetsouStielViscosityU`

- **In plain words:** Tells you the viscosity and how far it can be wrong, from the standard deviations of the inputs. Plain function: `LetsouStielViscosity`.
- **Call:** `func LetsouStielViscosityU(tc, pc, omega, mw, t Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `LetsouStielViscosity`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `Measured` | K | critical temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `pc` | `Measured` | Pa | critical pressure in Pa. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `omega` | `Measured` | none | acentric factor. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite |
| `mw` | `Measured` | g/mol | molar mass in g/mol. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `t` | `Measured` | K | temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |

- **Result:** `Result`. `Value` is the plain result of `LetsouStielViscosity` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `LetsouStielViscosity` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.LetsouStielViscosityU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 4000000, StdDev: 40000}, chemprops.Measured{Value: 0.3, StdDev: 0.003}, chemprops.Measured{Value: 100, StdDev: 1}, chemprops.Measured{Value: 300, StdDev: 3})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.0003164000221
std dev: 8.223e-06
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `LetsouStielViscosityPropagate`

- **In plain words:** Tells you the viscosity and how far it can be wrong, from the standard deviations of the inputs. Plain function: `LetsouStielViscosity`.
- **Call:** `func LetsouStielViscosityPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `LetsouStielViscosity`: tc, pc, omega, mw, t. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `LetsouStielViscosity` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `LetsouStielViscosity` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.LetsouStielViscosityPropagate([]float64{500, 4000000, 0.3, 100, 300}, []float64{5, 40000, 0.003, 1, 3}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.0003164000221
std dev: 8.223e-06
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `ChapmanEnskogViscosityU`

- **In plain words:** Tells you the viscosity and how far it can be wrong, from the standard deviations of the inputs. Plain function: `ChapmanEnskogViscosity`.
- **Call:** `func ChapmanEnskogViscosityU(mw, sigma, epsK, t Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `ChapmanEnskogViscosity`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `Measured` | g/mol | molar mass in g/mol. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `sigma` | `Measured` | angstrom | molecule diameter in angstrom. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `epsK` | `Measured` | K | energy ratio ε/k in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `t` | `Measured` | K | temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |

- **Result:** `Result`. `Value` is the plain result of `ChapmanEnskogViscosity` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `ChapmanEnskogViscosity` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.ChapmanEnskogViscosityU(chemprops.Measured{Value: 28, StdDev: 0.28}, chemprops.Measured{Value: 3.7, StdDev: 0.037}, chemprops.Measured{Value: 90, StdDev: 0.9}, chemprops.Measured{Value: 300, StdDev: 3})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 1.766459385e-05
std dev: 3.9e-07
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `ChapmanEnskogViscosityPropagate`

- **In plain words:** Tells you the viscosity and how far it can be wrong, from the standard deviations of the inputs. Plain function: `ChapmanEnskogViscosity`.
- **Call:** `func ChapmanEnskogViscosityPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `ChapmanEnskogViscosity`: mw, sigma, epsK, t. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `ChapmanEnskogViscosity` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `ChapmanEnskogViscosity` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.ChapmanEnskogViscosityPropagate([]float64{28, 3.7, 90, 300}, []float64{0.28, 0.037, 0.9, 3}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 1.766459385e-05
std dev: 3.9e-07
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `SatoRiedelConductivityU`

- **In plain words:** Tells you the thermal conductivity and how far it can be wrong, from the standard deviations of the inputs. Plain function: `SatoRiedelConductivity`.
- **Call:** `func SatoRiedelConductivityU(tc, tb, mw, t Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `SatoRiedelConductivity`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `Measured` | K | critical temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `tb` | `Measured` | K | normal boiling point in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0, below `tc` |
| `mw` | `Measured` | g/mol | molar mass in g/mol. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `t` | `Measured` | K | temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0, not above `tc` |

- **Result:** `Result`. `Value` is the plain result of `SatoRiedelConductivity` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `SatoRiedelConductivity` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.SatoRiedelConductivityU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 350, StdDev: 3.5}, chemprops.Measured{Value: 100, StdDev: 1}, chemprops.Measured{Value: 300, StdDev: 3})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.1285819542
std dev: 0.001979
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `SatoRiedelConductivityPropagate`

- **In plain words:** Tells you the thermal conductivity and how far it can be wrong, from the standard deviations of the inputs. Plain function: `SatoRiedelConductivity`.
- **Call:** `func SatoRiedelConductivityPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `SatoRiedelConductivity`: tc, tb, mw, t. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `SatoRiedelConductivity` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `SatoRiedelConductivity` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.SatoRiedelConductivityPropagate([]float64{500, 350, 100, 300}, []float64{5, 3.5, 1, 3}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.1285819542
std dev: 0.001979
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `EuckenConductivityU`

- **In plain words:** Tells you the thermal conductivity and how far it can be wrong, from the standard deviations of the inputs. Plain function: `EuckenConductivity`.
- **Call:** `func EuckenConductivityU(mw, cv, eta Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `EuckenConductivity`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `Measured` | g/mol | molar mass in g/mol. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `cv` | `Measured` | your unit | heat capacity at constant volume in J/ (above 0). Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | mol K |
| `eta` | `Measured` | Pa | viscosity in Pa s. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |

- **Result:** `Result`. `Value` is the plain result of `EuckenConductivity` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `EuckenConductivity` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.EuckenConductivityU(chemprops.Measured{Value: 28, StdDev: 0.28}, chemprops.Measured{Value: 20.8, StdDev: 0.21}, chemprops.Measured{Value: 1.8e-05, StdDev: 1.8e-07})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.02539770486
std dev: 0.0003837
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `EuckenConductivityPropagate`

- **In plain words:** Tells you the thermal conductivity and how far it can be wrong, from the standard deviations of the inputs. Plain function: `EuckenConductivity`.
- **Call:** `func EuckenConductivityPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `EuckenConductivity`: mw, cv, eta. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `EuckenConductivity` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `EuckenConductivity` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.EuckenConductivityPropagate([]float64{28, 20.8, 1.8e-05}, []float64{0.28, 0.21, 1.8e-07}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.02539770486
std dev: 0.0003837
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `EuckenModifiedConductivityU`

- **In plain words:** Tells you the thermal conductivity and how far it can be wrong, from the standard deviations of the inputs. Plain function: `EuckenModifiedConductivity`.
- **Call:** `func EuckenModifiedConductivityU(mw, cv, eta Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `EuckenModifiedConductivity`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mw` | `Measured` | g/mol | molar mass in g/mol. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `cv` | `Measured` | your unit | heat capacity at constant volume in J/ (above 0). Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | mol K |
| `eta` | `Measured` | Pa | viscosity in Pa s. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |

- **Result:** `Result`. `Value` is the plain result of `EuckenModifiedConductivity` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `EuckenModifiedConductivity` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.EuckenModifiedConductivityU(chemprops.Measured{Value: 28, StdDev: 0.28}, chemprops.Measured{Value: 20.8, StdDev: 0.21}, chemprops.Measured{Value: 1.8e-05, StdDev: 1.8e-07})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.02711095639
std dev: 0.0004228
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `EuckenModifiedConductivityPropagate`

- **In plain words:** Tells you the thermal conductivity and how far it can be wrong, from the standard deviations of the inputs. Plain function: `EuckenModifiedConductivity`.
- **Call:** `func EuckenModifiedConductivityPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `EuckenModifiedConductivity`: mw, cv, eta. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `EuckenModifiedConductivity` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `EuckenModifiedConductivity` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.EuckenModifiedConductivityPropagate([]float64{28, 20.8, 1.8e-05}, []float64{0.28, 0.21, 1.8e-07}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.02711095639
std dev: 0.0004228
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `AntoinePressureU`

- **In plain words:** Tells you the vapor pressure, and how far it can be wrong, from the standard deviations of the inputs. Plain function: `AntoinePressure`.
- **Call:** `func AntoinePressureU(a, b, c, t Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `AntoinePressure`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Measured` | your unit | the Antoine numbers. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite; their unit follows your source |
| `b` | `Measured` | your unit | the Antoine numbers. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite; their unit follows your source |
| `c` | `Measured` | your unit | the Antoine numbers. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite; their unit follows your source |
| `t` | `Measured` | your unit | the temperature, in the unit of your numbers. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite, and `t + c` must be above 0 |

- **Result:** `Result`. `Value` is the plain result of `AntoinePressure` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `AntoinePressure` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.AntoinePressureU(chemprops.Measured{Value: 10.2, StdDev: 0.1}, chemprops.Measured{Value: 1600, StdDev: 16}, chemprops.Measured{Value: -50, StdDev: 0.5}, chemprops.Measured{Value: 350, StdDev: 3.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 73564.22545
std dev: 2.195e+04
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `AntoinePressurePropagate`

- **In plain words:** Tells you the vapor pressure, and how far it can be wrong, from the standard deviations of the inputs. Plain function: `AntoinePressure`.
- **Call:** `func AntoinePressurePropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `AntoinePressure`: a, b, c, t. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `AntoinePressure` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `AntoinePressure` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.AntoinePressurePropagate([]float64{10.2, 1600, -50, 350}, []float64{0.1, 16, 0.5, 3.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 73564.22545
std dev: 2.195e+04
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `AntoineTemperatureU`

- **In plain words:** Tells you the temperature, and how far it can be wrong, from the standard deviations of the inputs. Plain function: `AntoineTemperature`.
- **Call:** `func AntoineTemperatureU(a, b, c, p Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `AntoineTemperature`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Measured` | your unit | the Antoine numbers. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite |
| `b` | `Measured` | your unit | the Antoine numbers. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite |
| `c` | `Measured` | your unit | the Antoine numbers. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite |
| `p` | `Measured` | your unit | the pressure, in the unit of your numbers. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite, above 0 |

- **Result:** `Result`. `Value` is the plain result of `AntoineTemperature` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `AntoineTemperature` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.AntoineTemperatureU(chemprops.Measured{Value: 10.2, StdDev: 0.1}, chemprops.Measured{Value: 1600, StdDev: 16}, chemprops.Measured{Value: -50, StdDev: 0.5}, chemprops.Measured{Value: 101325, StdDev: 1000})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 358.0309411
std dev: 6.706
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `AntoineTemperaturePropagate`

- **In plain words:** Tells you the temperature, and how far it can be wrong, from the standard deviations of the inputs. Plain function: `AntoineTemperature`.
- **Call:** `func AntoineTemperaturePropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `AntoineTemperature`: a, b, c, p. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `AntoineTemperature` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `AntoineTemperature` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.AntoineTemperaturePropagate([]float64{10.2, 1600, -50, 101325}, []float64{0.1, 16, 0.5, 1000}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 358.0309411
std dev: 6.706
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `LeeKeslerPressureU`

- **In plain words:** Tells you the vapor pressure and how far it can be wrong, from the standard deviations of the inputs. Plain function: `LeeKeslerPressure`.
- **Call:** `func LeeKeslerPressureU(tc, pc, omega, t Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `LeeKeslerPressure`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `Measured` | K | critical temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `pc` | `Measured` | Pa | critical pressure in Pa. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `omega` | `Measured` | none | acentric factor. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite |
| `t` | `Measured` | K | temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0, not above `tc` |

- **Result:** `Result`. `Value` is the plain result of `LeeKeslerPressure` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `LeeKeslerPressure` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.LeeKeslerPressureU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 4000000, StdDev: 40000}, chemprops.Measured{Value: 0.3, StdDev: 0.003}, chemprops.Measured{Value: 400, StdDev: 4})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 707255.2984
std dev: 8.68e+04
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `LeeKeslerPressurePropagate`

- **In plain words:** Tells you the vapor pressure and how far it can be wrong, from the standard deviations of the inputs. Plain function: `LeeKeslerPressure`.
- **Call:** `func LeeKeslerPressurePropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `LeeKeslerPressure`: tc, pc, omega, t. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `LeeKeslerPressure` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `LeeKeslerPressure` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.LeeKeslerPressurePropagate([]float64{500, 4000000, 0.3, 400}, []float64{5, 40000, 0.003, 4}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 707255.2984
std dev: 8.68e+04
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `AmbroseWaltonPressureU`

- **In plain words:** Tells you the vapor pressure and how far it can be wrong, from the standard deviations of the inputs. Plain function: `AmbroseWaltonPressure`.
- **Call:** `func AmbroseWaltonPressureU(tc, pc, omega, t Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `AmbroseWaltonPressure`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `Measured` | K | critical temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `pc` | `Measured` | Pa | critical pressure in Pa. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `omega` | `Measured` | none | acentric factor. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite |
| `t` | `Measured` | K | temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0, not above `tc` |

- **Result:** `Result`. `Value` is the plain result of `AmbroseWaltonPressure` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `AmbroseWaltonPressure` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.AmbroseWaltonPressureU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 4000000, StdDev: 40000}, chemprops.Measured{Value: 0.3, StdDev: 0.003}, chemprops.Measured{Value: 400, StdDev: 4})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 702897.3108
std dev: 8.631e+04
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `AmbroseWaltonPressurePropagate`

- **In plain words:** Tells you the vapor pressure and how far it can be wrong, from the standard deviations of the inputs. Plain function: `AmbroseWaltonPressure`.
- **Call:** `func AmbroseWaltonPressurePropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `AmbroseWaltonPressure`: tc, pc, omega, t. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `AmbroseWaltonPressure` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `AmbroseWaltonPressure` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.AmbroseWaltonPressurePropagate([]float64{500, 4000000, 0.3, 400}, []float64{5, 40000, 0.003, 4}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 702897.3108
std dev: 8.631e+04
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `AcentricFactorU`

- **In plain words:** Tells you the acentric factor and how far it can be wrong, from the standard deviations of the inputs. Plain function: `AcentricFactor`.
- **Call:** `func AcentricFactorU(pc, psat Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `AcentricFactor`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pc` | `Measured` | your unit | critical pressure. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `psat` | `Measured` | unit of `pc` | vapor pressure at `t = 0.7 tc`, in the same unit as `pc`. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |

- **Result:** `Result`. `Value` is the plain result of `AcentricFactor` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `AcentricFactor` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.AcentricFactorU(chemprops.Measured{Value: 4000000, StdDev: 40000}, chemprops.Measured{Value: 300000, StdDev: 3000})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.1249387366
std dev: 0.006142
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `AcentricFactorPropagate`

- **In plain words:** Tells you the acentric factor and how far it can be wrong, from the standard deviations of the inputs. Plain function: `AcentricFactor`.
- **Call:** `func AcentricFactorPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `AcentricFactor`: pc, psat. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `AcentricFactor` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `AcentricFactor` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.AcentricFactorPropagate([]float64{4000000, 300000}, []float64{40000, 3000}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.1249387366
std dev: 0.006142
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `LeeKeslerAcentricU`

- **In plain words:** Tells you the acentric factor and how far it can be wrong, from the standard deviations of the inputs. Plain function: `LeeKeslerAcentric`.
- **Call:** `func LeeKeslerAcentricU(tc, pc, tb Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `LeeKeslerAcentric`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `Measured` | K | critical temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `pc` | `Measured` | Pa | critical pressure in Pa. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `tb` | `Measured` | K | normal boiling point in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0, below `tc` |

- **Result:** `Result`. `Value` is the plain result of `LeeKeslerAcentric` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `LeeKeslerAcentric` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.LeeKeslerAcentricU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 4000000, StdDev: 40000}, chemprops.Measured{Value: 350, StdDev: 3.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.5963733871
std dev: 0.0803
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `LeeKeslerAcentricPropagate`

- **In plain words:** Tells you the acentric factor and how far it can be wrong, from the standard deviations of the inputs. Plain function: `LeeKeslerAcentric`.
- **Call:** `func LeeKeslerAcentricPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `LeeKeslerAcentric`: tc, pc, tb. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `LeeKeslerAcentric` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `LeeKeslerAcentric` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.LeeKeslerAcentricPropagate([]float64{500, 4000000, 350}, []float64{5, 40000, 3.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 0.5963733871
std dev: 0.0803
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `WatsonEnthalpyU`

- **In plain words:** Tells you the enthalpy of vaporization at `t`, and how far it can be wrong, from the standard deviations of the inputs. Plain function: `WatsonEnthalpy`.
- **Call:** `func WatsonEnthalpyU(tc, tRef, hRef, n, t Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `WatsonEnthalpy`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `Measured` | K | critical temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `tRef` | `Measured` | K | the known temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0, below `tc` |
| `hRef` | `Measured` | J/mol | the heat at `t_ref` in J/mol. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `n` | `Measured` | none | the Watson exponent. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0; 0.38 is common |
| `t` | `Measured` | K | new temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0, not above `tc` |

- **Result:** `Result`. `Value` is the plain result of `WatsonEnthalpy` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `WatsonEnthalpy` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.WatsonEnthalpyU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 350, StdDev: 3.5}, chemprops.Measured{Value: 30000, StdDev: 300}, chemprops.Measured{Value: 0.38, StdDev: 0.0038}, chemprops.Measured{Value: 400, StdDev: 4})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 25716.18707
std dev: 546.8
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `WatsonEnthalpyPropagate`

- **In plain words:** Tells you the enthalpy of vaporization at `t`, and how far it can be wrong, from the standard deviations of the inputs. Plain function: `WatsonEnthalpy`.
- **Call:** `func WatsonEnthalpyPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `WatsonEnthalpy`: tc, tRef, hRef, n, t. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `WatsonEnthalpy` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `WatsonEnthalpy` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.WatsonEnthalpyPropagate([]float64{500, 350, 30000, 0.38, 400}, []float64{5, 3.5, 300, 0.0038, 4}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 25716.18707
std dev: 546.8
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `PitzerEnthalpyU`

- **In plain words:** Tells you the enthalpy of vaporization and how far it can be wrong, from the standard deviations of the inputs. Plain function: `PitzerEnthalpy`.
- **Call:** `func PitzerEnthalpyU(tc, omega, t Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `PitzerEnthalpy`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `Measured` | K | critical temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `omega` | `Measured` | none | acentric factor. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | finite |
| `t` | `Measured` | K | temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0, not above `tc` |

- **Result:** `Result`. `Value` is the plain result of `PitzerEnthalpy` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `PitzerEnthalpy` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.PitzerEnthalpyU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 0.3, StdDev: 0.003}, chemprops.Measured{Value: 400, StdDev: 4})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 23205.08496
std dev: 689.6
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `PitzerEnthalpyPropagate`

- **In plain words:** Tells you the enthalpy of vaporization and how far it can be wrong, from the standard deviations of the inputs. Plain function: `PitzerEnthalpy`.
- **Call:** `func PitzerEnthalpyPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `PitzerEnthalpy`: tc, omega, t. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `PitzerEnthalpy` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `PitzerEnthalpy` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.PitzerEnthalpyPropagate([]float64{500, 0.3, 400}, []float64{5, 0.003, 4}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 23205.08496
std dev: 689.6
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `RiedelEnthalpyU`

- **In plain words:** Tells you the enthalpy of vaporization at `tb` and how far it can be wrong, from the standard deviations of the inputs. Plain function: `RiedelEnthalpy`.
- **Call:** `func RiedelEnthalpyU(tc, pc, tb Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `RiedelEnthalpy`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `Measured` | K | critical temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `pc` | `Measured` | Pa | critical pressure in Pa. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `tb` | `Measured` | K | normal boiling point in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0, below `tc` |

- **Result:** `Result`. `Value` is the plain result of `RiedelEnthalpy` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `RiedelEnthalpy` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.RiedelEnthalpyU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 4000000, StdDev: 40000}, chemprops.Measured{Value: 350, StdDev: 3.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 37005.05894
std dev: 1878
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `RiedelEnthalpyPropagate`

- **In plain words:** Tells you the enthalpy of vaporization at `tb` and how far it can be wrong, from the standard deviations of the inputs. Plain function: `RiedelEnthalpy`.
- **Call:** `func RiedelEnthalpyPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `RiedelEnthalpy`: tc, pc, tb. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `RiedelEnthalpy` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `RiedelEnthalpy` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.RiedelEnthalpyPropagate([]float64{500, 4000000, 350}, []float64{5, 40000, 3.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 37005.05894
std dev: 1878
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `ChenEnthalpyU`

- **In plain words:** Tells you the enthalpy of vaporization at `tb` and how far it can be wrong, from the standard deviations of the inputs. Plain function: `ChenEnthalpy`.
- **Call:** `func ChenEnthalpyU(tc, pc, tb Measured) (Result, error)`. The function computes in `float64`.
- **Inputs:** One `Measured` for each input of `ChenEnthalpy`, in the same order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tc` | `Measured` | K | critical temperature in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `pc` | `Measured` | Pa | critical pressure in Pa. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0 |
| `tb` | `Measured` | K | normal boiling point in K. Its `StdDev` is the standard deviation, 0 or more; 0 means exact. | above 0, below `tc` |

- **Result:** `Result`. `Value` is the plain result of `ChenEnthalpy` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `ChenEnthalpy` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation.
- **Example:**

```go
result, err := chemprops.ChenEnthalpyU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 4000000, StdDev: 40000}, chemprops.Measured{Value: 350, StdDev: 3.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 35886.62834
std dev: 1549
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

### `ChenEnthalpyPropagate`

- **In plain words:** Tells you the enthalpy of vaporization at `tb` and how far it can be wrong, from the standard deviations of the inputs. Plain function: `ChenEnthalpy`.
- **Call:** `func ChenEnthalpyPropagate(x, u []float64, corr [][]float64) (Result, error)`. The function computes in `float64`.
- **Inputs:** Slices of values and standard deviations, and an optional correlation matrix.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]float64` | see below | the input values, in the order of `ChenEnthalpy`: tc, pc, tb. | one value for each input |
| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |
| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |

- **Result:** `Result`. `Value` is the plain result of `ChenEnthalpy` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit.
- **Errors:** The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `ChenEnthalpy` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation. It also returns `*InvalidInputError` when `x` or `u` has the wrong length.
- **Example:**

```go
result, err := chemprops.ChenEnthalpyPropagate([]float64{500, 4000000, 350}, []float64{5, 40000, 3.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 35886.62834
std dev: 1549
```

- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. A pole or an infinite slope near the input gives `*UnavailableError`.

## Numbers with an uncertainty

The functions with the suffix `U` take `Measured` values and give a result with a standard deviation. The plain functions above do not change. The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows both calls side by side.

## Errors

A numerical function returns `(T, error)`. The error is `nil` or one of two types:

- `*InvalidInputError` has the fields `Name` (the argument) and `Reason` (what is wrong). `errors.Is(err, chemprops.ErrInvalidInput)` is true for it.
- `*NoValueError` has the field `Reason`. `errors.Is(err, chemprops.ErrNoValue)` is true for it. It means that the arguments are valid and the result has no value, for example when the result does not fit in the number type.

Use `errors.Is` to find the kind of error. Use `errors.As` with a pointer to `*chemprops.InvalidInputError` or `*chemprops.NoValueError` to read the fields. A function checks its arguments in the order of its signature and returns the first bad one. `IsInchikey` gives no error.

## Number types

`Float` is the type set `~float32 | ~float64`. A function takes `float32`, `float64` and named types with those underlying types. The result has the type of the arguments. A `float32` function computes in `float64` and rounds the final result once. Arrays of coefficients, such as `[5]T`, have the same type `T` as the other arguments.

Units are K for temperature, Pa for pressure, m³/mol for molar volume, J/mol for enthalpy, J/(mol K) for heat capacity and entropy, Pa s for viscosity, W/(m K) for thermal conductivity and g/mol for molar mass. A function with your own coefficients gives its result in the units of those coefficients.

## Accuracy

Go results can differ from Rust results in the last bits. They are not guaranteed to be bit-identical to Rust. The Go tests compare every result with a reference value, within the same bounds as the Rust tests. The largest allowed error of a row is a small multiple of the machine epsilon of the number type (2^-52 for `float64`, 2^-23 for `float32`), times a scale for that row. A zero scale needs the exact value. These checks measure the equation evaluation on invented inputs. They do not measure how well the coefficients that you supply fit a real chemical.

## Release notes

Newest first. This list holds only what a Go user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-chem-props/blob/main/CHANGELOG.md).

- **Go 0.1.2:** the first Go version. It is on the Go module proxy as `ricemath.com/chem-props` v0.1.2 (`go get ricemath.com/chem-props@v0.1.2`) and is also in this repository. It has all 60 functions of the Rust crate, `float32` and `float64` through the `Float` type set, and the error values `ErrInvalidInput` and `ErrNoValue`.

The Rust crate `ricemath-chem-props` has releases 0.1.1 (2026-12-08) and 0.1.0 (2026-12-07) on crates.io. The Go version number follows the version of the Rust crate. Each Go release will be a git tag of the form `go/vX.Y.Z`. Version v0 makes no stability promise.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-chem-props/issues). More Go text is in [docs/go.md](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/go.md) and the package documentation is at https://pkg.go.dev/ricemath.com/chem-props.

## Technical notes

- The package follows the Rust crate function by function. The port map from Rust names to Go names is in [docs/go.md](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/go.md).
- Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product before the addition, so no processor fuses it into an FMA (fused multiply-add).
- The Go tests replay the generated test tables of the repository (`tests/fixtures/values.tsv`, `values_f32.tsv`, `cases.tsv` and `records.tsv`). They do not change these tables. They also check error order, identities, endpoints and `float32` rounding.
- The test `go/readme_examples_test.go` runs each example block of this page and compares its output with the text block after it.
- The gate runs `nice -n 10 tools/gate.sh`. Its last line is `GATE GREEN`. From `go/`, the commands `go build ./...`, `go vet ./...` and `go test -race -count=1 ./...` run the same checks.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Not in this language: record_eval_propagate, record_eval_u, eucken_conductivity_propagate, eucken_conductivity_u, eucken_modified_conductivity_propagate, eucken_modified_conductivity_u, antoine_pressure_propagate, antoine_pressure_u, antoine_temperature_propagate, antoine_temperature_u, acentric_factor_propagate, acentric_factor_u, ambrose_walton_pressure_propagate, ambrose_walton_pressure_u, lee_kesler_acentric_propagate, lee_kesler_acentric_u, lee_kesler_pressure_propagate, lee_kesler_pressure_u, chen_enthalpy_propagate, chen_enthalpy_u, pitzer_enthalpy_propagate, pitzer_enthalpy_u, riedel_enthalpy_propagate, riedel_enthalpy_u, watson_enthalpy_propagate, watson_enthalpy_u, joback_vc_u, joback_vc_propagate, joback_hf_u, joback_hf_propagate, joback_gf_u, joback_gf_propagate, joback_hvap_u, joback_hvap_propagate, joback_hfus_u, joback_hfus_propagate, lydersen_tc_u, lydersen_tc_propagate, lydersen_pc_u, lydersen_pc_propagate, lydersen_vc_u, lydersen_vc_propagate, lorentz_sigma_u, lorentz_sigma_propagate, berthelot_epsilon_u, berthelot_epsilon_propagate, letsou_stiel_viscosity_u, letsou_stiel_viscosity_propagate, chapman_enskog_viscosity_u, chapman_enskog_viscosity_propagate, sato_riedel_conductivity_u, sato_riedel_conductivity_propagate, cg_tc_u, cg_tc_propagate, cg_pc_u, cg_pc_propagate, cg_vc_u, cg_vc_propagate, cg_tb_u, cg_tb_propagate, cg_tm_u, cg_tm_propagate, cg_omega_u, cg_omega_propagate, rackett_volume_u, rackett_volume_propagate, rackett_volume_ref_u, rackett_volume_ref_propagate, costald_volume_u, costald_volume_propagate, joback_tb_u, joback_tb_propagate, joback_tm_u, joback_tm_propagate, joback_tc_u, joback_tc_propagate, joback_pc_u, joback_pc_propagate, batch_kernel, dippr_100_batch, nasa7_cp_r_batch, shomate_cp_batch (the batch functions of the Rust crate)..
