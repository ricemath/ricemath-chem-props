# Pure Go chemprops

## Status

The pure Go package ports all 60 Rust free functions. All coefficients and group
contributions are caller inputs. No property data or contribution tables are embedded.
The fixture inputs are invented test inputs, not fluid data.

| Part | Scope | Status |
|---|---|---|
| 1 | Module, floating types, errors, compound keys, fixture helpers | done |
| 2 | Vapor pressure and group sums | done |
| 3 | DIPPR forms | done |
| 4 | NASA and Shomate polynomials | done |
| 5 | Density and transport estimates | done |
| 6 | Group-contribution estimates and coefficient loader | done |
| 7 | Corresponding-states vapor pressure and vaporization enthalpy | done |
| 8 | Guide, checked examples, and README link | done |

## Use

Module path: `github.com/ricemath/ricemath-chem-props-rust/go`.
The import name is `chemprops`. Use Go 1.24 or newer. The package uses the
standard library only, with no third-party modules, `require` entries, or `go.sum`.

The module is not published. Use a clone of this repository and a local `replace`
line in your application's `go.mod`, adjusting the relative path:

```gomod
module example.com/myapp

go 1.24

require github.com/ricemath/ricemath-chem-props-rust/go v0.0.0

replace github.com/ricemath/ricemath-chem-props-rust/go => ../ricemath-chem-props-rust/go
```

The `require` above belongs to the consuming application. Import the package with:

```go
import chemprops "github.com/ricemath/ricemath-chem-props-rust/go"
```

## API

The type set `Float` is `~float32 | ~float64`: functions accept `float32`, `float64`,
and named types with either underlying type. For example, `CgTc(float32(20))`
returns a `float32`; `CgTc(20.0)` returns a `float64`. Numerical functions return
`(T, error)`. `IsInchikey` returns `bool`, and `ParseRecord[T]` returns
`(*Record[T], error)` with a nil record for blank lines and comments.

Temperatures are K, pressures Pa, molar volumes m³/mol, enthalpies J/mol,
heat capacities and entropies J/(mol K), viscosities Pa s, conductivities W/(m K),
and molar masses g/mol. NASA ratios and acentric factors are dimensionless.
Chapman-Enskog collision diameter is in angstrom and well-depth temperature in K.
Antoine, DIPPR, and other caller-coefficient forms require consistent coefficient
units. Shomate enthalpy is in kJ/mol relative to 298.15 K. Watson preserves the
reference enthalpy units. Group sums use the supplied contribution units.
The Go source comments specify argument order, array sizes, domains, and units.

| Rust function | Go function | Result / units |
|---|---|---|
| `acentric_factor` | `AcentricFactor` | Acentric factor (unitless) |
| `ambrose_walton_pressure` | `AmbroseWaltonPressure` | Vapor pressure (Pa) (Ambrose-Walton) |
| `antoine_pressure` | `AntoinePressure` | Vapor pressure (coefficient pressure units) (Antoine) |
| `antoine_temperature` | `AntoineTemperature` | Saturation temperature (coefficient temperature units) (Antoine) |
| `cg_omega` | `CgOmega` | Acentric factor (unitless) (Constantinou-Gani-O'Connell) |
| `cg_pc` | `CgPc` | Critical pressure (Pa) (Constantinou-Gani) |
| `cg_tb` | `CgTb` | Normal boiling temperature (K) (Constantinou-Gani) |
| `cg_tc` | `CgTc` | Critical temperature (K) (Constantinou-Gani) |
| `cg_tm` | `CgTm` | Melting temperature (K) (Constantinou-Gani) |
| `cg_vc` | `CgVc` | Critical molar volume (m³/mol) (Constantinou-Gani) |
| `chapman_enskog_viscosity` | `ChapmanEnskogViscosity` | Gas viscosity (Pa s) (Chapman-Enskog/Neufeld) |
| `chen_enthalpy` | `ChenEnthalpy` | Enthalpy of vaporization (J/mol) (Chen) |
| `costald_volume` | `CostaldVolume` | Saturated liquid molar volume (m³/mol) (COSTALD) |
| `dippr_100` | `Dippr100` | Property (coefficient units) (DIPPR 100) |
| `dippr_101` | `Dippr101` | Property (coefficient units) (DIPPR 101) |
| `dippr_102` | `Dippr102` | Property (coefficient units) (DIPPR 102) |
| `dippr_104` | `Dippr104` | Property (coefficient units) (DIPPR 104) |
| `dippr_105` | `Dippr105` | Density (coefficient units) (DIPPR 105) |
| `dippr_106` | `Dippr106` | Property (coefficient units) (DIPPR 106) |
| `dippr_107` | `Dippr107` | Heat capacity (coefficient units) (DIPPR 107) |
| `eucken_conductivity` | `EuckenConductivity` | Gas thermal conductivity (W/(m K)) (Eucken) |
| `eucken_modified_conductivity` | `EuckenModifiedConductivity` | Gas thermal conductivity (W/(m K)) (Modified Eucken) |
| `group_sum` | `GroupSum` | Weighted contribution sum (contribution units) |
| `is_inchikey` | `IsInchikey` | Format match (unitless) |
| `joback_cp` | `JobackCp` | Ideal-gas heat capacity (J/(mol K)) (Joback) |
| `joback_gf` | `JobackGf` | Gibbs energy of formation (J/mol) (Joback) |
| `joback_hf` | `JobackHf` | Enthalpy of formation (J/mol) (Joback) |
| `joback_hfus` | `JobackHfus` | Enthalpy of fusion (J/mol) (Joback) |
| `joback_hvap` | `JobackHvap` | Enthalpy of vaporization (J/mol) (Joback) |
| `joback_pc` | `JobackPc` | Critical pressure (Pa) (Joback) |
| `joback_tb` | `JobackTb` | Normal boiling temperature (K) (Joback) |
| `joback_tc` | `JobackTc` | Critical temperature (K) (Joback) |
| `joback_tm` | `JobackTm` | Melting temperature (K) (Joback) |
| `joback_vc` | `JobackVc` | Critical molar volume (m³/mol) (Joback) |
| `joback_viscosity` | `JobackViscosity` | Liquid viscosity (Pa s) (Joback) |
| `lee_kesler_acentric` | `LeeKeslerAcentric` | Acentric factor (unitless) (Lee-Kesler) |
| `lee_kesler_pressure` | `LeeKeslerPressure` | Vapor pressure (Pa) (Lee-Kesler) |
| `letsou_stiel_viscosity` | `LetsouStielViscosity` | Liquid viscosity (Pa s) (Letsou-Stiel) |
| `lydersen_pc` | `LydersenPc` | Critical pressure (Pa) (Lydersen) |
| `lydersen_tc` | `LydersenTc` | Critical temperature (K) (Lydersen) |
| `lydersen_vc` | `LydersenVc` | Critical molar volume (m³/mol) (Lydersen) |
| `nasa7_cp_r` | `Nasa7CpR` | Heat capacity / R (unitless) (NASA 7-term) |
| `nasa7_h_rt` | `Nasa7HRt` | Enthalpy / (R T) (unitless) (NASA 7-term) |
| `nasa7_s_r` | `Nasa7SR` | Entropy / R (unitless) (NASA 7-term) |
| `nasa9_cp_r` | `Nasa9CpR` | Heat capacity / R (unitless) (NASA 9-term) |
| `nasa9_h_rt` | `Nasa9HRt` | Enthalpy / (R T) (unitless) (NASA 9-term) |
| `nasa9_s_r` | `Nasa9SR` | Entropy / R (unitless) (NASA 9-term) |
| `parse_record` | `ParseRecord` | Optional borrowed record (no numeric unit) |
| `pitzer_enthalpy` | `PitzerEnthalpy` | Enthalpy of vaporization (J/mol) (Pitzer) |
| `rackett_volume` | `RackettVolume` | Saturated liquid molar volume (m³/mol) (Rackett) |
| `rackett_volume_ref` | `RackettVolumeRef` | Saturated liquid molar volume (m³/mol) (Rackett) |
| `record_eval` | `RecordEval` | Property (selected form's units) |
| `riedel_enthalpy` | `RiedelEnthalpy` | Enthalpy of vaporization (J/mol) (Riedel) |
| `sato_riedel_conductivity` | `SatoRiedelConductivity` | Liquid thermal conductivity (W/(m K)) (Sato-Riedel) |
| `shomate_cp` | `ShomateCp` | Heat capacity (J/(mol K)) (Shomate) |
| `shomate_enthalpy` | `ShomateEnthalpy` | H − H(298.15 K) (kJ/mol) (Shomate) |
| `shomate_entropy` | `ShomateEntropy` | Entropy (J/(mol K)) (Shomate) |
| `wagner36_pressure` | `Wagner36Pressure` | Vapor pressure (Pa) (Wagner 3-6) |
| `wagner_pressure` | `WagnerPressure` | Vapor pressure (Pa) (Wagner 2.5-5) |
| `watson_enthalpy` | `WatsonEnthalpy` | Enthalpy of vaporization (reference enthalpy units) (Watson) |

| Rust type, variant, or member | Go name / representation |
|---|---|
| `Float` | `Float` type set |
| `Compound<'a>` | `Compound[T]`; owned strings, optional identifiers |
| `Compound::new` | `NewCompound[T]` |
| `Compound::name` | `Compound.Name` |
| `Compound::inchikey` | `Compound.Inchikey`, returns `(string, bool)` |
| `Compound::cid` | `Compound.Cid`, returns `(uint64, bool)` |
| `Error` | `error` interface |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError { Name, Reason }`, sentinel `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError { Reason }`, sentinel `ErrNoValue` |
| `Record<'a>` | `Record[T]`, with `Compound`, `Property`, `Form`, `Tmin`, `Tmax`, `Coefficients`, `Count` |
| `Form` | `Form`, with `String()` for the parser name |
| `Form::Antoine` | `FormAntoine` |
| `Form::Wagner25` | `FormWagner25` |
| `Form::Wagner36` | `FormWagner36` |
| `Form::Dippr100` | `FormDippr100` |
| `Form::Dippr101` | `FormDippr101` |
| `Form::Dippr102` | `FormDippr102` |
| `Form::Dippr104` | `FormDippr104` |
| `Form::Dippr105` | `FormDippr105` |
| `Form::Dippr106` | `FormDippr106` |
| `Form::Dippr107` | `FormDippr107` |
| `Form::Nasa7` | `FormNasa7` |
| `Form::Shomate` | `FormShomate` |

The Go-only `Version` constant is `"0.1.0"`. Rust's `INCHIKEY_LEN` (27) and
`GAS_CONSTANT` have no exported Go constants; the applicable methods use their
constants internally. `IsInchikey` checks uppercase ASCII syntax, not the check
digit. `NewCompound[T]` takes nil pointers for absent InChIKey and PubChem CID.
Compounds use names, InChIKeys, and PubChem CIDs, never CAS numbers.

The loader accepts eight semicolon-separated fields:
`name;inchikey;cid;property;form;tmin;tmax;coefficients`.
Coefficients are whitespace-separated. `RecordEval` checks the inclusive record
temperature bounds before evaluating the selected form. Go records own their text;
Rust records borrow it.

## Errors

The two sentinels are `ErrInvalidInput` and `ErrNoValue`. Use `errors.Is` to
classify an error, including one wrapped with `fmt.Errorf("context: %w", err)`.
Use `errors.As` with `var invalid *chemprops.InvalidInputError` to read `Name`
and `Reason`, or with `var missing *chemprops.NoValueError` to read `Reason`.
Both concrete types implement `error` through pointer receivers.

The texts match Rust `Display`:

- `invalid input {name}: {reason}` for `InvalidInputError`.
- `no value: {reason}` for `NoValueError`.

Arguments are checked in signature order; the first invalid argument is returned.
Invalid input includes nonfinite numbers, domain violations, mismatched slices,
and malformed record fields. Valid arguments can still produce `ErrNoValue`:
nonfinite output, nonzero output below the type's smallest normal magnitude, or
negative output where the method requires a nonnegative result. A computation that
underflows to zero in float64 returns zero. See the checked error example below.

## Results and bits

Go functions follow the computation steps of the Rust code. Transcendental functions
in Go's `math` package use algorithms different from Rust's `libm`. Go computes the
`float32` functions in `float64`, then rounds the final result to `float32`, as Rust
does. Go results can therefore differ from Rust results in the last bits: they are
not guaranteed to be bit-identical to Rust.

The Go tests hold every result within the tolerance of its fixture row, with the
same bounds as the Rust tests: `abs(result - oracle) <= k * epsilon * scale`.
Each row supplies `k` and `scale`; epsilon is `2^-52` for float64 and `2^-23` for
float32. A zero scale requires the exact oracle value. These checks measure equation
evaluation on invented inputs, not the physical accuracy of supplied coefficients.

Products that feed a sum are written `T(x*y) + z`, where `T` is the computation
type (`float64` internally). The explicit conversion rounds the product before
addition so no architecture fuses it into an FMA (fused multiply-add).

## Tests

Go replays `tests/fixtures/values.tsv` and `tests/fixtures/values_f32.tsv` with inputs
from `tests/fixtures/cases.tsv`; loader tests also replay `tests/fixtures/records.tsv`.
Fixtures come from `tools/oracle/gen_fixtures.py`. The repository gate verifies their
MANIFEST; Go tests do not regenerate or modify fixtures. Tests also check error
order, identities, endpoints, and float32 rounding.

From the repository root, run the complete declared gate:

```sh
nice -n 10 tools/gate.sh
```

Its final success line is `GATE GREEN`. Its Go steps use `GOTOOLCHAIN=local`,
`GOPROXY=off`, `GOWORK=off`, and an empty `GOFLAGS`. With the tools installed,
the following commands run from `go/` (the gate prints SKIPPED for missing tools):

```sh
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

Formatting commands must print nothing. `golangci-lint` uses `go/.golangci.yml`.
Without a C compiler, the gate runs tests without the race detector and with cgo
disabled. Cross builds include big-endian linux/s390x.

Run the five checked examples and guide tests directly from the root:

```sh
cd go && go test -race -run 'Example|Docs' -v ./...
```

`TestDocsGoHoldsTheExample` checks the marked code and output below.
`TestDocsGoNamesEveryFunction` checks all 60 names against the existing port map.
`TestDocsGoRejectsChangedOutput` checks that an edited output line is rejected
with its document line number. Each new test completes in under one minute.

## Example

These snippets are the marked bodies of `ExampleIsInchikey` and `Example_errors`
in `go/example_test.go`. Use imports `errors`, `fmt`, `math`, and `chemprops`
from the module path above. The key is invented. `IsInchikey` has no numerical
row in `values.tsv`; it uses the existing key replay input. The numeric examples
`ExampleCgTc`, `ExampleGroupSum`, and `ExampleNasa7CpR` use the first successful
row of each function in `values.tsv`, and print 10 significant digits.
The error example uses its first `antoine_pressure` error row (`InvalidInput:a`).

```go
fmt.Printf("valid key: %t\n", chemprops.IsInchikey("AAAAAAAAAAAAAA-BBBBBBBBBB-N"))
```

```go
_, err := chemprops.AntoinePressure(math.NaN(), 1500.0, -60.0, 200.0)
fmt.Printf("invalid input: %t\n", errors.Is(err, chemprops.ErrInvalidInput))
var invalid *chemprops.InvalidInputError
if errors.As(err, &invalid) {
	fmt.Printf("argument: %s; reason: %s\n", invalid.Name, invalid.Reason)
}
fmt.Printf("error: %v\n", err)
```

<!-- expected output of go/example_test.go -->

```text
valid key: true
invalid input: true
argument: a; reason: must be finite
error: invalid input a: must be finite
```
