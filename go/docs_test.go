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
	doc := docsRead(t, "../docs/go.md")
	source := docsRead(t, "example_test.go")
	pattern := regexp.MustCompile(`(?ms)^func (Example\w*)\(\) \{\n(.*?)^\}`)
	var outputs []string
	marked := 0
	for _, match := range pattern.FindAllStringSubmatch(source, -1) {
		_, body, ok := strings.Cut(match[2], "\t// docs:start\n")
		if !ok {
			continue
		}
		code, tail, ok := strings.Cut(body, "\t// docs:end\n")
		if !ok {
			t.Fatalf("%s: missing docs:end", match[1])
		}
		marked++
		code = strings.TrimPrefix(strings.ReplaceAll(code, "\n\t", "\n"), "\t")
		if !strings.Contains(doc, "```go\n"+code+"```") {
			t.Errorf("%s: marked code differs from docs/go.md", match[1])
		}
		_, output, ok := strings.Cut(tail, "\t// Output:\n")
		if !ok {
			t.Fatalf("%s: missing Output", match[1])
		}
		output = strings.TrimPrefix(strings.ReplaceAll(output, "\n\t// ", "\n"), "\t// ")
		outputs = append(outputs, strings.TrimSuffix(output, "\n"))
	}
	if marked != 2 {
		t.Fatalf("got %d marked examples, want 2", marked)
	}
	if issue := docsMismatch(doc, strings.Join(outputs, "\n")); issue != "" {
		t.Error(issue)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := docsRead(t, "../docs/go.md")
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
