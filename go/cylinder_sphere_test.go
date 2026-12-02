package htconv

import "testing"

// Given both float widths, when cross-flow fixtures replay, then all reference routes pass.
func TestCylinderSphereReplay(t *testing.T) {
	replay2(t, "churchill_bernstein_cylinder_nusselt", ChurchillBernsteinCylinderNusselt[float64])
	replay3(t, "zukauskas_cylinder_nusselt", ZukauskasCylinderNusselt[float64])
	replay3(t, "whitaker_sphere_nusselt", WhitakerSphereNusselt[float64])
	replay2(t, "churchill_bernstein_cylinder_nusselt", ChurchillBernsteinCylinderNusselt[float32])
	replay3(t, "zukauskas_cylinder_nusselt", ZukauskasCylinderNusselt[float32])
	replay3(t, "whitaker_sphere_nusselt", WhitakerSphereNusselt[float32])
	replayCylinderMore[float64](t)
	replayCylinderMore[float32](t)
}
