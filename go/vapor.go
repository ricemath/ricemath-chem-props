package chemprops

import "math"

// AntoinePressure evaluates p=10^(a-b/(t+c)); units follow the caller coefficients.
// InvalidInputError checks finite a, b, c, t, then t+c>0, naming t for the latter.
// NoValueError rejects negative, nonfinite or nonzero subnormal results after rounding.
// A float64 computation that underflows to zero is accepted; negative b is allowed.
func AntoinePressure[T Float](a T, b T, c T, t T) (T, error) {
	if err := antoineInputs(a, b, c, t, "t", false); err != nil {
		return 0, err
	}
	d := float64(t) + float64(c)
	if d <= 0 {
		return 0, &InvalidInputError{Name: "t", Reason: "t + c must be greater than 0"}
	}
	return checkedValue[T](math.Pow(10, float64(a)-float64(b)/d), true)
}

// AntoineTemperature evaluates t=b/(a-log10(p))-c in the coefficient temperature unit.
// InvalidInputError checks finite a, b, c, then finite positive p in caller pressure units.
// NoValueError rejects b/(a-log10(p))<=0 or NaN, and nonfinite or nonzero subnormal results.
func AntoineTemperature[T Float](a T, b T, c T, p T) (T, error) {
	if err := antoineInputs(a, b, c, p, "p", true); err != nil {
		return 0, err
	}
	q := float64(b) / (float64(a) - math.Log10(float64(p)))
	if math.IsNaN(q) || q <= 0 {
		return 0, &NoValueError{Reason: "no temperature of the Antoine equation gives this pressure"}
	}
	return checkedValue[T](q-float64(c), false)
}

func antoineInputs[T Float](a, b, c, last T, name string, positive bool) error {
	for i, v := range []T{a, b, c, last} {
		if err := checkArgument([]string{"a", "b", "c", name}[i], float64(v), i == 3 && positive); err != nil {
			return err
		}
	}
	return nil
}

// WagnerPressure evaluates p=pc*exp((tc/t)*(A*tau+B*tau^1.5+C*tau^2.5+D*tau^5)),
// tau=(tc-t)/tc. Coefficients are dimensionless, temperatures K, output in pc units.
// InvalidInputError checks finite coef, positive finite tc, pc, t, then t<=tc.
// NoValueError rejects negative, nonfinite or nonzero subnormal results after rounding.
func WagnerPressure[T Float](coef [4]T, tc T, pc T, t T) (T, error) {
	return wagnerPressure(coef, tc, pc, t, 2.5, 5)
}

// Wagner36Pressure evaluates p=pc*exp((tc/t)*(A*tau+B*tau^1.5+C*tau^3+D*tau^6)),
// tau=(tc-t)/tc. Coefficients are dimensionless, temperatures K, output in pc units.
// InvalidInputError checks finite coef, positive finite tc, pc, t, then t<=tc.
// NoValueError rejects negative, nonfinite or nonzero subnormal results after rounding.
func Wagner36Pressure[T Float](coef [4]T, tc T, pc T, t T) (T, error) {
	return wagnerPressure(coef, tc, pc, t, 3, 6)
}

func wagnerPressure[T Float](coef [4]T, tc, pc, t T, e3, e4 float64) (T, error) {
	var c [4]float64
	for i, v := range coef {
		if err := checkArgument("coef", float64(v), false); err != nil {
			return 0, err
		}
		c[i] = float64(v)
	}
	for i, v := range []T{tc, pc} {
		if err := checkArgument([]string{"tc", "pc"}[i], float64(v), true); err != nil {
			return 0, err
		}
	}
	if err := checkLimit("t", float64(t), float64(tc)); err != nil {
		return 0, err
	}
	tau := (float64(tc) - float64(t)) / float64(tc)
	s := ((float64(c[0]*tau) + float64(c[1]*math.Pow(tau, 1.5))) + float64(c[2]*math.Pow(tau, e3))) + float64(c[3]*math.Pow(tau, e4))
	return checkedValue[T](float64(pc)*math.Exp((float64(tc)/float64(t))*s), true)
}
