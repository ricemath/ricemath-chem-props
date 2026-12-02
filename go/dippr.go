package chemprops

import "math"

// Dippr100 evaluates (((E*t+D)*t+C)*t+B)*t+A in caller coefficient units, t in K. InvalidInputError names nonfinite c before nonpositive or nonfinite t; NoValueError rejects nonfinite or nonzero subnormal results.
func Dippr100[T Float](c [5]T, t T) (T, error) { return dipprEval(c[:], T(0), t, 100) }

// Dippr101 evaluates exp(A+B/t+C*ln(t)+D*t^E) in caller coefficient units, t in K. InvalidInputError names nonfinite c before nonpositive or nonfinite t; NoValueError rejects negative, nonfinite or nonzero subnormal results.
func Dippr101[T Float](c [5]T, t T) (T, error) { return dipprEval(c[:], T(0), t, 101) }

// Dippr102 evaluates A*t^B/(1+C/t+D/t^2) in caller coefficient units, t in K. InvalidInputError names nonfinite c before nonpositive or nonfinite t; NoValueError rejects nonfinite or nonzero subnormal results.
func Dippr102[T Float](c [4]T, t T) (T, error) { return dipprEval(c[:], T(0), t, 102) }

// Dippr104 evaluates A+B/t+C/t^3+D/t^8+E/t^9 in caller coefficient units, t in K. InvalidInputError names nonfinite c before nonpositive or nonfinite t; NoValueError rejects nonfinite or nonzero subnormal results.
func Dippr104[T Float](c [5]T, t T) (T, error) { return dipprEval(c[:], T(0), t, 104) }

// Dippr105 evaluates A/B^(1+((C-t)/C)^D) in caller coefficient units, t and C in K. InvalidInputError checks finite c, positive B and C, then positive finite t<=C; NoValueError rejects nonfinite or nonzero subnormal results.
func Dippr105[T Float](c [4]T, t T) (T, error) { return dipprEval(c[:], T(0), t, 105) }

// Dippr106 evaluates A*((tc-t)/tc)^(B+C*tr+D*tr^2+E*tr^3), tr=t/tc, in caller coefficient units, temperatures in K. InvalidInputError checks finite c, positive finite tc, then positive finite t<=tc; NoValueError rejects nonfinite or nonzero subnormal results.
func Dippr106[T Float](c [5]T, tc T, t T) (T, error) { return dipprEval(c[:], tc, t, 106) }

// Dippr107 evaluates A+B*(u/sinh(u))^2+D*(v/cosh(v))^2, u=C/t, v=E/t, in caller coefficient units, t in K; overflowing hyperbolic terms use zero ratios. InvalidInputError checks finite c, positive C and E, then positive finite t; NoValueError rejects nonfinite or nonzero subnormal results.
func Dippr107[T Float](c [5]T, t T) (T, error) { return dipprEval(c[:], T(0), t, 107) }

func dipprEval[T Float](c []T, tc, t T, form int) (T, error) {
	var k [5]float64
	for i, v := range c {
		if e := checkArgument("c", float64(v), false); e != nil {
			return 0, e
		}
		k[i] = float64(v)
	}
	if form == 105 && (k[1] <= 0 || k[2] <= 0) {
		return 0, &InvalidInputError{Name: "c", Reason: "B and C must be greater than 0"}
	}
	if form == 107 && (k[2] <= 0 || k[4] <= 0) {
		return 0, &InvalidInputError{Name: "c", Reason: "C and E must be greater than 0"}
	}
	limit := math.Inf(1)
	if form == 105 {
		limit = k[2]
	}
	if form == 106 {
		if e := checkArgument("tc", float64(tc), true); e != nil {
			return 0, e
		}
		limit = float64(tc)
	}
	if e := checkLimit("t", float64(t), limit); e != nil {
		return 0, e
	}
	return checkedValue[T](dipprFormula(k, float64(tc), float64(t), form), form == 101)
}

func dipprFormula(k [5]float64, tc, t float64, form int) float64 {
	a, b, c, d, e := k[0], k[1], k[2], k[3], k[4]
	formulas := map[int]func() float64{
		100: func() float64 { return float64(float64(float64(float64(e*t)+d)*t+c)*t+b)*t + a },
		101: func() float64 { return math.Exp(((a + b/t) + float64(c*math.Log(t))) + float64(d*math.Pow(t, e))) },
		102: func() float64 { return (a * math.Pow(t, b)) / ((1 + c/t) + d/(t*t)) },
		104: func() float64 {
			t3 := (t * t) * t
			t8 := (t3 * t3) * (t * t)
			return (((a + b/t) + c/t3) + d/t8) + e/(t8*t)
		},
		105: func() float64 { return a / math.Pow(b, 1+math.Pow((c-t)/c, d)) },
		106: func() float64 {
			tr := t / tc
			tr2 := tr * tr
			exponent := ((b + float64(c*tr)) + float64(d*tr2)) + float64(e*(tr2*tr))
			return a * math.Pow((tc-t)/tc, exponent)
		},
		107: func() float64 {
			return (a + float64(b*hyperbolicRatio(c/t, true))) + float64(d*hyperbolicRatio(e/t, false))
		},
	}
	return formulas[form]()
}

func hyperbolicRatio(x float64, sinh bool) float64 {
	h := math.Cosh(x)
	if sinh {
		h = math.Sinh(x)
	}
	if math.IsInf(h, 0) {
		return 0
	}
	r := x / h
	return r * r
}
