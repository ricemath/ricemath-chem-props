package chemprops

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-chem-props-rust/go/internal/fixture"
)

type replayTB interface {
	Helper()
	Fatalf(string, ...any)
	Errorf(string, ...any)
}
type row struct {
	key         string
	id          int
	t           float64
	x           []float64
	i           int
	want        string
	o, scale, k float64
}
type replayCase struct {
	id     int
	fields map[string]string
}
type replayReport struct {
	rows, errorRows int
	worstError      float64
}

func fileOf[T Float]() string {
	if is32[T]() {
		return "values_f32.tsv"
	}
	return "values.tsv"
}

func table(t replayTB, name, columns string) *fixture.Table {
	t.Helper()
	data, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		t.Fatalf("%s: %v", name, err)
	}
	if strings.Join(data.Columns, "\t") != columns {
		t.Fatalf("%s: column line", name)
	}
	return data
}

func number(t replayTB, s string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(s)
	if err != nil {
		t.Fatalf("bad value %q: %v", s, err)
	}
	if !ok {
		return math.NaN()
	}
	return v
}

func numbers(t replayTB, s string) []float64 {
	t.Helper()
	v, err := fixture.Floats(s, ",")
	if err != nil {
		t.Fatalf("bad list %q: %v", s, err)
	}
	return v
}

// rows reads every row for T; absent temperatures and error-row bounds are NaN.
func rows[T Float](t replayTB) []row {
	data := table(t, fileOf[T](), "function\tcase\tt\tx\ti\terror\to\tscale\tk")
	out := make([]row, 0, len(data.Rows))
	for _, f := range data.Rows {
		r := row{key: f[0], id: int(number(t, f[1])), t: number(t, f[2]), x: numbers(t, f[3]), i: -1, want: f[5], o: math.NaN(), scale: math.NaN(), k: math.NaN()}
		if f[4] != "-" {
			r.i = int(number(t, f[4]))
		}
		if r.want == "-" {
			r.o, r.scale, r.k = number(t, f[6]), number(t, f[7]), number(t, f[8])
		}
		out = append(out, r)
	}
	return out
}

func cases(t replayTB) map[int]replayCase {
	out := make(map[int]replayCase)
	for _, f := range table(t, "cases.tsv", "case\tfield\tvalues").Rows {
		id := int(number(t, f[0]))
		c, ok := out[id]
		if !ok {
			c = replayCase{id: id, fields: make(map[string]string)}
		}
		c.fields[f[1]] = f[2]
		out[id] = c
	}
	return out
}

// get returns an empty list when a field is missing, matching Case::get.
func (c replayCase) get(t replayTB, name string) []float64 {
	s, ok := c.fields[name]
	if !ok {
		return nil
	}
	return numbers(t, s)
}

func conv[T Float](v []float64) []T {
	out := make([]T, len(v))
	for i, x := range v {
		out[i] = fromF64[T](x)
	}
	return out
}

func errorMatches(want string, got error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var invalid *InvalidInputError
		return errors.As(got, &invalid) && invalid.Name == name
	}
	return errors.Is(got, ErrNoValue)
}

// replay supports all Rust call shapes through case parameters, temperature and
// extra arguments. Slice results allow column i to select multiple outputs.
// Route O uses |y-o| <= k*eps*scale, rejecting NaN and requiring exact zero
// error at scale zero. Route S agrees with O in the fixture generator.
// worstError is measured in eps*scale units, as in PLAN.md's accuracy table.
func replay[T Float](t replayTB, function string, f func(replayCase, T, []T) ([]T, error)) replayReport {
	t.Helper()
	all := cases(t)
	report := replayReport{}
	failures := make([]string, 0)
	for _, r := range rows[T](t) {
		if r.key != function {
			continue
		}
		report.rows++
		at := fmt.Sprintf("%s %s case %d t %g x %v i %d", fileOf[T](), r.key, r.id, r.t, r.x, r.i)
		c, ok := all[r.id]
		if !ok || c.id != r.id {
			t.Fatalf("%s: no case %d", at, r.id)
		}
		got, err := f(c, fromF64[T](r.t), conv[T](r.x))
		if r.want != "-" {
			report.errorRows++
			if !errorMatches(r.want, err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", at, r.want, err))
			}
			continue
		}
		y := math.NaN()
		if err == nil && r.i >= 0 && r.i < len(got) {
			y = float64(got[r.i])
		}
		delta := math.Abs(y - r.o)
		unit := float64(epsilon[T]()) * r.scale
		ratio := 0.0
		if delta != 0 {
			ratio = delta / unit
		}
		report.worstError = math.Max(report.worstError, ratio)
		bound := r.k * float64(epsilon[T]()) * r.scale
		if err != nil || !(delta <= bound) {
			failures = append(failures, fmt.Sprintf("%s: route O got %g error %v oracle %g delta %g bound %g", at, y, err, r.o, delta, bound))
		}
	}
	if report.rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	if len(failures) != 0 {
		t.Errorf("failed rows: %s %s (%d)\n%s", fileOf[T](), function, len(failures), strings.Join(failures, "\n"))
	}
	return report
}

// capture lets guard tests inspect the single aggregated error without failing t.
type replayCapture struct {
	*testing.T
	messages []string
}

func (c *replayCapture) Errorf(format string, args ...any) {
	c.messages = append(c.messages, fmt.Sprintf(format, args...))
}

// Given oracle rows, when replayed unchanged or perturbed, then bounds accept
// the oracle and reject changed values, wrong errors, NaN and missing outputs.
func TestReplayGuard(t *testing.T) {
	testReplayGuard[float64](t)
	testReplayGuard[float32](t)
}

func testReplayGuard[T Float](t *testing.T) {
	keys := make(map[string][]row)
	for _, r := range rows[T](t) {
		keys[r.key] = append(keys[r.key], r)
	}
	for key, rr := range keys {
		for mode := range 6 {
			capture := &replayCapture{T: t}
			index := 0
			report := replay[T](capture, key, func(c replayCase, _ T, _ []T) ([]T, error) {
				r := rr[index]
				index++
				if c.id != r.id {
					t.Fatal("case id")
				}
				_ = conv[T](c.get(t, "coef"))
				if r.want != "-" {
					if mode == 2 {
						return nil, &InvalidInputError{Name: "wrong"}
					}
					if name, ok := strings.CutPrefix(r.want, "InvalidInput:"); ok {
						return nil, &InvalidInputError{Name: name}
					}
					return nil, &NoValueError{}
				}
				value := fromF64[T](r.o)
				if mode == 1 {
					value = fromF64[T](r.o * (1 + 1e-6))
				}
				if mode == 3 {
					value = fromF64[T](math.NaN())
				}
				if mode == 4 {
					return nil, nil
				}
				if mode == 5 {
					return nil, &NoValueError{}
				}
				out := make([]T, r.i+1)
				out[r.i] = value
				return out, nil
			})
			if report.rows != len(rr) {
				t.Fatal("row count")
			}
			if mode == 0 {
				if len(capture.messages) != 0 {
					t.Fatal(capture.messages)
				}
				t.Logf("%s %s: %+v", fileOf[T](), key, report)
			} else if len(capture.messages) != 1 || !strings.HasPrefix(capture.messages[0], "failed rows") {
				t.Fatalf("mode %d: %v", mode, capture.messages)
			}
		}
	}
	capture := &replayCapture{T: t}
	replay[T](capture, "absent", func(replayCase, T, []T) ([]T, error) { t.Fatal("unexpected call"); return nil, nil })
	if len(capture.messages) != 1 {
		t.Fatal("missing function accepted")
	}
}
