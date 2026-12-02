package chemprops

// GroupSum returns sum(counts[k]*values[k]) in index order, in contribution units.
// InvalidInputError names invalid counts first (nonfinite or negative), then values
// (wrong length or nonfinite). NoValueError rejects unrepresentable nonzero results.
func GroupSum[T Float](counts []T, values []T) (T, error) {
	for _, n := range counts {
		if !isFinite(n) || n < 0 {
			return 0, &InvalidInputError{Name: "counts", Reason: "must be finite and at least 0"}
		}
	}
	if len(values) != len(counts) {
		return 0, &InvalidInputError{Name: "values", Reason: "must have the length of counts"}
	}
	acc := 0.0
	for i, v := range values {
		if e := checkArgument("values", float64(v), false); e != nil {
			return 0, e
		}
		acc = acc + float64(float64(counts[i])*float64(v))
	}
	return checkedValue[T](acc, false)
}
