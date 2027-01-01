package chemprops

import (
	"errors"
	"math"
	"testing"
)

func lin(names ...string) Model {
	return Model{Names: names, Eval: func(x []float64, _ []int) []Output {
		return []Output{{Value: x[0] + 2*x[1], Gradient: []float64{1, 2}}}
	}}
}

func TestPropagationIndependentAndCorrelated(t *testing.T) {
	in := []Measured{{1, 0.3}, {2, 0.4}}
	r, err := lin("a", "b").Propagate(in, nil)
	if err != nil {
		t.Fatal(err)
	}
	want := math.Sqrt(0.3*0.3 + 4*0.4*0.4)
	if math.Abs(r[0].StdDev-want) > 1e-15 {
		t.Fatal(r[0].StdDev, want)
	}
	rho := 0.5
	r, err = lin("a", "b").Propagate(in, [][]float64{{1, rho}, {rho, 1}})
	if err != nil {
		t.Fatal(err)
	}
	want = math.Sqrt(0.09 + 4*0.16 + 2*2*0.3*0.4*rho)
	if math.Abs(r[0].StdDev-want) > 1e-12 {
		t.Fatal(r[0].StdDev, want)
	}
	r, err = lin("a", "b").Propagate([]Measured{{1, 0}, {2, 0}}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if r[0].StdDev != 0 || r[0].Gradient[1] != 2 {
		t.Fatal(r[0])
	}
	if _, err = lin("a", "b").Propagate(in, [][]float64{{1, 0.5}, {0.4, 1}}); err == nil {
		t.Fatal("asymmetric matrix accepted")
	}
}

func TestCombinedSDOverflowDoesNotBecomeZero(t *testing.T) {
	if got := combinedSD([]float64{1e200, 1}, []float64{0, 1}, nil); got != 1 {
		t.Fatalf("zero deviation case: got %g, want 1", got)
	}
	r := [][]float64{{1, -0.5}, {-0.5, 1}}
	got := combinedSD([]float64{1e200, 1e200}, []float64{1, 1}, r)
	if math.Abs(got/1e200-1) > 1e-12 {
		t.Fatalf("negative correlation case: got %g, want about 1e200", got)
	}
	ordinary := combinedSD([]float64{1, 2}, []float64{0.5, 0.25}, nil)
	if ordinary != math.Sqrt(0.5) {
		t.Fatalf("ordinary case: got %g", ordinary)
	}
}

func TestPropagationInvalidStdDev(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := lin("a", "b").Propagate([]Measured{{1, 0}, {2, s}}, nil)
		var e *StdDevError
		if !errors.As(err, &e) || e.Input != "b" {
			t.Fatal(s, err)
		}
	}
}

func TestPropagationRangeWarning(t *testing.T) {
	m := lin("a", "b")
	m.Ranges = []Range{{0, 10}, {0, 10}}
	r, err := m.Propagate([]Measured{{1, 0.6}, {5, 0.1}}, nil)
	if err != nil || r[0].Warning == nil || r[0].Warning.String() != "near_limit: a" {
		t.Fatal(r, err)
	}
	_, err = m.Propagate([]Measured{{11, 0}, {5, 0}}, nil)
	var ie *InvalidInputError
	if !errors.As(err, &ie) {
		t.Fatal(err)
	}
}

// seamModel: output 0 steps by jump at x0 = 1; output 1 is continuous.
func seamModel(jump float64) Model {
	return Model{
		Names: []string{"a", "b"},
		Seams: []Seam{{Name: "a", Edge: 1, Branch: func(x []float64) (float64, []float64) { return x[0], []float64{1, 0} }}},
		Eval: func(x []float64, s []int) []Output {
			j, g := 0.0, 1.0
			if s[0] == 1 {
				j, g = jump, 3
			}
			return []Output{
				{Value: x[0] + j, Gradient: []float64{g, 0}},
				{Value: x[1], Gradient: []float64{0, 1}},
			}
		},
	}
}

func TestPropagationSeamSmallStep(t *testing.T) {
	r, err := seamModel(1e-4).Propagate([]Measured{{1.01, 0.1}, {2, 0.1}}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if r[0].Warning == nil || r[0].Warning.Kind != WarningNearLimit {
		t.Fatal(r[0])
	}
	if want := 0.3 + 1e-4; math.Abs(r[0].StdDev-want) > 1e-12 {
		t.Fatal(r[0].StdDev, want)
	}
	if sd := combinedSD(r[0].Gradient, []float64{0.1, 0.1}, nil); math.Abs(sd-r[0].StdDev) > 1e-12 {
		t.Fatal("gradient not scaled", sd, r[0].StdDev)
	}
}

func TestPropagationZeroU(t *testing.T) {
	r, err := seamModel(0).Propagate([]Measured{{1, 0}, {2, 0}}, nil)
	if err != nil || r[0].StdDev != 0 || math.IsNaN(r[0].StdDev) {
		t.Fatal(r, err)
	}
}

func TestPropagationJumps(t *testing.T) {
	r, err := seamModel(5).Propagate([]Measured{{1.01, 0.1}, {2, 0.1}}, nil)
	if err != nil {
		t.Fatal(err)
	}
	var ue *UnavailableError
	if !math.IsNaN(r[0].Value) || !errors.As(r[0].Err, &ue) {
		t.Fatal(r[0])
	}
	if r[1].Err != nil || r[1].Value != 2 || r[1].StdDev != 0.1 {
		t.Fatal(r[1])
	}
	m := seamModel(5)
	ev := m.Eval
	m.Eval = func(x []float64, s []int) []Output { return ev(x, s)[:1] }
	if _, err = m.Propagate([]Measured{{1.01, 0.1}, {2, 0.1}}, nil); !errors.As(err, &ue) {
		t.Fatal(err)
	}
}

func TestPropagationMultipleSeamsCorrelated(t *testing.T) {
	m := Model{
		Names: []string{"a", "b"},
		Seams: []Seam{
			{Name: "a", Edge: 1, Branch: func(x []float64) (float64, []float64) { return x[0], []float64{1, 0} }},
			{Name: "b", Edge: 2, Branch: func(x []float64) (float64, []float64) { return x[1], []float64{0, 1} }},
		},
		Eval: func(x []float64, s []int) []Output {
			g := []float64{1 + float64(s[0]), 1 + 2*float64(s[1])}
			return []Output{{Value: x[0] + x[1], Gradient: g}}
		},
	}
	r, err := m.Propagate([]Measured{{1.05, 0.1}, {1.95, 0.1}}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if want := math.Hypot(0.2, 0.3); math.Abs(r[0].StdDev-want) > 1e-12 || r[0].Warning == nil {
		t.Fatal(r[0], want)
	}
	rho := [][]float64{{1, -0.5}, {-0.5, 1}}
	r, err = m.Propagate([]Measured{{1.05, 0.1}, {1.95, 0.1}}, rho)
	if err != nil {
		t.Fatal(err)
	}
	// side (1,1): g = (2,3): var = 0.04 + 0.09 + 2*2*3*0.01*(-0.5)
	if want := math.Sqrt(0.04 + 0.09 - 0.06); r[0].StdDev < want-1e-12 {
		t.Fatal(r[0].StdDev, want)
	}
}
