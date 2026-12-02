package chemprops

import "math"

// CgTc returns 181.128*ln(sum) in K. InvalidInputError names a nonpositive or nonfinite sum; NoValueError rejects negative or unrepresentable results.
func CgTc[T Float](sum T) (T, error) { return cgEstimate(sum, 181.128, 0) }

// CgPc returns (1/(sum+0.10022)^2+1.3705)*1e5 in Pa. InvalidInputError names a nonfinite sum; NoValueError rejects unrepresentable results.
func CgPc[T Float](sum T) (T, error) { return cgEstimate(sum, 0, 1) }

// CgVc returns (sum-0.00435)*1e-3 in m^3/mol. InvalidInputError names a nonfinite sum; NoValueError rejects negative or unrepresentable results.
func CgVc[T Float](sum T) (T, error) { return cgEstimate(sum, 0, 2) }

// CgTb returns 204.359*ln(sum) in K. InvalidInputError names a nonpositive or nonfinite sum; NoValueError rejects negative or unrepresentable results.
func CgTb[T Float](sum T) (T, error) { return cgEstimate(sum, 204.359, 0) }

// CgTm returns 102.425*ln(sum) in K. InvalidInputError names a nonpositive or nonfinite sum; NoValueError rejects negative or unrepresentable results.
func CgTm[T Float](sum T) (T, error) { return cgEstimate(sum, 102.425, 0) }

// CgOmega returns 0.4085*ln(sum+1.1507)^(1/0.5050), dimensionless. InvalidInputError names a nonpositive or nonfinite sum; NoValueError rejects negative or unrepresentable results.
func CgOmega[T Float](sum T) (T, error) { return cgEstimate(sum, 0, 3) }

func cgEstimate[T Float](sum T, factor float64, form int) (T, error) {
	s := float64(sum)
	if e := checkArgument("sum", s, form != 1 && form != 2); e != nil {
		return 0, e
	}
	d := s + 0.10022
	formulas := []func() float64{func() float64 { return factor * math.Log(s) }, func() float64 { return (1/(d*d) + 1.3705) * 1e5 }, func() float64 { return (s - 0.00435) * 1e-3 }, func() float64 { return 0.4085 * math.Pow(math.Log(s+1.1507), 1/0.5050) }}
	return checkedValue[T](formulas[form](), true)
}

func checkArgument(name string, v float64, positive bool) error {
	reason := "must be finite"
	if positive {
		reason = "must be finite and greater than 0"
	}
	if !isFinite(v) || (positive && v <= 0) {
		return &InvalidInputError{Name: name, Reason: reason}
	}
	return nil
}

func checkLimit(name string, v, limit float64) error {
	if e := checkArgument(name, v, true); e != nil {
		return e
	}
	if v > limit {
		return &InvalidInputError{Name: name, Reason: "must not exceed the critical temperature"}
	}
	return nil
}

func checkedValue[T Float](v float64, positive bool) (T, error) {
	reason := ""
	r := T(v)
	switch {
	case positive && !(v >= 0):
		reason = "the result is less than 0: the arguments are outside the range of the method"
	case !isFinite(r):
		reason = "the result is not a finite value of the type"
	case v != 0 && math.Abs(float64(r)) < minPositive[T]():
		reason = "the result is below the smallest normal value of the type"
	}
	if reason != "" {
		return 0, &NoValueError{Reason: reason}
	}
	return r, nil
}
