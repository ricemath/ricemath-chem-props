package chemprops

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"strings"
	"testing"
)

var readmeBlock = regexp.MustCompile("(?s)```go\n(.*?)```\n\n```text\n(.*?)\n```\n")

type readmeExample struct{ code, want string }

func readmeExamples(readme string) []readmeExample {
	var list []readmeExample
	for _, m := range readmeBlock.FindAllStringSubmatch(readme, -1) {
		list = append(list, readmeExample{m[1], m[2]})
	}
	return list
}

func readmeGo() string {
	if path, err := exec.LookPath("go"); err == nil {
		return path
	}
	return filepath.Join(runtime.GOROOT(), "bin", "go")
}

// readmeRun runs one main package in a temporary folder of this module and returns its output.
func readmeRun(source string) (string, error) {
	dir, err := os.MkdirTemp(".", "readmerun")
	if err != nil {
		return "", err
	}
	defer os.RemoveAll(dir)
	if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); err != nil {
		return "", err
	}
	out, err := exec.Command(readmeGo(), "run", "./"+dir).CombinedOutput()
	return strings.TrimRight(string(out), "\n"), err
}

// readmeMismatch runs every example block of the page and compares its output with the block after it.
func readmeMismatch(readme string) error {
	program := "package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\t\"math\"\n\n\tchemprops \"ricemath.com/chem-props\"\n)\n\nvar _ = errors.Is\nvar _ = math.Pi\n\n"
	var snippets []readmeExample
	for _, ex := range readmeExamples(readme) {
		if strings.HasPrefix(ex.code, "package main") {
			got, err := readmeRun(ex.code)
			if err != nil {
				return fmt.Errorf("complete program failed: %v\n%s", err, got)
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
		return fmt.Errorf("snippets failed: %v\n%s", err, got)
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
	if count != 61 {
		t.Errorf("expected 61 exported functions, found %d", count)
	}
}
