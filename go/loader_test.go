package chemprops

import (
	"math"
	"strings"
	"testing"
)

func recordLines(t *testing.T) map[int]string {
	t.Helper()
	lines := make(map[int]string)
	for _, f := range table(t, "records.tsv", "record\tline").Rows {
		lines[int(number(t, f[0]))] = f[1]
	}
	require(t, len(lines) == 28, len(lines))
	return lines
}

// Given all generated records, when parsed and evaluated, then both output types match oracle rows.
func TestParseRecordRecordEvalReplay(t *testing.T) {
	loaderReplay[float64](t)
	loaderReplay[float32](t)
}

func loaderReplay[T Float](t *testing.T) {
	lines := recordLines(t)
	for _, key := range []string{"parse_record", "record_eval"} {
		report := replay[T](t, key, func(c replayCase, at T, _ []T) ([]T, error) {
			r, e := ParseRecord[T](lines[int(c.get(t, "record")[0])])
			if e != nil {
				return nil, e
			}
			if key == "record_eval" {
				return scalar(RecordEval(r, at))
			}
			values := append([]float64{r.Tmin, r.Tmax}, r.Coefficients[:r.Count]...)
			return conv[T](values), nil
		})
		n, errors := 104, 16
		if key == "record_eval" {
			n, errors = 60, 24
		}
		require(t, report.rows == n && report.errorRows == errors, report)
		t.Logf("%s %s: %+v", fileOf[T](), key, report)
	}
}

func recordDirect(r *Record[float64], at float64) (float64, error) {
	c := r.Coefficients
	switch r.Form {
	case FormAntoine:
		return AntoinePressure(c[0], c[1], c[2], at)
	case FormWagner25:
		return WagnerPressure([4]float64(c[:4]), c[4], c[5], at)
	case FormWagner36:
		return Wagner36Pressure([4]float64(c[:4]), c[4], c[5], at)
	case FormDippr100:
		return Dippr100([5]float64(c[:5]), at)
	case FormDippr101:
		return Dippr101([5]float64(c[:5]), at)
	case FormDippr102:
		return Dippr102([4]float64(c[:4]), at)
	case FormDippr104:
		return Dippr104([5]float64(c[:5]), at)
	case FormDippr105:
		return Dippr105([4]float64(c[:4]), at)
	case FormDippr106:
		return Dippr106([5]float64(c[:5]), c[5], at)
	case FormDippr107:
		return Dippr107([5]float64(c[:5]), at)
	case FormNasa7:
		return Nasa7CpR([7]float64(c[:7]), at)
	case FormShomate:
		return ShomateCp(c, at)
	}
	return 0, &InvalidInputError{Name: "form"}
}

func TestRecordDirectDispatchAndF32Rounding(t *testing.T) {
	forms := make(map[Form]bool)
	for _, line := range recordLines(t) {
		r, e := ParseRecord[float64](line)
		if e != nil {
			continue
		}
		forms[r.Form] = true
		r32, e := ParseRecord[float32](line)
		require(t, e == nil, e)
		for _, at := range []float64{r.Tmin, (r.Tmin + r.Tmax) / 2, r.Tmax} {
			a, e := RecordEval(r, at)
			b, d := recordDirect(r, at)
			require(t, e == nil && d == nil && math.Float64bits(a) == math.Float64bits(b), r.Form, a, b, e, d)
			a32, e := RecordEval(r32, float32(at))
			b, d = RecordEval(r, float64(float32(at)))
			rounded(t, a32, e, b, d)
		}
	}
	require(t, len(forms) == 12, forms)
}

func TestParseRecordBlankCommentsAndFieldWhitespace(t *testing.T) {
	for _, line := range []string{"", "   \t ", "# comment", " \t # comment"} {
		r, e := ParseRecord[float64](line)
		require(t, r == nil && e == nil, r, e)
	}
	for _, line := range recordLines(t) {
		r, e := ParseRecord[float64](line)
		if e != nil {
			continue
		}
		fields := strings.Split(line, ";")
		for i := range fields {
			fields[i] = " \t" + fields[i] + " \t"
		}
		padded, e := ParseRecord[float64](strings.Join(fields, ";"))
		require(t, e == nil && *r == *padded, r, padded, e)
		for _, v := range r.Coefficients[r.Count:] {
			require(t, math.Float64bits(v) == 0, v)
		}
	}
}

func TestParseRecordOrderedErrorsAndRecordEvalTemperatureBounds(t *testing.T) {
	lines := []string{";bad;bad;p;bad;bad;bad;bad", "x;bad;bad;p;bad;bad;bad;bad", "x;;18446744073709551616;p;bad;bad;bad;bad", "x;;;p;bad;bad;bad;bad", "x;;;p;antoine;NaN;bad;bad", "x;;;p;antoine;1;0;bad", "x;;;p;antoine;1;2;1 2 inf"}
	for i, line := range lines {
		_, e := ParseRecord[float64](line)
		requireInput(t, e, []string{"name", "inchikey", "cid", "form", "tmin", "tmax", "coefficients"}[i])
	}
	r, e := ParseRecord[float64]("invented;;;p;antoine;1;2;1 2 3")
	require(t, e == nil, e)
	for _, at := range []float64{math.NaN(), math.Inf(1), 0, -1, 0.5, 2.5} {
		_, e = RecordEval(r, at)
		requireInput(t, e, "t")
	}
}

func TestFormString(t *testing.T) {
	for i, want := range []string{"antoine", "wagner25", "wagner36", "dippr100", "dippr101", "dippr102", "dippr104", "dippr105", "dippr106", "dippr107", "nasa7", "shomate"} {
		require(t, Form(i).String() == want, i, want)
	}
	require(t, Form(-1).String() == "unknown" && Form(12).String() == "unknown", "unknown forms")
}

// Given decimal syntax, when parsed, then Rust-compatible numbers alone are accepted.
func TestParseRecordNumberSyntax(t *testing.T) {
	for _, text := range []string{"e", "1e", "0x1p0", "1_0", "--NaN", "++NaN", "1e+"} {
		_, e := ParseRecord[float64]("x;;;p;antoine;1;2;1 2 " + text)
		requireInput(t, e, "coefficients")
	}
	for _, text := range []string{"NaN", "+nan", "-NaN", "inf", "+Infinity", "1e999"} {
		_, e := ParseRecord[float64]("x;;;p;antoine;1;2;1 2 " + text)
		requireInput(t, e, "coefficients")
	}
	for _, text := range []string{"1e-999", "+0", "-0", ".5", "1.", "1.e-1"} {
		r, e := ParseRecord[float64]("x;;+1;p;antoine;1;2;1 2 " + text)
		require(t, e == nil && r != nil, text, e)
	}
}
