package chemprops

// LydersenTc returns tb/((0.567+sum)-sum*sum) in K.
// InvalidInputError names nonpositive/nonfinite tb, then nonfinite sum; NoValueError rejects negative or unrepresentable results.
func LydersenTc[T Float](tb T, sum T) (T, error) {
	if e := checkArgument("tb", float64(tb), true); e != nil {
		return 0, e
	}
	if e := checkArgument("sum", float64(sum), false); e != nil {
		return 0, e
	}
	s := float64(sum)
	return checkedValue[T](float64(tb)/((0.567+s)-float64(s*s)), true)
}

// LydersenPc returns (101325*mw)/(0.34+sum)^2 in Pa.
// InvalidInputError names nonpositive/nonfinite mw (g/mol), then nonfinite sum; NoValueError rejects negative or unrepresentable results.
func LydersenPc[T Float](mw T, sum T) (T, error) {
	if e := checkArgument("mw", float64(mw), true); e != nil {
		return 0, e
	}
	if e := checkArgument("sum", float64(sum), false); e != nil {
		return 0, e
	}
	d := 0.34 + float64(sum)
	return checkedValue[T]((101325*float64(mw))/(d*d), true)
}

// LydersenVc returns (40+sum)*1e-6 in m^3/mol. InvalidInputError names nonfinite sum; NoValueError rejects negative or unrepresentable results.
func LydersenVc[T Float](sum T) (T, error) { return jobackAffine(sum, 40, 1e-6, true) }
