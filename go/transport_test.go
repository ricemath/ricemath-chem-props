package chemprops

import (
	"math"
	"testing"
)

// Given both fixture types, when transport methods run, then values and named errors match.
func TestChapmanEnskogViscosityEuckenConductivityEuckenModifiedConductivityLetsouStielViscositySatoRiedelReplay(t *testing.T) {
	transportReplay[float64](t)
	transportReplay[float32](t)
}

func transportReplay[T Float](t *testing.T) {
	field := func(c replayCase, n string) T { return T(c.get(t, n)[0]) }
	checkReplays(t, []portReplay[T]{
		{"letsou_stiel_viscosity", 27, 18, func(c replayCase, at T, _ []T) ([]T, error) {
			return scalar(LetsouStielViscosity(field(c, "tc"), field(c, "pc"), field(c, "omega"), field(c, "mw"), at))
		}},
		{"chapman_enskog_viscosity", 25, 16, func(c replayCase, at T, _ []T) ([]T, error) {
			return scalar(ChapmanEnskogViscosity(field(c, "mw"), field(c, "sigma"), field(c, "eps_k"), at))
		}},
		{"sato_riedel_conductivity", 23, 18, func(c replayCase, at T, _ []T) ([]T, error) {
			return scalar(SatoRiedelConductivity(field(c, "tc"), field(c, "tb"), field(c, "mw"), at))
		}},
		{"eucken_conductivity", 17, 12, func(c replayCase, _ T, x []T) ([]T, error) {
			return scalar(EuckenConductivity(field(c, "mw"), x[0], x[1]))
		}},
		{"eucken_modified_conductivity", 17, 12, func(c replayCase, _ T, x []T) ([]T, error) {
			return scalar(EuckenModifiedConductivity(field(c, "mw"), x[0], x[1]))
		}},
	})
}

// Given invented inputs, when mass or viscosity scales, then transport follows its scale law.
func TestTransportScalingAndSatoBoilingPoint(t *testing.T) {
	transportProperties[float64](t)
	transportProperties[float32](t)
}

func transportProperties[T Float](t *testing.T) {
	for _, at := range []T{20, 310, 9000} {
		a, e := ChapmanEnskogViscosity(T(31), T(4.2), T(83), at)
		b, d := ChapmanEnskogViscosity(T(124), T(4.2), T(83), at)
		require(t, e == nil && d == nil && math.Abs(float64(b-2*a)) <= 2*float64(epsilon[T]()*b), a, b, e, d)
	}
	for _, eta := range []T{1e-6, 3e-5, 2e-4} {
		for _, f := range []func(T, T, T) (T, error){EuckenConductivity[T], EuckenModifiedConductivity[T]} {
			a, e := f(31, 24, eta)
			b, d := f(31, 24, 2*eta)
			require(t, e == nil && d == nil && b == 2*a, a, b, e, d)
		}
	}
	for _, tb := range []T{1, 390, 599.999} {
		a, e := SatoRiedelConductivity(T(600), tb, T(81), tb)
		want := 1.11 / math.Sqrt(81)
		require(t, e == nil && math.Abs(float64(a)-want) <= 4*float64(epsilon[T]())*want, a, e)
	}
}

func transportEvaluators[T Float]() []func(T) (T, error) {
	tc, pc, omega, mw, sigma, eps, tb, cv, eta := T(600), T(4.3e6), T(float32(0.31)), T(81), T(float32(4.2)), T(83), T(390), T(24), T(float32(3e-5))
	return []func(T) (T, error){
		func(at T) (T, error) { return LetsouStielViscosity(tc, pc, omega, mw, at) },
		func(at T) (T, error) { return ChapmanEnskogViscosity(mw, sigma, eps, at) },
		func(at T) (T, error) { return SatoRiedelConductivity(tc, tb, mw, at) },
		func(_ T) (T, error) { return EuckenConductivity(mw, cv, eta) },
		func(_ T) (T, error) { return EuckenModifiedConductivity(mw, cv, eta) },
	}
}

// Given exactly promoted inputs, when float32 runs, then its bits equal narrowed float64.
func TestTransportRoundedF64(t *testing.T) {
	for _, at := range []float32{450, 510.5, 599.99} {
		for i, f := range transportEvaluators[float32]() {
			a, e := f(at)
			b, d := transportEvaluators[float64]()[i](float64(at))
			rounded(t, a, e, b, d)
		}
	}
}

// Given multiple invalid arguments, when checked, then signature order determines the named error.
func TestTransportInputCheckOrder(t *testing.T) {
	tests := []struct {
		name string
		f    func() (float64, error)
	}{
		{"tc", func() (float64, error) { return LetsouStielViscosity(0., 0, math.NaN(), 0, 0) }},
		{"pc", func() (float64, error) { return LetsouStielViscosity(600., 0, math.NaN(), 0, 0) }},
		{"omega", func() (float64, error) { return LetsouStielViscosity(600., 4e6, math.NaN(), 0, 0) }},
		{"mw", func() (float64, error) { return LetsouStielViscosity(600., 4e6, 0.31, 0, 0) }},
		{"t", func() (float64, error) { return LetsouStielViscosity(600., 4e6, 0.31, 81, 0) }},
		{"mw", func() (float64, error) { return ChapmanEnskogViscosity(0., 0, 0, 0) }},
		{"sigma", func() (float64, error) { return ChapmanEnskogViscosity(31., 0, 0, 0) }},
		{"eps_k", func() (float64, error) { return ChapmanEnskogViscosity(31., 4.2, 0, 0) }},
		{"t", func() (float64, error) { return ChapmanEnskogViscosity(31., 4.2, 83, 0) }},
		{"tb", func() (float64, error) { return SatoRiedelConductivity(600., 600, 0, 0) }},
		{"mw", func() (float64, error) { return SatoRiedelConductivity(600., 390, 0, 601) }},
		{"t", func() (float64, error) { return SatoRiedelConductivity(600., 390, 81, 601) }},
	}
	for _, tc := range tests {
		_, e := tc.f()
		requireInput(t, e, tc.name)
	}
	for _, f := range []func(float64, float64, float64) (float64, error){EuckenConductivity[float64], EuckenModifiedConductivity[float64]} {
		for i, args := range [][3]float64{{0, 0, 0}, {31, 0, 0}, {31, 24, 0}} {
			_, e := f(args[0], args[1], args[2])
			requireInput(t, e, []string{"mw", "cv", "eta"}[i])
		}
	}
}
