package chemprops

import (
	"math"
	"testing"
)

// Given both fixture types, when pressure and acentric methods run, then values and named errors match.
func TestLeeKeslerPressureAmbroseWaltonPressureAcentricFactorLeeKeslerAcentricReplay(t *testing.T) {
	vaporCSReplay[float64](t)
	vaporCSReplay[float32](t)
}

func vaporCSReplay[T Float](t *testing.T) {
	field := func(c replayCase, n string) T { return T(c.get(t, n)[0]) }
	errors := 15
	if is32[T]() {
		errors = 17
	}
	checkReplays(t, []portReplay[T]{
		{"lee_kesler_pressure", 33, errors, func(c replayCase, at T, _ []T) ([]T, error) {
			return scalar(LeeKeslerPressure(field(c, "tc"), field(c, "pc"), field(c, "omega"), at))
		}},
		{"ambrose_walton_pressure", 33, errors, func(c replayCase, at T, _ []T) ([]T, error) {
			return scalar(AmbroseWaltonPressure(field(c, "tc"), field(c, "pc"), field(c, "omega"), at))
		}},
		{"acentric_factor", 14, 8, func(c replayCase, _ T, x []T) ([]T, error) {
			return scalar(AcentricFactor(field(c, "pc"), x[0]))
		}},
		{"lee_kesler_acentric", 22, 14, func(c replayCase, _ T, x []T) ([]T, error) {
			return scalar(LeeKeslerAcentric(field(c, "tc"), field(c, "pc"), x[0]))
		}},
	})
}

// Given invented inputs, when temperature rises, then both pressures rise and Ambrose-Walton reaches pc.
func TestLeeKeslerPressureAmbroseWaltonPressureProperties(t *testing.T) {
	vaporCSProperties[float64](t)
	vaporCSProperties[float32](t)
}

func vaporCSProperties[T Float](t *testing.T) {
	for _, omega := range []T{-0.2, 0, 0.35, 1, 1.5} {
		p, e := AmbroseWaltonPressure(T(560), T(4.5e6), omega, T(560))
		require(t, e == nil && p == T(4.5e6), p, e)
		for _, f := range []func(T, T, T, T) (T, error){LeeKeslerPressure[T], AmbroseWaltonPressure[T]} {
			last := T(0)
			for _, at := range []T{200, 300, 400, 500, 559, 560} {
				p, e := f(560, 4.5e6, omega, at)
				require(t, e == nil && p > last, omega, at, p, e)
				last = p
			}
		}
	}
}

// Given a boiling point, when estimated omega is used, then pressure returns one atmosphere.
func TestLeeKeslerAcentricRoundTripAndAcentricFactorZero(t *testing.T) {
	for _, tb := range []float64{300, 370, 450} {
		w, e := LeeKeslerAcentric(560., 4.5e6, tb)
		p, d := LeeKeslerPressure(560., 4.5e6, w, tb)
		require(t, e == nil && d == nil && math.Abs(p-101325) <= 1e-12*101325, p, e, d)
	}
	w, e := AcentricFactor(4.5e6, 4.5e6/10.)
	require(t, e == nil && math.Abs(w) <= 4*float64(epsilon[float64]()), w, e)
	v, e := AcentricFactor(float32(4.5e6), float32(4.5e6)/10)
	require(t, e == nil && math.Abs(float64(v)) <= 4*float64(epsilon[float32]()), v, e)
}

// Given float32 inputs, when widened, then all four results equal rounded float64 results.
func TestLeeKeslerPressureAmbroseWaltonPressureAcentricFactorLeeKeslerAcentricRounding(t *testing.T) {
	for _, at := range []float32{250, 370.25, 555.5} {
		tc, pc, w := float32(560), float32(4.5e6), float32(0.35)
		for i, f := range []func(float32, float32, float32, float32) (float32, error){LeeKeslerPressure[float32], AmbroseWaltonPressure[float32]} {
			a, e := f(tc, pc, w, at)
			b, d := []func(float64, float64, float64, float64) (float64, error){LeeKeslerPressure[float64], AmbroseWaltonPressure[float64]}[i](float64(tc), float64(pc), float64(w), float64(at))
			rounded(t, a, e, b, d)
		}
		a, e := LeeKeslerAcentric(tc, pc, at)
		b, d := LeeKeslerAcentric(float64(tc), float64(pc), float64(at))
		rounded(t, a, e, b, d)
		a, e = AcentricFactor(pc, at)
		b, d = AcentricFactor(float64(pc), float64(at))
		rounded(t, a, e, b, d)
	}
}

// Given several invalid inputs, when checked, then errors.As identifies the first argument in Rust order.
func TestLeeKeslerPressureAmbroseWaltonPressureInputChecks(t *testing.T) {
	nan := math.NaN()
	for _, f := range []func(float64, float64, float64, float64) (float64, error){LeeKeslerPressure[float64], AmbroseWaltonPressure[float64]} {
		for i, a := range [][4]float64{{0, nan, nan, nan}, {560, -1, nan, nan}, {560, 4.5e6, nan, 0}, {560, 4.5e6, 0.3, 0}, {560, 4.5e6, 0.3, 560.5}} {
			_, e := f(a[0], a[1], a[2], a[3])
			requireInput(t, e, []string{"tc", "pc", "omega", "t", "t"}[i])
		}
	}
	for i, a := range [][2]float64{{0, nan}, {4.5e6, 0}} {
		_, e := AcentricFactor(a[0], a[1])
		requireInput(t, e, []string{"pc", "psat"}[i])
	}
	for i, a := range [][3]float64{{nan, nan, nan}, {560, 0, nan}, {560, 4.5e6, -1}, {560, 4.5e6, 560}} {
		_, e := LeeKeslerAcentric(a[0], a[1], a[2])
		requireInput(t, e, []string{"tc", "pc", "tb", "tb"}[i])
	}
}
