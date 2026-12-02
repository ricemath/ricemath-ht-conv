package htconv

import (
	"errors"
	"math"
	"testing"
)

func require(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}

func requireNear(t *testing.T, got, want, relative float64) {
	t.Helper()
	if math.Abs(got-want) > relative*math.Abs(want) {
		t.Fatalf("got %.17g, want %.17g", got, want)
	}
}

func replayHorizontal[T Float](t *testing.T) {
	t.Helper()
	replayConvection(t, []convectionCase[T]{
		{"horizontal_plate_upper_hot_nusselt", func(r, _, _ T) (Estimate[T], error) { return HorizontalPlateUpperHotNusselt(r) }, [4]int{13, 4, 3, 9}},
		{"horizontal_plate_lower_hot_nusselt", func(r, _, _ T) (Estimate[T], error) { return HorizontalPlateLowerHotNusselt(r) }, [4]int{10, 4, 3, 5}},
	})
}

// Given both fixture precisions, when horizontal plates run, then values, errors and flags agree.
func TestHorizontalPlateUpperHotNusseltReplay(t *testing.T) {
	replayHorizontal[float64](t)
	replayHorizontal[float32](t)
}

func TestHorizontalPlateLowerHotNusseltProperties(t *testing.T) {
	e, err := HorizontalPlateLowerHotNusselt(1e8)
	require(t, !(err != nil), err)
	requireNear(t, e.Value, 27, 1e-12)
	for _, ra := range []float32{1e5, 1e6, 1e7, 1e8, 1e10} {
		u, ue := HorizontalPlateUpperHotNusselt(float64(ra))
		l, le := HorizontalPlateLowerHotNusselt(float64(ra))
		require(t, !(ue != nil || le != nil || u.Value <= l.Value), ra, u, l, ue, le)

	}
	for _, f := range []func(float64) (Estimate[float64], error){HorizontalPlateUpperHotNusselt[float64], HorizontalPlateLowerHotNusselt[float64]} {
		for _, ra := range []float64{0, math.Copysign(0, -1), -1, math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, err := f(ra)
			if ra == 0 {
				require(t, !(!errors.Is(err, ErrNoValue)), err)
			} else {
				var invalid *InvalidInputError
				require(t, !(!errors.As(err, &invalid) || invalid.Name != "ra"), err)
			}
		}
	}
}
