package chemprops

import (
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func docsRead(t *testing.T, path string) string {
	t.Helper()
	return string(repoFile(t, path))
}

func docsExampleMismatch(document, source string) error {
	pattern := regexp.MustCompile(`(?s)(?:\A|\n)func (Example\w*)\(\) \{\n(.*?\n)\}`)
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
		if !strings.Contains(document, "```go\n"+code+"```\n") {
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
	portMap := regexp.MustCompile(`(?s)ports := map\[string\]any\{(.*?)\n\t\}`).FindStringSubmatch(source)
	if len(portMap) != 2 {
		t.Fatal("port map missing or unterminated")
	}
	names := regexp.MustCompile(`"([a-z0-9_]+)":\s*([A-Za-z0-9]+)`).FindAllStringSubmatch(portMap[1], -1)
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
	start := strings.Index(document, marker)
	if start < 0 {
		t.Fatal("output marker missing")
	}
	start += len(marker)
	err := docsExampleMismatch(document[:start]+"changed"+document[start:], source)
	line := strings.Count(document[:start], "\n") + 1
	if err == nil || !strings.Contains(err.Error(), fmt.Sprintf("docs/go.md line %d:", line)) {
		t.Fatalf("changed output: expected line %d, got %v", line, err)
	}
}

// Given the guide, when read, then the required sections and numerical limits are explicit.
func TestDocsGoSectionsAndAccuracy(t *testing.T) {
	document := docsRead(t, "docs/go.md")
	for _, phrase := range []string{
		"\n## Status\n", "\n## Use\n", "\n## API\n", "\n## Errors\n",
		"\n## Results and bits\n", "\n## Tests\n", "\n## Example\n",
		"Go 1.24 or newer", "go get ricemath.com/chem-props@latest", "standard library only",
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

func docsLocal(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// docsReadmeMismatch checks the sections, the go block and the text block of a README.
func docsReadmeMismatch(readme, source string) error {
	if !strings.HasPrefix(readme, "# chemprops, for Go\n") {
		return fmt.Errorf("README.md: missing title")
	}
	last := 0
	for _, heading := range []string{
		"## Install", "## Quick start", "## Functions", "## Errors", "## Number types",
		"## Accuracy", "## Release notes", "## Help", "## Technical notes",
	} {
		at := strings.Index(readme, "\n"+heading+"\n")
		if at < 0 || at <= last {
			return fmt.Errorf("README.md: heading %q missing or out of order", heading)
		}
		last = at
	}
	pattern := regexp.MustCompile(`(?s)(?:\A|\n)func (Example\w*)\(\) \{\n(.*?\n)\}`)
	for _, example := range pattern.FindAllStringSubmatch(source, -1) {
		_, body, ok := strings.Cut(example[2], "\t// docs:start\n")
		if !ok {
			continue
		}
		code, rest, _ := strings.Cut(body, "\t// docs:end\n")
		code = strings.TrimPrefix(strings.ReplaceAll(code, "\n\t", "\n"), "\t")
		want := "func main() {\n\t" + strings.ReplaceAll(strings.TrimSuffix(code, "\n"), "\n", "\n\t") + "\n}\n```\n"
		if !strings.Contains(readme, want) {
			return fmt.Errorf("README.md: go block differs from %s", example[1])
		}
		_, output, ok := strings.Cut(rest, "\t// Output:\n")
		if !ok {
			return fmt.Errorf("%s: missing Output", example[1])
		}
		var outputs []string
		for _, line := range strings.Split(strings.TrimSuffix(output, "\n"), "\n") {
			outputs = append(outputs, strings.TrimPrefix(line, "\t// "))
		}
		start := strings.Index(readme, "```text\n")
		if start < 0 {
			return fmt.Errorf("README.md: missing text block")
		}
		block, _, _ := strings.Cut(readme[start+len("```text\n"):], "```\n")
		got := strings.Split(strings.TrimSuffix(block, "\n"), "\n")
		for i, line := range outputs {
			if i >= len(got) || got[i] != line {
				return fmt.Errorf("README.md line %d: expected %q", strings.Count(readme[:start], "\n")+2+i, line)
			}
		}
		if len(got) != len(outputs) {
			return fmt.Errorf("README.md: expected %d output lines, got %d", len(outputs), len(got))
		}
		return nil
	}
	return fmt.Errorf("no marked example")
}

// Given the head, when the README is checked, then sections, code and output match the first marked example.
func TestDocsGoReadme(t *testing.T) {
	if err := docsReadmeMismatch(docsLocal(t, "README.md"), docsLocal(t, "example_test.go")); err != nil {
		t.Fatal(err)
	}
}

// Given a README output block that differs, when checked, then the check fails and names the line.
func TestDocsGoReadmeRejectsChangedOutput(t *testing.T) {
	readme := docsLocal(t, "README.md")
	marker := "```text\n"
	at := strings.Index(readme, marker) + len(marker)
	err := docsReadmeMismatch(readme[:at]+"changed"+readme[at:], docsLocal(t, "example_test.go"))
	line := strings.Count(readme[:at], "\n") + 1
	if err == nil || !strings.Contains(err.Error(), fmt.Sprintf("README.md line %d:", line)) {
		t.Fatalf("expected line %d, got %v", line, err)
	}
}

// Given the guides, when links are read, then each is https or a relative file in this folder.
func TestDocsGoLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		text := regexp.MustCompile("(?s)```.*?```|`[^`\n]*`").ReplaceAllString(docsLocal(t, name), "")
		for _, m := range link.FindAllStringSubmatch(text, -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: bad link %q", name, target)
				continue
			}
			if _, err := os.Stat(filepath.FromSlash(target)); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

// Given the changelog, when read, then its top version equals Version and it names the tag form.
func TestDocsGoChangelogVersion(t *testing.T) {
	text := docsLocal(t, "CHANGELOG.md")
	top := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if len(top) < 2 || top[1] != Version {
		t.Fatalf("top version %v, want %s", top, Version)
	}
	if !strings.Contains(text, "`go/v<version>`") {
		t.Error("tag form go/v<version> missing")
	}
}

// Given the folder, when read, then no file tells a replace line for the module.
func TestDocsGoNoReplaceLine(t *testing.T) {
	forbidden := []string{"replace " + "ricemath.com/chem-props", "github.com/ricemath/ricemath-chem-props-rust" + "/go"}
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	for _, e := range entries {
		if e.IsDir() {
			continue
		}
		text := docsLocal(t, e.Name())
		for _, f := range forbidden {
			if strings.Contains(text, f) {
				t.Errorf("%s contains %q", e.Name(), f)
			}
		}
	}
}
