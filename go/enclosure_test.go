package htconv

import (
	"errors"
	"math"
	"testing"
)

type convectionCase[T Float] struct {
	name   string
	call   func(T, T, T) (Estimate[T], error)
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

func TestHollandsHorizontalEnclosureNusseltConductionLimit(t *testing.T) {
	for _, ra := range []float64{0, 1000, 1708} {
		e, err := HollandsHorizontalEnclosureNusselt(ra)
		if err != nil || e.Value != 1 {
			t.Fatalf("ra=%g: %+v %v", ra, e, err)
		}
	}
}

func TestHollandsHorizontalEnclosureNusseltInvalidInput(t *testing.T) {
	for _, ra := range []float64{-1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := HollandsHorizontalEnclosureNusselt(ra)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != "ra" {
			t.Fatalf("ra=%g: %v", ra, err)
		}
	}
}

func TestCattonVerticalEnclosureNusseltZeroRayleighHasNoValue(t *testing.T) {
	for _, tc := range enclosureCases[float64]()[1:] {
		_, err := tc.call(0, 7, 20)
		var noValue *NoValueError
		if !errors.As(err, &noValue) {
			t.Fatalf("%s: %v", tc.name, err)
		}
	}
}

func TestGlobeDropkinHorizontalEnclosureNusseltRayleighScalingRatios(t *testing.T) {
	for _, ra := range []float64{3e5, 1e6, 1e7} {
		checkRatio(t, GlobeDropkinHorizontalEnclosureNusselt[float64], GlobeDropkinHorizontalEnclosureNusselt[float64], [2]float64{8 * ra, 7}, [2]float64{ra, 7}, 2, 1e-12)
		m := func(r, p float64) (Estimate[float64], error) { return MacgregorEmeryVerticalEnclosureNusselt(r, p, 20) }
		checkRatio(t, m, m, [2]float64{16 * ra, 7}, [2]float64{ra, 7}, 2, 1e-12)
	}
}
