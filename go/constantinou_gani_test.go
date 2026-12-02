package chemprops

import (
	"errors"
	"math"
	"testing"
)

// Given either fixture type, when each estimate runs, then values and named errors match.
func TestCgTcCgPcCgVcCgTbCgTmCgOmega(t *testing.T) { cgReplay[float64](t); cgReplay[float32](t) }

type portReplay[T Float] struct {
	key          string
	rows, errors int
	run          func(replayCase, T, []T) ([]T, error)
}

func checkReplays[T Float](t *testing.T, tests []portReplay[T]) {
	for _, test := range tests {
		r := replay[T](t, test.key, test.run)
		require(t, r.rows == test.rows && r.errorRows == test.errors, r)
		t.Logf("%s %s: %+v", fileOf[T](), test.key, r)
	}
}

func cgReplay[T Float](t *testing.T) {
	funcs := []func(T) (T, error){CgTc[T], CgPc[T], CgVc[T], CgTb[T], CgTm[T], CgOmega[T]}
	for i, key := range []string{"cg_tc", "cg_pc", "cg_vc", "cg_tb", "cg_tm", "cg_omega"} {
		checkReplays(t, []portReplay[T]{{key, []int{9, 6, 5, 8, 8, 9}[i], []int{5, 2, 3, 5, 5, 4}[i], func(c replayCase, _ T, x []T) ([]T, error) {
			require(t, len(c.get(t, "sum")) == 0, "unexpected sum")
			y, e := funcs[i](x[0])
			return []T{y}, e
		}}})
	}
}

// Given logarithmic boundaries, when evaluated, then zero, errors and temperature ratios agree.
func TestCgTcBoundaries(t *testing.T) {
	for _, s := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		_, e := CgTc(s)
		var invalid *InvalidInputError
		require(t, !(!errors.As(e, &invalid) || invalid.Name != "sum"), e)
	}
	for _, s := range []float64{1.25, 2, 10, 100} {
		tc, _ := CgTc(s)
		tb, _ := CgTb(s)
		tm, _ := CgTm(s)
		require(t, !(math.Abs(tc/tb-181.128/204.359) > 4*float64(epsilon[float64]())*181.128/204.359 || math.Abs(tm/tb-102.425/204.359) > 4*float64(epsilon[float64]())*102.425/204.359), s)
	}
	cgBoundary[float64](t)
	cgBoundary[float32](t)
	for _, s := range []float32{1, 1.25, 2.1, 10, 100} {
		for i, f := range []func(float32) (float32, error){CgTc[float32], CgPc[float32], CgVc[float32], CgTb[float32], CgTm[float32], CgOmega[float32]} {
			a, e := f(s)
			b, d := []func(float64) (float64, error){CgTc[float64], CgPc[float64], CgVc[float64], CgTb[float64], CgTm[float64], CgOmega[float64]}[i](float64(s))
			rounded(t, a, e, b, d)
		}
	}
}

func cgBoundary[T Float](t *testing.T) {
	a, e := CgTc(T(1))
	_, d := CgTc(T(0.5))
	require(t, !(e != nil || math.Float64bits(float64(a)) != 0 || !errors.Is(d, ErrNoValue)), a, e, d)
}

func rounded(t *testing.T, a float32, e error, b float64, d error) {
	t.Helper()
	require(t, !(e != nil || d != nil || math.Float32bits(a) != math.Float32bits(float32(b))), a, e, b, d)
}

func require(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}
