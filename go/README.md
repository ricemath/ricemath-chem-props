# chemprops

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/chem-props.svg)](https://pkg.go.dev/ricemath.com/chem-props)

This package calculates pure-component properties: vapor pressure, DIPPR forms, NASA and Shomate polynomials, liquid volume, transport properties, enthalpy of vaporization, and group-contribution estimates. It is a port of the Rust crate of this repository. All coefficients are caller inputs. The package embeds no property data.

## Install

```sh
go get ricemath.com/chem-props@latest
```

Use Go 1.24 or newer. The package needs no cgo and no other module.

## Example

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

## Functions

| Name | What it does |
|---|---|
| `Float` | Type set `~float32 \| ~float64` |
| `Compound[T]`, `NewCompound[T]` | Compound with name and optional InChIKey and PubChem CID |
| `Record[T]`, `ParseRecord[T]`, `RecordEval` | Parse a coefficient record line and evaluate it |
| `Form` | Equation form of a record |
| `IsInchikey` | Check the format of an InChIKey |
| `AntoinePressure`, `AntoineTemperature` | Antoine vapor pressure and saturation temperature |
| `WagnerPressure`, `Wagner36Pressure` | Wagner vapor pressure |
| `LeeKeslerPressure`, `LeeKeslerAcentric`, `AmbroseWaltonPressure`, `AcentricFactor` | Corresponding-states vapor pressure and acentric factor |
| `Dippr100` to `Dippr107` | DIPPR equation forms 100, 101, 102, 104, 105, 106, 107 |
| `Nasa7CpR`, `Nasa7HRt`, `Nasa7SR`, `Nasa9CpR`, `Nasa9HRt`, `Nasa9SR` | NASA polynomials |
| `ShomateCp`, `ShomateEnthalpy`, `ShomateEntropy` | Shomate polynomials |
| `RackettVolume`, `RackettVolumeRef`, `CostaldVolume` | Saturated liquid molar volume |
| `ChapmanEnskogViscosity`, `LetsouStielViscosity`, `JobackViscosity` | Viscosity |
| `SatoRiedelConductivity`, `EuckenConductivity`, `EuckenModifiedConductivity` | Thermal conductivity |
| `WatsonEnthalpy`, `PitzerEnthalpy`, `RiedelEnthalpy`, `ChenEnthalpy` | Enthalpy of vaporization |
| `JobackTb`, `JobackTc`, `JobackPc`, `JobackVc`, `JobackTm`, `JobackHf`, `JobackGf`, `JobackHvap`, `JobackHfus`, `JobackCp` | Joback estimates |
| `LydersenTc`, `LydersenPc`, `LydersenVc` | Lydersen estimates |
| `CgTb`, `CgTc`, `CgPc`, `CgVc`, `CgTm`, `CgOmega` | Constantinou-Gani estimates |
| `GroupSum` | Weighted sum of group contributions |

## Errors

The package has two sentinel errors: `ErrInvalidInput` and `ErrNoValue`. Use `errors.Is` to classify an error. Use `errors.As` with `*InvalidInputError` (fields `Name` and `Reason`) or `*NoValueError` (field `Reason`) to read the details. A function checks the arguments in signature order and returns the first invalid one.

## Accuracy

Go results can differ from Rust results in the last bits. They are not guaranteed to be bit-identical to Rust. The Go tests hold every result within the tolerance of its fixture row, with the same bounds as the Rust tests. These checks measure the equation evaluation on invented inputs. They do not measure the physical accuracy of the coefficients that you supply.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/chem-props
- https://github.com/ricemath/ricemath-chem-props/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
