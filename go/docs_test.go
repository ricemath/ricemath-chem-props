package chemprops

import (
	"fmt"
	"io/fs"
	"os"
	"regexp"
	"strings"
	"testing"
)

func docsRead(t *testing.T, path string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS(".."), path)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func docsBlocks(document, language string) []string {
	pattern := regexp.MustCompile("(?m)^```" + language + "\\n([\\s\\S]*?)^```$")
	matches := pattern.FindAllStringSubmatch(document, -1)
	blocks := make([]string, 0, len(matches))
	for _, match := range matches {
		blocks = append(blocks, match[1])
	}
	return blocks
}

func docsExampleMismatch(document, source string) error {
	pattern := regexp.MustCompile(`(?ms)^func (Example\w*)\(\) \{\n(.*?)^\}`)
	outputs := make([]string, 0, 2)
	marked := 0
	for _, example := range pattern.FindAllStringSubmatch(source, -1) {
		_, body, ok := strings.Cut(example[2], "\t// docs:start\n")
		if !ok {
			continue
		}
		code, rest, ok := strings.Cut(body, "\t// docs:end\n")
		if !ok {
			return fmt.Errorf("%s: missing docs:end", example[1])
		}
		code = strings.TrimPrefix(strings.ReplaceAll(code, "\n\t", "\n"), "\t")
		found := false
		for _, block := range docsBlocks(document, "go") {
			found = found || block == code
		}
		if !found {
			return fmt.Errorf("%s: marked code missing from a go block", example[1])
		}
		_, output, ok := strings.Cut(rest, "\t// Output:\n")
		if !ok {
			return fmt.Errorf("%s: missing Output", example[1])
		}
		for _, line := range strings.Split(strings.TrimSuffix(output, "\n"), "\n") {
			line, ok = strings.CutPrefix(line, "\t// ")
			if !ok {
				return fmt.Errorf("%s: malformed output line", example[1])
			}
			outputs = append(outputs, line)
		}
		marked++
	}
	if marked != 2 {
		return fmt.Errorf("expected two marked examples, got %d", marked)
	}
	return docsOutputMismatch(document, outputs)
}

func docsOutputMismatch(document string, outputs []string) error {
	marker := "<!-- expected output of go/example_test.go -->\n\n```text\n"
	before, after, ok := strings.Cut(document, marker)
	if !ok {
		return fmt.Errorf("missing expected output block")
	}
	output, _, ok := strings.Cut(after, "\n```\n")
	if !ok {
		return fmt.Errorf("unterminated expected output block")
	}
	got := strings.Split(output, "\n")
	for i, want := range outputs {
		if i >= len(got) || got[i] != want {
			return fmt.Errorf("docs/go.md line %d: expected %q", strings.Count(before+marker, "\n")+i+1, want)
		}
	}
	if len(got) != len(outputs) {
		return fmt.Errorf("docs/go.md: expected %d output lines, got %d", len(outputs), len(got))
	}
	return nil
}

// Given the marked examples, when the guide is checked, then code and output match exactly.
func TestDocsGoHoldsTheExample(t *testing.T) {
	if err := docsExampleMismatch(docsRead(t, "docs/go.md"), docsRead(t, "go/example_test.go")); err != nil {
		t.Fatal(err)
	}
}

// Given the Rust-to-Go port map, when the guide is checked, then all 60 names are present.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	document := docsRead(t, "docs/go.md")
	source := docsRead(t, "go/vaporization_test.go")
	_, ports, ok := strings.Cut(source, "ports := map[string]any{")
	if !ok {
		t.Fatal("port map missing")
	}
	ports, _, ok = strings.Cut(ports, "\n\t}")
	if !ok {
		t.Fatal("port map is unterminated")
	}
	names := regexp.MustCompile(`"([a-z0-9_]+)":\s*([A-Za-z0-9]+)`).FindAllStringSubmatch(ports, -1)
	if len(names) != 60 {
		t.Fatalf("expected 60 ports, got %d", len(names))
	}
	for _, name := range names {
		for _, identifier := range name[1:] {
			if !strings.Contains(document, "`"+identifier+"`") {
				t.Errorf("docs/go.md missing %s", identifier)
			}
		}
	}
}

// Given an edited output line, when checked, then the guide check rejects it and names its line.
func TestDocsGoRejectsChangedOutput(t *testing.T) {
	document, source := docsRead(t, "docs/go.md"), docsRead(t, "go/example_test.go")
	marker := "<!-- expected output of go/example_test.go -->\n\n```text\n"
	before, after, ok := strings.Cut(document, marker)
	if !ok {
		t.Fatal("output marker missing")
	}
	_, rest, ok := strings.Cut(after, "\n")
	if !ok {
		t.Fatal("first output line missing")
	}
	changed := before + marker + "changed\n" + rest
	err := docsExampleMismatch(changed, source)
	line := strings.Count(before+marker, "\n") + 1
	if err == nil || !strings.Contains(err.Error(), fmt.Sprintf("docs/go.md line %d:", line)) {
		t.Fatalf("changed output: expected line %d, got %v", line, err)
	}
}

// Given the guide, when read, then the required sections and numerical limits are explicit.
func TestDocsGoSectionsAndAccuracy(t *testing.T) {
	document := docsRead(t, "docs/go.md")
	for _, section := range []string{"Status", "Use", "API", "Errors", "Results and bits", "Tests", "Example"} {
		if !strings.Contains(document, "\n## "+section+"\n") {
			t.Errorf("missing section %s", section)
		}
	}
	for _, phrase := range []string{
		"Go 1.24 or newer", "not published", "standard library only",
		"within the tolerance of its fixture row", "same bounds as the Rust tests",
		"not guaranteed to be bit-identical to Rust", "T(x*y) + z",
		"FMA (fused multiply-add)",
	} {
		if !strings.Contains(document, phrase) {
			t.Errorf("missing statement %q", phrase)
		}
	}
	if strings.Contains(document, "TODO") {
		t.Error("guide contains TODO")
	}
}
