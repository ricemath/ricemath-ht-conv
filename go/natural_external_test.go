package htconv

import (
	"errors"
	"math"
	"testing"
)

func naturalFunctions[T Float]() []func(T, T) (Estimate[T], error) {
	return []func(T, T) (Estimate[T], error){ChurchillChuVerticalPlateNusselt[T], ChurchillChuVerticalPlateLaminarNusselt[T], ChurchillChuHorizontalCylinderNusselt[T], ChurchillSphereNaturalNusselt[T]}
}

func replayNatural[T Float](t *testing.T) {
	t.Helper()
	names := []string{"churchill_chu_vertical_plate_nusselt", "churchill_chu_vertical_plate_laminar_nusselt", "churchill_chu_horizontal_cylinder_nusselt", "churchill_sphere_natural_nusselt"}
	counts := [][4]int{{55, 7, 12, 48}, {49, 7, 12, 0}, {49, 7, 6, 42}, {37, 7, 15, 11}}
	for i, f := range naturalFunctions[T]() {
		r := replay2(t, names[i], f)
		require(t, [4]int{r.rows, r.errorRows, r.flaggedRows, r.xRows} == counts[i], r)
	}
	replayMixed[T](t)
	replayNaturalCylinders[T](t)
}

// Given both fixture precisions, when natural correlations run, then all values, errors and flags agree.
func TestChurchillChuVerticalPlateNusseltChurchillChuVerticalPlateLaminarNusseltChurchillChuHorizontalCylinderNusseltChurchillSphereNaturalNusseltReplay(t *testing.T) {
	replayNatural[float64](t)
	replayNatural[float32](t)
}

func replayMixed[T Float](t *testing.T) {
	t.Helper()
	path, table := replayFixture[T]("../tests/data/mixed_convection")
	for _, r := range table.Rows {
		var e Estimate[T]
		var err error
		switch r[0] {
		case "mixed_convection_nusselt":
			e, err = MixedConvectionNusselt(T(num(r[2])), T(num(r[3])), T(num(r[4])), r[1] == "assisting")
		case "richardson_number":
			e, err = RichardsonNumber(T(num(r[2])), T(num(r[3])))
		default:
			t.Fatal(r)
		}
		if r[5] != "-" {
			require(t, r[5] == "no_value" && errors.Is(err, ErrNoValue), r, err)
			continue
		}
		require(t, err == nil, r, err)
		require(t, math.Abs(float64(e.Value)-num(r[6])) <= num(r[7]), r, e)
		flag := r[8]
		if flag == "-" {
			flag = ""
		}
		require(t, e.OutOfRange == flag, r, e)
	}
	require(t, len(table.Rows) == 236, len(table.Rows))
	t.Logf("%s: replayed %d rows", path, len(table.Rows))
}

func replayNaturalCylinders[T Float](t *testing.T) {
	t.Helper()
	path, table := replayFixture[T]("../tests/data/natural_cylinders")
	for _, r := range table.Rows {
		var e Estimate[T]
		var err error
		if r[0] == "popiel_churchill_vertical_cylinder_nusselt" {
			e, err = PopielChurchillVerticalCylinderNusselt(T(num(r[1])), T(num(r[2])), T(num(r[3])))
		} else {
			require(t, r[0] == "kuehn_goldstein_horizontal_cylinder_nusselt", r)
			e, err = KuehnGoldsteinHorizontalCylinderNusselt(T(num(r[1])), T(num(r[2])))
		}
		if r[4] != "-" {
			require(t, replayError("InvalidInput:"+r[4], err), r, err)
			continue
		}
		require(t, err == nil, r, err)
		o, x := num(r[5]), num(r[10])
		bound := num(r[8]) * float64(epsilon[T]()) * num(r[7])
		require(t, math.Abs(float64(e.Value)-o) <= bound, r, e)
		requireNear(t, x, o, 1e-12)
		relative := 1e-12
		if is32[T]() {
			relative = 1e-5
		}
		requireNear(t, float64(e.Value), x, relative)
		flag := r[9]
		if flag == "-" {
			flag = ""
		}
		require(t, e.OutOfRange == flag, r, e)
	}
	require(t, len(table.Rows) == 159, len(table.Rows))
	t.Logf("%s: replayed %d rows", path, len(table.Rows))
}
