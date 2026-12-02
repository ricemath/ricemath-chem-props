package chemprops

import "math"

// Conversions match Rust bits: ties-to-even narrowing and exact widening.
// Math Sqrt is correctly rounded. Exp, Log, Log10, Pow, Cbrt, Sinh and Cosh
// use other float64 algorithms than libm; float32 widens before computation
// and rounds afterward. Fixture bounds, rather than identical bits, apply.
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func epsilon[T Float]() T { return fromF64[T](math.Ldexp(1, 1-mantissaDigits[T]())) }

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
