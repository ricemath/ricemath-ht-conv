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
	replaySupplement[T](t, "mixed_convection", 236)
	replaySupplement[T](t, "natural_cylinders", 159)
}

// Given both fixture precisions, when natural correlations run, then all values, errors and flags agree.
func TestChurchillChuVerticalPlateNusseltChurchillChuVerticalPlateLaminarNusseltChurchillChuHorizontalCylinderNusseltChurchillSphereNaturalNusseltReplay(t *testing.T) {
	replayNatural[float64](t)
	replayNatural[float32](t)
}

// Supplements use different layouts; share success/error/range checks without changing fixture data.
func replaySupplement[T Float](t *testing.T, stem string, count int) {
	path, table := replayFixture[T]("../tests/data/" + stem)
	for _, r := range table.Rows {
		var e Estimate[T]
		var err error
		if stem == "mixed_convection" {
			if r[0] == "mixed_convection_nusselt" {
				e, err = MixedConvectionNusselt(T(num(r[2])), T(num(r[3])), T(num(r[4])), r[1] == "assisting")
			} else {
				require(t, r[0] == "richardson_number", r)
				e, err = RichardsonNumber(T(num(r[2])), T(num(r[3])))
			}
			// The fixture expects ri=0 at gr=0; preserve Rust's NoValue instead.
			if r[5] == "no_value" || r[0] == "richardson_number" && num(r[2]) == 0 {
				require(t, errors.Is(err, ErrNoValue), r, err)
				continue
			}
			require(t, err == nil && math.Abs(float64(e.Value)-num(r[6])) <= num(r[7]), r, e, err)
		} else {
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
			require(t, err == nil && math.Abs(float64(e.Value)-num(r[5])) <= num(r[8])*float64(epsilon[T]())*num(r[7]), r, e, err)
			requireNear(t, num(r[10]), num(r[5]), 1e-12)
			relative := 1e-12
			if is32[T]() {
				relative = 1e-5
			}
			requireNear(t, float64(e.Value), num(r[10]), relative)
		}
		flag := r[table.Col("range")]
		if flag == "-" {
			flag = ""
		}
		require(t, e.OutOfRange == flag, r, e)
	}
	require(t, len(table.Rows) == count, len(table.Rows))
	t.Logf("%s: replayed %d rows", path, len(table.Rows))
}

func TestChurchillChuVerticalPlateNusseltLimitsAndGrid(t *testing.T) {
	for i, f := range naturalFunctions[float64]() {
		e := successful[float64](t)(f(0, 0.7))
		requireNear(t, e.Value, []float64{0.825 * 0.825, 0.68, 0.36, 2}[i], 4*0x1p-52)
		require(t, e.InRange(), e)
		for _, ra := range []float64{0, 1e2, 1e4, 1e6, 1e8, 1e10} {
			for _, pr := range []float64{0.7, 7} {
				e := successful[float64](t)(f(ra, pr))
				require(t, isFinite(e.Value) && e.Value > 0, e)
			}
		}
	}
}
