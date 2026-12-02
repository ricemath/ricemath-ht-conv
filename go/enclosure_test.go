package htconv

import (
	"errors"
	"math"
	"testing"
)

type convectionCase[T Float] struct {
	name string
	call func(T, T, T) (Estimate[T], error)
	counts [4]int
}

func enclosureCases[T Float]() []convectionCase[T] {
	return []convectionCase[T]{
		{"hollands_horizontal_enclosure_nusselt", func(r, _, _ T) (Estimate[T], error) { return HollandsHorizontalEnclosureNusselt(r) }, [4]int{14, 3, 2, 0}},
		{"globe_dropkin_horizontal_enclosure_nusselt", func(r, p, _ T) (Estimate[T], error) { return GlobeDropkinHorizontalEnclosureNusselt(r, p) }, [4]int{35, 11, 12, 0}},
		{"catton_vertical_enclosure_nusselt", CattonVerticalEnclosureNusselt[T], [4]int{299, 59, 174, 0}},
		{"macgregor_emery_vertical_enclosure_nusselt", MacgregorEmeryVerticalEnclosureNusselt[T], [4]int{131, 31, 82, 0}},
	}
}

func TestCattonVerticalEnclosureNusseltReplay(t *testing.T) {
	replayConvection(t, enclosureCases[float64]())
	replayConvection(t, enclosureCases[float32]())
}

func replayConvection[T Float](t *testing.T, cases []convectionCase[T]) {
	t.Helper()
	for _, tc := range cases {
		r := replay(t, tc.name, func(_ string, a []T) (Estimate[T], error) {
			v := [3]T{}
			copy(v[:], a)
			return tc.call(v[0], v[1], v[2])
		})
		if got := [4]int{r.rows, r.errorRows, r.flaggedRows, r.xRows}; got != tc.counts {
			t.Errorf("%s counts %v, want %v", tc.name, got, tc.counts)
		}
	}
}

// Given subcritical Rayleigh numbers, when Hollands runs, then only conduction remains.
func TestHollandsHorizontalEnclosureNusseltConductionLimit(t *testing.T) {
	for _, ra := range []float64{0, 1000, 1708} {
		e, err := HollandsHorizontalEnclosureNusselt(ra)
		if err != nil || e.Value != 1 {
			t.Fatalf("ra=%g: %+v %v", ra, e, err)
		}
	}
}

// Given invalid Rayleigh numbers, when Hollands runs, then errors.As identifies ra.
func TestHollandsHorizontalEnclosureNusseltInvalidInput(t *testing.T) {
	for _, ra := range []float64{-1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := HollandsHorizontalEnclosureNusselt(ra)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != "ra" {
			t.Fatalf("ra=%g: %v", ra, err)
		}
	}
}

// Given scaled Rayleigh numbers, when enclosure formulas run, then their power laws hold.
func TestGlobeDropkinHorizontalEnclosureNusseltRayleighScalingRatios(t *testing.T) {
	for _, ra := range []float64{3e5, 1e6, 1e7} {
		for _, tc := range []struct {
			call  func(float64) (Estimate[float64], error)
			scale float64
		}{
			{func(r float64) (Estimate[float64], error) { return GlobeDropkinHorizontalEnclosureNusselt(r, 7) }, 8},
			{func(r float64) (Estimate[float64], error) { return MacgregorEmeryVerticalEnclosureNusselt(r, 7, 20) }, 16},
		} {
			a, ea := tc.call(ra)
			b, eb := tc.call(tc.scale * ra)
			if ea != nil || eb != nil || math.Abs(b.Value/a.Value/2-1) > 1e-12 {
				t.Fatalf("ra=%g: %v %v %v %v", ra, a, b, ea, eb)
			}
		}
	}
}

// Given zero Rayleigh, when non-Hollands enclosures run, then no positive value exists.
func TestCattonVerticalEnclosureNusseltZeroRayleighHasNoValue(t *testing.T) {
	for _, tc := range enclosureCases[float64]()[1:] {
		_, err := tc.call(0, 7, 20)
		var noValue *NoValueError
		if !errors.As(err, &noValue) {
			t.Fatalf("%s: %v", tc.name, err)
		}
	}
}

