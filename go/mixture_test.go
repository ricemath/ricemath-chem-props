package chemprops

import (
	"math"
	"testing"
)

// Given the reference rows of tests/data/mixture.tsv, when each rule runs, then it agrees within 4 eps, as the Rust test does.
func TestMixtureReferenceRows(t *testing.T) {
	rows := tsvRows(t, "tests/data/mixture.tsv")
	require(t, len(rows) == 19, len(rows))
	for _, f := range rows {
		a, b := tsvNums(t, f[1]), tsvNums(t, f[2])
		want := tsvNums(t, f[4])[0]
		var got float64
		var err error
		switch f[0] {
		case "kay_tc":
			got, err = KayTc(a, b)
		case "kay_pc":
			got, err = KayPc(a, b)
		case "kay_omega":
			got, err = KayOmega(a, b)
		case "lorentz_sigma":
			got, err = LorentzSigma(a[0], b[0])
		case "berthelot_epsilon":
			got, err = BerthelotEpsilon(a[0], b[0], tsvNums(t, f[3])[0])
		default:
			t.Fatal("unknown function", f[0])
		}
		require(t, err == nil, f, err)
		require(t, math.Abs(got-want) <= 4*0x1p-52*math.Max(math.Abs(want), 1e-300), f, got)
	}
}

// Given one bad argument at a time, when the rules run, then InvalidInputError names that argument.
func TestMixtureInvalidInputs(t *testing.T) {
	_, e := KayTc([]float64{}, []float64{})
	requireInput(t, e, "x")
	_, e = KayTc([]float64{0.5, 0.6}, []float64{300, 400})
	requireInput(t, e, "x")
	_, e = KayTc([]float64{0.5, 0.5}, []float64{300, 0})
	requireInput(t, e, "tc")
	_, e = KayOmega([]float64{0.5, 0.5}, []float64{0.1, math.Inf(1)})
	requireInput(t, e, "omega")
	_, e = LorentzSigma(0., 1.)
	requireInput(t, e, "sigma_i")
	_, e = BerthelotEpsilon(1., 1., 1.)
	requireInput(t, e, "k_ij")
}
