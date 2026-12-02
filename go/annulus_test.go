package htconv

import (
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

