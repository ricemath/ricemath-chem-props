package chemprops

import (
	"fmt"
	"math"
)

// Measured is one measured number: a value and its standard deviation.
// A StdDev of 0 is an exact input.
type Measured struct{ Value, StdDev float64 }

// WarningNearLimit is the kind of a warning about a range edge or a seam.
const WarningNearLimit = "near_limit"

// Warning reports that a result is valid but needs care.
type Warning struct{ Kind, Input string }

// String formats the warning as "near_limit: input".
func (w Warning) String() string { return w.Kind + ": " + w.Input }

// StdDevError reports a StdDev that is negative, infinite or NaN.
type StdDevError struct{ Input string }

func (e *StdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// Is reports whether target is ErrInvalidInput.
func (e *StdDevError) Is(target error) bool { return target == ErrInvalidInput }

// CorrelationError reports an invalid correlation matrix.
type CorrelationError struct{ Reason string }

func (e *CorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *CorrelationError) Is(target error) bool { return target == ErrInvalidInput }

// UnavailableError reports an output that has no correct StdDev.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *UnavailableError) Is(target error) bool { return target == ErrNoValue }

// Result is one propagated output. When Err is not nil, Value and StdDev are NaN.
type Result struct {
	Value, StdDev float64
	// Gradient holds the partial derivatives, also for exact inputs.
	Gradient []float64
	Warning  *Warning
	Err      error
}

// Range is the closed range of an input; use infinities for no limit.
type Range struct{ Lo, Hi float64 }

// Output is the value and gradient of one output at a point, for one side
// combination of the seams.
type Output struct {
	Value    float64
	Gradient []float64
	Err      error
}

// Seam is a place where a branch quantity changes the formula.
// Branch returns the quantity and its gradient. A quantity at or above Edge
// is on side 1; below Edge it is on side 0.
type Seam struct {
	Name   string
	Edge   float64
	Branch func(x []float64) (float64, []float64)
}

// Model describes a function for propagation.
type Model struct {
	Names  []string
	Ranges []Range // nil, or one per input
	Seams  []Seam
	// Eval returns all outputs for the values x and the side of each seam.
	Eval func(x []float64, sides []int) []Output
}

// jumpRatio is the largest accepted output step, as a fraction of u.
const jumpRatio = 0.01

func nameOf(names []string, i int) string {
	if i < len(names) {
		return names[i]
	}
	return fmt.Sprintf("x%d", i)
}

// checkCorrelation checks symmetry, unit diagonal, entries in [-1, 1] and
// positive semidefiniteness (tolerance 1e-9).
func checkCorrelation(r [][]float64) error {
	const tol = 1e-9
	n := len(r)
	bad := func(s string) error { return &CorrelationError{Reason: s} }
	for i := range r {
		if len(r[i]) != n {
			return bad("is not square")
		}
	}
	for i := 0; i < n; i++ {
		if math.Abs(r[i][i]-1) > tol {
			return bad("has a diagonal other than 1")
		}
		for j := 0; j < n; j++ {
			v := r[i][j]
			if math.IsNaN(v) || math.Abs(v) > 1+tol {
				return bad("has an entry that is not in [-1, 1]")
			}
			if math.Abs(v-r[j][i]) > tol {
				return bad("is not symmetric")
			}
		}
	}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		d := r[j][j]
		for k := 0; k < j; k++ {
			d -= l[j][k] * l[j][k]
		}
		if d < -tol {
			return bad("is not positive semidefinite")
		}
		piv := 0.0
		if d > tol {
			piv = math.Sqrt(d)
		}
		for i := j; i < n; i++ {
			s := r[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			if piv == 0 {
				if math.Abs(s) > 1e-6 {
					return bad("is not positive semidefinite")
				}
			} else {
				l[i][j] = s / piv
			}
		}
	}
	return nil
}

// combinedSD returns sqrt(sum g[i] g[j] u[i] u[j] r[i][j]); r nil is the identity.
func combinedSD(g, u []float64, r [][]float64) float64 {
	v := plainVariance(g, u, r)
	if !math.IsNaN(v) && !math.IsInf(v, 0) {
		return math.Sqrt(math.Max(v, 0))
	}
	m, ok := uncertaintyScale(g, u)
	if !ok {
		return math.NaN()
	}
	w := normalizedVariance(g, u, r, m)
	if math.IsNaN(w) {
		return math.NaN()
	}
	return m * math.Sqrt(math.Max(w, 0))
}

// plainVariance returns the sum g[i] g[j] u[i] u[j] r[i][j] in its usual order, skipping zero terms.
func plainVariance(g, u []float64, r [][]float64) float64 {
	v := 0.0
	for i := range g {
		if zeroContribution(g[i], u[i]) {
			continue
		}
		for j := range g {
			if zeroContribution(g[j], u[j]) {
				continue
			}
			c := correlationAt(r, i, j)
			if c == 0 {
				continue
			}
			v += g[i] * g[j] * u[i] * u[j] * c
		}
	}
	return v
}

func zeroContribution(g, u float64) bool {
	return g == 0 || u == 0
}

func correlationAt(r [][]float64, i, j int) float64 {
	if r != nil {
		return r[i][j]
	}
	if i == j {
		return 1
	}
	return 0
}

func uncertaintyScale(g, u []float64) (float64, bool) {
	m := 0.0
	for i := range g {
		a := math.Abs(g[i] * u[i])
		if math.IsNaN(a) || math.IsInf(a, 0) {
			return 0, false
		}
		if a > m {
			m = a
		}
	}
	return m, true
}

func normalizedVariance(g, u []float64, r [][]float64, m float64) float64 {
	w := 0.0
	for i := range g {
		if zeroContribution(g[i], u[i]) {
			continue
		}
		for j := range g {
			if zeroContribution(g[j], u[j]) {
				continue
			}
			c := correlationAt(r, i, j)
			if c != 0 {
				w += (g[i] * u[i] / m) * (g[j] * u[j] / m) * c
			}
		}
	}
	return w
}

func unavailable(n int, err error) Result {
	return Result{Value: math.NaN(), StdDev: math.NaN(), Gradient: make([]float64, n), Err: err}
}

// checkInputs validates the inputs, the correlation matrix and the ranges. It
// returns the values, the standard deviations and the first near-limit warning.
func (m *Model) checkInputs(in []Measured, corr [][]float64) (values, sds []float64, near *Warning, err error) {
	n := len(in)
	x := make([]float64, n)
	u := make([]float64, n)
	for i, a := range in {
		if math.IsNaN(a.StdDev) || math.IsInf(a.StdDev, 0) || a.StdDev < 0 {
			return nil, nil, nil, &StdDevError{Input: nameOf(m.Names, i)}
		}
		x[i], u[i] = a.Value, a.StdDev
	}
	if corr != nil {
		if len(corr) != n {
			return nil, nil, nil, &CorrelationError{Reason: "has the wrong size"}
		}
		if cerr := checkCorrelation(corr); cerr != nil {
			return nil, nil, nil, cerr
		}
	}
	var warn *Warning
	for i := range x {
		if i >= len(m.Ranges) {
			continue
		}
		rg := m.Ranges[i]
		name := nameOf(m.Names, i)
		if math.IsNaN(x[i]) || x[i] < rg.Lo || x[i] > rg.Hi {
			return nil, nil, nil, &InvalidInputError{Name: name, Reason: "out of range"}
		}
		if warn == nil && (x[i]-2*u[i] < rg.Lo || x[i]+2*u[i] > rg.Hi) {
			warn = &Warning{Kind: WarningNearLimit, Input: name}
		}
	}
	return x, u, warn, nil
}

// Propagate evaluates the model at the measured inputs and propagates the
// uncertainty. corr is nil for independent inputs. It returns an error for an
// invalid input, an out-of-range value, an invalid correlation matrix, or when
// every output is lost. An output lost alone carries NaN and an Err.
func (m Model) Propagate(in []Measured, corr [][]float64) ([]Result, error) {
	n := len(in)
	x, u, warn, err := m.checkInputs(in, corr)
	if err != nil {
		return nil, err
	}
	sel, near := m.selectSeams(x, u, corr)
	base := m.Eval(x, sel)
	res := make([]Result, len(base))
	for o, b := range base {
		if b.Err != nil {
			res[o] = unavailable(n, b.Err)
			continue
		}
		res[o] = Result{
			Value:    b.Value,
			StdDev:   combinedSD(b.Gradient, u, corr),
			Gradient: append([]float64(nil), b.Gradient...),
			Warning:  warn,
		}
	}
	if len(near) > 0 {
		applySeams(&m, x, u, corr, sel, near, base, res)
	}
	for _, r := range res {
		if r.Err == nil {
			return res, nil
		}
	}
	if len(res) == 0 {
		return res, &UnavailableError{Reason: "the model has no output"}
	}
	return res, res[0].Err
}

// selectSeams picks the branch of every seam and lists the seams near an edge.
func (m *Model) selectSeams(x, u []float64, corr [][]float64) (sel, near []int) {
	sel = make([]int, len(m.Seams))
	for k, s := range m.Seams {
		q, gq := s.Branch(x)
		if q >= s.Edge {
			sel[k] = 1
		}
		if math.Abs(q-s.Edge) <= 2*combinedSD(gq, u, corr) {
			near = append(near, k)
		}
	}
	return sel, near
}

// applySeams compares the full gradients of every side combination of the
// nearby seams and widens each output by the largest step s.
func applySeams(m *Model, x, u []float64, corr [][]float64, sel, near []int, base []Output, res []Result) {
	n := len(x)
	uMax := make([]float64, len(res))
	sMax := make([]float64, len(res))
	lost := make([]error, len(res))
	for o := range res {
		if res[o].Err == nil {
			uMax[o] = res[o].StdDev
		}
	}
	for c := 0; c < 1<<len(near); c++ {
		sides := append([]int(nil), sel...)
		for b, k := range near {
			sides[k] = (c >> b) & 1
		}
		outs := m.Eval(x, sides)
		for o := range res {
			if res[o].Err != nil || o >= len(outs) {
				continue
			}
			if outs[o].Err != nil || math.IsNaN(outs[o].Value) {
				lost[o] = &UnavailableError{Reason: "an output on another side of a nearby seam has no value"}
				continue
			}
			uMax[o] = math.Max(uMax[o], combinedSD(outs[o].Gradient, u, corr))
			sMax[o] = math.Max(sMax[o], math.Abs(outs[o].Value-base[o].Value))
		}
	}
	w := &Warning{Kind: WarningNearLimit, Input: m.Seams[near[0]].Name}
	for o := range res {
		if res[o].Err != nil {
			continue
		}
		if lost[o] != nil {
			res[o] = unavailable(n, lost[o])
			continue
		}
		if sMax[o] > jumpRatio*uMax[o] {
			res[o] = unavailable(n, &UnavailableError{Reason: "the output jumps across a nearby seam by more than 0.01 of its standard deviation"})
			continue
		}
		total := uMax[o] + sMax[o]
		if cur := res[o].StdDev; cur > 0 {
			f := total / cur
			for i := range res[o].Gradient {
				res[o].Gradient[i] *= f
			}
		}
		res[o].StdDev = total
		res[o].Warning = w
	}
}
