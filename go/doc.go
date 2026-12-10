// Package chemprops provides pure-component property correlations and estimation
// methods. It ports the Rust crate ricemath-chem-props of the same repository.
//
// The package uses the Go standard library only. It needs no cgo and no other
// module. All coefficients and group contributions are caller inputs. The
// package embeds no property data.
//
// # What it calculates
//
// The package holds vapor pressure forms (Antoine, Wagner, Lee-Kesler,
// Ambrose-Walton), DIPPR equation forms, NASA 7-term and 9-term and Shomate
// polynomials, liquid volume (Rackett, COSTALD), transport properties
// (Chapman-Enskog, Letsou-Stiel, Sato-Riedel, Eucken), enthalpy of vaporization
// (Watson, Pitzer, Riedel, Chen), and the group-contribution methods of Joback,
// Lydersen and Constantinou-Gani. [GroupSum] adds group contributions. [ParseRecord]
// and [RecordEval] read and evaluate a coefficient record.
//
// Units are K, Pa, m^3/mol, J/mol, J/(mol K), Pa s, W/(m K), and g/mol for molar
// mass. A correlation with caller coefficients uses the units of those coefficients.
//
// # Types
//
// [Float] is the type set ~float32 | ~float64. A function accepts float32,
// float64 and named types with those underlying types. The result has the type of
// the arguments. A float32 function computes in float64 and rounds the final result.
//
// # Errors
//
// A numerical function returns (T, error). The error is [*InvalidInputError]
// (match with [ErrInvalidInput]) or [*NoValueError] (match with [ErrNoValue]).
// Use [errors.Is] to classify an error and [errors.As] to read its fields.
// The function checks the arguments in signature order and returns the first
// invalid one.
//
// # Examples
//
// See the examples in the documentation of this package: [ExampleIsInchikey]
// and Example_errors in the file example_test.go.
package chemprops
