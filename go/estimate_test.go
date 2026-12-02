package htconv

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-ht-conv-rust/go/internal/fixture"
)

// Given range checks, when multiple bounds fail, then the first name survives.
func TestEstimateRangeKeepsTheFirstName(t *testing.T) {
	testEstimateRange[float64](t)
	testEstimateRange[float32](t)
}

func testEstimateRange[T Float](t *testing.T) {
	t.Helper()
	cases := []struct {
		r    rangeCheck[T]
		want string
	}{
		{rangeCheck[T]{}.atLeast("re", 10, 100).within("pr", -1, 0.5, 2), "re"},
		{rangeCheck[T]{}.within("re", 10, 1, 100).atMost("pr", 3, 2), "pr"},
		{rangeCheck[T]{}.within("re", T(math.NaN()), 1, 2), "re"},
		{rangeCheck[T]{}.within("re", 1, 1, 1), ""},
		{rangeCheck[T]{}.atMost("re", T(math.NaN()), 2), "re"},
		{rangeCheck[T]{}.within("pr", fromF64[T](0.1), 0.1, 0.1), ""},
	}
	for _, tc := range cases {
		e, err := tc.r.value(3)
		if err != nil || e.OutOfRange != tc.want {
			t.Fatalf("range = %+v, %v; want %q", e, err, tc.want)
		}
	}
}

// Given candidate values, when building an estimate, then only finite positive values pass.
func TestEstimateValueMustBeFiniteAndPositive(t *testing.T) {
	testEstimateValue[float32](t)
	testEstimateValue[float64](t)
}

func testEstimateValue[T Float](t *testing.T) {
	t.Helper()
	for _, bad := range []float64{0, math.Copysign(0, -1), -1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := (rangeCheck[T]{}).atLeast("re", 0, 1).value(T(bad))
		var detail *NoValueError
		if !errors.Is(err, ErrNoValue) || !errors.As(err, &detail) ||
			detail.Reason != "the correlation gives no finite value greater than 0 here" {
			t.Fatalf("value(%v): %v", bad, err)
		}
	}
	for _, good := range []T{fromF64[T](math.Ldexp(1, -126)), 1} {
		if _, err := (rangeCheck[T]{}).value(good); err != nil {
			t.Fatal(err)
		}
	}
}

// Given estimates, when checked, then range flags control the value and typed error.
func TestEstimateCheckedAndInRange(t *testing.T) {
	inside := Estimate[float64]{Value: 2}
	if v, err := inside.Checked(); !inside.InRange() || v != 2 || err != nil {
		t.Fatal(v, err)
	}
	outside := Estimate[float32]{Value: 2, OutOfRange: "ra"}
	v, err := outside.Checked()
	var detail *OutOfRangeError
	if outside.InRange() || v != 0 || !errors.Is(err, ErrOutOfRange) ||
		!errors.As(err, &detail) || detail.Name != "ra" {
		t.Fatal(v, err)
	}
}

// Given shared fixture values, when wrapped, then their value and range flag survive.
func TestEstimateFixtureReplay(t *testing.T) {
	for _, name := range []string{"values.tsv", "values_f32.tsv"} {
		table, err := fixture.Read("../tests/fixtures/" + name)
		if err != nil {
			t.Fatal(err)
		}
		count := 0
		for _, row := range table.Rows {
			if row[table.Col("error")] != "-" {
				continue
			}
			v, _, err := fixture.Float(row[table.Col("o")])
			if err != nil {
				t.Fatal(err)
			}
			flag := row[table.Col("range")]
			if flag == "in" {
				flag = ""
			}
			if name == "values_f32.tsv" {
				replayEstimate(t, float32(v), flag)
			} else {
				replayEstimate(t, v, flag)
			}
			count++
		}
		if count != 3316 {
			t.Fatalf("%s: got %d value rows", name, count)
		}
		t.Logf("%s: Estimate replay: %d value/range rows passed", name, count)
	}
}

func replayEstimate[T Float](t *testing.T, v T, flag string) {
	t.Helper()
	e, err := (rangeCheck[T]{first: flag}).value(v)
	if err != nil || e.Value != v || e.OutOfRange != flag || e.InRange() != (flag == "") {
		t.Fatalf("estimate = %+v, %v", e, err)
	}
	got, err := e.Checked()
	if flag == "" {
		if err != nil || got != v {
			t.Fatal(got, err)
		}
	} else if !errors.Is(err, ErrOutOfRange) {
		t.Fatal(err)
	}
}
