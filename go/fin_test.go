package htconv

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func finCall[T Float](name string, a, b, c T) (Estimate[T], error) {
	switch name {
	case "straight_fin_efficiency_adiabatic_tip":
		return StraightFinEfficiencyAdiabaticTip(a)
	case "straight_fin_efficiency_convective_tip":
		return StraightFinEfficiencyConvectiveTip(a, b)
	case "pin_fin_efficiency_adiabatic_tip":
		return PinFinEfficiencyAdiabaticTip(a)
	case "pin_fin_efficiency_convective_tip":
		return PinFinEfficiencyConvectiveTip(a, b)
	case "annular_fin_efficiency_adiabatic_tip":
		return AnnularFinEfficiencyAdiabaticTip(a, b)
	case "annular_fin_efficiency_convective_tip":
		return AnnularFinEfficiencyConvectiveTip(a, b, c)
	case "corrected_fin_length":
		return CorrectedFinLength(a, b)
	case "overall_surface_efficiency":
		return OverallSurfaceEfficiency(a, b, c)
	default:
		panic(name)
	}
}

// Given generated fin references, when either precision runs, then every value meets the Rust bound.
func TestFinReferences(t *testing.T) { finReferences[float64](t); finReferences[float32](t) }

func finReferences[T Float](t *testing.T) {
	t.Helper()
	seen := make(map[string]bool)
	for _, line := range strings.Split(string(repoFile(t, "tests/data/fin/fin.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function") {
			continue
		}
		f := strings.Fields(line)
		n := make([]T, 5)
		for i := range n {
			v, err := strconv.ParseFloat(f[i+1], 64)
			if err != nil {
				t.Fatal(err)
			}
			n[i] = T(v)
		}
		got, err := finCall(f[0], n[0], n[1], n[2])
		if err != nil || got.OutOfRange != "" || abs(got.Value-n[3]) > n[4]*epsilon[T]()*abs(n[3]) {
			t.Fatalf("%s: %+v %v", line, got, err)
		}
		seen[f[0]] = true
	}
	if len(seen) != 8 {
		t.Fatalf("functions: %d", len(seen))
	}
	for name := range seen {
		if _, err := finCall[T](name, -1, 2, 0); !errors.Is(err, ErrInvalidInput) {
			t.Fatalf("%s: %v", name, err)
		}
	}
}

// Given domain boundaries and physical limits, when evaluated, then zeros, error order and shape identities hold.
func TestFinBoundaries(t *testing.T) {
	for _, ml := range []float64{0, 1e-200, 1, 100, 1e200} {
		a, err := StraightFinEfficiencyAdiabaticTip(ml)
		if err != nil || a.Value <= 0 || a.Value > 1 {
			t.Fatalf("ml %g: %+v %v", ml, a, err)
		}
		b, err := PinFinEfficiencyAdiabaticTip(ml)
		if err != nil || a != b {
			t.Fatalf("pin identity: %+v %v", b, err)
		}
		c, err := StraightFinEfficiencyConvectiveTip(ml, 0)
		if err != nil || a != c {
			t.Fatalf("adiabatic limit: %+v %v", c, err)
		}
	}
	for _, result := range []struct {
		value Estimate[float64]
		err   error
	}{
		finResult(CorrectedFinLength(0.0, 0.0)), finResult(OverallSurfaceEfficiency(0.0, 1.0, 1.0)),
	} {
		if result.err != nil || result.value.Value != 0 {
			t.Fatalf("zero: %+v", result)
		}
	}
	equal, err := AnnularFinEfficiencyConvectiveTip(1.0, 1.0, 2.0)
	if err != nil || equal.Value != 1 {
		t.Fatalf("equal radii: %+v %v", equal, err)
	}
	for _, test := range []struct {
		name    string
		a, b, c float64
		field   string
	}{
		{"straight_fin_efficiency_convective_tip", 1, -1, 0, "tip_parameter"},
		{"pin_fin_efficiency_convective_tip", 1, -1, 0, "tip_parameter"},
		{"corrected_fin_length", 1, -1, 0, "area_over_perimeter"},
		{"overall_surface_efficiency", 2, -1, 0, "fin_efficiency"},
		{"overall_surface_efficiency", 1, 2, 1, "fin_area"},
		{"overall_surface_efficiency", 1, 0, 0, "total_area"},
		{"annular_fin_efficiency_convective_tip", 2, 1, -1, "outer_mr"},
		{"annular_fin_efficiency_convective_tip", 1, 2, -1, "tip_parameter"},
	} {
		_, err := finCall(test.name, test.a, test.b, test.c)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != test.field {
			t.Fatalf("%s: %v", test.name, err)
		}
	}
}

func finResult(value Estimate[float64], err error) struct {
	value Estimate[float64]
	err   error
} {
	return struct {
		value Estimate[float64]
		err   error
	}{value, err}
}

// Given nonfinite inputs or overflowing sums, when called, then invalid input or no value is returned.
func TestFinNonfinite(t *testing.T) {
	for name := range tubeBankPublicPorts() {
		if !strings.Contains(name, "fin_") && name != "overall_surface_efficiency" {
			continue
		}
		for _, v := range []float64{math.NaN(), math.Inf(1)} {
			if _, err := finCall(name, v, 2.0, 0.0); !errors.Is(err, ErrInvalidInput) {
				t.Fatalf("%s: %v", name, err)
			}
		}
	}
	if _, err := CorrectedFinLength(math.MaxFloat64, math.MaxFloat64); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}
