package platesshells

import (
	"context"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"math"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
	"time"

	"ricemath.com/plates-shells/internal/fixture"
)

func TestDocsGoHoldsTheExample(t *testing.T) {
	docBytes := repoFile(t, "docs/go.md")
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
	docBytes := repoFile(t, "docs/go.md")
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

func readGoFile(t *testing.T, name string) string {
	t.Helper()
	b, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

func TestReadmeHasSectionsInOrder(t *testing.T) {
	readme := readGoFile(t, "README.md")
	last := -1
	for _, heading := range []string{
		"# platesshells, for Go\n",
		"\n## Install\n", "\n## Quick start\n", "\n## Functions\n", "\n## Errors\n",
		"\n## Number types\n", "\n## Accuracy\n", "\n## Release notes\n", "\n## Help\n", "\n## Technical notes\n",
	} {
		at := strings.Index(readme, heading)
		if at < 0 {
			t.Fatalf("README.md: missing %q", heading)
		}
		if at <= last {
			t.Errorf("README.md: %q is out of order", heading)
		}
		last = at
	}
}

func TestReadmeExampleMatchesExampleTest(t *testing.T) {
	readme := readGoFile(t, "README.md")
	source := readGoFile(t, "example_test.go")
	marked := regexp.MustCompile(`(?s)// docs:start\n(.*?)\s*// docs:end\n\s*// Output:\n((?:\s*//[^\n]*\n)+)`)
	first := marked.FindStringSubmatch(source)
	if first == nil {
		t.Fatal("example_test.go: no marked example")
	}
	var code strings.Builder
	for _, line := range strings.Split(strings.TrimRight(first[1], "\n\t "), "\n") {
		code.WriteString(strings.TrimPrefix(line, "\t") + "\n")
	}
	lines := strings.Split(strings.TrimSpace(first[2]), "\n")
	want := make([]string, 0, len(lines))
	for _, line := range lines {
		want = append(want, strings.TrimPrefix(strings.TrimSpace(line), "// "))
	}
	_, tail, ok := strings.Cut(readme, "```go\n")
	if !ok {
		t.Fatal("README.md: no go block")
	}
	block, rest, _ := strings.Cut(tail, "```")
	var body []string
	inMain := false
	for _, line := range strings.Split(strings.TrimSuffix(block, "\n"), "\n") {
		if line == "func main() {" {
			inMain = true
			continue
		}
		if inMain && line == "}" {
			break
		}
		if inMain {
			body = append(body, strings.TrimPrefix(line, "\t"))
		}
	}
	if got := strings.Join(body, "\n") + "\n"; got != code.String() {
		t.Errorf("README.md go block differs from example_test.go:\n%s\nwant:\n%s", got, code.String())
	}
	_, tail, ok = strings.Cut(rest, "```text\n")
	if !ok {
		t.Fatal("README.md: no text block")
	}
	out, _, _ := strings.Cut(tail, "```")
	got := strings.Split(strings.TrimSuffix(out, "\n"), "\n")
	firstLine := strings.Count(readme[:len(readme)-len(tail)], "\n") + 1
	for i, w := range want {
		if i >= len(got) {
			t.Errorf("README.md:%d: missing output line %q", firstLine+i, w)
		} else if got[i] != w {
			t.Errorf("README.md:%d: output line = %q, want %q", firstLine+i, got[i], w)
		}
	}
	if len(got) != len(want) {
		t.Errorf("README.md:%d: got %d output lines, want %d", firstLine, len(got), len(want))
	}
}

func TestGoDocLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(readGoFile(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, target)
				continue
			}
			if _, err := os.Stat(strings.SplitN(target, "#", 2)[0]); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestChangelogTopVersionIsVersion(t *testing.T) {
	changelog := readGoFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(changelog)
	if m == nil {
		t.Fatal("CHANGELOG.md: no version heading")
	}
	if m[1] != Version {
		t.Errorf("CHANGELOG.md: top version = %q, want %q", m[1], Version)
	}
	if !strings.Contains(changelog, "`go/v<version>`") {
		t.Error("CHANGELOG.md: missing tag form go/v<version>")
	}
}

func TestNoReplaceLineInGoFolder(t *testing.T) {
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	module := "ricemath.com/plates-shells"
	for _, entry := range entries {
		if entry.IsDir() || entry.Name() == "docs_test.go" {
			continue
		}
		text := readGoFile(t, entry.Name())
		if strings.Contains(text, "github.com/ricemath/ricemath-plates-shells-rust/go") {
			t.Errorf("%s: names the old module location", entry.Name())
		}
		for _, line := range strings.Split(text, "\n") {
			if strings.Contains(line, "replace "+module) {
				t.Errorf("%s: replace line: %q", entry.Name(), line)
			}
		}
	}
}

// Given the user page, when its examples run, then every printed result matches the page.
func TestReadmeRunsEveryExample(t *testing.T) {
	doc := readGoFile(t, "README.md")
	blocks := regexp.MustCompile("(?s)```go\\n(.*?)```\\n\\s*```text\\n(.*?)```").FindAllStringSubmatch(doc, -1)
	if len(blocks) != 22 {
		t.Fatalf("got %d executable examples, want 22", len(blocks))
	}
	var program strings.Builder
	program.WriteString("package main\nimport (\"fmt\"; \"errors\"; platesshells \"ricemath.com/plates-shells\")\nfunc main() {\n")
	for _, block := range blocks {
		body := block[1]
		if strings.HasPrefix(body, "package main") {
			file, err := parser.ParseFile(token.NewFileSet(), "example.go", body, 0)
			if err != nil {
				t.Fatal(err)
			}
			for _, decl := range file.Decls {
				if fn, ok := decl.(*ast.FuncDecl); ok && fn.Name.Name == "main" {
					body = body[int(fn.Body.Lbrace) : int(fn.Body.Rbrace)-1]
				}
			}
		}
		program.WriteString("func() {\n" + body + "\n}()\nfmt.Print(\"\\x1e\")\n")
	}
	program.WriteString("}\n")
	path := filepath.Join(t.TempDir(), "main.go")
	if err := os.WriteFile(path, []byte(program.String()), 0o600); err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithTimeout(context.Background(), 45*time.Second)
	defer cancel()
	cmd := exec.CommandContext(ctx, "go", "run", "-p=2")
	cmd.Args = append(cmd.Args, path)
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("run examples: %v\n%s", err, out)
	}
	results := strings.Split(string(out), "\x1e")
	if len(results) != len(blocks)+1 {
		t.Fatalf("got %d output groups", len(results))
	}
	for i, block := range blocks {
		if results[i] != block[2] {
			t.Errorf("example %d: got %q, want %q", i+1, results[i], block[2])
		}
	}
}

// Given the public numeric API, when the page is read, then each section has all required parts.
func TestReadmeFunctionSections(t *testing.T) {
	doc := readGoFile(t, "README.md")
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	for _, path := range files {
		if strings.HasSuffix(path, "_test.go") {
			continue
		}
		file, err := parser.ParseFile(token.NewFileSet(), path, nil, 0)
		if err != nil {
			t.Fatal(err)
		}
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if !ok || fn.Type.TypeParams == nil || !fn.Name.IsExported() {
				continue
			}
			_, body, found := strings.Cut(doc, "### `"+fn.Name.Name+"`\n")
			if !found {
				t.Errorf("missing section %s", fn.Name.Name)
				continue
			}
			body, _, _ = strings.Cut(body, "\n### ")
			for _, part := range []string{"In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"} {
				if !strings.Contains(body, fmt.Sprintf("**%s:**", part)) {
					t.Errorf("%s lacks %s", fn.Name.Name, part)
				}
			}
		}
	}
}

// Given the reference rows, when replayed, then the page gives the measured largest error.
func TestReadmeAccuracy(t *testing.T) {
	doc := readGoFile(t, "README.md")
	for _, summary := range []string{readmeAccuracy[float64](t), readmeAccuracy[float32](t)} {
		if !strings.Contains(doc, summary) {
			t.Errorf("README.md must contain %q", summary)
		}
	}
}

func readmeAccuracy[T Float](t *testing.T) string {
	t.Helper()
	table, err := fixture.Read("testdata/fixtures/cases.tsv")
	if err != nil {
		t.Fatal(err)
	}
	seen := make(map[[2]string]bool)
	worst := 0.0
	for _, row := range table.Rows {
		key := [2]string{row[0], row[1]}
		if seen[key] {
			continue
		}
		seen[key] = true
		call := bindingRow[T]
		if key[0] == "plate" {
			call = plateRow[T]
		}
		report, failures, err := replayRows(key[0], key[1], call)
		if err != nil || len(failures) != 0 {
			t.Fatalf("replay %v: %v %v", key, err, failures)
		}
		worst = math.Max(worst, report.worst)
	}
	precision := "double"
	if is32[T]() {
		precision = "single"
	}
	return fmt.Sprintf("%.2f for %s precision", worst, precision)
}
