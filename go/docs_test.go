package stats

import (
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func docsRead(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// docsMismatch reports the document line of the first output difference.
func docsMismatch(doc, want string) string {
	const marker = "<!-- expected output of go/example_test.go -->\n"
	before, after, ok := strings.Cut(doc, marker)
	if !ok || !strings.HasPrefix(after, "```text\n") {
		return "missing expected output text block"
	}
	got, _, closed := strings.Cut(strings.TrimPrefix(after, "```text\n"), "\n```")
	if !closed {
		return "unclosed expected output text block"
	}
	gotLines, wantLines := strings.Split(got, "\n"), strings.Split(want, "\n")
	firstLine := strings.Count(before, "\n") + 3
	for i := 0; i < max(len(gotLines), len(wantLines)); i++ {
		g, w := "<missing>", "<missing>"
		if i < len(gotLines) {
			g = gotLines[i]
		}
		if i < len(wantLines) {
			w = wantLines[i]
		}
		if g != w {
			return fmt.Sprintf("docs/go.md:%d: output line %d: got %q, want %q", firstLine+i, i+1, g, w)
		}
	}
	return ""
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := docsRead(t, "example_test.go")
	pattern := regexp.MustCompile(`(?ms)^func (Example\w*)\(\) \{\n\t// docs:start\n(.*?)\t// docs:end\n\n\t// Output:\n(.*?)^\}`)
	matches := pattern.FindAllStringSubmatch(source, -1)
	if len(matches) != 2 {
		t.Fatalf("got %d marked examples with Output blocks, want 2", len(matches))
	}
	outputs := make([]string, 0, len(matches))
	for _, match := range matches {
		code := strings.TrimPrefix(strings.ReplaceAll(match[2], "\n\t", "\n"), "\t")
		if !strings.Contains(doc, "```go\n"+code+"```") {
			t.Errorf("%s: marked code differs from docs/go.md", match[1])
		}
		output := strings.TrimPrefix(strings.ReplaceAll(match[3], "\n\t// ", "\n"), "\t// ")
		outputs = append(outputs, strings.TrimSuffix(output, "\n"))
	}
	if issue := docsMismatch(doc, strings.Join(outputs, "\n")); issue != "" {
		t.Error(issue)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	ports := docsRead(t, "wilcoxon_test.go")
	pattern := regexp.MustCompile(`"([a-z_]+)": ([A-Z][A-Za-z]+)\[float64\]`)
	matches := pattern.FindAllStringSubmatch(ports, -1)
	if len(matches) != 36 {
		t.Fatalf("port map has %d functions, want 36", len(matches))
	}
	for _, match := range matches {
		if !strings.Contains(doc, "| `"+match[1]+"` | `"+match[2]+"` |") {
			t.Errorf("docs/go.md: missing API mapping %s to %s", match[1], match[2])
		}
	}
}

// docsExampleParts returns the first marked example code and its output lines.
func docsExampleParts(t *testing.T) (code, output string) {
	t.Helper()
	source := docsRead(t, "example_test.go")
	pattern := regexp.MustCompile(`(?ms)^func Example\w*\(\) \{\n\t// docs:start\n(.*?)\t// docs:end\n\n\t// Output:\n(.*?)^\}`)
	match := pattern.FindStringSubmatch(source)
	if match == nil {
		t.Fatal("no marked example in example_test.go")
	}
	code = strings.TrimPrefix(strings.ReplaceAll(match[1], "\n\t", "\n"), "\t")
	output = strings.TrimPrefix(strings.ReplaceAll(match[2], "\n\t// ", "\n"), "\t// ")
	return code, strings.TrimSuffix(output, "\n")
}

// docsFenced returns the body of the first fenced block with the given tag.
func docsFenced(doc, tag string) (string, bool) {
	_, after, ok := strings.Cut(doc, "```"+tag+"\n")
	if !ok {
		return "", false
	}
	body, _, closed := strings.Cut(after, "```\n")
	return body, closed
}

// docsLineDiff names the first line where got and want differ.
func docsLineDiff(file, got, want string) string {
	gotLines, wantLines := strings.Split(got, "\n"), strings.Split(want, "\n")
	for i := 0; i < max(len(gotLines), len(wantLines)); i++ {
		g, w := "<missing>", "<missing>"
		if i < len(gotLines) {
			g = gotLines[i]
		}
		if i < len(wantLines) {
			w = wantLines[i]
		}
		if g != w {
			return fmt.Sprintf("%s: line %d: got %q, want %q", file, i+1, g, w)
		}
	}
	return ""
}

func TestGoReadmeHasSectionsInOrder(t *testing.T) {
	doc := docsRead(t, "README.md")
	if !strings.HasPrefix(doc, "# ricemath-descriptive-stats, for Go\n\n**Languages:**") {
		t.Error("README.md: title and Languages line missing")
	}
	pos := 0
	for _, name := range []string{"Install", "Quick start", "Functions", "Errors", "Number types", "Accuracy", "Release notes", "Help", "Technical notes"} {
		i := strings.Index(doc[pos:], "\n## "+name+"\n")
		if i < 0 {
			t.Fatalf("README.md: section %q missing or out of order", name)
		}
		pos += i + 1
	}
}

func TestGoReadmeHoldsTheExample(t *testing.T) {
	doc := docsRead(t, "README.md")
	code, output := docsExampleParts(t)
	examples := pageExamples(doc)
	if len(examples) == 0 {
		t.Fatal("README.md: no go block")
	}
	program := examples[0].code
	_, body, ok := strings.Cut(program, "func main() {\n")
	if !ok {
		t.Fatal("README.md: go block has no func main")
	}
	body = strings.TrimSuffix(body, "}\n")
	body = strings.TrimPrefix(strings.ReplaceAll(body, "\n\t", "\n"), "\t")
	if issue := docsLineDiff("README.md go block", body, code); issue != "" {
		t.Error(issue)
	}
	if issue := docsLineDiff("README.md text block", examples[0].want, output); issue != "" {
		t.Error(issue)
	}
}

func TestDocsLineDiffNamesTheLine(t *testing.T) {
	if got := docsLineDiff("README.md", "a\nb", "a\nc"); !strings.HasPrefix(got, "README.md: line 2:") {
		t.Errorf("unexpected diagnostic %q", got)
	}
	if got := docsLineDiff("README.md", "a", "a"); got != "" {
		t.Errorf("unexpected diagnostic %q", got)
	}
}

func TestGoDocLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, match := range link.FindAllStringSubmatch(docsRead(t, name), -1) {
			target := match[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			target, _, _ = strings.Cut(target, "#")
			if target == "" || target == "..." {
				continue
			}
			if strings.Contains(target, ":") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, match[1])
				continue
			}
			if _, err := os.Stat(filepath.Clean(target)); err != nil {
				t.Errorf("%s: link %q: %v", name, match[1], err)
			}
		}
	}
}

func TestGoChangelogTopVersion(t *testing.T) {
	doc := docsRead(t, "CHANGELOG.md")
	match := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(doc)
	if match == nil || match[1] != Version {
		t.Errorf("CHANGELOG.md top version %v, want %q", match, Version)
	}
	if !strings.Contains(doc, "`go/v<version>`") {
		t.Error("CHANGELOG.md: tag form go/v<version> missing")
	}
}

func TestGoFilesHaveNoReplaceLine(t *testing.T) {
	module := "ricemath.com/" + "descriptive-stats"
	old := "github.com/ricemath/ricemath-descriptive-stats" + "-rust/go"
	err := filepath.WalkDir(".", func(path string, entry os.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if entry.IsDir() {
			if entry.Name() == "testdata" {
				return filepath.SkipDir
			}
			return nil
		}
		if path == "README.md" || path == "pages_test.go" {
			return nil
		}
		for i, line := range strings.Split(docsRead(t, path), "\n") {
			if strings.Contains(line, old) || (strings.Contains(line, "replace") && strings.Contains(line, module)) {
				t.Errorf("%s:%d: names a replace line or the old path", path, i+1)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}

func TestDocsGoOutputMismatchNamesTheLine(t *testing.T) {
	const prefix = "# Example\n<!-- expected output of go/example_test.go -->\n```text\n"
	for _, tc := range []struct{ got, want, issue string }{
		{"r=wrong\np=0.1", "r=0.5\np=0.1", "docs/go.md:4: output line 1"},
		{"r=0.5\np=wrong", "r=0.5\np=0.1", "docs/go.md:5: output line 2"},
		{"r=0.5", "r=0.5\np=0.1", "docs/go.md:5: output line 2"},
		{"r=0.5\np=0.1", "r=0.5", "docs/go.md:5: output line 2"},
	} {
		if issue := docsMismatch(prefix+tc.got+"\n```\n", tc.want); !strings.HasPrefix(issue, tc.issue) {
			t.Errorf("unexpected diagnostic: %q, want prefix %q", issue, tc.issue)
		}
	}
}
