package chemprops

import "math"

// LetsouStielViscosity returns (e0+omega*e1)/xi in Pa s, with tr=t/tc,
// e0=((1.5174-2.135*tr)+0.75*tr^2)*1e-5, e1=((4.2552-7.674*tr)+3.4*tr^2)*1e-5,
// xi=2173.424*tc^(1/6)/sqrt(mw)/pc^(2/3). Temperatures are K, pc is Pa, mw is g/mol.
// InvalidInputError names the first nonpositive/nonfinite argument (omega need only be finite).
// NoValueError rejects negative, nonfinite, or nonzero subnormal results in the output type.
func LetsouStielViscosity[T Float](tc T, pc T, omega T, mw T, t T) (T, error) {
	v, e := transportInputs([]T{tc, pc, omega, mw, t}, []string{"tc", "pc", "omega", "mw", "t"})
	if e != nil {
		return 0, e
	}
	tr := v[4] / v[0]
	tr2 := tr * tr
	e0 := ((1.5174 - float64(2.135*tr)) + float64(0.75*tr2)) * 1e-5
	e1 := ((4.2552 - float64(7.674*tr)) + float64(3.4*tr2)) * 1e-5
	xi := ((2173.424 * math.Pow(v[0], 1.0/6.0)) / math.Sqrt(v[3])) / math.Pow(v[1], 2.0/3.0)
	return checkedValue[T]((e0+float64(v[2]*e1))/xi, true)
}

// ChapmanEnskogViscosity returns 2.669e-6*sqrt(mw*t)/(sigma^2*om) in Pa s,
// om=(1.16145*ts^-0.14874+0.52487*exp(-0.77320*ts))+2.16178*exp(-2.43787*ts), ts=t/epsK.
// mw is g/mol, sigma is angstrom, epsK and t are K. InvalidInputError names the first
// nonpositive/nonfinite input (epsK is named eps_k); NoValueError rejects negative or unrepresentable results.
func ChapmanEnskogViscosity[T Float](mw T, sigma T, epsK T, t T) (T, error) {
	v, e := transportInputs([]T{mw, sigma, epsK, t}, []string{"mw", "sigma", "eps_k", "t"})
	if e != nil {
		return 0, e
	}
	ts := v[3] / v[2]
	om := (float64(1.16145*math.Pow(ts, -0.14874)) + float64(0.52487*math.Exp(-0.77320*ts))) + float64(2.16178*math.Exp(-2.43787*ts))
	return checkedValue[T]((2.669e-6*math.Sqrt(v[0]*v[3]))/((v[1]*v[1])*om), true)
}

// SatoRiedelConductivity returns (1.11/sqrt(mw))*(3+20*((tc-t)/tc)^(2/3))/(3+20*((tc-tb)/tc)^(2/3))
// in W/(m K); temperatures are K, mw is g/mol. InvalidInputError checks positive finite
// tc, then 0<tb<tc, then mw>0, then 0<t<=tc, in order. NoValueError rejects negative or unrepresentable results.
func SatoRiedelConductivity[T Float](tc T, tb T, mw T, t T) (T, error) {
	if e := checkArgument("tc", float64(tc), true); e != nil {
		return 0, e
	}
	if e := checkArgument("tb", float64(tb), true); e != nil {
		return 0, e
	}
	if tb >= tc {
		return 0, &InvalidInputError{Name: "tb", Reason: "must be less than the critical temperature"}
	}
	if e := checkArgument("mw", float64(mw), true); e != nil {
		return 0, e
	}
	if e := checkLimit("t", float64(t), float64(tc)); e != nil {
		return 0, e
	}
	w := (float64(tc) - float64(t)) / float64(tc)
	wb := (float64(tc) - float64(tb)) / float64(tc)
	return checkedValue[T](((1.11/math.Sqrt(float64(mw)))*(3+float64(20*math.Pow(w, 2.0/3.0))))/(3+float64(20*math.Pow(wb, 2.0/3.0))), true)
}

// EuckenConductivity returns eta*(cv+2.25*R)/(mw*1e-3) in W/(m K), R=8.31446261815324 J/(mol K).
// mw is g/mol, cv is J/(mol K), eta is Pa s. InvalidInputError names the first nonpositive/nonfinite
// input; NoValueError rejects negative, nonfinite, or nonzero subnormal results in the output type.
func EuckenConductivity[T Float](mw T, cv T, eta T) (T, error) {
	return euckenEval(mw, cv, eta, false)
}

// EuckenModifiedConductivity returns eta*(1.32*cv+1.77*R)/(mw*1e-3) in W/(m K), R=8.31446261815324 J/(mol K).
// mw is g/mol, cv is J/(mol K), eta is Pa s. InvalidInputError names the first nonpositive/nonfinite
// input; NoValueError rejects negative, nonfinite, or nonzero subnormal results in the output type.
func EuckenModifiedConductivity[T Float](mw T, cv T, eta T) (T, error) {
	return euckenEval(mw, cv, eta, true)
}

func euckenEval[T Float](mw, cv, eta T, modified bool) (T, error) {
	v, e := transportInputs([]T{mw, cv, eta}, []string{"mw", "cv", "eta"})
	if e != nil {
		return 0, e
	}
	r := float64(8.31446261815324)
	factor := v[1] + float64(2.25*r)
	if modified {
		factor = float64(1.32*v[1]) + float64(1.77*r)
	}
	return checkedValue[T]((v[2]*factor)/(v[0]*1e-3), true)
}

func transportInputs[T Float](inputs []T, names []string) ([5]float64, error) {
	var v [5]float64
	for i, input := range inputs {
		v[i] = float64(input)
		if e := checkArgument(names[i], v[i], names[i] != "omega"); e != nil {
			return v, e
		}
	}
	return v, nil
}
