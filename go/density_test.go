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
	for i, key := range []string{"rackett_volume", "rackett_volume_ref", "costald_volume"} {
		r := replay[T](t, key, func(c replayCase, at T, _ []T) ([]T, error) {
			v := func(n string) T { return T(c.get(t, n)[0]) }
			var y T
			var e error
			switch i {
			case 0:
				y, e = RackettVolume(v("tc"), v("pc"), v("zra"), at)
			case 1:
				y, e = RackettVolumeRef(v("tc"), v("zra"), v("t_ref"), v("v_ref"), at)
			case 2:
				y, e = CostaldVolume(v("tc"), v("v_star"), v("omega"), at)
			}
			return []T{y}, e
		})
		if r.rows != []int{25, 29, 26}[i] || r.errorRows != []int{17, 22, 17}[i] {
			t.Fatal(r)
		}
		t.Logf("%s %s: %+v", fileOf[T](), key, r)
	}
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
		require(t, !(_, e := CostaldVolume(tc, T(0.00021), T(0.18), at); e != nil), e)
	}
	for _, at := range []T{128, 620.8} {
		_, e := CostaldVolume(tc, T(0.00021), T(0.18), at)
		require(t, !(!errorMatches("InvalidInput:t", e)), e)
	}
}

// Given multiple invalid inputs, when checked, then the first argument is reported.
func TestDensityCheckOrderAndRounding(t *testing.T) {
	for _, r := range []struct {
		name string
		args []float64
		f    func([]float64) (float64, error)
	}{
		{"tc", []float64{0, 0, 0, 0}, func(x []float64) (float64, error) { return RackettVolume(x[0], x[1], x[2], x[3]) }},
		{"pc", []float64{640, 0, 0, 0}, func(x []float64) (float64, error) { return RackettVolume(x[0], x[1], x[2], x[3]) }},
		{"zra", []float64{640, 3.2e6, 0, 0}, func(x []float64) (float64, error) { return RackettVolume(x[0], x[1], x[2], x[3]) }},
		{"t_ref", nil, func([]float64) (float64, error) { return RackettVolumeRef(640., 0.27, 641, 0, 0) }},
		{"v_ref", nil, func([]float64) (float64, error) { return RackettVolumeRef(640., 0.27, 320, 0, 0) }},
		{"omega", nil, func([]float64) (float64, error) { return CostaldVolume(640., 0.00021, math.NaN(), 0) }},
	} {
		_, e := r.f(r.args)
		require(t, !(!errorMatches("InvalidInput:"+r.name, e)), r.name, e)
	}
	require(t, !(_, e := RackettVolumeRef(640., 0.27, 640, 0.00008, 640); e != nil), e)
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
