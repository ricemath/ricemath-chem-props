package chemprops

import (
	"math"
	"testing"
)

// Given generated rows, when all polynomials run, then oracle bounds and named errors match.
func TestNasa7CpRNasa7HRtNasa7SRNasa9CpRNasa9HRtNasa9SRShomateReplay(t *testing.T) {
	nasaReplay[float64](t)
	nasaReplay[float32](t)
}

func nasaReplay[T Float](t *testing.T) {
	for i, f := range []func([7]T, T) (T, error){Nasa7CpR[T], Nasa7HRt[T], Nasa7SR[T]} {
		checkReplays(t, []portReplay[T]{{[]string{"nasa7_cp_r", "nasa7_h_rt", "nasa7_s_r"}[i], 18, 6, func(c replayCase, at T, _ []T) ([]T, error) { return scalar(f([7]T(conv[T](c.get(t, "a"))), at)) }}})
	}
	for i, f := range []func([9]T, T) (T, error){Nasa9CpR[T], Nasa9HRt[T], Nasa9SR[T]} {
		checkReplays(t, []portReplay[T]{{[]string{"nasa9_cp_r", "nasa9_h_rt", "nasa9_s_r"}[i], 13, 6, func(c replayCase, at T, _ []T) ([]T, error) { return scalar(f([9]T(conv[T](c.get(t, "a"))), at)) }}})
	}
	for i, f := range []func([8]T, T) (T, error){ShomateCp[T], ShomateEnthalpy[T], ShomateEntropy[T]} {
		checkReplays(t, []portReplay[T]{{[]string{"shomate_cp", "shomate_enthalpy", "shomate_entropy"}[i], 13, 6, func(c replayCase, at T, _ []T) ([]T, error) { return scalar(f([8]T(conv[T](c.get(t, "c"))), at)) }}})
	}
}

func nasaEvaluators[T Float]() []func(T) (T, error) {
	a7 := [7]T{2.5, 0.002, -3e-7, 4e-11, -2e-15, 17, -3}
	a9 := [9]T{125, -0.3, 2.5, 0.002, -3e-7, 4e-11, -2e-15, 17, -3}
	c := [8]T{21, 3, -0.5, 0.2, 0.1, -7, 4, 2}
	return []func(T) (T, error){
		func(at T) (T, error) { return Nasa7CpR(a7, at) }, func(at T) (T, error) { return Nasa7HRt(a7, at) }, func(at T) (T, error) { return Nasa7SR(a7, at) },
		func(at T) (T, error) { return Nasa9CpR(a9, at) }, func(at T) (T, error) { return Nasa9HRt(a9, at) }, func(at T) (T, error) { return Nasa9SR(a9, at) },
		func(at T) (T, error) { return ShomateCp(c, at) }, func(at T) (T, error) { return ShomateEnthalpy(c, at) }, func(at T) (T, error) { return ShomateEntropy(c, at) },
	}
}

// Given invented coefficients, when h and s are differentiated, then they reproduce cp.
func TestNasaThermodynamicDerivatives(t *testing.T) {
	fs := nasaEvaluators[float64]()
	for _, at := range []float64{250, 700, 1800} {
		for i := range 3 {
			cp, e := fs[3*i](at)
			require(t, e == nil, e)
			for j := 1; j <= 2; j++ {
				eval := func(x float64) float64 {
					y, err := fs[3*i+j](x)
					require(t, err == nil, err)
					if j == 1 && i < 2 {
						y *= x
					}
					return y
				}
				got := (eval(at+1e-3) - eval(at-1e-3)) / 2e-3
				want := cp / at
				if j == 1 {
					want = cp
					if i == 2 {
						got *= 1000
					}
				}
				require(t, math.Abs(got-want) <= 1e-7*math.Abs(want), i, j, at, got, want)
			}
		}
	}
}

// Given constant cp, when enthalpy runs, then t*h/(R*t) equals cp/R*t plus its constant.
func TestNasaConstantHeatCapacity(t *testing.T) {
	for _, at := range []float64{1, 300, 2000} {
		h, e := Nasa7HRt([7]float64{3, 0, 0, 0, 0, -12, 7}, at)
		require(t, e == nil && math.Abs(at*h-(3*at-12)) < 1e-10, h, e)
	}
}

// Given promoted float32 inputs, when evaluated, then narrowing float64 gives identical bits.
func TestNasaRoundedF64(t *testing.T) {
	for _, at := range []float32{250.25, 700.5, 1800.75} {
		for i, f := range nasaEvaluators[float32]() {
			// Widen the rounded coefficients, rather than their original decimal literals.
			a7 := [7]float32{2.5, 0.002, -3e-7, 4e-11, -2e-15, 17, -3}
			a9 := [9]float32{125, -0.3, 2.5, 0.002, -3e-7, 4e-11, -2e-15, 17, -3}
			c := [8]float32{21, 3, -0.5, 0.2, 0.1, -7, 4, 2}
			var b7 [7]float64
			var b9 [9]float64
			var bc [8]float64
			for k, v := range a7 {
				b7[k] = float64(v)
			}
			for k, v := range a9 {
				b9[k] = float64(v)
			}
			for k, v := range c {
				bc[k] = float64(v)
			}
			var b float64
			var d error
			if i < 3 {
				b, d = []func([7]float64, float64) (float64, error){Nasa7CpR[float64], Nasa7HRt[float64], Nasa7SR[float64]}[i](b7, float64(at))
			} else if i < 6 {
				b, d = []func([9]float64, float64) (float64, error){Nasa9CpR[float64], Nasa9HRt[float64], Nasa9SR[float64]}[i-3](b9, float64(at))
			} else {
				b, d = []func([8]float64, float64) (float64, error){ShomateCp[float64], ShomateEnthalpy[float64], ShomateEntropy[float64]}[i-6](bc, float64(at))
			}
			a, e := f(at)
			rounded(t, a, e, b, d)
		}
	}
}

// Given invalid arrays and temperature, when checked, then every array entry precedes t.
func TestNasa7CpRInputCheckOrder(t *testing.T) {
	for _, f := range []func([7]float64, float64) (float64, error){Nasa7CpR[float64], Nasa7HRt[float64], Nasa7SR[float64]} {
		nasaCheckInputs(t, 7, "a", func(a []float64, at float64) (float64, error) { return f([7]float64(a), at) })
	}
	for _, f := range []func([9]float64, float64) (float64, error){Nasa9CpR[float64], Nasa9HRt[float64], Nasa9SR[float64]} {
		nasaCheckInputs(t, 9, "a", func(a []float64, at float64) (float64, error) { return f([9]float64(a), at) })
	}
	for _, f := range []func([8]float64, float64) (float64, error){ShomateCp[float64], ShomateEnthalpy[float64], ShomateEntropy[float64]} {
		nasaCheckInputs(t, 8, "c", func(a []float64, at float64) (float64, error) { return f([8]float64(a), at) })
	}
}

func nasaCheckInputs(t *testing.T, n int, name string, f func([]float64, float64) (float64, error)) {
	t.Helper()
	a := make([]float64, n)
	for i := range a {
		for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			a[i] = bad
			_, e := f(a, 0)
			requireInput(t, e, name)
		}
		a[i] = 0
	}
	for _, at := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		_, e := f(a, at)
		requireInput(t, e, "t")
	}
}
