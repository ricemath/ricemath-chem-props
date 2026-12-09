// Package chemprops provides pure-component property correlations and estimation
// methods. It ports this repository's Rust crate ricemath-chem-props using only
// the Go standard library. Coefficients and group contributions are caller inputs.
// Units are K, Pa, m^3/mol, J/mol, J/(mol K), Pa s, W/(m K), and g/mol for molar
// mass; correlations with caller coefficients use the units of those coefficients.
package chemprops

// Version is the library version shared with the Rust crate.
const Version = "0.1.1"

// Float accepts both floating-point types and types defined from them.
type Float interface{ ~float32 | ~float64 }
