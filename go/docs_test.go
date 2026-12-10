package htconv

import (
	"fmt"
	"go/doc"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"runtime"
	"strings"
	"testing"
)

func readLocal(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// Given go/README.md, when its headings are read, then the sections are present in order.
func TestReadmeSectionsInOrder(t *testing.T) {
	readme := readLocal(t, "README.md")
	if !strings.HasPrefix(readme, "# htconv\n") {
		t.Fatal("README must start with # htconv")
	}
	want := []string{"## Install", "## Example", "## Functions", "## Errors", "## Accuracy", "## Versions", "## Documentation", "## Licence"}
	pos := 0
	for _, heading := range want {
		i := strings.Index(readme[pos:], "\n"+heading+"\n")
		if i < 0 {
			t.Fatalf("section %q missing or out of order", heading)
		}
		pos += i + 1 + len(heading)
	}
	badge := "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/ht-conv.svg)](https://pkg.go.dev/ricemath.com/ht-conv)"
	if !strings.Contains(readme, badge) {
		t.Error("badge missing")
	}
}

// Given go/README.md, when its blocks are read, then the program holds the first marked example and the output equals its Output lines.
func TestReadmeHoldsTheFirstExample(t *testing.T) {
	readme := readLocal(t, "README.md")
	source := readLocal(t, "example_test.go")
	files := token.NewFileSet()
	file, err := parser.ParseFile(files, "example_test.go", []byte(source), parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	var code, output string
	for _, example := range doc.Examples(file) {
		body := source[files.Position(example.Code.Pos()).Offset:files.Position(example.Code.End()).Offset]
		block, ok := markedGoBlock(t, example.Name, body)
		if ok {
			code, output = block, example.Output
			break
		}
	}
	if code == "" {
		t.Fatal("no marked example")
	}
	_, rest, ok := strings.Cut(readme, "```go\n")
	if !ok {
		t.Fatal("README has no go block")
	}
	program, _, _ := strings.Cut(rest, "\n```")
	_, body, ok := strings.Cut(program, "func main() {\n")
	if !ok {
		t.Fatal("README program has no func main")
	}
	lines := strings.Split(strings.TrimSuffix(body, "\n}"), "\n")
	for i := range lines {
		lines[i] = strings.TrimPrefix(lines[i], "\t")
	}
	body = strings.Join(lines, "\n")
	want := strings.TrimSuffix(strings.TrimPrefix(code, "```go\n"), "\n```")
	if body != want {
		t.Errorf("README example differs from example_test.go:\n%s\nwant:\n%s", body, want)
	}
	if err := compareReadmeOutput(readme, output); err != nil {
		t.Error(err)
	}
	changed := strings.Replace(readme, "```text\n", "```text\nchanged\n", 1)
	if err := compareReadmeOutput(changed, output); err == nil || !strings.Contains(err.Error(), "line 1") {
		t.Errorf("changed output must fail at line 1: %v", err)
	}
}

func compareReadmeOutput(readme, want string) error {
	_, rest, ok := strings.Cut(readme, "```text\n")
	if !ok {
		return fmt.Errorf("README has no text block")
	}
	got, _, _ := strings.Cut(rest, "\n```")
	actual, expected := strings.Split(got, "\n"), strings.Split(strings.TrimSuffix(want, "\n"), "\n")
	for i := 0; i < len(actual) || i < len(expected); i++ {
		if i >= len(actual) || i >= len(expected) {
			return fmt.Errorf("README output line %d: line count differs", i+1)
		}
		if actual[i] != expected[i] {
			return fmt.Errorf("README output line %d: got %q, want %q", i+1, actual[i], expected[i])
		}
	}
	return nil
}

// Given the three guides, when their links are read, then each is a file of go/ or an https link.
func TestGuideLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]*)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(readLocal(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q must be relative in go/ or https", name, target)
				continue
			}
			if _, err := os.Stat(target); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

// Given go/CHANGELOG.md, when its top version is read, then it equals Version and the tag form is named.
func TestChangelogTopVersion(t *testing.T) {
	text := readLocal(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if m == nil || m[1] != Version {
		t.Fatalf("top version = %v, want %s", m, Version)
	}
	if !strings.Contains(text, "go/v<version>") {
		t.Error("tag form go/v<version> missing")
	}
}

// Given the files of go/, when they are read, then none names a replace line or the old module path.
func TestNoReplaceLine(t *testing.T) {
	banned := []string{"replace ricemath.com" + "/ht-conv", "github.com/ricemath/" + "ricemath-ht-conv-rust/go"}
	err := filepath.WalkDir(".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if entry.IsDir() {
			if entry.Name() == "testdata" {
				return filepath.SkipDir
			}
			return nil
		}
		if !strings.HasSuffix(path, ".go") && !strings.HasSuffix(path, ".md") && !strings.HasSuffix(path, ".mod") {
			return nil
		}
		data, err := fs.ReadFile(os.DirFS("."), path)
		if err != nil {
			return err
		}
		for _, text := range banned {
			if strings.Contains(string(data), text) {
				t.Errorf("%s names %q", path, text)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}

func readGoDoc(t *testing.T) string {
	t.Helper()
	return string(repoFile(t, "docs/go.md"))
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
	var expected strings.Builder
	marked := 0
	for _, example := range doc.Examples(file) {
		name := "Example" + example.Name
		body := string(source[files.Position(example.Code.Pos()).Offset:files.Position(example.Code.End()).Offset])
		block, ok := markedGoBlock(t, name, body)
		if !ok {
			continue
		}
		if !strings.Contains(guide, block) {
			t.Errorf("%s: marked code missing from a go block", name)
		}
		if example.Output == "" {
			t.Fatalf("%s: missing Output", name)
		}
		expected.WriteString(example.Output)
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
