package platesshells

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"regexp"
	"strings"
	"testing"
)

func TestDocsGoHoldsTheExample(t *testing.T) {
	docBytes, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	sourceBytes, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	doc, source := string(docBytes), string(sourceBytes)
	marked := regexp.MustCompile(`(?s)// docs:start\n(.*?)\s*// docs:end\n\s*// Output:\n((?:\s*//[^\n]*\n)+)`)
	examples := marked.FindAllStringSubmatch(source, -1)
	if len(examples) != 2 {
		t.Fatalf("example_test.go: got %d marked examples, want 2", len(examples))
	}
	var output strings.Builder
	for _, example := range examples {
		var code strings.Builder
		for _, line := range strings.Split(strings.TrimRight(example[1], "\n\t "), "\n") {
			code.WriteString(strings.TrimPrefix(line, "\t") + "\n")
		}
		if !strings.Contains(doc, "```go\n"+code.String()+"```") {
			t.Errorf("docs/go.md: missing Go block matching example:\n%s", code.String())
		}
		for _, line := range strings.Split(strings.TrimSpace(example[2]), "\n") {
			output.WriteString(strings.TrimPrefix(strings.TrimSpace(line), "// ") + "\n")
		}
	}
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	_, tail, ok := strings.Cut(doc, marker)
	if !ok {
		t.Fatal("docs/go.md: missing expected output marker and text block")
	}
	actual, _, closed := strings.Cut(tail, "```")
	if !closed {
		t.Fatal("docs/go.md: unclosed expected output block")
	}
	wantLines := strings.Split(strings.TrimSuffix(output.String(), "\n"), "\n")
	gotLines := strings.Split(strings.TrimSuffix(actual, "\n"), "\n")
	firstLine := strings.Count(doc[:len(doc)-len(tail)], "\n") + 1
	for i, want := range wantLines {
		if i >= len(gotLines) {
			t.Errorf("docs/go.md:%d: missing output line %q", firstLine+i, want)
		} else if gotLines[i] != want {
			t.Errorf("docs/go.md:%d: output line = %q, want %q", firstLine+i, gotLines[i], want)
		}
	}
	if len(gotLines) != len(wantLines) {
		t.Errorf("docs/go.md:%d: got %d output lines, want %d", firstLine, len(gotLines), len(wantLines))
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	docBytes, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	doc := string(docBytes)
	file, err := parser.ParseFile(token.NewFileSet(), "navier_test.go", nil, 0)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			pair, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			instance, ok := pair.Value.(*ast.IndexExpr)
			if !ok {
				return true
			}
			name, ok := instance.X.(*ast.Ident)
			if ok {
				count++
				if !strings.Contains(doc, "`"+name.Name+"`") {
					t.Errorf("docs/go.md: missing function %s", name.Name)
				}
			}
			return true
		})
	}
	if count != 19 {
		t.Fatalf("found %d functions in the port map, want 19", count)
	}
}
