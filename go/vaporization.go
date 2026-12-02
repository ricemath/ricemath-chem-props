package chemprops

import "math"

const vaporizationGasConstant = 8.31446261815324

// WatsonEnthalpy returns hRef*((tc-t)/(tc-tRef))^n in hRef units (J/mol); temperatures are K.
// InvalidInputError checks positive finite tc,t_ref then t_ref<tc, positive finite h_ref,n,t then t<=tc.
// NoValueError rejects negative or unrepresentable results; zero is allowed.
func WatsonEnthalpy[T Float](tc T, tRef T, hRef T, n T, t T) (T, error) {
	if err := checkArgument("tc", float64(tc), true); err != nil {
		return 0, err
	}
	if err := checkArgument("t_ref", float64(tRef), true); err != nil {
		return 0, err
	}
	if tRef >= tc {
		return 0, &InvalidInputError{Name: "t_ref", Reason: "t_ref must be less than tc"}
	}
	for i, v := range []T{hRef, n} {
		if err := checkArgument([]string{"h_ref", "n"}[i], float64(v), true); err != nil {
			return 0, err
		}
	}
	if err := checkLimit("t", float64(t), float64(tc)); err != nil {
		return 0, err
	}
	return checkedValue[T](float64(hRef)*math.Pow((float64(tc)-float64(t))/(float64(tc)-float64(tRef)), float64(n)), true)
}

// PitzerEnthalpy returns (R*tc)*(7.08*w^0.354+(10.95*omega)*w^0.456) in J/mol,
// w=(tc-t)/tc; temperatures are K and R is vaporizationGasConstant.
// InvalidInputError checks positive finite tc, finite omega, then positive finite t<=tc.
// NoValueError rejects negative or unrepresentable results; zero is allowed.
func PitzerEnthalpy[T Float](tc T, omega T, t T) (T, error) {
	if err := checkArgument("tc", float64(tc), true); err != nil {
		return 0, err
	}
	if err := checkArgument("omega", float64(omega), false); err != nil {
		return 0, err
	}
	if err := checkLimit("t", float64(t), float64(tc)); err != nil {
		return 0, err
	}
	w := (float64(tc) - float64(t)) / float64(tc)
	s := float64(7.08*math.Pow(w, 0.354)) + float64((10.95*float64(omega))*math.Pow(w, 0.456))
	return checkedValue[T]((vaporizationGasConstant*float64(tc))*s, true)
}

// RiedelEnthalpy returns (((1.093*R)*tc)*tbr)*(ln(pc/1e5)-1.013)/(0.930-tbr)
// in J/mol, tbr=tb/tc, R=vaporizationGasConstant; temperatures are K and pc is Pa.
// InvalidInputError checks positive finite tc,pc,tb then tb<tc.
// NoValueError rejects negative or unrepresentable results; zero is allowed.
func RiedelEnthalpy[T Float](tc T, pc T, tb T) (T, error) {
	if err := boilingInputs(tc, pc, tb); err != nil {
		return 0, err
	}
	tbr := float64(tb) / float64(tc)
	k := ((1.093 * vaporizationGasConstant) * float64(tc)) * tbr
	return checkedValue[T](k*((math.Log(float64(pc)/1e5)-1.013)/(0.930-tbr)), true)
}

// ChenEnthalpy returns ((R*tc)*tbr)*((3.978*tbr-3.958+1.555*ln(pc/1e5))/(1.07-tbr))
// in J/mol, tbr=tb/tc, R=vaporizationGasConstant; temperatures are K and pc is Pa.
// InvalidInputError checks positive finite tc,pc,tb then tb<tc.
// NoValueError rejects negative or unrepresentable results; zero is allowed.
func ChenEnthalpy[T Float](tc T, pc T, tb T) (T, error) {
	if err := boilingInputs(tc, pc, tb); err != nil {
		return 0, err
	}
	tbr := float64(tb) / float64(tc)
	k := (vaporizationGasConstant * float64(tc)) * tbr
	num := (float64(3.978*tbr) - 3.958) + float64(1.555*math.Log(float64(pc)/1e5))
	return checkedValue[T](k*(num/(1.07-tbr)), true)
}

func boilingInputs[T Float](tc, pc, tb T) error {
	for i, v := range []T{tc, pc, tb} {
		if err := checkArgument([]string{"tc", "pc", "tb"}[i], float64(v), true); err != nil {
			return err
		}
	}
	if tb >= tc {
		return &InvalidInputError{Name: "tb", Reason: "tb must be less than tc"}
	}
	return nil
}
