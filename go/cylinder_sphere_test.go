package htconv

import (
	"testing"
)

// Given both float widths, when cross-flow fixtures replay, then all reference routes pass.
func TestCylinderSphereReplay(t *testing.T) {
	cylinderSphereReplay[float64](t)
	cylinderSphereReplay[float32](t)
}

func cylinderSphereReplay[T Float](t *testing.T) {
	t.Helper()
	reports := []replayReport{
		replay2(t, "churchill_bernstein_cylinder_nusselt", ChurchillBernsteinCylinderNusselt[T]),
		replay3(t, "zukauskas_cylinder_nusselt", ZukauskasCylinderNusselt[T]),
		replay3(t, "whitaker_sphere_nusselt", WhitakerSphereNusselt[T]),
	}
	for i, want := range [][4]int{{53, 8, 9, 45}, {194, 12, 72, 168}, {132, 12, 102, 0}} {
		r := reports[i]
		if [4]int{r.rows, r.errorRows, r.flaggedRows, r.xRows} != want {
			t.Fatal(r, want)
		}
	}
	replayCylinderMore[T](t)
}

func cylinderValue[T Float](name string, re, pr, third T) (Estimate[T], error) {
	switch name {
	case "churchill_bernstein_cylinder_nusselt":
		return ChurchillBernsteinCylinderNusselt(re, pr)
	case "zukauskas_cylinder_nusselt":
		return ZukauskasCylinderNusselt(re, pr, third)
	case "whitaker_sphere_nusselt":
		return WhitakerSphereNusselt(re, pr, third)
	case "fand_cylinder_nusselt":
		return FandCylinderNusselt(re, pr)
	case "perkins_leppert_cylinder_nusselt":
		return PerkinsLeppertCylinderNusselt(re, pr, third)
	default:
		return SanitjaiGoldsteinCylinderNusselt(re, pr)
	}
}
