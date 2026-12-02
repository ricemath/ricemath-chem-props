package chemprops

import "math"

// RackettVolume returns (R*tc/pc)*zra^(1+((tc-t)/tc)^(2/7)) in m^3/mol; temperatures are K and pc is Pa.
// InvalidInputError names the first nonpositive or nonfinite input, or t above tc. NoValueError rejects negative or unrepresentable results.
func RackettVolume[T Float](tc T, pc T, zra T, t T) (T, error) {
	a, b, c, d := float64(tc), float64(pc), float64(zra), float64(t)
	if e := densityChecks([]string{"tc", "pc", "zra"}, []float64{a, b, c}); e != nil {
		return 0, e
	}
	if e := checkLimit("t", d, a); e != nil {
		return 0, e
	}
	return checkedValue[T](((8.31446261815324*a)/b)*math.Pow(c, 1+math.Pow((a-d)/a, 2.0/7.0)), true)
}

// RackettVolumeRef returns vRef*zra^(w^(2/7)-wr^(2/7)), w=(tc-t)/tc and wr=(tc-tRef)/tc, in m^3/mol; temperatures are K.
// InvalidInputError names the first nonpositive or nonfinite input, checking tRef<=tc before vRef, then t<=tc. NoValueError rejects negative or unrepresentable results.
func RackettVolumeRef[T Float](tc T, zra T, tRef T, vRef T, t T) (T, error) {
	a, b, c, d, at := float64(tc), float64(zra), float64(tRef), float64(vRef), float64(t)
	if e := densityChecks([]string{"tc", "zra"}, []float64{a, b}); e != nil {
		return 0, e
	}
	if e := checkLimit("t_ref", c, a); e != nil {
		return 0, e
	}
	if e := checkArgument("v_ref", d, true); e != nil {
		return 0, e
	}
	if e := checkLimit("t", at, a); e != nil {
		return 0, e
	}
	return checkedValue[T](d*math.Pow(b, math.Pow((a-at)/a, 2.0/7.0)-math.Pow((a-c)/a, 2.0/7.0)), true)
}

// CostaldVolume returns (vStar*v0)*(1-omega*vd) in m^3/mol, with v0 and vd the COSTALD reduced-volume polynomials; temperatures are K.
// InvalidInputError names the first invalid input: all positive and finite except finite omega, then t<=tc and t/tc in [0.25,0.95]. NoValueError rejects negative or unrepresentable results.
func CostaldVolume[T Float](tc T, vStar T, omega T, t T) (T, error) {
	a, b, o, at := float64(tc), float64(vStar), float64(omega), float64(t)
	if e := densityChecks([]string{"tc", "v_star"}, []float64{a, b}); e != nil {
		return 0, e
	}
	if e := checkArgument("omega", o, false); e != nil {
		return 0, e
	}
	if e := checkLimit("t", at, a); e != nil {
		return 0, e
	}
	tr, w := at/a, (a-at)/a
	if tr < 0.25 || tr > 0.95 {
		return 0, &InvalidInputError{Name: "t", Reason: "t / tc must be in [0.25, 0.95]"}
	}
	w13, tr2 := math.Cbrt(w), tr*tr
	v0 := (((1 + float64(-1.52816*w13)) + float64(1.43907*(w13*w13))) + float64(-0.81446*w)) + float64(0.190454*(w13*w))
	vd := (((-0.296123 + float64(0.386914*tr)) + float64(-0.0427258*tr2)) + float64(-0.0480645*(tr2*tr))) / (tr - 1.00001)
	return checkedValue[T]((b*v0)*(1-float64(o*vd)), true)
}

func densityChecks(names []string, values []float64) error {
	for i, v := range values {
		if e := checkArgument(names[i], v, true); e != nil {
			return e
		}
	}
	return nil
}
