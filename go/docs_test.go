package htconv

import (
	"fmt"
	"go/ast"
	"go/doc"
	"go/parser"
	"go/token"
	"os"
	"reflect"
	"runtime"
	"strings"
	"testing"
)

func readGoDoc(t *testing.T) string {
	t.Helper()
	data, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// Given the marked examples, when the guide is checked, then code and output match exactly.
func TestDocsGoHoldsTheExample(t *testing.T) {
	guide := readGoDoc(t)
	source, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	files := token.NewFileSet()
	file, err := parser.ParseFile(files, "example_test.go", source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	outputs := make(map[string]string)
	for _, example := range doc.Examples(file) {
		outputs["Example"+example.Name] = example.Output
	}
	var expected strings.Builder
	marked := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok {
			continue
		}
		body := string(source[files.Position(fn.Pos()).Offset:files.Position(fn.End()).Offset])
		block, ok := markedGoBlock(t, fn.Name.Name, body)
		if !ok {
			continue
		}
		if !strings.Contains(guide, block) {
			t.Errorf("%s: marked code missing from a go block", fn.Name.Name)
		}
		output, ok := outputs[fn.Name.Name]
		if !ok || output == "" {
			t.Fatalf("%s: missing Output", fn.Name.Name)
		}
		expected.WriteString(output)
		marked++
	}
	if marked != 2 {
		t.Fatalf("marked examples = %d, want 2", marked)
	}
	if err := compareGoOutput(guide, expected.String()); err != nil {
		t.Fatal(err)
	}
	// Given an altered first output line, when compared, then the diagnostic names that line.
	changed := strings.Replace(guide, expected.String(), "changed\n"+expected.String(), 1)
	if err := compareGoOutput(changed, expected.String()); err == nil || !strings.Contains(err.Error(), "line 1") {
		t.Fatalf("changed output must fail at line 1: %v", err)
	}
}

func markedGoBlock(t *testing.T, name, body string) (string, bool) {
	t.Helper()
	_, rest, ok := strings.Cut(body, "// docs:start\n")
	if !ok {
		return "", false
	}
	code, _, ok := strings.Cut(rest, "\t// docs:end")
	if !ok {
		t.Fatalf("%s: missing docs:end", name)
	}
	lines := strings.Split(strings.TrimSuffix(code, "\n"), "\n")
	for i := range lines {
		lines[i] = strings.TrimPrefix(lines[i], "\t")
	}
	return "```go\n" + strings.Join(lines, "\n") + "\n```", true
}

func compareGoOutput(guide, want string) error {
	const marker = "<!-- expected output of go/example_test.go -->\n```text\n"
	_, rest, ok := strings.Cut(guide, marker)
	if !ok {
		return fmt.Errorf("missing example output marker and text block")
	}
	got, _, ok := strings.Cut(rest, "\n```")
	if !ok {
		return fmt.Errorf("unclosed example output block")
	}
	actual, expected := strings.Split(got, "\n"), strings.Split(strings.TrimSuffix(want, "\n"), "\n")
	for i := 0; i < len(actual) || i < len(expected); i++ {
		if i >= len(actual) || i >= len(expected) {
			return fmt.Errorf("example output line %d: line count differs", i+1)
		}
		if actual[i] != expected[i] {
			return fmt.Errorf("example output line %d: got %q, want %q", i+1, actual[i], expected[i])
		}
	}
	return nil
}

// Given the Rust-to-Go map, when the guide is read, then every Go function is named.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	guide := readGoDoc(t)
	ports := tubeBankPublicPorts()
	if len(ports) != 54 {
		t.Fatalf("public function count = %d, want 54", len(ports))
	}
	for rust, function := range ports {
		name := runtime.FuncForPC(reflect.ValueOf(function).Pointer()).Name()
		name, _, _ = strings.Cut(name, "[")
		name = name[strings.LastIndex(name, ".")+1:]
		if !strings.Contains(guide, "`"+name+"`") {
			t.Errorf("missing Go function %s (%s)", name, rust)
		}
	}
}
