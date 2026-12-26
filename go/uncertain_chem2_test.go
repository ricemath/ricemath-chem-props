package chemprops

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

func three(f func(a, b, c Measured) (Result, error), p func(x, u []float64, c [][]float64) (Result, error)) chemEntry {
	return chemEntry{3, func(m []Measured) (Result, error) { return f(m[0], m[1], m[2]) }, p}
}

func four(f func(a, b, c, d Measured) (Result, error), p func(x, u []float64, c [][]float64) (Result, error)) chemEntry {
	return chemEntry{4, func(m []Measured) (Result, error) { return f(m[0], m[1], m[2], m[3]) }, p}
}

func five(f func(a, b, c, d, e Measured) (Result, error), p func(x, u []float64, c [][]float64) (Result, error)) chemEntry {
	return chemEntry{5, func(m []Measured) (Result, error) { return f(m[0], m[1], m[2], m[3], m[4]) }, p}
}

// secondGroup lists the 19 functions that follow the first group in document order.
func secondGroup() (names []string, table map[string]chemEntry) {
	table = map[string]chemEntry{
		"lydersen_pc":                  two(LydersenPcU, LydersenPcPropagate),
		"lydersen_vc":                  one(LydersenVcU, LydersenVcPropagate),
		"lorentz_sigma":                two(LorentzSigmaU, LorentzSigmaPropagate),
		"berthelot_epsilon":            three(BerthelotEpsilonU, BerthelotEpsilonPropagate),
		"letsou_stiel_viscosity":       five(LetsouStielViscosityU, LetsouStielViscosityPropagate),
		"chapman_enskog_viscosity":     four(ChapmanEnskogViscosityU, ChapmanEnskogViscosityPropagate),
		"sato_riedel_conductivity":     four(SatoRiedelConductivityU, SatoRiedelConductivityPropagate),
		"eucken_conductivity":          three(EuckenConductivityU, EuckenConductivityPropagate),
		"eucken_modified_conductivity": three(EuckenModifiedConductivityU, EuckenModifiedConductivityPropagate),
		"antoine_pressure":             four(AntoinePressureU, AntoinePressurePropagate),
		"antoine_temperature":          four(AntoineTemperatureU, AntoineTemperaturePropagate),
		"lee_kesler_pressure":          four(LeeKeslerPressureU, LeeKeslerPressurePropagate),
		"ambrose_walton_pressure":      four(AmbroseWaltonPressureU, AmbroseWaltonPressurePropagate),
		"acentric_factor":              two(AcentricFactorU, AcentricFactorPropagate),
		"lee_kesler_acentric":          three(LeeKeslerAcentricU, LeeKeslerAcentricPropagate),
		"watson_enthalpy":              five(WatsonEnthalpyU, WatsonEnthalpyPropagate),
		"pitzer_enthalpy":              three(PitzerEnthalpyU, PitzerEnthalpyPropagate),
		"riedel_enthalpy":              three(RiedelEnthalpyU, RiedelEnthalpyPropagate),
		"chen_enthalpy":                three(ChenEnthalpyU, ChenEnthalpyPropagate),
	}
	names = []string{
		"lydersen_pc", "lydersen_vc", "lorentz_sigma", "berthelot_epsilon", "letsou_stiel_viscosity",
		"chapman_enskog_viscosity", "sato_riedel_conductivity", "eucken_conductivity",
		"eucken_modified_conductivity", "antoine_pressure", "antoine_temperature",
		"lee_kesler_pressure", "ambrose_walton_pressure", "acentric_factor", "lee_kesler_acentric",
		"watson_enthalpy", "pitzer_enthalpy", "riedel_enthalpy", "chen_enthalpy",
	}
	return names, table
}

// allGroups merges the two groups.
func allGroups() (names []string, table map[string]chemEntry) {
	n1, t1 := firstGroup()
	n2, t2 := secondGroup()
	for k, v := range t2 {
		t1[k] = v
	}
	return append(n1, n2...), t1
}

// plainOf returns the plain value of a function of the second group at x.
var secondPlain = map[string]func(x []float64) (float64, error){
	"lydersen_pc":                  lydersenPcSpec.plain,
	"lydersen_vc":                  lydersenVcSpec.plain,
	"lorentz_sigma":                lorentzSpec.plain,
	"berthelot_epsilon":            berthelotSpec.plain,
	"letsou_stiel_viscosity":       letsouSpec.plain,
	"chapman_enskog_viscosity":     chapmanSpec.plain,
	"sato_riedel_conductivity":     satoSpec.plain,
	"eucken_conductivity":          euckenSpec.plain,
	"eucken_modified_conductivity": euckenModSpec.plain,
	"antoine_pressure":             antoinePSpec.plain,
	"antoine_temperature":          antoineTSpec.plain,
	"lee_kesler_pressure":          leeKeslerPSpec.plain,
	"ambrose_walton_pressure":      ambroseSpec.plain,
	"acentric_factor":              acentricSpec.plain,
	"lee_kesler_acentric":          leeKeslerAcSpec.plain,
	"watson_enthalpy":              watsonSpec.plain,
	"pitzer_enthalpy":              pitzerSpec.plain,
	"riedel_enthalpy":              riedelSpec.plain,
	"chen_enthalpy":                chenSpec.plain,
}

// Given the 39 functions in scope of docs/uncertainty-scope.md, when the two groups are
// counted, then none is omitted and each has a U and a Propagate form.
func TestCompleteAPICoverage(t *testing.T) {
	names, table := allGroups()
	if len(names) != 39 {
		t.Fatalf("%d functions, want 39", len(names))
	}
	seen := map[string]bool{}
	for _, n := range names {
		if seen[n] {
			t.Errorf("%s counted twice", n)
		}
		seen[n] = true
		if n == "record_eval" {
			continue
		}
		e := table[n]
		if e.u == nil || e.prop == nil || e.n == 0 {
			t.Errorf("%s has no U and Propagate pair", n)
		}
	}
	// The scope document is the source of the list; read it when the module is in the repository.
	doc, err := os.ReadFile("../docs/uncertainty-scope.md")
	if err != nil {
		return
	}
	inScope := 0
	for _, line := range strings.Split(string(doc), "\n") {
		if !strings.HasPrefix(line, "| `") || !strings.Contains(line, "::") || !strings.Contains(line, "| In scope |") {
			continue
		}
		f := strings.SplitN(line, "`", 3)
		name := f[1][strings.Index(f[1], "::")+2:]
		if strings.HasSuffix(name, "_u") || strings.HasSuffix(name, "_propagate") {
			continue
		}
		inScope++
		if !seen[name] {
			t.Errorf("in scope but not covered: %s", name)
		}
	}
	if inScope != 39 {
		t.Errorf("scope document lists %d functions in scope", inScope)
	}
}

// Given every row of the reference table, when the Go replay runs, then each row has a
// function and agrees on value and gradient.
func TestCompleteReferenceReplay(t *testing.T) {
	_, table := allGroups()
	_, second := secondGroup()
	rows := 0
	secondRows := 0
	for _, row := range referenceRows(t) {
		base := baseName(row.name)
		if form, ok := strings.CutPrefix(base, "record_eval_"); ok {
			if _, known := chemRecords[form]; !known {
				t.Errorf("row %s has no record", row.name)
			}
			continue
		}
		e, ok := table[base]
		if !ok {
			t.Errorf("reference row %s has no Go function", row.name)
			continue
		}
		rows++
		if _, ok := second[base]; ok {
			secondRows++
		}
		for _, viaU := range []bool{true, false} {
			var r Result
			var err error
			if viaU {
				r, err = e.u(measuredOf(row.x, 0))
			} else {
				r, err = e.prop(row.x, make([]float64, len(row.x)), nil)
			}
			if err != nil {
				t.Fatalf("%s %v: %v", row.name, row.x, err)
			}
			if !relClose(r.Value, row.value, 1e-9) {
				t.Errorf("%s value %v want %v", row.name, r.Value, row.value)
			}
			if len(r.Gradient) != len(row.grad) {
				t.Fatalf("%s gradient length %d", row.name, len(r.Gradient))
			}
			for k, g := range r.Gradient {
				if !relClose(g, row.grad[k], 1e-9) {
					t.Errorf("%s grad %d: %v want %v", row.name, k, g, row.grad[k])
				}
			}
			if r.StdDev != 0 {
				t.Errorf("%s: exact inputs give StdDev %v", row.name, r.StdDev)
			}
		}
	}
	if secondRows < 19*4 {
		t.Errorf("only %d rows of the second group replayed", secondRows)
	}
	if rows < 39*4-4*19+19*4 {
		t.Errorf("only %d rows replayed", rows)
	}
}

// Given the reference inputs, when U runs with a relative std_dev, then the nominal value has
// the bits of the plain result, the std_dev is positive and the gradient is a finite
// difference of the plain call.
func TestSecondGroupValueBitsAndSlopes(t *testing.T) {
	_, table := secondGroup()
	n := 0
	for _, row := range referenceRows(t) {
		plain, ok := secondPlain[baseName(row.name)]
		if !ok || !strings.HasSuffix(row.name, "_u") && strings.HasSuffix(row.name, "_propagate") {
			continue
		}
		e := table[baseName(row.name)]
		want, err := plain(row.x)
		if err != nil {
			t.Fatalf("%s: %v", row.name, err)
		}
		r, err := e.u(measuredOf(row.x, 0.001))
		if err != nil {
			continue // a pole or an edge within 2 std_dev is a diagnostic, tested elsewhere
		}
		n++
		if math.Float64bits(r.Value) != math.Float64bits(want) {
			t.Errorf("%s: value bits differ", row.name)
		}
		if !(r.StdDev > 0) {
			t.Errorf("%s: StdDev %v", row.name, r.StdDev)
		}
		for i := range row.x {
			h := 1e-6 * math.Abs(row.x[i])
			if h == 0 {
				continue
			}
			lo := append([]float64(nil), row.x...)
			hi := append([]float64(nil), row.x...)
			lo[i] -= h
			hi[i] += h
			fl, e1 := plain(lo)
			fh, e2 := plain(hi)
			if e1 != nil || e2 != nil {
				continue
			}
			if d := (fh - fl) / (2 * h); !relClose(r.Gradient[i], d, 1e-4) && math.Abs(r.Gradient[i]-d) > 1e-9*math.Abs(want) {
				t.Errorf("%s slope %d: %v, finite difference %v", row.name, i, r.Gradient[i], d)
			}
		}
	}
	if n < 19 {
		t.Errorf("only %d points checked", n)
	}
}

// Given the Rust warning cases, when the Go functions run on the same inputs, then the same
// inputs receive the same warning.
func TestSecondGroupWarnings(t *testing.T) {
	w := warnOf
	cases := []struct {
		name, got, want string
	}{
		{"lydersen_vc", w(LydersenVcU(ms(-39.5, 1))), "sum"},
		{"lydersen_vc far", w(LydersenVcU(ms(2, 0.1))), ""},
		{"lydersen_pc mw", w(LydersenPcU(ms(1, 0.6), ms(0.3, 0.01))), "mw"},
		{"lorentz j", w(LorentzSigmaU(ms(3, 0.1), ms(0.1, 0.1))), "sigma_j"},
		{"lorentz i", w(LorentzSigmaU(ms(0.1, 0.1), ms(3, 0.1))), "sigma_i"},
		{"berthelot k", w(BerthelotEpsilonU(ms(100, 1), ms(120, 1), ms(0.95, 0.05))), "k_ij"},
		{"berthelot eps_j", w(BerthelotEpsilonU(ms(100, 1), ms(1, 1), ms(0.1, 0.01))), "eps_j"},
		{"chapman", w(ChapmanEnskogViscosityU(ms(28, 0.1), ms(3.7, 0.1), ms(1, 1), ms(300, 1))), "eps_k"},
		{"sato t", w(SatoRiedelConductivityU(ms(500, 1), ms(350, 1), ms(80, 1), ms(499, 1))), "t"},
		{"sato tb", w(SatoRiedelConductivityU(ms(500, 1), ms(499, 1), ms(80, 1), ms(300, 1))), "tb"},
		{"eucken", w(EuckenConductivityU(ms(28, 0.1), ms(20, 20), ms(1e-5, 1e-7))), "cv"},
		{"antoine t+c", w(AntoinePressureU(ms(5, 0.1), ms(1200, 1), ms(-40, 1), ms(41, 1))), "t"},
		{"antoine p", w(AntoineTemperatureU(ms(5, 0.01), ms(1200, 1), ms(-40, 1), ms(1, 1))), "p"},
		{"lee_kesler t", w(LeeKeslerPressureU(ms(500, 1), ms(4e6, 1e4), ms(0.3, 0.01), ms(499.5, 1))), "t"},
		{"ambrose tc", w(AmbroseWaltonPressureU(ms(1, 1), ms(4e6, 1e4), ms(0.3, 0.01), ms(0.5, 0.01))), "tc"},
		{"acentric psat", w(AcentricFactorU(ms(4e6, 1e4), ms(1e5, 1e5))), "psat"},
		{"watson t_ref", w(WatsonEnthalpyU(ms(500, 1), ms(499, 1), ms(3e4, 10), ms(0.38, 0.01), ms(300, 1))), "t_ref"},
		{"watson n", w(WatsonEnthalpyU(ms(500, 1), ms(300, 1), ms(3e4, 10), ms(0.5, 0.5), ms(400, 1))), "n"},
		{"pitzer t", w(PitzerEnthalpyU(ms(500, 1), ms(0.3, 0.01), ms(499, 1))), "t"},
		{"chen tb", w(ChenEnthalpyU(ms(600, 1), ms(4e6, 1e4), ms(599, 1))), "tb"},
		{"chen far", w(ChenEnthalpyU(ms(600, 1), ms(4e6, 1e4), ms(350, 1))), ""},
	}
	for _, c := range cases {
		if c.got != c.want {
			t.Errorf("%s: warning %q want %q", c.name, c.got, c.want)
		}
	}
}

// Given the Rust error and unavailable cases, when the Go functions run on the same inputs,
// then the same inputs give the same errors, and exact inputs keep their results.
func TestSecondGroupDiagnostics(t *testing.T) {
	if _, err := LydersenPcU(ms(100, 1), ms(-0.339, 0.01)); !isUnavailable(err) {
		t.Errorf("lydersen_pc pole: %v", err)
	}
	if _, err := LydersenPcU(ms(100, 0), ms(-0.34, 0)); !errors.Is(err, ErrNoValue) {
		t.Errorf("lydersen_pc plain error at the pole: %v", err)
	}
	if _, err := AntoineTemperatureU(ms(5.0005, 0.01), ms(1200, 1), ms(-40, 1), ms(1e5, 0.01)); !isUnavailable(err) {
		t.Errorf("antoine_temperature pole: %v", err)
	}
	if _, err := RiedelEnthalpyU(ms(500, 1), ms(4e6, 1e4), ms(464, 2)); !isUnavailable(err) {
		t.Errorf("riedel pole at tb/tc = 0.930: %v", err)
	}
	if _, err := LeeKeslerAcentricU(ms(500, 1), ms(4e6, 1e4), ms(500*0.37, 1)); err != nil && !isUnavailable(err) {
		t.Errorf("lee_kesler_acentric: %v", err)
	}
	// Plain errors stay plain errors with no value; typed errors can be inspected.
	r, err := LorentzSigmaU(ms(-1, 0), ms(3, 0))
	if !errors.Is(err, ErrInvalidInput) || !math.IsNaN(r.Value) {
		t.Errorf("lorentz plain error: %v %v", r, err)
	}
	var sde *StdDevError
	if _, perr := BerthelotEpsilonPropagate([]float64{1, 2, 0.1}, []float64{0, -1, 0}, nil); !errors.As(perr, &sde) || sde.Input != "eps_j" {
		t.Errorf("negative std_dev: %v", perr)
	}
	var ce *CorrelationError
	if _, perr := ChenEnthalpyPropagate([]float64{600, 4e6, 400}, []float64{1, 1, 1}, [][]float64{{1, 2, 0}, {2, 1, 0}, {0, 0, 1}}); !errors.As(perr, &ce) {
		t.Errorf("bad matrix: %v", perr)
	}
	// Berthelot has a square-root edge at 0: the nominal point inside gets the result and a warning.
	r, err = BerthelotEpsilonU(ms(1e-3, 1e-3), ms(120, 1), ms(0.1, 0.01))
	if err != nil || r.Warning == nil || r.Warning.Input != "eps_i" {
		t.Errorf("berthelot near 0: %v %v", r, err)
	}
	// The slope is infinite at the edge: unavailable with u > 0, finite parts kept for exact input.
	if _, err := BerthelotEpsilonU(ms(0, 1), ms(120, 1), ms(0.1, 0.01)); !isUnavailable(err) {
		t.Errorf("berthelot at 0: %v", err)
	}
	if _, err := BerthelotEpsilonPropagate([]float64{0, 120, 0.1}, []float64{0, 0, 0}, nil); !isUnavailable(err) {
		t.Errorf("berthelot propagate at 0: %v", err)
	}
	// Wrong argument counts are refused without a panic.
	_, table := secondGroup()
	for name, e := range table {
		if _, err := e.prop(make([]float64, e.n+1), make([]float64, e.n+1), nil); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("%s: wrong x length: %v", name, err)
		}
		if _, err := e.prop(make([]float64, e.n), nil, nil); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("%s: wrong u length: %v", name, err)
		}
	}
}

// Given exact, linked and correlated inputs, when the functions run, then exact inputs add no
// variance, an identity matrix agrees with U, and temperature differences follow the Rust rules.
func TestSecondGroupBoundaries(t *testing.T) {
	_, table := secondGroup()
	for _, row := range referenceRows(t) {
		e, ok := table[baseName(row.name)]
		if !ok || !strings.HasSuffix(row.name, "_u") {
			continue
		}
		n := len(row.x)
		u := make([]float64, n)
		identity := make([][]float64, n)
		for i := range u {
			u[i] = 1e-4 * math.Abs(row.x[i])
			identity[i] = make([]float64, n)
			identity[i][i] = 1
		}
		viaU, err1 := e.u(measuredOf(row.x, 1e-4))
		viaP, err2 := e.prop(row.x, u, identity)
		if (err1 == nil) != (err2 == nil) {
			t.Errorf("%s: U %v, Propagate %v", row.name, err1, err2)
			continue
		}
		if err1 == nil && (!relClose(viaP.StdDev, viaU.StdDev, 1e-12) || viaP.Value != viaU.Value) {
			t.Errorf("%s: identity %v vs U %v", row.name, viaP.StdDev, viaU.StdDev)
		}
		// Only the first input uncertain: the deviation is |slope| u.
		one := make([]float64, n)
		one[0] = u[0]
		r, err := e.prop(row.x, one, nil)
		if err != nil {
			continue
		}
		if want := math.Abs(r.Gradient[0]) * u[0]; !relClose(r.StdDev, want, 1e-12) {
			t.Errorf("%s: exact inputs add variance: %v want %v", row.name, r.StdDev, want)
		}
	}
}

// Given linked temperatures near the critical point, when Propagate runs, then the difference rules apply.
func TestSecondGroupLinkedTemperatures(t *testing.T) {
	// tc and t moving together leave tc-t unchanged; independent deviations warn near tc.
	edge := []float64{500, 4e6, 0.3, 499.5}
	ue := []float64{1, 0, 0, 1}
	linked := [][]float64{{1, 0, 0, 1}, {0, 1, 0, 0}, {0, 0, 1, 0}, {1, 0, 0, 1}}
	ind, err := LeeKeslerPressurePropagate(edge, ue, nil)
	if err != nil || ind.Warning == nil || ind.Warning.Input != "t" {
		t.Errorf("independent near tc: %v %v", ind, err)
	}
	cor, err := LeeKeslerPressurePropagate(edge, ue, linked)
	if err != nil || cor.Warning != nil {
		t.Errorf("correlated difference near tc: %v %v", cor, err)
	}
	// The full gradient is returned for exact inputs.
	p, err := PitzerEnthalpyPropagate([]float64{500, 0.3, 300}, []float64{0, 0, 0}, nil)
	if err != nil || len(p.Gradient) != 3 || p.StdDev != 0 {
		t.Errorf("pitzer exact: %v %v", p, err)
	}
	// Plain calls are unchanged by the new forms: the bits are those of the plain function.
	v, verr := PitzerEnthalpy(500.0, 0.3, 300.0)
	if verr != nil {
		t.Fatal(verr)
	}
	if math.Float64bits(p.Value) != math.Float64bits(v) {
		t.Error("pitzer value bits")
	}
}

// Given docs/go.md, when it is read, then the plain example comes first without uncertainty,
// and a later section shows both calls side by side and says plain calls do not change.
func TestDocsGoUncertaintySection(t *testing.T) {
	data, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Skip("the module stands alone: no guide to check")
	}
	doc := string(data)
	ex := strings.Index(doc, "\n## Example\n")
	un := strings.Index(doc, "\n## Uncertainty\n")
	if ex < 0 || un < ex {
		t.Fatalf("sections out of order: example %d, uncertainty %d", ex, un)
	}
	if strings.Contains(strings.ToLower(doc[ex:un]), "uncertain") {
		t.Error("the plain example discusses uncertainty")
	}
	for _, s := range []string{"side by side", "The plain calls do not change", "LydersenTcU(", "LydersenTc(300.0, 0.25)"} {
		if !strings.Contains(doc[un:], s) {
			t.Errorf("uncertainty section lacks %q", s)
		}
	}
}
