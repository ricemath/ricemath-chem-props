package chemprops

import "math"

// chemSpec describes one uncertain function of the first group: the plain call, the
// gradient and the warning and pole limits. It mirrors the Rust Spec of src/uncertain.rs.
type chemSpec struct {
	names  []string
	plain  func(x []float64) (float64, error)
	grad   func(x []float64) []float64
	limits func(x, u []float64, corr [][]float64) (warning, pole string)
}

// nearEdge reports that x-2u is below lo or x+2u is above hi.
func nearEdge(x, u, lo, hi float64) bool { return x-2*u < lo || x+2*u > hi }

func (sp chemSpec) u(m ...Measured) (Result, error) {
	x := make([]float64, len(m))
	u := make([]float64, len(m))
	for i, a := range m {
		x[i], u[i] = a.Value, a.StdDev
	}
	return sp.run(x, u, nil, false)
}

func (sp chemSpec) propagate(x, u []float64, corr [][]float64) (Result, error) {
	var e error
	switch {
	case len(x) != len(sp.names):
		e = &InvalidInputError{Name: "x", Reason: "wrong number of inputs"}
	case len(u) != len(x):
		e = &InvalidInputError{Name: "u", Reason: "wrong number of standard deviations"}
	}
	if e != nil {
		return unavailable(len(x), e), e
	}
	return sp.run(x, u, corr, true)
}

// run mirrors the Rust run: standard deviations, correlation, plain call, slopes, poles.
func (sp chemSpec) run(x, u []float64, corr [][]float64, full bool) (Result, error) {
	n := len(x)
	fail := func(e error) (Result, error) { return unavailable(n, e), e }
	for i, s := range u {
		if math.IsNaN(s) || math.IsInf(s, 0) || s < 0 {
			return fail(&StdDevError{Input: sp.names[i]})
		}
	}
	if corr != nil {
		if len(corr) != n {
			return fail(&CorrelationError{Reason: "has the wrong size"})
		}
		if err := checkCorrelation(corr); err != nil {
			return fail(err)
		}
	}
	value, err := sp.plain(x)
	if err != nil {
		return fail(err)
	}
	g := sp.grad(x)
	anyU := false
	for i := range u {
		if u[i] > 0 {
			anyU = true
		}
		if !isFinite(g[i]) && (full || u[i] > 0) {
			return fail(&UnavailableError{Reason: "the slope for input `" + sp.names[i] + "` is not finite here"})
		}
	}
	grad := make([]float64, n)
	for i, gi := range g {
		if isFinite(gi) {
			grad[i] = gi
		}
	}
	res := Result{Value: value, Gradient: grad}
	if !anyU {
		return res, nil
	}
	warning, pole := sp.limits(x, u, corr)
	if pole != "" {
		return fail(&UnavailableError{Reason: pole})
	}
	sd := combinedSD(grad, u, corr)
	if !isFinite(sd) {
		return fail(&UnavailableError{Reason: "the std_dev is not finite"})
	}
	res.StdDev = sd
	if warning != "" {
		res.Warning = &Warning{Kind: WarningNearLimit, Input: warning}
	}
	return res, nil
}

type limitFunc = func(x, u []float64, corr [][]float64) (string, string)

func oneInput(f func(float64) (float64, error)) func([]float64) (float64, error) {
	return func(x []float64) (float64, error) { return f(x[0]) }
}

func twoInputs(f func(a, b float64) (float64, error)) func([]float64) (float64, error) {
	return func(x []float64) (float64, error) { return f(x[0], x[1]) }
}

// sumLimit is the limit function of a function of one sum with a lower limit lo.
func sumLimit(lo float64) limitFunc {
	return func(x, u []float64, _ [][]float64) (string, string) {
		if nearEdge(x[0], u[0], lo, math.Inf(1)) {
			return "sum", ""
		}
		return "", ""
	}
}

func noLimit(_, _ []float64, _ [][]float64) (near, far string) { return "", "" }

func constGrad(k float64) func([]float64) []float64 {
	return func([]float64) []float64 { return []float64{k} }
}

func sumSpec(plain func(float64) (float64, error), grad func([]float64) []float64, limits limitFunc) chemSpec {
	return chemSpec{names: []string{"sum"}, plain: oneInput(plain), grad: grad, limits: limits}
}

func logGrad(k float64) func([]float64) []float64 {
	return func(x []float64) []float64 { return []float64{k / x[0]} }
}

// poleOrTb is the limit function of a function of tb and a sum with a denominator q.
func poleOrTb(q func(float64) float64) limitFunc {
	return func(x, u []float64, _ [][]float64) (string, string) {
		if q(x[1]-2*u[1]) <= 0 || q(x[1]+2*u[1]) <= 0 {
			return "", "sum is within 2 std_dev of a zero of the denominator"
		}
		if nearEdge(x[0], u[0], 0, math.Inf(1)) {
			return "tb", ""
		}
		return "", ""
	}
}

var (
	cgTcSpec = sumSpec(CgTc[float64], logGrad(181.128), sumLimit(1))
	cgTbSpec = sumSpec(CgTb[float64], logGrad(204.359), sumLimit(1))
	cgTmSpec = sumSpec(CgTm[float64], logGrad(102.425), sumLimit(1))
	cgPcSpec = sumSpec(CgPc[float64], func(x []float64) []float64 {
		d := x[0] + 0.10022
		return []float64{-2.0e5 / (d * d * d)}
	}, func(x, u []float64, _ [][]float64) (string, string) {
		if math.Abs(x[0]+0.10022) <= 2*u[0] {
			return "", "sum is within 2 std_dev of the pole at -0.10022"
		}
		return "", ""
	})
	cgVcSpec    = sumSpec(CgVc[float64], constGrad(1e-3), sumLimit(0.00435))
	cgOmegaSpec = sumSpec(CgOmega[float64], func(x []float64) []float64 {
		a := x[0] + 1.1507
		p := 1.0 / 0.5050
		return []float64{0.4085 * p * math.Pow(math.Log(a), p-1) / a}
	}, sumLimit(0))

	jobackTbSpec   = sumSpec(JobackTb[float64], constGrad(1), sumLimit(-198))
	jobackTmSpec   = sumSpec(JobackTm[float64], constGrad(1), sumLimit(-122.5))
	jobackVcSpec   = sumSpec(JobackVc[float64], constGrad(1e-6), sumLimit(-17.5))
	jobackHfSpec   = sumSpec(JobackHf[float64], constGrad(1e3), noLimit)
	jobackGfSpec   = sumSpec(JobackGf[float64], constGrad(1e3), noLimit)
	jobackHvapSpec = sumSpec(JobackHvap[float64], constGrad(1e3), sumLimit(-15.30))
	jobackHfusSpec = sumSpec(JobackHfus[float64], constGrad(1e3), noLimit)

	jobackTcSpec = chemSpec{
		names: []string{"tb", "sum"},
		plain: twoInputs(JobackTc[float64]),
		grad: func(x []float64) []float64 {
			tb, s := x[0], x[1]
			q := (0.584 + 0.965*s) - s*s
			return []float64{1 / q, -tb * (0.965 - 2*s) / (q * q)}
		},
		limits: poleOrTb(func(v float64) float64 { return (0.584 + 0.965*v) - v*v }),
	}
	jobackPcSpec = chemSpec{
		names: []string{"atoms", "sum"},
		plain: twoInputs(JobackPc[float64]),
		grad: func(x []float64) []float64 {
			d := (0.113 + 0.0032*x[0]) - x[1]
			k := -2.0e5 / (d * d * d)
			return []float64{k * 0.0032, -k}
		},
		limits: func(x, u []float64, corr [][]float64) (string, string) {
			d := (0.113 + 0.0032*x[0]) - x[1]
			if math.Abs(d) <= 2*combinedSD([]float64{0.0032, -1}, u, corr) {
				return "", "d = 0.113 + 0.0032 atoms - sum is within 2 std_dev of 0"
			}
			if nearEdge(x[0], u[0], 0, math.Inf(1)) {
				return "atoms", ""
			}
			return "", ""
		},
	}
	lydersenTcSpec = chemSpec{
		names: []string{"tb", "sum"},
		plain: twoInputs(LydersenTc[float64]),
		grad: func(x []float64) []float64 {
			tb, s := x[0], x[1]
			q := (0.567 + s) - s*s
			return []float64{1 / q, -tb * (1 - 2*s) / (q * q)}
		},
		limits: poleOrTb(func(v float64) float64 { return (0.567 + v) - v*v }),
	}
)

// Each U function takes one Measured per plain input in the plain order and returns the
// value (the plain result bits), the standard deviation, the gradient and any warning.
// Each Propagate function takes the values x, the standard deviations u and an optional
// correlation matrix (nil: independent inputs). Errors: *StdDevError, *CorrelationError,
// the plain errors, and *UnavailableError for a slope that is not finite or a pole within 2 std_dev.

// CgTcU is the uncertain form of CgTc.
func CgTcU(sum Measured) (Result, error) { return cgTcSpec.u(sum) }

// CgTcPropagate is the slice form of CgTcU.
func CgTcPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return cgTcSpec.propagate(x, u, corr)
}

// CgPcU is the uncertain form of CgPc.
func CgPcU(sum Measured) (Result, error) { return cgPcSpec.u(sum) }

// CgPcPropagate is the slice form of CgPcU.
func CgPcPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return cgPcSpec.propagate(x, u, corr)
}

// CgVcU is the uncertain form of CgVc.
func CgVcU(sum Measured) (Result, error) { return cgVcSpec.u(sum) }

// CgVcPropagate is the slice form of CgVcU.
func CgVcPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return cgVcSpec.propagate(x, u, corr)
}

// CgTbU is the uncertain form of CgTb.
func CgTbU(sum Measured) (Result, error) { return cgTbSpec.u(sum) }

// CgTbPropagate is the slice form of CgTbU.
func CgTbPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return cgTbSpec.propagate(x, u, corr)
}

// CgTmU is the uncertain form of CgTm.
func CgTmU(sum Measured) (Result, error) { return cgTmSpec.u(sum) }

// CgTmPropagate is the slice form of CgTmU.
func CgTmPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return cgTmSpec.propagate(x, u, corr)
}

// CgOmegaU is the uncertain form of CgOmega.
func CgOmegaU(sum Measured) (Result, error) { return cgOmegaSpec.u(sum) }

// CgOmegaPropagate is the slice form of CgOmegaU.
func CgOmegaPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return cgOmegaSpec.propagate(x, u, corr)
}

// JobackTbU is the uncertain form of JobackTb.
func JobackTbU(sum Measured) (Result, error) { return jobackTbSpec.u(sum) }

// JobackTbPropagate is the slice form of JobackTbU.
func JobackTbPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return jobackTbSpec.propagate(x, u, corr)
}

// JobackTmU is the uncertain form of JobackTm.
func JobackTmU(sum Measured) (Result, error) { return jobackTmSpec.u(sum) }

// JobackTmPropagate is the slice form of JobackTmU.
func JobackTmPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return jobackTmSpec.propagate(x, u, corr)
}

// JobackTcU is the uncertain form of JobackTc.
func JobackTcU(tb, sum Measured) (Result, error) { return jobackTcSpec.u(tb, sum) }

// JobackTcPropagate is the slice form of JobackTcU.
func JobackTcPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return jobackTcSpec.propagate(x, u, corr)
}

// JobackPcU is the uncertain form of JobackPc.
func JobackPcU(atoms, sum Measured) (Result, error) { return jobackPcSpec.u(atoms, sum) }

// JobackPcPropagate is the slice form of JobackPcU.
func JobackPcPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return jobackPcSpec.propagate(x, u, corr)
}

// JobackVcU is the uncertain form of JobackVc.
func JobackVcU(sum Measured) (Result, error) { return jobackVcSpec.u(sum) }

// JobackVcPropagate is the slice form of JobackVcU.
func JobackVcPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return jobackVcSpec.propagate(x, u, corr)
}

// JobackHfU is the uncertain form of JobackHf.
func JobackHfU(sum Measured) (Result, error) { return jobackHfSpec.u(sum) }

// JobackHfPropagate is the slice form of JobackHfU.
func JobackHfPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return jobackHfSpec.propagate(x, u, corr)
}

// JobackGfU is the uncertain form of JobackGf.
func JobackGfU(sum Measured) (Result, error) { return jobackGfSpec.u(sum) }

// JobackGfPropagate is the slice form of JobackGfU.
func JobackGfPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return jobackGfSpec.propagate(x, u, corr)
}

// JobackHvapU is the uncertain form of JobackHvap.
func JobackHvapU(sum Measured) (Result, error) { return jobackHvapSpec.u(sum) }

// JobackHvapPropagate is the slice form of JobackHvapU.
func JobackHvapPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return jobackHvapSpec.propagate(x, u, corr)
}

// JobackHfusU is the uncertain form of JobackHfus.
func JobackHfusU(sum Measured) (Result, error) { return jobackHfusSpec.u(sum) }

// JobackHfusPropagate is the slice form of JobackHfusU.
func JobackHfusPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return jobackHfusSpec.propagate(x, u, corr)
}

// LydersenTcU is the uncertain form of LydersenTc.
func LydersenTcU(tb, sum Measured) (Result, error) { return lydersenTcSpec.u(tb, sum) }

// LydersenTcPropagate is the slice form of LydersenTcU.
func LydersenTcPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return lydersenTcSpec.propagate(x, u, corr)
}
