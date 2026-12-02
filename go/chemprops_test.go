package chemprops

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-chem-props-rust/go/internal/fixture"
)

// Given module metadata, when read, then version, module path and dependency rules match.
func TestVersionAndModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-chem-props-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module definition")
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

// Given wrapped typed errors, when inspected, then sentinel identity, fields and Rust text survive.
func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "t", Reason: "must be finite"}
	missing := &NoValueError{Reason: "overflow"}
	for _, tc := range []struct {
		err, own, other error
		text            string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input t: must be finite"},
		{missing, ErrNoValue, ErrInvalidInput, "no value: overflow"},
	} {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, errors.New("other")) {
			t.Fatal("sentinel mismatch")
		}
		if tc.err.Error() != tc.text {
			t.Fatalf("error text: %s", tc.err)
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInputError fields lost")
	}
	var gotMissing *NoValueError
	if !errors.As(fmt.Errorf("wrapped: %w", missing), &gotMissing) || *gotMissing != *missing {
		t.Fatal("NoValueError fields lost")
	}
}

// Given shared fixtures, when read, then every row count and header matches.
func TestFixtureTables(t *testing.T) {
	for _, tc := range []struct {
		name, header string
		rows         int
	}{
		{"cases.tsv", "case\tfield\tvalues", 1324},
		{"records.tsv", "record\tline", 28},
		{"values.tsv", "function\tcase\tt\tx\ti\terror\to\tscale\tk", 1114},
		{"values_f32.tsv", "function\tcase\tt\tx\ti\terror\to\tscale\tk", 1114},
	} {
		table, err := fixture.Read("../tests/fixtures/" + tc.name)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != tc.rows || !slices.Equal(table.Columns, strings.Split(tc.header, "\t")) {
			t.Fatalf("%s: %d rows, columns %v", tc.name, len(table.Rows), table.Columns)
		}
		for i, name := range table.Columns {
			if table.Col(name) != i {
				t.Fatal("wrong column index")
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("missing column found")
		}
	}
}

// Given malformed or missing input, when read, then errors are returned; literal fields survive.
func TestFixtureReadErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, content := range []string{"", "a\tb\n1\n", "a\tb\n1\t2\t3\n", "# comment\n"} {
		if err := os.WriteFile(path, []byte(content), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted %q", content)
		}
	}
	if _, err := fixture.Read(path + ".missing"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("missing file: %v", err)
	}
	if err := os.WriteFile(path, []byte("# comment\na\tb\n# ignored\n\"1\"\t\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil || len(table.Rows) != 1 || table.Rows[0][0] != "\"1\"" || table.Rows[0][1] != "" {
		t.Fatalf("empty trailing field: %v, %v", table, err)
	}
}

// Given numeric fields, when parsed, then absence, special values and invalid lists are handled.
func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"nan", "inf", "-inf", "1.25", "-"} {
		value, ok, err := fixture.Float(field)
		if err != nil || ok != (field != "-") {
			t.Fatalf("%s: %v, %v", field, ok, err)
		}
		if (field == "nan" && !math.IsNaN(value)) || (field == "inf" && !math.IsInf(value, 1)) || (field == "-inf" && !math.IsInf(value, -1)) || (field == "1.25" && value != 1.25) {
			t.Fatalf("%s: %g", field, value)
		}
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("accepted bad float")
	}
	values, err := fixture.Floats("1;2", ";")
	if err != nil || !slices.Equal(values, []float64{1, 2}) {
		t.Fatalf("list: %v, %v", values, err)
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatalf("absent list: %v, %v", values, err)
	}
	for _, field := range []string{"bad", "1,-", "1,", ""} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("accepted list %q", field)
		}
	}
}
