package chemprops

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

var readmeBlock = regexp.MustCompile("```go\n([^`]*)```\n\n```text\n([^`]*)\n```\n")

type readmeExample struct{ code, want string }

func readmeExamples(readme string) []readmeExample {
	found := readmeBlock.FindAllStringSubmatch(readme, -1)
	list := make([]readmeExample, 0, len(found))
	for _, m := range found {
		list = append(list, readmeExample{m[1], m[2]})
	}
	return list
}

// readmeRun runs one main package in a temporary folder of this module and returns its output.
func readmeRun(source string) (output string, err error) {
	dir, err := os.MkdirTemp(".", "readmerun")
	if err != nil {
		return "", err
	}
	defer func() {
		if rmErr := os.RemoveAll(dir); rmErr != nil && err == nil {
			err = rmErr
		}
	}()
	if writeErr := os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); writeErr != nil {
		return "", writeErr
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	out, runErr := cmd.CombinedOutput()
	return strings.TrimRight(string(out), "\n"), runErr
}

// readmeMismatch runs every example block of the page and compares its output with the block after it.
func readmeMismatch(readme string) error {
	program := "package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\t\"math\"\n\n\tchemprops \"ricemath.com/chem-props\"\n)\n\nvar _ = errors.Is\nvar _ = math.Pi\n\n"
	var snippets []readmeExample
	for _, ex := range readmeExamples(readme) {
		if strings.HasPrefix(ex.code, "package main") {
			got, err := readmeRun(ex.code)
			if err != nil {
				return fmt.Errorf("complete program failed: %w\n%s", err, got)
			}
			if got != ex.want {
				return fmt.Errorf("complete program printed %q, page shows %q", got, ex.want)
			}
			continue
		}
		snippets = append(snippets, ex)
	}
	main := "func main() {\n"
	for i, ex := range snippets {
		program += fmt.Sprintf("func ex%d() {\n%s}\n\n", i, ex.code)
		main += fmt.Sprintf("\tfmt.Println(\"=== %d\")\n\tex%d()\n", i, i)
	}
	got, err := readmeRun(program + main + "}\n")
	if err != nil {
		return fmt.Errorf("snippets failed: %w\n%s", err, got)
	}
	chunks := strings.Split(got, "=== ")[1:]
	if len(chunks) != len(snippets) {
		return fmt.Errorf("expected %d outputs, got %d", len(snippets), len(chunks))
	}
	for i, chunk := range chunks {
		_, output, _ := strings.Cut(chunk, "\n")
		if strings.TrimRight(output, "\n") != snippets[i].want {
			return fmt.Errorf("snippet %d printed %q, page shows %q", i, output, snippets[i].want)
		}
	}
	return nil
}

// Given the page examples, when the tests run, then each example runs and prints what the page shows.
func TestReadmeExamplesPrintTheShownOutput(t *testing.T) {
	if err := readmeMismatch(docsLocal(t, "README.md")); err != nil {
		t.Fatal(err)
	}
}

// Given a page whose shown output is changed, when checked, then the check fails.
func TestReadmeExamplesRejectChangedOutput(t *testing.T) {
	readme := docsLocal(t, "README.md")
	at := strings.Index(readme, "```text\n") + len("```text\n")
	if err := readmeMismatch(readme[:at] + "changed " + readme[at:]); err == nil {
		t.Fatal("changed output was accepted")
	}
}

// Given the exported functions, when the page is read, then each has a section with the seven parts.
func TestReadmeHasASectionForEveryFunction(t *testing.T) {
	readme := docsLocal(t, "README.md")
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	declared := regexp.MustCompile(`(?m)^func ([A-Z]\w*)(?:\[T Float\])?\(`)
	count := 0
	for _, e := range entries {
		if e.IsDir() || strings.HasSuffix(e.Name(), "_test.go") || !strings.HasSuffix(e.Name(), ".go") {
			continue
		}
		for _, m := range declared.FindAllStringSubmatch(docsLocal(t, e.Name()), -1) {
			count++
			_, section, ok := strings.Cut(readme, "\n### `"+m[1]+"`\n")
			if !ok {
				t.Errorf("no section for %s", m[1])
				continue
			}
			section, _, _ = strings.Cut(section, "\n### ")
			for _, part := range []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"} {
				if !strings.Contains(section, part) {
					t.Errorf("section %s has no %s", m[1], part)
				}
			}
		}
	}
	if count != 115 {
		t.Errorf("expected 115 exported functions, found %d", count)
	}
}
