package stats

import (
	"regexp"
	"strings"
	"testing"
)

func TestDocsGoHoldsTheLinearFitExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := docsRead(t, "example_test.go")
	pattern := regexp.MustCompile(`(?s)func ExampleLinearFit\(\) \{\n\t// docs2:start\n(.*?)\t// docs2:end\n\n\t// Output:\n(.*?\n)\}`)
	m := pattern.FindStringSubmatch(source)
	if m == nil {
		t.Fatal("no docs2 example in example_test.go")
	}
	code := strings.TrimPrefix(strings.ReplaceAll(m[1], "\n\t", "\n"), "\t")
	want := strings.TrimSuffix(strings.TrimPrefix(strings.ReplaceAll(m[2], "\n\t// ", "\n"), "\t// "), "\n")
	if !strings.Contains(doc, "```go\n"+code+"```") {
		t.Error("docs/go.md: the LinearFit code differs from example_test.go")
	}
	if !strings.Contains(doc, "<!-- expected output of ExampleLinearFit -->\n```text\n"+want+"\n```") {
		t.Error("docs/go.md: the LinearFit output differs from example_test.go")
	}
}
