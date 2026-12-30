package chemprops

import (
	"errors"
	"math"
	"strconv"
	"strings"
)

// Form selects a caller correlation in its coefficient units; ParseRecord validates names.
type Form int

// Forms select the following formulas and units; parsing rejects unknown names.
const (
	FormAntoine  Form = iota // FormAntoine selects p=10^(a-b/(t+c)), in coefficient units.
	FormWagner25             // FormWagner25 selects Wagner powers 1,1.5,2.5,5, in pc units.
	FormWagner36             // FormWagner36 selects Wagner powers 1,1.5,3,6, in pc units.
	FormDippr100             // FormDippr100 selects the quartic polynomial, in coefficient units.
	FormDippr101             // FormDippr101 selects the exponential, in coefficient units.
	FormDippr102             // FormDippr102 selects the rational power, in coefficient units.
	FormDippr104             // FormDippr104 selects the inverse-power sum, in coefficient units.
	FormDippr105             // FormDippr105 selects the density power, in coefficient units.
	FormDippr106             // FormDippr106 selects the reduced-temperature power, in coefficient units.
	FormDippr107             // FormDippr107 selects hyperbolic heat capacity, in coefficient units.
	FormNasa7                // FormNasa7 selects dimensionless NASA cp/R.
	FormShomate              // FormShomate selects Shomate cp in J/(mol K).
)

// String returns the parser name, or "unknown"; no calculation or errors apply.
func (f Form) String() string {
	names := [...]string{"antoine", "wagner25", "wagner36", "dippr100", "dippr101", "dippr102", "dippr104", "dippr105", "dippr106", "dippr107", "nasa7", "shomate"}
	if f < FormAntoine || f > FormShomate {
		return "unknown"
	}
	return names[f]
}

// Record holds Form coefficients in float64 and inclusive K bounds; ParseRecord checks fields, RecordEval checks inputs.
type Record[T Float] struct {
	Compound     Compound[T]
	Property     string
	Form         Form
	Tmin, Tmax   float64
	Coefficients [8]float64
	Count        int
}

// ParseRecord parses name;inchikey;cid;property;form;tmin;tmax;coefficients, or nil for blank/comments.
// Form defines formulas and coefficient units; bounds are K. InvalidInputError checks fields,name,inchikey,cid,form,tmin,tmax,coefficients in order: finite 0<tmin<tmax and finite coefficients with the form count.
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
	if strings.ContainsAny(text, "_xXpP") || (err != nil && !errors.Is(err, strconv.ErrRange)) {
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

// RecordEval applies Form in float64, then rounds to T; t is K, output uses coefficient units, NASA cp/R or Shomate J/(mol K).
// InvalidInputError checks positive finite t in [Tmin,Tmax], then form inputs; NoValueError rejects unrepresentable output.
func RecordEval[T Float](record *Record[T], t T) (T, error) {
	if err := checkArgument("t", float64(t), true); err != nil {
		return 0, err
	}
	if !(float64(t) >= record.Tmin && float64(t) <= record.Tmax) {
		return 0, &InvalidInputError{Name: "t", Reason: "must be in the record temperature range"}
	}
	result, err := recordDispatch(record.Form, record.Coefficients, float64(t))
	if err != nil {
		return 0, err
	}
	return checkedValue[T](result, false)
}

func recordDispatch(form Form, c [8]float64, t float64) (float64, error) {
	forms := [...]func() (float64, error){
		func() (float64, error) { return AntoinePressure(c[0], c[1], c[2], t) },
		func() (float64, error) { return WagnerPressure([4]float64(c[:4]), c[4], c[5], t) },
		func() (float64, error) { return Wagner36Pressure([4]float64(c[:4]), c[4], c[5], t) },
		func() (float64, error) { return Dippr100([5]float64(c[:5]), t) },
		func() (float64, error) { return Dippr101([5]float64(c[:5]), t) },
		func() (float64, error) { return Dippr102([4]float64(c[:4]), t) },
		func() (float64, error) { return Dippr104([5]float64(c[:5]), t) },
		func() (float64, error) { return Dippr105([4]float64(c[:4]), t) },
		func() (float64, error) { return Dippr106([5]float64(c[:5]), c[5], t) },
		func() (float64, error) { return Dippr107([5]float64(c[:5]), t) },
		func() (float64, error) { return Nasa7CpR([7]float64(c[:7]), t) },
		func() (float64, error) { return ShomateCp(c, t) },
	}
	if form < FormAntoine || form > FormShomate {
		return 0, &InvalidInputError{Name: "form", Reason: "unknown form"}
	}
	return forms[form]()
}
