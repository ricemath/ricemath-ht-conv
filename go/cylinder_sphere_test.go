package htconv

import (
	"math"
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

// Given small Reynolds and wall Prandtl changes, when evaluated, then the analytic limits hold.
func TestChurchillBernsteinCylinderNusseltLimitsAndWallRatio(t *testing.T) {
	cylinder, e1 := ChurchillBernsteinCylinderNusselt(1e-10, 1.0)
	sphere, e2 := WhitakerSphereNusselt(1e-10, 1.0, 1.0)
	if e1 != nil || e2 != nil || math.Abs(cylinder.Value-0.3) >= 1e-4 || math.Abs(sphere.Value-2) >= 1e-4 {
		t.Fatal(cylinder, sphere, e1, e2)
	}
	equal, e1 := ZukauskasCylinderNusselt(1e4, 5.0, 5.0)
	doubled, e2 := ZukauskasCylinderNusselt(1e4, 5.0, 10.0)
	if e1 != nil || e2 != nil || math.Abs(equal.Value/doubled.Value/math.Sqrt(math.Sqrt(2))-1) >= 1e-12 {
		t.Fatal(equal, doubled, e1, e2)
	}
}

// Given float32 inputs, when the three original correlations run, then float64 agrees.
func TestWhitakerSphereNusseltFloatAgreement(t *testing.T) {
	for _, a := range [][4]float32{{3.5, 0.71, 0.8, 1}, {1000, 10, 12, 2}, {76000, 380, 300, 3.2}} {
		for _, name := range []string{"churchill_bernstein_cylinder_nusselt", "zukauskas_cylinder_nusselt", "whitaker_sphere_nusselt"} {
			third := a[2]
			if name == "whitaker_sphere_nusselt" {
				third = a[3]
			}
			small, e1 := cylinderValue(name, a[0], a[1], third)
			wide, e2 := cylinderValue(name, float64(a[0]), float64(a[1]), float64(third))
			if e1 != nil || e2 != nil || math.Abs(float64(small.Value)-wide.Value) > 32*0x1p-23*wide.Value {
				t.Fatal(name, a, small, wide, e1, e2)
			}
		}
	}
}

// Given rising Reynolds numbers, when the newer correlations run, then values rise and float widths agree.
func TestFandCylinderNusseltPerkinsLeppertCylinderNusseltSanitjaiGoldsteinCylinderNusseltProperties(t *testing.T) {
	for _, name := range []string{"fand_cylinder_nusselt", "perkins_leppert_cylinder_nusselt", "sanitjai_goldstein_cylinder_nusselt"} {
		for _, pr := range []float32{0.7, 7, 100} {
			previous := 0.0
			for _, re := range []float32{0.1, 1, 10, 100, 1000, 1e4, 1e5, 1e6} {
				wide, e1 := cylinderValue(name, float64(re), float64(pr), 1.5)
				small, e2 := cylinderValue(name, re, pr, float32(1.5))
				if e1 != nil || e2 != nil || wide.Value <= previous || math.Abs(float64(small.Value)-wide.Value) > 1e-5*wide.Value {
					t.Fatal(name, re, pr, wide, small, e1, e2)
				}
				previous = wide.Value
			}
		}
	}
	checkSanitjaiExtrapolation[float64](t)
	checkSanitjaiExtrapolation[float32](t)
}

func checkSanitjaiExtrapolation[T Float](t *testing.T) {
	t.Helper()
	e, err := SanitjaiGoldsteinCylinderNusselt(T(1e5), T(0.7))
	if err != nil || !isFinite(e.Value) || e.Value <= 0 || e.OutOfRange != "re" {
		t.Fatal(e, err)
	}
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
