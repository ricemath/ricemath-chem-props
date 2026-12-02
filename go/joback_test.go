package chemprops

import (
	"math"
	"testing"
)

// Given both fixture types, when all Joback methods run, then values and named errors match.
func TestJobackTbTmTcPcVcHfGfHvapHfusCpViscosityReplay(t *testing.T) {
	jobackReplay[float64](t)
	jobackReplay[float32](t)
}

func jobackReplay[T Float](t *testing.T) {
	funcs := []func(T) (T, error){JobackTb[T], JobackTm[T], JobackVc[T], JobackHf[T], JobackGf[T], JobackHvap[T], JobackHfus[T]}
	for i, key := range []string{"joback_tb", "joback_tm", "joback_vc", "joback_hf", "joback_gf", "joback_hvap", "joback_hfus"} {
		checkReplays(t, []portReplay[T]{{key, []int{9, 9, 9, 8, 8, 8, 8}[i], []int{3, 3, 3, 2, 2, 4, 2}[i], func(_ replayCase, _ T, x []T) ([]T, error) { return scalar(funcs[i](x[0])) }}})
	}
	n := 10
	if is32[T]() {
		n++
	}
	checkReplays(t, []portReplay[T]{
		{"joback_tc", 12, 7, func(_ replayCase, _ T, x []T) ([]T, error) { return scalar(JobackTc(x[0], x[1])) }},
		{"joback_pc", 10, 6, func(_ replayCase, _ T, x []T) ([]T, error) { return scalar(JobackPc(x[0], x[1])) }},
		{"joback_cp", 12, 6, func(c replayCase, temp T, _ []T) ([]T, error) {
			s := conv[T](c.get(t, "sums"))
			return scalar(JobackCp([4]T(s), temp))
		}},
		{"joback_viscosity", 15, n, func(c replayCase, temp T, _ []T) ([]T, error) {
			s := conv[T](c.get(t, "sums"))
			return scalar(JobackViscosity(conv[T](c.get(t, "mw"))[0], [2]T(s), temp))
		}},
	})
}

func TestJobackTcSecondPath(t *testing.T) {
	for _, s := range []float64{-0.1, 0, 0.125, 0.5, 1} {
		want := 345 / (0.584 + s*(0.965-s))
		y, e := JobackTc(345, s)
		require(t, e == nil && math.Abs(y-want) <= 8*epsilon[float64]()*math.Abs(want), s, y, e)
	}
}

func TestJobackHfGfDifferenceAndGroupSum(t *testing.T) {
	for _, s := range []float64{-100, 0, 50} {
		h, e := JobackHf(s)
		g, d := JobackGf(s)
		require(t, e == nil && d == nil && math.Abs((h-g)-14410) <= 1e-9*14410, h, g, e, d)
	}
	s, e := GroupSum([]float64{2, 3}, []float64{4, -0.5})
	a, d := JobackTb(s)
	b, f := JobackTb(6.5)
	require(t, e == nil && d == nil && f == nil && a == b, a, b, e, d, f)
}

func TestJobackCpChangesLinearlyWithSums(t *testing.T) {
	base := [4]float64{40, 0.1, 0.001, 0.000001}
	delta := [4]float64{2, 0.02, 0.0002, 0.0000002}
	shifted := base
	for i := range shifted {
		shifted[i] += delta[i]
	}
	for _, temp := range []float64{1, 250, 500} {
		want := delta[0] + float64(delta[1]*temp) + float64(delta[2]*temp*temp) + float64(delta[3]*temp*temp*temp)
		a, e := JobackCp(shifted, temp)
		b, d := JobackCp(base, temp)
		require(t, e == nil && d == nil && math.Abs((a-b)-want) <= 32*epsilon[float64]()*math.Abs(want), a, b, e, d)
	}
}

func TestJobackRoundedF64(t *testing.T) {
	f32 := []func(float32) (float32, error){JobackTb[float32], JobackTm[float32], JobackVc[float32], JobackHf[float32], JobackGf[float32], JobackHvap[float32], JobackHfus[float32]}
	f64 := []func(float64) (float64, error){JobackTb[float64], JobackTm[float64], JobackVc[float64], JobackHf[float64], JobackGf[float64], JobackHvap[float64], JobackHfus[float64]}
	for _, s := range []float32{0.125, 0.25, 0.375} {
		for i, f := range f32 {
			a, e := f(s)
			b, d := f64[i](float64(s))
			rounded(t, a, e, b, d)
		}
		a, e := JobackTc(float32(345), s)
		b, d := JobackTc(345, float64(s))
		rounded(t, a, e, b, d)
		a, e = JobackPc(float32(12), s)
		b, d = JobackPc(12, float64(s))
		rounded(t, a, e, b, d)
	}
	sums := [4]float32{40.1, 0.125, 0.001, 0.000001}
	visc := [2]float32{650.1, 1.25}
	for _, temp := range []float32{100.5, 300.25, 500} {
		a, e := JobackCp(sums, temp)
		b, d := JobackCp([4]float64{float64(sums[0]), float64(sums[1]), float64(sums[2]), float64(sums[3])}, float64(temp))
		rounded(t, a, e, b, d)
		a, e = JobackViscosity(80.5, visc, temp)
		b, d = JobackViscosity(80.5, [2]float64{float64(visc[0]), float64(visc[1])}, float64(temp))
		rounded(t, a, e, b, d)
	}
}

func TestJobackChecksFollowSignatureOrder(t *testing.T) {
	nan := math.NaN()
	_, e := JobackTc(0, nan)
	requireInput(t, e, "tb")
	_, e = JobackPc(0, nan)
	requireInput(t, e, "atoms")
	_, e = JobackCp([4]float64{nan, nan, nan, nan}, 0)
	requireInput(t, e, "sums")
	_, e = JobackViscosity(0, [2]float64{nan, nan}, 0)
	requireInput(t, e, "mw")
	_, e = JobackViscosity(80, [2]float64{nan, nan}, 0)
	requireInput(t, e, "sums")
	_, e = JobackViscosity(80, [2]float64{}, 0)
	requireInput(t, e, "t")
}
