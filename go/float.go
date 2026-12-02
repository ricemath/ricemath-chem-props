package chemprops

import "math"

// Conversions round ties to even (including float32) or widen exactly, matching
// the Rust Float trait bits. No transcendental wrappers belong to that trait.
// Later correlations use math's float64 algorithms: Sqrt is correctly rounded;
// Exp, Log, Log10, Pow, Cbrt, Sinh and Cosh need not match libm bit for bit.
// Float32 inputs widen before those algorithms and round only at the result;
// agreement with Rust is checked with the unchanged fixture bounds.
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return T(0x1p-23)
	}
	return T(0x1p-52)
}

func mantissaDigits[T Float]() int {
	if is32[T]() {
		return 24
	}
	return 53
}

func minPositive[T Float]() float64 {
	if is32[T]() {
		return 0x1p-126
	}
	return 0x1p-1022
}

func fromF64[T Float](v float64) T { return T(v) }
func toF64[T Float](v T) float64   { return float64(v) }
func isFinite[T Float](v T) bool   { return !math.IsNaN(float64(v)) && !math.IsInf(float64(v), 0) }
