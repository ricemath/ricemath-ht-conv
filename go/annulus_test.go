package htconv

import (
	"errors"
	"math"
	"testing"
)

// Given both float widths, when annulus fixtures replay, then values, errors and ranges match.
func TestAnnulusReplay(t *testing.T) {
	annulusReplay[float64](t)
	annulusReplay[float32](t)
}

func annulusReplay[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name  string
		f     func(T, T, T) (Estimate[T], error)
		flags int
	}{
		{"concentric_cylinders_conductivity_ratio", ConcentricCylindersConductivityRatio[T], 60},
		{"concentric_spheres_conductivity_ratio", ConcentricSpheresConductivityRatio[T], 88},
	} {
		r := replay3(t, tc.name, tc.f)
		if r.rows != 151 || r.errorRows != 39 || r.flaggedRows != tc.flags || r.xRows != 0 {
			t.Fatalf("%s: %+v", tc.name, r)
		}
	}
}

// Given annuli, when Rayleigh or diameter changes, then quarter scaling, domain and flags hold.
func TestConcentricCylindersConductivityRatioProperties(t *testing.T) {
	for _, f := range []func(float64, float64, float64) (Estimate[float64], error){ConcentricCylindersConductivityRatio[float64], ConcentricSpheresConductivityRatio[float64]} {
		lo, e1 := f(1e4, 5, 2)
		hi, e2 := f(16e4, 5, 2)
		if e1 != nil || e2 != nil || math.Abs(hi.Value/lo.Value-2)/2 > 1e-12 {
			t.Fatal(lo, hi, e1, e2)
		}
		if _, err := f(0, 5, 2); !errors.Is(err, ErrNoValue) {
			t.Fatal(err)
		}
		_, err := f(1e4, 5, 1)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != "diameter_ratio" {
			t.Fatal(err)
		}
		for _, ra := range []float64{100, 1e8} {
			e, err := f(ra, 0.7, 2)
			if err != nil || e.OutOfRange != "ra" {
				t.Fatal(e, err)
			}
		}
	}
}

// Given rounded float32 inputs, when either annulus runs, then it agrees with float64.
func TestConcentricSpheresConductivityRatioFloatAgreement(t *testing.T) {
	for _, a := range [][3]float32{{1e4, 0.7, 2}, {1e6, 7, 1.5}, {1e8, 0.7, 4}} {
		for _, pair := range []struct {
			small func(float32, float32, float32) (Estimate[float32], error)
			wide  func(float64, float64, float64) (Estimate[float64], error)
		}{
			{ConcentricCylindersConductivityRatio[float32], ConcentricCylindersConductivityRatio[float64]},
			{ConcentricSpheresConductivityRatio[float32], ConcentricSpheresConductivityRatio[float64]},
		} {
			small, err := pair.small(a[0], a[1], a[2])
			wide, err64 := pair.wide(float64(a[0]), float64(a[1]), float64(a[2]))
			if err != nil || err64 != nil || math.Abs(float64(small.Value)-wide.Value) > 32*0x1p-23*wide.Value {
				t.Fatal(a, small, wide, err, err64)
			}
		}
	}
}
