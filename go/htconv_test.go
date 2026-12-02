package htconv

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-ht-conv-rust/go/internal/fixture"
)

// Given the module, when metadata is read, then it matches the crate and has no dependencies.
func TestMetadata(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "\nversion = \""+Version+"\"\n") {
		t.Fatal("Version differs from Cargo.toml")
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-ht-conv-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected module: %s", mod)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must be absent: %v", err)
	}
}

// Given each typed error, when wrapped, then Is, As and its text preserve Rust semantics.
func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "re", Reason: "must be finite"}
	noValue := &NoValueError{Reason: "not positive"}
	out := &OutOfRangeError{Name: "pr"}
	cases := []struct {
		err, sentinel error
		text          string
	}{
		{invalid, ErrInvalidInput, "invalid input re: must be finite"},
		{noValue, ErrNoValue, "no value: not positive"},
		{out, ErrOutOfRange, "pr is outside the validity range of the correlation"},
	}
	for _, tc := range cases {
		wrapped := fmt.Errorf("correlation: %w", tc.err)
		if tc.err.Error() != tc.text {
			t.Errorf("text = %q, want %q", tc.err.Error(), tc.text)
		}
		for _, target := range []error{ErrInvalidInput, ErrNoValue, ErrOutOfRange, errors.New("other"), nil} {
			if errors.Is(wrapped, target) != errors.Is(tc.sentinel, target) {
				t.Errorf("Is(%v, %v)", wrapped, target)
			}
		}
	}
	var gotInvalid *InvalidInputError
	var gotNoValue *NoValueError
	var gotOut *OutOfRangeError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInputError fields lost")
	}
	if !errors.As(fmt.Errorf("wrapped: %w", noValue), &gotNoValue) || *gotNoValue != *noValue {
		t.Fatal("NoValueError fields lost")
	}
	if !errors.As(fmt.Errorf("wrapped: %w", out), &gotOut) || *gotOut != *out {
		t.Fatal("OutOfRangeError fields lost")
	}
}

// Given both shared fixture files, when read, then all rows and header columns survive.
func TestSharedFixtures(t *testing.T) {
	want := strings.Fields("function variant a1 a2 a3 a4 a5 error o o_dec scale k range x mono")
	for _, name := range []string{"values.tsv", "values_f32.tsv"} {
		table, err := fixture.Read("../tests/fixtures/" + name)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != 4026 || !reflect.DeepEqual(table.Columns, want) {
			t.Fatalf("%s: %d rows, columns %v", name, len(table.Rows), table.Columns)
		}
		for i, name := range want {
			if table.Col(name) != i {
				t.Errorf("Col(%q) != %d", name, i)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("absent column found")
		}
	}
}

// Given malformed rows or a missing file, when read, then the reader returns an error.
func TestFixtureReadErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	if _, err := fixture.Read(path); err == nil {
		t.Fatal("missing file accepted")
	}
	for _, text := range []string{"a\tb\nonly-one\n", "a\tb\nx\ty\tz\n"} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("incorrect field count accepted")
		}
	}
}

// Given optional, special and invalid fields, when parsed, then absence and errors are distinct.
func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		switch field {
		case "-":
			if ok || err != nil {
				t.Fatal("missing field")
			}
		case "nan":
			if !ok || err != nil || !math.IsNaN(v) {
				t.Fatal("nan")
			}
		case "inf", "-inf":
			if !ok || err != nil || !math.IsInf(v, 0) || (v < 0) != (field == "-inf") {
				t.Fatal("inf")
			}
		case "1.25":
			if !ok || err != nil || v != 1.25 {
				t.Fatal("number")
			}
		case "bad":
			if err == nil {
				t.Fatal("invalid number accepted")
			}
		}
	}
}

// Given list fields, when parsed, then values, absence and invalid entries stay distinct.
func TestFixtureLists(t *testing.T) {
	values, err := fixture.Floats("1.25;-2", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, -2}) {
		t.Fatal(values, err)
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatal(values, err)
	}
	if _, err := fixture.Floats("1,bad", ","); err == nil {
		t.Fatal("invalid list accepted")
	}
}
