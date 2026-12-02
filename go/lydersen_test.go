package chemprops

import (
	"math"
	"testing"
)

func TestLydersenTcPcVcReplay(t *testing.T) { lydersenReplay[float64](t); lydersenReplay[float32](t) }

func lydersenReplay[T Float](t *testing.T) {
	checkReplays(t, []portReplay[T]{
		{"lydersen_tc", 11, 6, func(c replayCase, _ T, x []T) ([]T, error) {
			require(t, len(c.get(t, "sum")) == 0, "unexpected sum")
			return scalar(LydersenTc(x[0], x[1]))
		}},
		{"lydersen_pc", 10, 6, func(_ replayCase, _ T, x []T) ([]T, error) { return scalar(LydersenPc(x[0], x[1])) }},
		{"lydersen_vc", 7, 3, func(_ replayCase, _ T, x []T) ([]T, error) { return scalar(LydersenVc(x[0])) }},
	})
}

func TestLydersenLinearScaling(t *testing.T) {
	for _, s := range []float64{-0.1, 0, 0.25, 0.75} {
		a, e := LydersenTc(300, s)
		b, d := LydersenTc(600, s)
		require(t, e == nil && d == nil && math.Float64bits(b) == math.Float64bits(2*a), a, b, e, d)
		a, e = LydersenPc(50, s)
		b, d = LydersenPc(100, s)
		require(t, e == nil && d == nil && math.Float64bits(b) == math.Float64bits(2*a), a, b, e, d)
	}
}

func TestLydersenInputOrder(t *testing.T) {
	_, e := LydersenTc(0, math.NaN())
	requireInput(t, e, "tb")
	_, e = LydersenPc(-1, math.NaN())
	requireInput(t, e, "mw")
}

// Given exact f32 inputs, when evaluated, then every estimate rounds f64 once.
func TestLydersenRoundedF64(t *testing.T) {
	for _, s := range []float32{-0.1, 0, 0.2, 0.75} {
		a, e := LydersenTc(float32(301.25), s)
		b, d := LydersenTc(301.25, float64(s))
		rounded(t, a, e, b, d)
		a, e = LydersenPc(float32(50.5), s)
		b, d = LydersenPc(50.5, float64(s))
		rounded(t, a, e, b, d)
		a, e = LydersenVc(s)
		b, d = LydersenVc(float64(s))
		rounded(t, a, e, b, d)
	}
}
