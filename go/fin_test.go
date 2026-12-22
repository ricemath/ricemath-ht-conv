package htconv

import (
	"errors"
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
