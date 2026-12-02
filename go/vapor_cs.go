package chemprops

import "math"

func leeKeslerTerms(tr float64) (float64, float64) {
	ln, tr6 := math.Log(tr), math.Pow(tr, 6)
	f0 := ((5.92714 - 6.09648/tr) - float64(1.28862*ln)) + float64(0.169347*tr6)
	f1 := ((15.2518 - 15.6875/tr) - float64(13.4721*ln)) + float64(0.43577*tr6)
	return f0, f1
}

func pressureInputs[T Float](tc, pc, omega, t T) error {
	for i, v := range []T{tc, pc, omega} {
		if err := checkArgument([]string{"tc", "pc", "omega"}[i], float64(v), i != 2); err != nil {
			return err
		}
	}
	return checkLimit("t", float64(t), float64(tc))
}

// LeeKeslerPressure returns pc*exp(f0(tr)+omega*f1(tr)) in Pa, tr=t/tc.
// f0=5.92714-6.09648/tr-1.28862*ln(tr)+0.169347*tr^6;
// f1=15.2518-15.6875/tr-13.4721*ln(tr)+0.43577*tr^6. Temperatures are K.
// InvalidInputError checks positive finite tc,pc, finite omega, then positive finite t<=tc.
// NoValueError rejects negative or unrepresentable results; zero is allowed.
func LeeKeslerPressure[T Float](tc T, pc T, omega T, t T) (T, error) {
	if err := pressureInputs(tc, pc, omega, t); err != nil {
		return 0, err
	}
	f0, f1 := leeKeslerTerms(float64(t) / float64(tc))
	return checkedValue[T](float64(pc)*math.Exp(f0+float64(float64(omega)*f1)), true)
}

// AmbroseWaltonPressure returns pc*exp(g0+omega*g1+omega^2*g2) in Pa; temperatures are K.
// Each g=(q0*tau+q1*tau^1.5+q2*tau^2.5+q3*tau^5)/tr, tr=t/tc, tau=(tc-t)/tc.
// The q rows are (-5.97616,1.29874,-0.60394,-1.06841),
// (-5.03365,1.11505,-5.41217,-7.46628), and (-0.64771,2.41539,-4.26979,3.25259).
// InvalidInputError checks positive finite tc,pc, finite omega, then positive finite t<=tc.
// NoValueError rejects negative or unrepresentable results; zero is allowed.
func AmbroseWaltonPressure[T Float](tc T, pc T, omega T, t T) (T, error) {
	if err := pressureInputs(tc, pc, omega, t); err != nil {
		return 0, err
	}
	tr := float64(t) / float64(tc)
	tau := (float64(tc) - float64(t)) / float64(tc)
	p15, p25, p5 := math.Pow(tau, 1.5), math.Pow(tau, 2.5), math.Pow(tau, 5)
	g := func(q0, q1, q2, q3 float64) float64 {
		return (((float64(q0*tau) + float64(q1*p15)) + float64(q2*p25)) + float64(q3*p5)) / tr
	}
	g0 := g(-5.97616, 1.29874, -0.60394, -1.06841)
	g1 := g(-5.03365, 1.11505, -5.41217, -7.46628)
	g2 := g(-0.64771, 2.41539, -4.26979, 3.25259)
	w := float64(omega)
	return checkedValue[T](float64(pc)*math.Exp((g0+float64(w*g1))+float64((w*w)*g2)), true)
}

// AcentricFactor returns dimensionless -log10(psat/pc)-1; psat at t=0.7*tc and pc use Pa.
// InvalidInputError checks positive finite pc then psat. NoValueError rejects unrepresentable results.
func AcentricFactor[T Float](pc T, psat T) (T, error) {
	if err := checkArgument("pc", float64(pc), true); err != nil {
		return 0, err
	}
	if err := checkArgument("psat", float64(psat), true); err != nil {
		return 0, err
	}
	return checkedValue[T](-math.Log10(float64(psat)/float64(pc))-1, false)
}

// LeeKeslerAcentric returns dimensionless (ln(101325/pc)-f0(tb/tc))/f1(tb/tc),
// using the functions documented by LeeKeslerPressure; temperatures are K and pc is Pa.
// InvalidInputError checks positive finite tc,pc,tb then tb<tc. NoValueError rejects unrepresentable results.
func LeeKeslerAcentric[T Float](tc T, pc T, tb T) (T, error) {
	for i, v := range []T{tc, pc, tb} {
		if err := checkArgument([]string{"tc", "pc", "tb"}[i], float64(v), true); err != nil {
			return 0, err
		}
	}
	if tb >= tc {
		return 0, &InvalidInputError{Name: "tb", Reason: "must be less than tc"}
	}
	f0, f1 := leeKeslerTerms(float64(tb) / float64(tc))
	return checkedValue[T]((math.Log(101325/float64(pc))-f0)/f1, false)
}
