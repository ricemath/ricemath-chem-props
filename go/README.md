# chemprops, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/chem-props.svg)](https://pkg.go.dev/ricemath.com/chem-props)

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#vb)

This library works out the properties of one pure chemical, such as how hard it pushes out of a liquid or how much heat it takes to warm it.
A process engineer needs these numbers to size a pump, a boiler or a distillation column.
A student needs them to check a hand calculation.
The library does not hold a table of chemicals. You bring your own numbers for the chemical, and the library does the maths.
For example, you know the three Antoine numbers of a liquid and its temperature. You call `antoine_pressure`, and it tells you the pressure of the vapor above the liquid at that temperature.
The library has the same functions in many languages, and the answers are the same.

The Go package is `ricemath.com/chem-props`. Its import name is `chemprops`. It has no other module and no cgo. It is a port of the Rust crate `ricemath-chem-props`.

## Install

The Go package has no release yet, so `go get` does not work today. Build it from a checkout of the repository:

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

- **Go 0.1.2:** the first Go version. It is in this repository and has no release tag yet. It has all 60 functions of the Rust crate, `float32` and `float64` through the `Float` type set, and the error values `ErrInvalidInput` and `ErrNoValue`.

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
