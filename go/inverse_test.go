package chemprops

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func tsvNums(t *testing.T, s string) []float64 {
	t.Helper()
	out := make([]float64, 0, 8)
	for _, f := range strings.Fields(s) {
		v, err := strconv.ParseFloat(f, 64)
		require(t, err == nil, s)
		out = append(out, v)
	}
	return out
}

func tsvRows(t *testing.T, rel string) [][]string {
	t.Helper()
	var rows [][]string
	for _, line := range strings.Split(string(repoFile(t, rel)), "\n") {
		if line != "" && !strings.HasPrefix(line, "#") {
			rows = append(rows, strings.Split(line, "\t"))
		}
	}
	return rows
}

// Given the reference rows of tests/data/inverse.tsv, when each inverse runs, then it agrees within 1e-8 relative, as the Rust test does.
func TestInverseReferenceRows(t *testing.T) {
	rows := tsvRows(t, "tests/data/inverse.tsv")
	require(t, len(rows) == 48, len(rows))
	for _, f := range rows {
		p := tsvNums(t, f[1])
		want := tsvNums(t, f[2])[0]
		y, lo, hi := tsvNums(t, f[3])[0], tsvNums(t, f[4])[0], tsvNums(t, f[5])[0]
		var got float64
		var err error
		switch f[0] {
		case "wagner_temperature":
			got, err = WagnerTemperature([4]float64(p[:4]), p[4], p[5], y, lo, hi)
		case "wagner36_temperature":
			got, err = Wagner36Temperature([4]float64(p[:4]), p[4], p[5], y, lo, hi)
		case "dippr_100_temperature":
			got, err = Dippr100Temperature([5]float64(p), y, lo, hi)
		case "dippr_101_temperature":
			got, err = Dippr101Temperature([5]float64(p), y, lo, hi)
		case "dippr_102_temperature":
			got, err = Dippr102Temperature([4]float64(p), y, lo, hi)
		case "dippr_104_temperature":
			got, err = Dippr104Temperature([5]float64(p), y, lo, hi)
		case "dippr_105_temperature":
			got, err = Dippr105Temperature([4]float64(p), y, lo, hi)
		case "dippr_106_temperature":
			got, err = Dippr106Temperature([5]float64(p[:5]), p[5], y, lo, hi)
		case "dippr_107_temperature":
			got, err = Dippr107Temperature([5]float64(p), y, lo, hi)
		default:
			t.Fatal("unknown function", f[0])
		}
		require(t, err == nil, f, err)
		require(t, math.Abs(got-want) <= 1e-8*want, f, got)
	}
}

// Given one bad argument at a time, when the inverses run, then InvalidInputError names it or NoValueError is returned.
func TestInverseInvalidInputs(t *testing.T) {
	c := [5]float64{2, 0.5, 0, 0, 0}
	_, e := Dippr100Temperature(c, 150, 400, 200)
	requireInput(t, e, "t_hi")
	_, e = Dippr100Temperature(c, math.NaN(), 200, 400)
	requireInput(t, e, "y")
	_, e = Dippr100Temperature([5]float64{math.NaN(), 0, 0, 0, 0}, 150, 200, 400)
	requireInput(t, e, "c")
	_, e = Dippr100Temperature(c, 1e9, 200, 400)
	var nv *NoValueError
	require(t, errors.As(e, &nv), e)
	_, e = Dippr106Temperature(c, 300, 1, 200, 400)
	requireInput(t, e, "t_hi")
	_, e = WagnerTemperature([4]float64{-7.8, 1.6, -2.1, -2.9}, 560, 4.5e6, -1, 200, 450)
	requireInput(t, e, "p")
	_, e = Wagner36Temperature([4]float64{-7.8, 1.6, -2.1, -2.9}, 560, 4.5e6, 1e5, 200, 600)
	requireInput(t, e, "t_hi")
}

// Given a float32 forward value, when inverted, then the float32 temperature is near the input.
func TestInverseFloat32RoundTrip(t *testing.T) {
	coef := [4]float32{-7.8, 1.6, -2.1, -2.9}
	p, e := WagnerPressure(coef, 560, 4.5e6, 400)
	require(t, e == nil, e)
	got, e := WagnerTemperature(coef, 560, 4.5e6, p, 300, 500)
	require(t, e == nil && math.Abs(float64(got)-400) < 0.5, got, e)
}
