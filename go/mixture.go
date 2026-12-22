package chemprops

import "math"

func nonNegative(name string, v float64) error {
	if !isFinite(v) || v < 0 {
		return &InvalidInputError{Name: name, Reason: "must be finite and at least 0"}
	}
	return nil
}

func kayRule[T Float](x, v []T, name string, positive bool) (T, error) {
	if len(x) == 0 || len(x) != len(v) {
		return 0, &InvalidInputError{Name: "x", Reason: "must be non-empty and as long as the property slice"}
	}
	sum := 0.0
	for _, xi := range x {
		if err := nonNegative("x", float64(xi)); err != nil {
			return 0, err
		}
		sum += float64(xi)
	}
	if math.Abs(sum-1) > 1e-9 {
		return 0, &InvalidInputError{Name: "x", Reason: "must sum to 1"}
	}
	y := 0.0
	for i, xi := range x {
		if err := checkArgument(name, float64(v[i]), positive); err != nil {
			return 0, err
		}
		y += float64(xi) * float64(v[i])
	}
	return checkedValue[T](y, false)
}

// KayTc evaluates sum(x[i]*tc[i]), tc in K. InvalidInputError checks x non-empty, as long as tc, each x finite and at least 0, sum of x equal to 1 within 1e-9, then each tc finite and greater than 0; NoValueError rejects unrepresentable results.
func KayTc[T Float](x, tc []T) (T, error) { return kayRule(x, tc, "tc", true) }

// KayPc evaluates sum(x[i]*pc[i]), pc in the caller pressure unit; rules and errors as for KayTc.
func KayPc[T Float](x, pc []T) (T, error) { return kayRule(x, pc, "pc", true) }

// KayOmega evaluates sum(x[i]*omega[i]); rules as for KayTc, but each omega only needs to be finite.
func KayOmega[T Float](x, omega []T) (T, error) { return kayRule(x, omega, "omega", false) }

// LorentzSigma evaluates (sigma_i+sigma_j)/2. InvalidInputError checks sigma_i then sigma_j finite and greater than 0; NoValueError rejects unrepresentable results.
func LorentzSigma[T Float](sigmaI, sigmaJ T) (T, error) {
	if err := checkArgument("sigma_i", float64(sigmaI), true); err != nil {
		return 0, err
	}
	if err := checkArgument("sigma_j", float64(sigmaJ), true); err != nil {
		return 0, err
	}
	a, b := float64(sigmaI), float64(sigmaJ)
	return checkedValue[T](a+(b-a)/2, false)
}

// BerthelotEpsilon evaluates (1-kij)*sqrt(eps_i*eps_j). InvalidInputError checks eps_i, eps_j finite and at least 0, then k_ij finite and less than 1; NoValueError rejects unrepresentable results.
func BerthelotEpsilon[T Float](epsI, epsJ, kIJ T) (T, error) {
	if err := nonNegative("eps_i", float64(epsI)); err != nil {
		return 0, err
	}
	if err := nonNegative("eps_j", float64(epsJ)); err != nil {
		return 0, err
	}
	if err := checkArgument("k_ij", float64(kIJ), false); err != nil {
		return 0, err
	}
	if float64(kIJ) >= 1 {
		return 0, &InvalidInputError{Name: "k_ij", Reason: "must be less than 1"}
	}
	return checkedValue[T]((1-float64(kIJ))*math.Sqrt(float64(epsI)*float64(epsJ)), false)
}
