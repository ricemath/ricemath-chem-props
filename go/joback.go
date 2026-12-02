package chemprops

import "math"

// JobackTb returns 198+sum in K. InvalidInputError names nonfinite sum; NoValueError rejects negative or unrepresentable results.
func JobackTb[T Float](sum T) (T, error) { return jobackAffine(sum, 198, 1, true) }

// JobackTm returns 122.5+sum in K. InvalidInputError names nonfinite sum; NoValueError rejects negative or unrepresentable results.
func JobackTm[T Float](sum T) (T, error) { return jobackAffine(sum, 122.5, 1, true) }

// JobackVc returns (17.5+sum)*1e-6 in m^3/mol. InvalidInputError names nonfinite sum; NoValueError rejects negative or unrepresentable results.
func JobackVc[T Float](sum T) (T, error) { return jobackAffine(sum, 17.5, 1e-6, true) }

// JobackHf returns (68.29+sum)*1e3 in J/mol. InvalidInputError names nonfinite sum; NoValueError rejects unrepresentable results.
func JobackHf[T Float](sum T) (T, error) { return jobackAffine(sum, 68.29, 1e3, false) }

// JobackGf returns (53.88+sum)*1e3 in J/mol. InvalidInputError names nonfinite sum; NoValueError rejects unrepresentable results.
func JobackGf[T Float](sum T) (T, error) { return jobackAffine(sum, 53.88, 1e3, false) }

// JobackHvap returns (15.30+sum)*1e3 in J/mol. InvalidInputError names nonfinite sum; NoValueError rejects negative or unrepresentable results.
func JobackHvap[T Float](sum T) (T, error) { return jobackAffine(sum, 15.30, 1e3, true) }

// JobackHfus returns (-0.88+sum)*1e3 in J/mol. InvalidInputError names nonfinite sum; NoValueError rejects unrepresentable results.
func JobackHfus[T Float](sum T) (T, error) { return jobackAffine(sum, -0.88, 1e3, false) }

func jobackAffine[T Float](sum T, offset, scale float64, positive bool) (T, error) {
	if e := checkArgument("sum", float64(sum), false); e != nil {
		return 0, e
	}
	return checkedValue[T]((offset+float64(sum))*scale, positive)
}

// JobackTc returns tb/((0.584+0.965*sum)-sum*sum) in K.
// InvalidInputError names nonpositive/nonfinite tb, then nonfinite sum; NoValueError rejects negative or unrepresentable results.
func JobackTc[T Float](tb T, sum T) (T, error) {
	if e := checkArgument("tb", float64(tb), true); e != nil {
		return 0, e
	}
	if e := checkArgument("sum", float64(sum), false); e != nil {
		return 0, e
	}
	s := float64(sum)
	return checkedValue[T](float64(tb)/((0.584+float64(0.965*s))-float64(s*s)), true)
}

// JobackPc returns 1e5/d^2 in Pa, d=(0.113+0.0032*atoms)-sum.
// InvalidInputError names nonpositive/nonfinite atoms, then nonfinite sum; NoValueError rejects negative or unrepresentable results.
func JobackPc[T Float](atoms T, sum T) (T, error) {
	if e := checkArgument("atoms", float64(atoms), true); e != nil {
		return 0, e
	}
	if e := checkArgument("sum", float64(sum), false); e != nil {
		return 0, e
	}
	d := (0.113 + float64(0.0032*float64(atoms))) - float64(sum)
	return checkedValue[T](1e5/(d*d), true)
}

// JobackCp returns a0+t*(a1+t*(a2+t*a3)) in J/(mol K), where
// a=[sums[0]-37.93,sums[1]+0.210,sums[2]-3.91e-4,sums[3]+2.06e-7].
// InvalidInputError names nonfinite sums, then nonpositive/nonfinite t; NoValueError rejects unrepresentable results.
func JobackCp[T Float](sums [4]T, t T) (T, error) {
	if e := jobackInputs(sums[:], t); e != nil {
		return 0, e
	}
	a0, a1, a2, a3 := float64(sums[0])-37.93, float64(sums[1])+0.210, float64(sums[2])-3.91e-4, float64(sums[3])+2.06e-7
	temp := float64(t)
	return checkedValue[T](a0+float64(temp*(a1+float64(temp*(a2+float64(temp*a3))))), false)
}

// JobackViscosity returns mw*exp(((sums[0]-597.82)/t+sums[1])-11.202) in Pa s.
// InvalidInputError names nonpositive/nonfinite mw (g/mol), nonfinite sums, then nonpositive/nonfinite t (K), in order; NoValueError rejects negative or unrepresentable results.
func JobackViscosity[T Float](mw T, sums [2]T, t T) (T, error) {
	if e := checkArgument("mw", float64(mw), true); e != nil {
		return 0, e
	}
	if e := jobackInputs(sums[:], t); e != nil {
		return 0, e
	}
	return checkedValue[T](float64(mw)*math.Exp(((float64(sums[0])-597.82)/float64(t)+float64(sums[1]))-11.202), true)
}

func jobackInputs[T Float](sums []T, t T) error {
	for _, s := range sums {
		if e := checkArgument("sums", float64(s), false); e != nil {
			return e
		}
	}
	return checkArgument("t", float64(t), true)
}
