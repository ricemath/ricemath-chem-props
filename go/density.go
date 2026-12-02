package chemprops

import "math"

// RackettVolume returns (R*tc/pc)*zra^(1+((tc-t)/tc)^(2/7)) in m^3/mol; temperatures are K and pc is Pa.
// InvalidInputError names the first nonpositive or nonfinite input, or t above tc. NoValueError rejects negative or unrepresentable results.
func RackettVolume[T Float](tc T, pc T, zra T, t T) (T, error) {
	return densityEval([]T{tc, pc, zra, t}, []string{"tc", "pc", "zra", "t"}, 0)
}

// RackettVolumeRef returns vRef*zra^(w^(2/7)-wr^(2/7)), w=(tc-t)/tc and wr=(tc-tRef)/tc, in m^3/mol; temperatures are K.
// InvalidInputError names the first nonpositive or nonfinite input, checking tRef<=tc before vRef, then t<=tc. NoValueError rejects negative or unrepresentable results.
func RackettVolumeRef[T Float](tc T, zra T, tRef T, vRef T, t T) (T, error) {
	return densityEval([]T{tc, zra, tRef, vRef, t}, []string{"tc", "zra", "t_ref", "v_ref", "t"}, 1)
}

// CostaldVolume returns (vStar*v0)*(1-omega*vd) in m^3/mol, with v0 and vd the COSTALD reduced-volume polynomials; temperatures are K.
// InvalidInputError names the first invalid input: all positive and finite except finite omega, then t<=tc and t/tc in [0.25,0.95]. NoValueError rejects negative or unrepresentable results.
func CostaldVolume[T Float](tc T, vStar T, omega T, t T) (T, error) {
	return densityEval([]T{tc, vStar, omega, t}, []string{"tc", "v_star", "omega", "t"}, 2)
}

func densityEval[T Float](inputs []T, names []string, form int) (T, error) {
	var v [5]float64
	for i, input := range inputs {
		v[i] = float64(input)
		var e error
		if names[i] == "t" || names[i] == "t_ref" {
			e = checkLimit(names[i], v[i], v[0])
		} else {
			e = checkArgument(names[i], v[i], names[i] != "omega")
		}
		if e != nil {
			return 0, e
		}
	}
	a, b, c := v[0], v[1], v[2]
	at := v[len(inputs)-1]
	w := (a - at) / a
	switch form {
	case 0:
		return checkedValue[T](((8.31446261815324*a)/b)*math.Pow(c, 1+math.Pow(w, 2.0/7.0)), true)
	case 1:
		return checkedValue[T](v[3]*math.Pow(b, math.Pow(w, 2.0/7.0)-math.Pow((a-c)/a, 2.0/7.0)), true)
	default:
		tr := at / a
		if tr < 0.25 || tr > 0.95 {
			return 0, &InvalidInputError{Name: "t", Reason: "t / tc must be in [0.25, 0.95]"}
		}
		w13, tr2 := math.Cbrt(w), tr*tr
		v0 := (((1 + float64(-1.52816*w13)) + float64(1.43907*(w13*w13))) + float64(-0.81446*w)) + float64(0.190454*(w13*w))
		vd := (((-0.296123 + float64(0.386914*tr)) + float64(-0.0427258*tr2)) + float64(-0.0480645*(tr2*tr))) / (tr - 1.00001)
		return checkedValue[T]((b*v0)*(1-float64(c*vd)), true)
	}
}
