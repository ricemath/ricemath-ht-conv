package htconv

import (
	"fmt"
	"go/doc"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"os/exec"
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
	if !strings.HasPrefix(readme, "# htconv, for Go\n") {
		t.Fatal("README must start with # htconv, for Go")
	}
	want := []string{"## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes"}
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
	program := ""
	for _, block := range goBlocks(readme) {
		if strings.Contains(block, "package main") {
			program = block
			break
		}
	}
	if program == "" {
		t.Fatal("README has no go program")
	}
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
		for _, m := range link.FindAllStringSubmatch(prose(readLocal(t, name)), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if _, err := os.Stat(target); err != nil || strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

// Given go/CHANGELOG.md, when its top version is read, then it equals Version and the tag form is named.
func TestChangelogTopVersion(t *testing.T) {
	text := readLocal(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if len(m) < 2 || m[1] != Version {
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
		if err != nil || (entry.IsDir() && entry.Name() != "testdata") {
			return err
		}
		if entry.IsDir() {
			return filepath.SkipDir
		}
		if ext := filepath.Ext(path); ext != ".go" && ext != ".md" && ext != ".mod" {
			return nil
		}
		data, err := fs.ReadFile(os.DirFS("."), path)
		for _, text := range banned {
			if strings.Contains(string(data), text) {
				t.Errorf("%s names %q", path, text)
			}
		}
		return err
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

// goBlocks returns the body of each go block of text.
func goBlocks(text string) []string {
	var blocks []string
	for {
		_, rest, ok := strings.Cut(text, "```go\n")
		if !ok {
			return blocks
		}
		block, after, _ := strings.Cut(rest, "\n```")
		blocks = append(blocks, block)
		text = after
	}
}

// Given each go example of go/README.md, when the gate runs it, then its printed output equals the text block after it.
func TestReadmeExamplesPrintTheShownOutput(t *testing.T) {
	readme := readLocal(t, "README.md")
	type block struct{ lang, body string }
	var blocks []block
	rest := readme
	for {
		_, after, ok := strings.Cut(rest, "\n```")
		if !ok {
			break
		}
		lang, after, _ := strings.Cut(after, "\n")
		body, tail, _ := strings.Cut(after, "\n```")
		blocks = append(blocks, block{lang, body})
		rest = tail
	}
	var snippets, programs [][2]string
	for i := 0; i+1 < len(blocks); i++ {
		if blocks[i].lang != "go" || blocks[i+1].lang != "text" {
			continue
		}
		pair := [2]string{blocks[i].body, blocks[i+1].body}
		if strings.Contains(pair[0], "package main") {
			programs = append(programs, pair)
		} else {
			snippets = append(snippets, pair)
		}
	}
	if len(snippets) < 50 || len(programs) != 2 {
		t.Fatalf("found %d snippets and %d programs", len(snippets), len(programs))
	}
	dir, err := os.MkdirTemp(".", "doccheck_")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		if err := os.RemoveAll(dir); err != nil {
			t.Error(err)
		}
	})
	parts := strings.Split(runProgram(t, dir, "snippets", snippetProgram(snippets)), "=== ")[1:]
	if len(parts) != len(snippets) {
		t.Fatalf("got %d outputs for %d snippets", len(parts), len(snippets))
	}
	for i, part := range parts {
		_, got, _ := strings.Cut(part, "\n")
		if got = strings.TrimSuffix(got, "\n"); got != snippets[i][1] {
			t.Errorf("snippet %d:\n%s\nprints %q, page shows %q", i, snippets[i][0], got, snippets[i][1])
		}
	}
	for i, program := range programs {
		if got := runProgram(t, dir, fmt.Sprintf("program%d", i), program[0]); got != program[1] {
			t.Errorf("program %d prints %q, page shows %q", i, got, program[1])
		}
	}
}

// prose removes fenced blocks and inline code from a guide, so that only its links remain.
func prose(text string) string {
	text = regexp.MustCompile("(?s)\n```.*?\n```").ReplaceAllString(text, "")
	return regexp.MustCompile("`[^`\n]*`").ReplaceAllString(text, "")
}

// snippetProgram wraps each example snippet in a function of one main program.
func snippetProgram(snippets [][2]string) string {
	var all strings.Builder
	all.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\n\thtconv \"ricemath.com/ht-conv\"\n)\n\nvar _ = errors.Is\n\n")
	for i, snippet := range snippets {
		fmt.Fprintf(&all, "func ex%d() {\n%s\n}\n\n", i, snippet[0])
	}
	all.WriteString("func main() {\n")
	for i := range snippets {
		fmt.Fprintf(&all, "\tfmt.Println(\"=== %d\")\n\tex%d()\n", i, i)
	}
	all.WriteString("}\n")
	return all.String()
}

// runProgram writes source to dir/name/main.go, runs it and returns its output without the last newline.
func runProgram(t *testing.T, dir, name, source string) string {
	t.Helper()
	folder := filepath.Join(dir, name)
	if err := os.Mkdir(folder, 0o750); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(folder, "main.go"), []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	out, err := exec.Command("go", "run", "./"+folder).CombinedOutput() //nolint:gosec // the folder is made by this test
	if err != nil {
		t.Fatalf("%s: %v\n%s", name, err, out)
	}
	return strings.TrimSuffix(string(out), "\n")
}
