package htconv

import "testing"

// Given both float widths, when annulus fixtures replay, then values, errors and ranges match.
func TestAnnulusReplay(t *testing.T) {
	annulusReplay[float64](t)
	annulusReplay[float32](t)
}

func annulusReplay[T Float](t *testing.T) {
	t.Helper()
	c := replay3(t, "concentric_cylinders_conductivity_ratio", ConcentricCylindersConductivityRatio[T])
	s := replay3(t, "concentric_spheres_conductivity_ratio", ConcentricSpheresConductivityRatio[T])
	if c.rows+s.rows != 302 {
		t.Fatal(c, s)
	}
}
