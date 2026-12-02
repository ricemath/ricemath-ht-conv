package htconv

import "testing"

// Given both float widths, when annulus fixtures replay, then values, errors and ranges match.
func TestAnnulusReplay(t *testing.T) {
	for _, r := range []replayReport{
		replay3(t, "concentric_cylinders_conductivity_ratio", ConcentricCylindersConductivityRatio[float64]),
		replay3(t, "concentric_spheres_conductivity_ratio", ConcentricSpheresConductivityRatio[float64]),
		replay3(t, "concentric_cylinders_conductivity_ratio", ConcentricCylindersConductivityRatio[float32]),
		replay3(t, "concentric_spheres_conductivity_ratio", ConcentricSpheresConductivityRatio[float32]),
	} {
		if r.rows != 151 {
			t.Fatal(r)
		}
	}
}
