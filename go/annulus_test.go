package htconv

import "testing"

// Given both float widths, when annulus fixtures replay, then values, errors and ranges match.
func TestAnnulusReplay(t *testing.T) {
	annulusReplay[float64](t)
	annulusReplay[float32](t)
}

func annulusReplay[T Float](t *testing.T) {
	t.Helper()
	reports := []replayReport{
		replay3(t, "concentric_cylinders_conductivity_ratio", ConcentricCylindersConductivityRatio[T]),
		replay3(t, "concentric_spheres_conductivity_ratio", ConcentricSpheresConductivityRatio[T]),
	}
	for i, r := range reports {
		if r.rows != 151 || r.errorRows != 39 || r.flaggedRows != []int{60, 88}[i] || r.xRows != 0 {
			t.Fatal(r)
		}
	}
}
