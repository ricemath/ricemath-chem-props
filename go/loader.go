package chemprops

import (
	"math"
	"strconv"
	"strings"
)

// Form selects a caller correlation; each formula uses its coefficient units.
// Form itself performs no calculation or validation; ParseRecord checks its name.
type Form int

const (
	// FormAntoine selects p=10^(a-b/(t+c)), in caller coefficient units.
	FormAntoine Form = iota
	// FormWagner25 selects Wagner pressure with powers 1, 1.5, 2.5, 5, in pc units.
	FormWagner25
	// FormWagner36 selects Wagner pressure with powers 1, 1.5, 3, 6, in pc units.
	FormWagner36
	// FormDippr100 selects the DIPPR quartic polynomial, in coefficient units.
	FormDippr100
	// FormDippr101 selects the DIPPR exponential, in coefficient units.
	FormDippr101
	// FormDippr102 selects the DIPPR rational power, in coefficient units.
	FormDippr102
	// FormDippr104 selects the DIPPR inverse-power sum, in coefficient units.
	FormDippr104
	// FormDippr105 selects the DIPPR density power, in coefficient units.
	FormDippr105
	// FormDippr106 selects the DIPPR reduced-temperature power, in coefficient units.
	FormDippr106
	// FormDippr107 selects the DIPPR hyperbolic heat capacity, in coefficient units.
	FormDippr107
	// FormNasa7 selects NASA 7 heat capacity cp/R, dimensionless.
	FormNasa7
	// FormShomate selects Shomate heat capacity, in J/(mol K).
	FormShomate
)

// String returns the parser name, or "unknown" for an unsupported form.
// No formula, units, or errors apply to this conversion.
func (f Form) String() string {
	names := [...]string{"antoine", "wagner25", "wagner36", "dippr100", "dippr101", "dippr102", "dippr104", "dippr105", "dippr106", "dippr107", "nasa7", "shomate"}
	if f < FormAntoine || f > FormShomate {
		return "unknown"
	}
	return names[f]
}

// Record holds caller coefficients for its Form formula, with inclusive K bounds.
// Bounds and coefficients remain float64 even for Record[float32], matching Rust.
// ParseRecord validates fields; RecordEval checks temperature and the form inputs.
type Record[T Float] struct {
	Compound     Compound[T]
	Property     string
	Form         Form
	Tmin, Tmax   float64
	Coefficients [8]float64
	Count        int
}

// ParseRecord parses name;inchikey;cid;property;form;tmin;tmax;coefficients.
// Blank and comment lines return nil. Bounds are K; coefficients use Form units.
// Formulas are those of AntoinePressure, WagnerPressure, Wagner36Pressure,
// Dippr100/101/102/104/105/106/107, Nasa7CpR, and ShomateCp.
// InvalidInputError checks fields, name, inchikey, cid, form, tmin, tmax, coefficients,
// in order. Bounds require 0<tmin<tmax, finite numbers and the form coefficient count.
func ParseRecord[T Float](line string) (*Record[T], error) {
	line = strings.TrimSpace(line)
	if line == "" || strings.HasPrefix(line, "#") {
		return nil, nil
	}
	fields := strings.Split(line, ";")
	if len(fields) != 8 {
		return nil, &InvalidInputError{Name: "fields", Reason: "must have exactly eight fields"}
	}
	for i := range fields {
		fields[i] = strings.TrimSpace(fields[i])
	}
	compound, err := recordCompound[T](fields[0], fields[1], fields[2])
	if err != nil {
		return nil, err
	}
	form, count, err := recordForm(fields[4])
	if err != nil {
		return nil, err
	}
	low, err := recordNumber("tmin", fields[5], true)
	if err != nil {
		return nil, err
	}
	high, err := recordNumber("tmax", fields[6], false)
	if err != nil {
		return nil, err
	}
	if high <= low {
		return nil, &InvalidInputError{Name: "tmax", Reason: "must be greater than tmin"}
	}
	coef, err := recordCoefficients(fields[7], count)
	if err != nil {
		return nil, err
	}
	return &Record[T]{Compound: compound, Property: fields[3], Form: form, Tmin: low, Tmax: high, Coefficients: coef, Count: count}, nil
}

func recordCompound[T Float](name, key, cidText string) (Compound[T], error) {
	var inchikey *string
	if key != "" {
		inchikey = &key
	}
	compound, err := NewCompound[T](name, inchikey, nil)
	if err != nil || cidText == "" {
		return compound, err
	}
	cid, err := strconv.ParseUint(strings.TrimPrefix(cidText, "+"), 10, 64)
	if err != nil {
		return compound, &InvalidInputError{Name: "cid", Reason: "must be a positive whole number"}
	}
	return NewCompound[T](name, inchikey, &cid)
}

func recordForm(name string) (Form, int, error) {
	counts := [...]int{3, 6, 6, 5, 5, 4, 5, 4, 6, 5, 7, 8}
	for f := FormAntoine; f <= FormShomate; f++ {
		if f.String() == name {
			return f, counts[f], nil
		}
	}
	return 0, 0, &InvalidInputError{Name: "form", Reason: "unknown form"}
}

func recordNumber(name, text string, positive bool) (float64, error) {
	// Rust decimal parsing accepts signed, case-insensitive NaN and infinities,
	// but not Go hexadecimal floats or digit separators.
	lower := strings.ToLower(text)
	unsigned := strings.TrimLeft(lower, "+-")
	v, err := strconv.ParseFloat(text, 64)
	if unsigned == "nan" && len(lower)-len(unsigned) <= 1 {
		v, err = math.NaN(), nil
	}
	if strings.ContainsAny(text, "_xXpP") {
		return 0, &InvalidInputError{Name: name, Reason: "must be a number"}
	}
	if err != nil && !(math.IsInf(v, 0) || v == 0 && strings.Contains(lower, "e")) {
		return 0, &InvalidInputError{Name: name, Reason: "must be a number"}
	}
	return v, checkArgument(name, v, positive)
}

func recordCoefficients(text string, count int) ([8]float64, error) {
	var coef [8]float64
	entries := strings.Fields(text)
	for i := 0; i < count; i++ {
		if i >= len(entries) {
			return coef, &InvalidInputError{Name: "coefficients", Reason: "too few coefficients"}
		}
		v, err := recordNumber("coefficients", entries[i], false)
		if err != nil {
			return coef, err
		}
		coef[i] = v
	}
	if len(entries) > count {
		return coef, &InvalidInputError{Name: "coefficients", Reason: "too many coefficients"}
	}
	return coef, nil
}

// RecordEval applies the selected Form in float64 and rounds once to T.
// Temperature is K; output uses caller coefficient units, NASA cp/R, or Shomate J/(mol K).
// InvalidInputError checks positive finite t within [Tmin,Tmax], then the form inputs.
// Form errors pass through; NoValueError rejects nonfinite or nonzero subnormal output.
func RecordEval[T Float](record *Record[T], t T) (T, error) {
	if err := checkArgument("t", float64(t), true); err != nil {
		return 0, err
	}
	if float64(t) < record.Tmin || float64(t) > record.Tmax {
		return 0, &InvalidInputError{Name: "t", Reason: "must be in the record temperature range"}
	}
	result, err := recordDispatch(record.Form, record.Coefficients, float64(t))
	if err != nil {
		return 0, err
	}
	return checkedValue[T](result, false)
}

func recordDispatch(form Form, c [8]float64, t float64) (float64, error) {
	switch form {
	case FormAntoine:
		return AntoinePressure(c[0], c[1], c[2], t)
	case FormWagner25:
		return WagnerPressure([4]float64(c[:4]), c[4], c[5], t)
	case FormWagner36:
		return Wagner36Pressure([4]float64(c[:4]), c[4], c[5], t)
	case FormDippr100:
		return Dippr100([5]float64(c[:5]), t)
	case FormDippr101:
		return Dippr101([5]float64(c[:5]), t)
	case FormDippr102:
		return Dippr102([4]float64(c[:4]), t)
	case FormDippr104:
		return Dippr104([5]float64(c[:5]), t)
	case FormDippr105:
		return Dippr105([4]float64(c[:4]), t)
	case FormDippr106:
		return Dippr106([5]float64(c[:5]), c[5], t)
	case FormDippr107:
		return Dippr107([5]float64(c[:5]), t)
	case FormNasa7:
		return Nasa7CpR([7]float64(c[:7]), t)
	case FormShomate:
		return ShomateCp(c, t)
	}
	return 0, &InvalidInputError{Name: "form", Reason: "unknown form"}
}
