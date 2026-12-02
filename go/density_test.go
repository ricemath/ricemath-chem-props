package chemprops

import (
	"math"
	"testing"
)

// Given density fixtures, when replayed, then both output types obey the oracle bounds.
func TestCostaldVolumeRackettVolume(t *testing.T) {
	densityReplay[float64](t)
	densityReplay[float32](t)
	densityProperties[float64](t)
	densityProperties[float32](t)
}

func densityReplay[T Float](t *testing.T) {
	field := func(c replayCase, n string) T { return T(c.get(t, n)[0]) }
	checkReplays(t, []portReplay[T]{
		{"rackett_volume", 25, 17, func(c replayCase, at T, _ []T) ([]T, error) {
			y, e := RackettVolume(field(c, "tc"), field(c, "pc"), field(c, "zra"), at)
			return []T{y}, e
		}},
		{"rackett_volume_ref", 29, 22, func(c replayCase, at T, _ []T) ([]T, error) {
			y, e := RackettVolumeRef(field(c, "tc"), field(c, "zra"), field(c, "t_ref"), field(c, "v_ref"), at)
			return []T{y}, e
		}},
		{"costald_volume", 26, 17, func(c replayCase, at T, _ []T) ([]T, error) {
			y, e := CostaldVolume(field(c, "tc"), field(c, "v_star"), field(c, "omega"), at)
			return []T{y}, e
		}},
	})
}

// Given reference and range endpoints, when evaluated, then volumes rise and only valid ranges pass.
func densityProperties[T Float](t *testing.T) {
	tc, pc, z, tr := T(640), T(3.2e6), T(0.27), T(320)
	vr, e := RackettVolume(tc, pc, z, tr)
	require(t, !(e != nil), e)
	last, ref := T(0), T(0)
	for _, at := range []T{80, 160, 320, 480, 639, 640} {
		a, e := RackettVolume(tc, pc, z, at)
		b, d := RackettVolumeRef(tc, z, tr, vr, at)
		require(t, !(e != nil || d != nil || a <= last || b <= ref || math.Abs(float64(a)-float64(b)) > 16*float64(epsilon[T]())*float64(a)), a, b, e, d)
		last, ref = a, b
	}
	a, e := RackettVolumeRef(tc, z, tr, vr, tr)
	require(t, !(e != nil || a != vr), a, e)
	for _, at := range []T{160, 608} {
		_, e := CostaldVolume(tc, T(0.00021), T(0.18), at)
		require(t, e == nil, e)
	}
	for _, at := range []T{128, 620.8} {
		_, e := CostaldVolume(tc, T(0.00021), T(0.18), at)
		require(t, !(!errorMatches("InvalidInput:t", e)), e)
	}
}

// Given multiple invalid inputs, when checked, then the first argument is reported.
func TestDensityCheckOrderAndRounding(t *testing.T) {
	tests := []func() (float64, error){
		func() (float64, error) { return RackettVolume(0., 0, 0, 0) }, func() (float64, error) { return RackettVolume(640., 0, 0, 0) }, func() (float64, error) { return RackettVolume(640., 3.2e6, 0, 0) }, func() (float64, error) { return RackettVolume(640., 3.2e6, 0.27, 641) },
		func() (float64, error) { return RackettVolumeRef(0., 0, 0, 0, 0) }, func() (float64, error) { return RackettVolumeRef(640., 0, 0, 0, 0) }, func() (float64, error) { return RackettVolumeRef(640., 0.27, 641, 0, 0) }, func() (float64, error) { return RackettVolumeRef(640., 0.27, 320, 0, 0) }, func() (float64, error) { return RackettVolumeRef(640., 0.27, 320, 0.00008, 641) },
		func() (float64, error) { return CostaldVolume(0., 0, math.NaN(), 0) }, func() (float64, error) { return CostaldVolume(640., 0, math.NaN(), 0) }, func() (float64, error) { return CostaldVolume(640., 0.00021, math.NaN(), 0) }, func() (float64, error) { return CostaldVolume(640., 0.00021, 0.18, 0) },
	}
	for i, f := range tests {
		_, e := f()
		require(t, errorMatches("InvalidInput:"+[]string{"tc", "pc", "zra", "t", "tc", "zra", "t_ref", "v_ref", "t", "tc", "v_star", "omega", "t"}[i], e), i, e)
	}

	_, e := RackettVolumeRef(640., 0.27, 640, 0.00008, 640)
	require(t, e == nil, e)
	for _, at := range []float32{160, 320, 608} {
		x := []float32{640, 3.2e6, 0.27, 320, 0.00008, 0.00021, 0.18}
		d := conv[float64]([]float64{float64(x[0]), float64(x[1]), float64(x[2]), float64(x[3]), float64(x[4]), float64(x[5]), float64(x[6])})
		a, e := RackettVolume(x[0], x[1], x[2], at)
		b, f := RackettVolume(d[0], d[1], d[2], float64(at))
		rounded(t, a, e, b, f)
		a, e = RackettVolumeRef(x[0], x[2], x[3], x[4], at)
		b, f = RackettVolumeRef(d[0], d[2], d[3], d[4], float64(at))
		rounded(t, a, e, b, f)
		a, e = CostaldVolume(x[0], x[5], x[6], at)
		b, f = CostaldVolume(d[0], d[5], d[6], float64(at))
		rounded(t, a, e, b, f)
	}
}
