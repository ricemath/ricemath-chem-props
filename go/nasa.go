package chemprops

import "math"

// Nasa7CpR returns cp/R = a0+a1*t+a2*t^2+a3*t^3+a4*t^4 (dimensionless), t in K.
// InvalidInputError names nonfinite a before nonpositive/nonfinite t; NoValueError rejects unrepresentable nonzero results.
func Nasa7CpR[T Float](a [7]T, t T) (T, error) { return nasaEval(a[:], t, "a", 0) }

// Nasa7HRt returns h/(R*t) = a0+a1*t/2+a2*t^2/3+a3*t^3/4+a4*t^4/5+a5/t (dimensionless), t in K.
// InvalidInputError names nonfinite a before nonpositive/nonfinite t; NoValueError rejects unrepresentable nonzero results.
func Nasa7HRt[T Float](a [7]T, t T) (T, error) { return nasaEval(a[:], t, "a", 1) }

// Nasa7SR returns s/R = a0*ln(t)+a1*t+a2*t^2/2+a3*t^3/3+a4*t^4/4+a6 (dimensionless), t in K.
// InvalidInputError names nonfinite a before nonpositive/nonfinite t; NoValueError rejects unrepresentable nonzero results.
func Nasa7SR[T Float](a [7]T, t T) (T, error) { return nasaEval(a[:], t, "a", 2) }

// Nasa9CpR returns cp/R = a0/t^2+a1/t+a2+a3*t+a4*t^2+a5*t^3+a6*t^4 (dimensionless), t in K.
// InvalidInputError names nonfinite a before nonpositive/nonfinite t; NoValueError rejects unrepresentable nonzero results.
func Nasa9CpR[T Float](a [9]T, t T) (T, error) { return nasaEval(a[:], t, "a", 3) }

// Nasa9HRt returns h/(R*t) = -a0/t^2+a1*ln(t)/t+a2+a3*t/2+a4*t^2/3+a5*t^3/4+a6*t^4/5+a7/t (dimensionless), t in K.
// InvalidInputError names nonfinite a before nonpositive/nonfinite t; NoValueError rejects unrepresentable nonzero results.
func Nasa9HRt[T Float](a [9]T, t T) (T, error) { return nasaEval(a[:], t, "a", 4) }

// Nasa9SR returns s/R = -a0/(2*t^2)-a1/t+a2*ln(t)+a3*t+a4*t^2/2+a5*t^3/3+a6*t^4/4+a8 (dimensionless), t in K.
// InvalidInputError names nonfinite a before nonpositive/nonfinite t; NoValueError rejects unrepresentable nonzero results.
func Nasa9SR[T Float](a [9]T, t T) (T, error) { return nasaEval(a[:], t, "a", 5) }

// ShomateCp returns A+B*s+C*s^2+D*s^3+E/s^2 in J/(mol K), s=t/1000, t in K, c=[A,B,C,D,E,F,G,H].
// InvalidInputError names nonfinite c before nonpositive/nonfinite t; NoValueError rejects unrepresentable nonzero results.
func ShomateCp[T Float](c [8]T, t T) (T, error) { return nasaEval(c[:], t, "c", 6) }

// ShomateEnthalpy returns A*s+B*s^2/2+C*s^3/3+D*s^4/4-E/s+F-H in kJ/mol relative to 298.15 K,
// s=t/1000, t in K, c=[A,B,C,D,E,F,G,H]. InvalidInputError names nonfinite c before nonpositive/nonfinite t;
// NoValueError rejects unrepresentable nonzero results.
func ShomateEnthalpy[T Float](c [8]T, t T) (T, error) { return nasaEval(c[:], t, "c", 7) }

// ShomateEntropy returns A*ln(s)+B*s+C*s^2/2+D*s^3/3-E/(2*s^2)+G in J/(mol K), s=t/1000,
// t in K, c=[A,B,C,D,E,F,G,H]. InvalidInputError names nonfinite c before nonpositive/nonfinite t;
// NoValueError rejects unrepresentable nonzero results.
func ShomateEntropy[T Float](c [8]T, t T) (T, error) { return nasaEval(c[:], t, "c", 8) }

func nasaEval[T Float](coeff []T, t T, name string, form int) (T, error) {
	var a [9]float64
	for i, v := range coeff {
		if e := checkArgument(name, float64(v), false); e != nil {
			return 0, e
		}
		a[i] = float64(v)
	}
	if e := checkArgument("t", float64(t), true); e != nil {
		return 0, e
	}
	return checkedValue[T](nasaFormula(a, float64(t), form), false)
}

func nasaFormula(a [9]float64, t float64, form int) float64 {
	a0, a1, a2, a3, a4, a5, a6 := a[0], a[1], a[2], a[3], a[4], a[5], a[6]
	switch form {
	case 0:
		q := float64(a4*t) + a3
		q = float64(q*t) + a2
		q = float64(q*t) + a1
		return float64(q*t) + a0
	case 1:
		q := float64((a4/5)*t) + a3/4
		q = float64(q*t) + a2/3
		q = float64(q*t) + a1/2
		return (float64(q*t) + a0) + a5/t
	case 2:
		q := float64((a4/4)*t) + a3/3
		q = float64(q*t) + a2/2
		q = float64(q*t) + a1
		return (float64(a0*math.Log(t)) + float64(q*t)) + a6
	case 3:
		return ((a0/t+a1)/t + a2) + nasa9Tail(a, t, [4]float64{1, 1, 1, 1})
	case 4:
		return (((-a0/t+float64(a1*math.Log(t)))/t + a2) + nasa9Tail(a, t, [4]float64{2, 3, 4, 5})) + a[7]/t
	case 5:
		return (((-a0/(2*t)-a1)/t + float64(a2*math.Log(t))) + nasa9Tail(a, t, [4]float64{1, 2, 3, 4})) + a[8]
	case 6:
		s := t / 1000
		q := a2 + float64(s*a3)
		q = a1 + float64(s*q)
		return (a0 + float64(s*q)) + a4/(s*s)
	case 7:
		s := t / 1000
		q := a2/3 + float64(s*(a3/4))
		q = a1/2 + float64(s*q)
		q = a0 + float64(s*q)
		return ((float64(s*q) - a4/s) + a5) - a[7]
	default:
		s := t / 1000
		q := a2/2 + float64(s*(a3/3))
		q = a1 + float64(s*q)
		return ((float64(a0*math.Log(s)) + float64(s*q)) - a4/(2*(s*s))) + a6
	}
}

func nasa9Tail(a [9]float64, t float64, d [4]float64) float64 {
	q := a[5]/d[2] + float64(t*(a[6]/d[3]))
	q = a[4]/d[1] + float64(t*q)
	q = a[3]/d[0] + float64(t*q)
	return t * q
}
