package stats

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// pageExample is a Go code block of the page and the text block that follows it.
type pageExample struct {
	code, want string
}

// pageExamples returns every go block that a text block follows directly.
func pageExamples(doc string) []pageExample {
	pattern := regexp.MustCompile("(?s)```go\n(.*?)```\n\n```text\n(.*?)```")
	matches := pattern.FindAllStringSubmatch(doc, -1)
	found := make([]pageExample, 0, len(matches))
	for _, m := range matches {
		found = append(found, pageExample{code: m[1], want: strings.TrimSuffix(m[2], "\n")})
	}
	return found
}

// pageRun runs one Go program in a temporary module that points at this checkout.
func pageRun(t *testing.T, source string) string {
	t.Helper()
	root, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	mod := "module pagecheck\n\ngo 1.24\n\nrequire ricemath.com/descriptive-stats v0.0.0\n\n" +
		"replace ricemath.com/descriptive-stats => " + filepath.ToSlash(root) + "\n"
	for name, text := range map[string]string{"go.mod": mod, "main.go": source} {
		if writeErr := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o600); writeErr != nil {
			t.Fatal(writeErr)
		}
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off", "GOWORK=off")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, out)
	}
	return string(out)
}

// TestGoReadmeExamplesPrintTheShownResult runs each example block of go/README.md
// and compares its output with the text block that follows it.
func TestGoReadmeExamplesPrintTheShownResult(t *testing.T) {
	examples := pageExamples(docsRead(t, "README.md"))
	if len(examples) < 38 {
		t.Fatalf("got %d examples, want at least 38 (two programs and one per function)", len(examples))
	}
	var snippets []pageExample
	for _, e := range examples {
		if strings.Contains(e.code, "package main") {
			if got := strings.TrimSuffix(pageRun(t, e.code), "\n"); got != e.want {
				t.Errorf("program output:\n%s\nwant:\n%s", got, e.want)
			}
			continue
		}
		snippets = append(snippets, e)
	}
	var program strings.Builder
	program.WriteString("package main\n\nimport (\n\t\"fmt\"\n\n\tstats \"ricemath.com/descriptive-stats\"\n)\n\n")
	for i, e := range snippets {
		fmt.Fprintf(&program, "func ex%d() {\n\t%s\n}\n\n", i, strings.ReplaceAll(strings.TrimSuffix(e.code, "\n"), "\n", "\n\t"))
	}
	program.WriteString("func main() {\n")
	for i := range snippets {
		fmt.Fprintf(&program, "\tfmt.Println(\"@@%d\")\n\tex%d()\n", i, i)
	}
	program.WriteString("}\n")
	outputs := strings.Split(pageRun(t, program.String()), "@@")[1:]
	if len(outputs) != len(snippets) {
		t.Fatalf("got %d outputs for %d snippets", len(outputs), len(snippets))
	}
	for i, e := range snippets {
		_, got, _ := strings.Cut(outputs[i], "\n")
		if got = strings.TrimSuffix(got, "\n"); got != e.want {
			t.Errorf("example %d (%s): got %q, want %q", i, strings.SplitN(e.code, "\n", 2)[0], got, e.want)
		}
	}
}

// TestGoReadmeHasASectionForEveryFunction checks the section list of the page.
func TestGoReadmeHasASectionForEveryFunction(t *testing.T) {
	doc := docsRead(t, "README.md")
	for _, name := range []string{"Mean", "Median", "Rank", "Wilcoxon", "FisherOddsRatioInterval", "KendallTauBMerge"} {
		_, section, ok := strings.Cut(doc, "\n### `"+name+"`\n")
		if !ok {
			t.Errorf("README.md: no section for %s", name)
			continue
		}
		section, _, _ = strings.Cut(section, "\n### ")
		for _, label := range []string{"In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"} {
			if !strings.Contains(section, "**"+label+":**") {
				t.Errorf("README.md: section %s lacks %q", name, label)
			}
		}
	}
}
