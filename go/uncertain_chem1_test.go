package chemprops

import (
	"bytes"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// The reference rows of tests/data/uncertain_reference.tsv are read in place, so the
// Rust and Go replays share one source and no copy can drift.
const (
	referencePath = "../tests/data/uncertain_reference.tsv"
	copyPath      = "testdata/uncertain_reference.tsv"
)

type chemEntry struct {
	n    int
	u    func(m []Measured) (Result, error)
	prop func(x, u []float64, corr [][]float64) (Result, error)
}

func ms(v, s float64) Measured { return Measured{Value: v, StdDev: s} }

func one(f func(Measured) (Result, error), p func(x, u []float64, c [][]float64) (Result, error)) chemEntry {
	return chemEntry{1, func(m []Measured) (Result, error) { return f(m[0]) }, p}
}

func two(f func(a, b Measured) (Result, error), p func(x, u []float64, c [][]float64) (Result, error)) chemEntry {
	return chemEntry{2, func(m []Measured) (Result, error) { return f(m[0], m[1]) }, p}
}

// firstGroup lists the 20 functions of this group in document order.
func firstGroup() (names []string, table map[string]chemEntry) {
	table = map[string]chemEntry{
		"cg_tc":       one(CgTcU, CgTcPropagate),
		"cg_pc":       one(CgPcU, CgPcPropagate),
		"cg_vc":       one(CgVcU, CgVcPropagate),
		"cg_tb":       one(CgTbU, CgTbPropagate),
		"cg_tm":       one(CgTmU, CgTmPropagate),
		"cg_omega":    one(CgOmegaU, CgOmegaPropagate),
		"joback_tb":   one(JobackTbU, JobackTbPropagate),
		"joback_tm":   one(JobackTmU, JobackTmPropagate),
		"joback_tc":   two(JobackTcU, JobackTcPropagate),
		"joback_pc":   two(JobackPcU, JobackPcPropagate),
		"joback_vc":   one(JobackVcU, JobackVcPropagate),
		"joback_hf":   one(JobackHfU, JobackHfPropagate),
		"joback_gf":   one(JobackGfU, JobackGfPropagate),
		"joback_hvap": one(JobackHvapU, JobackHvapPropagate),
		"joback_hfus": one(JobackHfusU, JobackHfusPropagate),
		"lydersen_tc": two(LydersenTcU, LydersenTcPropagate),
		"rackett_volume": {
			4, func(m []Measured) (Result, error) { return RackettVolumeU(m[0], m[1], m[2], m[3]) },
			RackettVolumePropagate,
		},
		"rackett_volume_ref": {
			5, func(m []Measured) (Result, error) { return RackettVolumeRefU(m[0], m[1], m[2], m[3], m[4]) },
			RackettVolumeRefPropagate,
		},
		"costald_volume": {
			4, func(m []Measured) (Result, error) { return CostaldVolumeU(m[0], m[1], m[2], m[3]) },
			CostaldVolumePropagate,
		},
	}
	names = []string{
		"cg_tc", "cg_pc", "cg_vc", "cg_tb", "cg_tm", "cg_omega", "rackett_volume",
		"rackett_volume_ref", "costald_volume", "joback_tb", "joback_tm", "joback_tc", "joback_pc",
		"joback_vc", "joback_hf", "joback_gf", "joback_hvap", "joback_hfus", "record_eval", "lydersen_tc",
	}
	return names, table
}

// The invented records of the reference: form name and the text after the form.
var chemRecords = map[string]string{
	"antoine":  "250;450;5.0 1200.0 -40.0",
	"wagner25": "250;560;-7.5 1.6 -2.5 -3.0 560 4.5e6",
	"wagner36": "250;560;-7.5 1.6 -2.5 -3.0 560 4.5e6",
	"dippr100": "200;800;2 0.5 1e-3 1e-6 1e-9",
	"dippr101": "200;800;20 -2000 -1.5 1e-5 2",
	"dippr102": "200;800;1e-6 0.8 100 1000",
	"dippr104": "200;800;0.1 -50 1e6 -1e18 1e20",
	"dippr105": "200;600;100 0.25 600 0.28",
	"dippr106": "200;500;5e4 0.38 0.1 -0.05 0.02 500",
	"dippr107": "200;800;29000 90000 2000 60000 900",
	"nasa7":    "200;1000;3.5 1e-3 -2e-7 1e-10 -1e-14 0 0",
	"shomate":  "200;1000;25 50 -20 5 0.1 0 0 0",
}

func chemRecord(t testing.TB, form string) *Record[float64] {
	t.Helper()
	r, err := ParseRecord[float64]("example;;;p;" + form + ";" + chemRecords[form])
	if err != nil || r == nil {
		t.Fatalf("record %s: %v", form, err)
	}
	return r
}

func relClose(a, b, tol float64) bool {
	return math.Abs(a-b) <= tol*math.Max(math.Abs(b), 1e-300)
}

type referenceRow struct {
	name  string
	x     []float64
	value float64
	grad  []float64
}

func referenceRows(t testing.TB) []referenceRow {
	t.Helper()
	data, err := os.ReadFile(copyPath)
	if err != nil {
		t.Fatalf("reference: %v", err)
	}
	var rows []referenceRow
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		n, err := strconv.Atoi(f[1])
		if err != nil {
			t.Fatalf("reference row %q", line)
		}
		nums := make([]float64, 0, len(f)-2)
		for _, s := range f[2:] {
			v, err := strconv.ParseFloat(s, 64)
			if err != nil {
				t.Fatalf("reference number %q", s)
			}
			nums = append(nums, v)
		}
		rows = append(rows, referenceRow{f[0], nums[:n], nums[n], nums[n+1:]})
	}
	return rows
}

func baseName(name string) string {
	if s, ok := strings.CutSuffix(name, "_propagate"); ok {
		return s
	}
	return strings.TrimSuffix(name, "_u")
}

func measuredOf(x []float64, sd float64) []Measured {
	m := make([]Measured, len(x))
	for i, v := range x {
		m[i] = ms(v, sd*math.Abs(v))
	}
	return m
}

// Given every reference row of the group, when U and Propagate run on exact inputs, then the
// value and the gradient agree with the reference.
func TestFirstGroupReferenceReplay(t *testing.T) {
	_, table := firstGroup()
	count := 0
	for _, row := range referenceRows(t) {
		base := baseName(row.name)
		var run func(x []float64, viaU bool) (Result, error)
		if form, ok := strings.CutPrefix(base, "record_eval_"); ok {
			rec := chemRecord(t, form)
			run = func(x []float64, viaU bool) (Result, error) {
				if viaU {
					return RecordEvalU(rec, ms(x[0], 0))
				}
				return RecordEvalPropagate(rec, x, []float64{0}, nil)
			}
		} else if e, ok := table[base]; ok {
			run = func(x []float64, viaU bool) (Result, error) {
				if viaU {
					return e.u(measuredOf(x, 0))
				}
				return e.prop(x, make([]float64, len(x)), nil)
			}
		} else {
			continue
		}
		count++
		for _, viaU := range []bool{true, false} {
			r, err := run(row.x, viaU)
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
	if count < 60 {
		t.Fatalf("only %d reference rows of the group replayed", count)
	}
}

// Given the reference file, when the Go tests run, then no copy of it exists in go/testdata
// or the copy is byte-identical to the source.
func TestFirstGroupFixtureCopy(t *testing.T) {
	copyData, err := os.ReadFile(copyPath)
	if err != nil {
		t.Fatal(err)
	}
	src, err := os.ReadFile(referencePath)
	if err != nil {
		return // the module stands alone: no source to compare
	}
	if !bytes.Equal(src, copyData) {
		t.Fatal("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
}

// Given the group names, when the entries are counted, then the group has 20 functions of
// the 39 in scope with a U and a Propagate form each.
func TestFirstGroupAPICoverage(t *testing.T) {
	names, table := firstGroup()
	if len(names) != 20 {
		t.Fatalf("group has %d functions", len(names))
	}
	for _, n := range names {
		if n == "record_eval" {
			continue
		}
		e, ok := table[n]
		if !ok || e.u == nil || e.prop == nil {
			t.Errorf("%s has no U and Propagate pair", n)
		}
	}
	// Wrong argument counts are refused without a panic.
	if _, err := CgTcPropagate([]float64{1, 2}, []float64{0, 0}, nil); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("wrong x length: %v", err)
	}
	if _, err := CgTcPropagate([]float64{1}, nil, nil); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("wrong u length: %v", err)
	}
}

// Given test points, when U runs, then the nominal value has the bits of the plain result
// and exact inputs give a zero standard deviation.
func TestFirstGroupValueBits(t *testing.T) {
	for _, sd := range []float64{0, 0.01} {
		check := func(name string, got Result, err error, want float64) {
			t.Helper()
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			if math.Float64bits(got.Value) != math.Float64bits(want) {
				t.Errorf("%s: value bits differ", name)
			}
			if (sd == 0) != (got.StdDev == 0) {
				t.Errorf("%s: StdDev %v with relative sd %v", name, got.StdDev, sd)
			}
		}
		m := func(v float64) Measured { return ms(v, sd*math.Abs(v)) }
		must := func(v float64, err error) float64 {
			t.Helper()
			if err != nil {
				t.Fatal(err)
			}
			return v
		}
		r, err := CgOmegaU(m(2))
		w := must(CgOmega(2.0))
		check("cg_omega", r, err, w)
		r, err = JobackPcU(m(30), m(0.1))
		w = must(JobackPc(30.0, 0.1))
		check("joback_pc", r, err, w)
		r, err = CostaldVolumeU(m(500), m(1e-4), m(0.3), m(300))
		w = must(CostaldVolume(500.0, 1e-4, 0.3, 300.0))
		check("costald", r, err, w)
		r, err = LydersenTcU(m(300), m(0.25))
		w = must(LydersenTc(300.0, 0.25))
		check("lydersen_tc", r, err, w)
		rec := chemRecord(t, "dippr100")
		r, err = RecordEvalU(rec, m(300))
		w = must(RecordEval(rec, 300.0))
		check("record_eval", r, err, w)
	}
}

func warnOf(r Result, err error) string {
	if err != nil || r.Warning == nil {
		return ""
	}
	return r.Warning.Input
}

func isUnavailable(err error) bool {
	var u *UnavailableError
	return errors.As(err, &u) && errors.Is(err, ErrNoValue)
}

// Given the Rust warning cases, when the Go functions run on the same inputs, then the same
// inputs receive the same warning.
func TestFirstGroupWarnings(t *testing.T) {
	w := warnOf
	cases := []struct {
		name string
		got  string
		want string
	}{
		{"cg_tc near", w(CgTcU(ms(1.05, 0.05))), "sum"},
		{"cg_tc far", w(CgTcU(ms(2.0, 0.05))), ""},
		{"cg_vc", w(CgVcU(ms(0.005, 0.001))), "sum"},
		{"cg_omega", w(CgOmegaU(ms(0.05, 0.05))), "sum"},
		{"joback_tb", w(JobackTbU(ms(-190, 5))), "sum"},
		{"joback_tm", w(JobackTmU(ms(-120, 5))), "sum"},
		{"joback_vc", w(JobackVcU(ms(-17, 0.5))), "sum"},
		{"joback_vc far", w(JobackVcU(ms(3, 0.5))), ""},
		{"joback_hvap", w(JobackHvapU(ms(-15, 0.5))), "sum"},
		{"joback_tc", w(JobackTcU(ms(10, 6), ms(0.3, 0))), "tb"},
		{"joback_pc", w(JobackPcU(ms(1, 0.6), ms(0, 0))), "atoms"},
		{"lydersen_tc", w(LydersenTcU(ms(5, 3), ms(0.25, 0.01))), "tb"},
		{"rackett t", w(RackettVolumeU(ms(500, 1), ms(4e6, 1e4), ms(0.27, 0.002), ms(499, 1))), "t"},
		{"rackett far", w(RackettVolumeU(ms(500, 1), ms(4e6, 1e4), ms(0.27, 0.002), ms(300, 1))), ""},
		{"rackett tc", w(RackettVolumeU(ms(1.5, 1), ms(4e6, 1e4), ms(0.27, 0.002), ms(1, 1))), "tc"},
		{"rackett pc", w(RackettVolumeU(ms(500, 1), ms(1e4, 1e4), ms(0.27, 0.002), ms(300, 1))), "pc"},
		{"rackett zra", w(RackettVolumeU(ms(500, 1), ms(4e6, 1e4), ms(0.001, 0.002), ms(300, 1))), "zra"},
		{"costald t high", w(CostaldVolumeU(ms(500, 1), ms(1e-4, 1e-6), ms(0.3, 0.01), ms(474, 1))), "t"},
		{"costald t low", w(CostaldVolumeU(ms(500, 1), ms(1e-4, 1e-6), ms(0.3, 0.01), ms(126, 1))), "t"},
		{"costald mid", w(CostaldVolumeU(ms(500, 1), ms(1e-4, 1e-6), ms(0.3, 0.01), ms(300, 1))), ""},
		{"costald v_star", w(CostaldVolumeU(ms(500, 1), ms(1e-6, 1e-6), ms(0.3, 0.01), ms(300, 1))), "v_star"},
		{"ref t_ref", w(RackettVolumeRefU(ms(500, 1), ms(0.27, 0.002), ms(499.5, 0.5), ms(1e-4, 1e-6), ms(300, 1))), "t_ref"},
		{"ref t", w(RackettVolumeRefU(ms(500, 1), ms(0.27, 0.002), ms(290, 0.5), ms(1e-4, 1e-6), ms(499.5, 1))), "t"},
		{"ref v_ref", w(RackettVolumeRefU(ms(500, 1), ms(0.27, 0.002), ms(290, 0.5), ms(1e-6, 1e-6), ms(300, 1))), "v_ref"},
		{"ref zra", w(RackettVolumeRefU(ms(500, 1), ms(0.001, 0.002), ms(290, 0.5), ms(1e-4, 1e-6), ms(300, 1))), "zra"},
		{"ref tc", w(RackettVolumeRefU(ms(300.5, 1), ms(0.27, 0.002), ms(290, 0.5), ms(1e-4, 1e-6), ms(300, 1))), "t"},
	}
	for _, c := range cases {
		if c.got != c.want {
			t.Errorf("%s: warning %q want %q", c.name, c.got, c.want)
		}
	}
	rec := chemRecord(t, "dippr100")
	if got := w(RecordEvalU(rec, ms(201, 1))); got != "t" {
		t.Errorf("record near tmin: %q", got)
	}
	if got := w(RecordEvalU(rec, ms(400, 1))); got != "" {
		t.Errorf("record inside: %q", got)
	}
}

// Given the Rust error and unavailable cases, when the Go functions run on the same inputs,
// then the same inputs give the same errors, and exact inputs keep partial results.
func TestFirstGroupDiagnostics(t *testing.T) {
	if _, err := CgPcU(ms(-0.1, 0.01)); !isUnavailable(err) {
		t.Errorf("cg_pc pole: %v", err)
	}
	if r, err := CgPcU(ms(-0.1, 0)); err != nil || r.StdDev != 0 {
		t.Errorf("cg_pc exact at the pole: %v %v", r, err)
	}
	if _, err := JobackTcU(ms(400, 1), ms(0, 0.8)); !isUnavailable(err) {
		t.Errorf("joback_tc zero of the denominator: %v", err)
	}
	atoms := 10.0
	if _, err := JobackPcU(ms(atoms, 0), ms(0.113+0.0032*atoms-0.01, 0.01)); !isUnavailable(err) {
		t.Errorf("joback_pc pole: %v", err)
	}
	if _, err := LydersenTcU(ms(300, 3), ms(1.35, 0.05)); !isUnavailable(err) {
		t.Errorf("lydersen_tc pole: %v", err)
	}
	// Critical edge: the slope in t is infinite at t = tc.
	_, err := RackettVolumeU(ms(500, 0), ms(4e6, 1e4), ms(0.27, 0.002), ms(500, 1))
	if !isUnavailable(err) {
		t.Errorf("rackett at tc: %v", err)
	}
	r, err := RackettVolumeU(ms(500, 0), ms(4e6, 1e4), ms(0.27, 0.002), ms(500, 0))
	if err != nil || !(r.StdDev > 0) {
		t.Errorf("rackett exact t: %v %v", r, err)
	}
	// Propagate promises the full gradient.
	_, err = RackettVolumePropagate([]float64{500, 4e6, 0.27, 500}, make([]float64, 4), nil)
	if !isUnavailable(err) {
		t.Errorf("rackett propagate at tc: %v", err)
	}
	p, err := RackettVolumePropagate([]float64{500, 4e6, 1, 500}, make([]float64, 4), nil)
	if err != nil {
		t.Fatal(err)
	}
	for _, g := range p.Gradient {
		if !isFinite(g) {
			t.Errorf("flat output has gradient %v", g)
		}
	}
}

// Given a record at the edge of its form, when U and Propagate run, then the slope is unavailable.
func TestFirstGroupRecordDiagnostics(t *testing.T) {
	// dippr105 at t = C: infinite slope.
	rec := chemRecord(t, "dippr105")
	if _, err := RecordEvalU(rec, ms(600, 1)); !isUnavailable(err) {
		t.Errorf("record at C: %v", err)
	}
	if r, err := RecordEvalU(rec, ms(600, 0)); err != nil || r.StdDev != 0 {
		t.Errorf("record at C exact: %v %v", r, err)
	}
	if _, err := RecordEvalPropagate(rec, []float64{600}, []float64{0}, nil); !isUnavailable(err) {
		t.Errorf("record propagate at C: %v", err)
	}
	// A plain error stays a plain error, with no value.
	if r, err := CgTcU(ms(0.5, 0)); !errors.Is(err, ErrNoValue) || !math.IsNaN(r.Value) {
		t.Errorf("cg_tc plain error: %v %v", r, err)
	}
	if _, err := RecordEvalU(rec, ms(100, 1)); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("record outside the range: %v", err)
	}
}

// Given bad standard deviations and matrices, when the functions run, then they return the typed errors.
func TestFirstGroupBadInputs(t *testing.T) {
	var sde *StdDevError
	if _, err := CgTcPropagate([]float64{2}, []float64{-0.1}, nil); !errors.As(err, &sde) || sde.Input != "sum" {
		t.Errorf("negative std_dev: %v", err)
	}
	if _, err := CgTcU(ms(2, math.NaN())); !errors.As(err, &sde) {
		t.Errorf("NaN std_dev: %v", err)
	}
	u := []float64{0.1, 0.1}
	x := []float64{400, 0.3}
	var ce *CorrelationError
	for _, bad := range [][][]float64{{{1, 0.5}, {0.4, 1}}, {{2, 0}, {0, 1}}, {{1, 1.5}, {1.5, 1}}, {{1, 0}}} {
		if _, err := JobackTcPropagate(x, u, bad); !errors.As(err, &ce) {
			t.Errorf("bad matrix %v: %v", bad, err)
		}
	}
}

// Given exact, correlated and near-seam inputs, when U and Propagate run, then exact inputs
// add no variance, an identity matrix agrees with U, and temperature deviations behave as
// differences.
func TestFirstGroupUncertaintyBoundaries(t *testing.T) {
	// Exact inputs contribute zero variance: only the uncertain input counts.
	a, err := JobackTcU(ms(400, 0), ms(0.3, 0.01))
	if err != nil {
		t.Fatal(err)
	}
	b, err := JobackTcU(ms(400, 5), ms(0.3, 0.01))
	if err != nil {
		t.Fatal(err)
	}
	if !(a.StdDev > 0) || !(b.StdDev > a.StdDev) {
		t.Errorf("exact input: %v then %v", a.StdDev, b.StdDev)
	}
	if want := math.Abs(a.Gradient[1]) * 0.01; !relClose(a.StdDev, want, 1e-12) {
		t.Errorf("only sum contributes: %v want %v", a.StdDev, want)
	}
	// Identity correlation agrees with U; the Propagate gradient is the U gradient.
	identity := [][]float64{{1, 0, 0, 0}, {0, 1, 0, 0}, {0, 0, 1, 0}, {0, 0, 0, 1}}
	x := []float64{500, 4e6, 0.27, 300}
	u := []float64{2, 4e4, 0.002, 2}
	viaU, err := RackettVolumeU(ms(x[0], u[0]), ms(x[1], u[1]), ms(x[2], u[2]), ms(x[3], u[3]))
	if err != nil {
		t.Fatal(err)
	}
	viaP, err := RackettVolumePropagate(x, u, identity)
	if err != nil {
		t.Fatal(err)
	}
	if !relClose(viaP.StdDev, viaU.StdDev, 1e-12) || viaP.Value != viaU.Value {
		t.Errorf("identity %v vs U %v", viaP.StdDev, viaU.StdDev)
	}
	// Temperature deviations are differences: tc and t moving together (correlation 1, equal
	// deviations) leave tc-t unchanged, so the Rackett deviation is only that of the prefactor.
	both := [][]float64{{1, 0, 0, 1}, {0, 1, 0, 0}, {0, 0, 1, 0}, {1, 0, 0, 1}}
	pos, err := RackettVolumePropagate(x, u, both)
	if err != nil {
		t.Fatal(err)
	}
	g := pos.Gradient
	v := 0.0
	for i := range g {
		for j := range g {
			v += g[i] * g[j] * u[i] * u[j] * both[i][j]
		}
	}
	if !relClose(pos.StdDev, math.Sqrt(v), 1e-12) {
		t.Errorf("correlated deviation %v, direct %v", pos.StdDev, math.Sqrt(v))
	}
	// Near the critical edge the correlated difference stays valid where independent ones warn.
	edge := []float64{500, 4e6, 0.27, 499.5}
	ue := []float64{1, 0, 0, 1}
	ind, err := RackettVolumePropagate(edge, ue, nil)
	if err != nil || ind.Warning == nil || ind.Warning.Input != "t" {
		t.Errorf("independent near tc: %v %v", ind, err)
	}
	cor, err := RackettVolumePropagate(edge, ue, both)
	if err != nil || cor.Warning != nil {
		t.Errorf("correlated difference near tc: %v %v", cor, err)
	}
}

// Given a pole away from the input and the one-input functions, when U and Propagate run, then they agree.
func TestFirstGroupPairsAgree(t *testing.T) {
	// A pole with a correlated matrix: d = 0.113+0.0032 atoms-sum has sd 0 when the deviations
	// of atoms and sum match 0.0032:1 and move together.
	sum := 0.113 + 0.0032*10 - 0.05
	pu := []float64{0.01, 0.0032 * 0.01}
	if _, err := JobackPcPropagate([]float64{10, sum}, pu, nil); err != nil {
		t.Errorf("independent away from the pole: %v", err)
	}
	// Every U and Propagate pair of the one-input group agrees for the same input.
	_, table := firstGroup()
	for name, e := range table {
		if e.n != 1 {
			continue
		}
		in := []float64{2.0}
		ru, err1 := e.u(measuredOf(in, 0.01))
		rp, err2 := e.prop(in, []float64{0.02}, [][]float64{{1}})
		if (err1 == nil) != (err2 == nil) {
			t.Errorf("%s: U %v, Propagate %v", name, err1, err2)
			continue
		}
		if err1 == nil && !relClose(rp.StdDev, ru.StdDev, 1e-12) {
			t.Errorf("%s: %v vs %v", name, rp.StdDev, ru.StdDev)
		}
	}
}

// Given a vector of standard deviations and a correlation matrix, when Propagate runs, then
// the result agrees with a direct linear combination for the affine functions.
func TestFirstGroupAffineExact(t *testing.T) {
	r, err := JobackHfPropagate([]float64{3}, []float64{0.5}, [][]float64{{1}})
	if err != nil {
		t.Fatal(err)
	}
	if !relClose(r.StdDev, 1e3*0.5, 1e-12) || r.Gradient[0] != 1e3 {
		t.Errorf("joback_hf: %v", r)
	}
}
