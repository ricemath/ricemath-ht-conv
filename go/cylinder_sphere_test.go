package htconv

import "testing"

// Given both float widths, when cross-flow fixtures replay, then all reference routes pass.
func TestCylinderSphereReplay(t *testing.T) {
	cylinderSphereReplay[float64](t)
	cylinderSphereReplay[float32](t)
}

func cylinderSphereReplay[T Float](t *testing.T) {
	t.Helper()
	c := replay2(t, "churchill_bernstein_cylinder_nusselt", ChurchillBernsteinCylinderNusselt[T])
	z := replay3(t, "zukauskas_cylinder_nusselt", ZukauskasCylinderNusselt[T])
	w := replay3(t, "whitaker_sphere_nusselt", WhitakerSphereNusselt[T])
	if c.rows+z.rows+w.rows != 379 {
		t.Fatal(c, z, w)
	}
	replayCylinderMore[T](t)
}

func cylinderValue[T Float](name string, re, pr, third T) (Estimate[T], error) {
	switch name {
	case "fand_cylinder_nusselt":
		return FandCylinderNusselt(re, pr)
	case "perkins_leppert_cylinder_nusselt":
		return PerkinsLeppertCylinderNusselt(re, pr, third)
	default:
		return SanitjaiGoldsteinCylinderNusselt(re, pr)
	}
}
