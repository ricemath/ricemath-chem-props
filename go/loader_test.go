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
		n, errors := 104, 16
		if key == "record_eval" {
			n, errors = 60, 24
		}
		checkReplays(t, []portReplay[T]{{key, n, errors, func(c replayCase, at T, _ []T) ([]T, error) {
			r, e := ParseRecord[T](lines[int(c.get(t, "record")[0])])
			if e != nil {
				return nil, e
			}
			if key == "record_eval" {
				return scalar(RecordEval(r, at))
			}
			values := append([]float64{r.Tmin, r.Tmax}, r.Coefficients[:r.Count]...)
			return conv[T](values), nil
		}}})
	}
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
