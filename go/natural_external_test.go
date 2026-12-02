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
		// The supplement expects ri=0 at gr=0, but Rust rejects nonpositive results.
		if r[0] == "richardson_number" && num(r[2]) == 0 {
			require(t, errors.Is(err, ErrNoValue), r, err)
			t.Logf("%s: Richardson gr=0 re=1: fixture expects zero; preserved Rust NoValue", path)
			continue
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

func TestChurchillChuVerticalPlateNusseltLimitsGridAndPrecision(t *testing.T) {
	limits := []float64{0.825 * 0.825, 0.68, 0.36, 2}
	for i, f := range naturalFunctions[float64]() {
		e, err := f(0, 0.7)
		require(t, err == nil && e.InRange(), e, err)
		requireNear(t, e.Value, limits[i], 4*0x1p-52)
		_, err = f(-1, 0.7)
		require(t, replayError("InvalidInput:ra", err), err)
		_, err = naturalFunctions[float32]()[i](-1, 0.7)
		require(t, replayError("InvalidInput:ra", err), err)
		for _, ra := range []float64{0, 1e2, 1e4, 1e6, 1e8, 1e10} {
			for _, pr := range []float64{0.7, 7} {
				v, err := f(ra, pr)
				require(t, err == nil && isFinite(v.Value) && v.Value > 0, v, err)
			}
		}
		for _, a := range [][2]float32{{0, 0.7}, {1e4, 0.7}, {1e6, 7}} {
			small, err := naturalFunctions[float32]()[i](a[0], a[1])
			require(t, err == nil, err)
			large, err := f(float64(a[0]), float64(a[1]))
			require(t, err == nil, err)
			requireNear(t, float64(small.Value), large.Value, 32*0x1p-23)
		}
	}
}

func TestMixedConvectionNusseltLimitsAndRanges(t *testing.T) {
	for _, a := range []struct{ forced, natural, exponent, want float64 }{{4, 0, 3, 4}, {0, 5, 3.5, 5}} {
		e, err := MixedConvectionNusselt(a.forced, a.natural, a.exponent, true)
		require(t, err == nil && e.Value == a.want, e, err)
	}
	a, err := MixedConvectionNusselt(4.0, 2, 3, true)
	require(t, err == nil && a.Value >= 4, a, err)
	_, err = MixedConvectionNusselt(4.0, 4, 3, false)
	var noValue *NoValueError
	require(t, errors.As(err, &noValue) && noValue.Reason == "opposing mixed convection has no positive Nusselt number", err)
	ri, err := RichardsonNumber(0.01, 1)
	require(t, err == nil && ri.OutOfRange == "ri", ri, err)
	ri, err = RichardsonNumber(1.0, 1)
	require(t, err == nil && ri.InRange(), ri, err)
	for _, a := range []struct {
		forced, natural, exponent float64
		name                      string
	}{{-1, -1, 0, "nu_forced"}, {1, -1, 0, "nu_natural"}, {1, 1, 0, "exponent"}} {
		_, err := MixedConvectionNusselt(a.forced, a.natural, a.exponent, true)
		require(t, replayError("InvalidInput:"+a.name, err), err)
	}
}

func TestKuehnGoldsteinHorizontalCylinderNusseltPopielChurchillVerticalCylinderNusseltProperties(t *testing.T) {
	for _, pr := range []float64{0.01, 0.7, 7, 100} {
		previous := 0.0
		for _, ra := range []float64{1e-4, 1e-2, 1, 1e2, 1e4, 1e6, 1e9, 1e12} {
			h, err := KuehnGoldsteinHorizontalCylinderNusselt(ra, pr)
			require(t, err == nil && h.Value > previous, h, err)
			previous = h.Value
			single, err := KuehnGoldsteinHorizontalCylinderNusselt(float32(ra), float32(pr))
			require(t, err == nil, err)
			requireNear(t, float64(single.Value), h.Value, 1e-5)
			plate, err := ChurchillChuVerticalPlateNusselt(ra, pr)
			require(t, err == nil, err)
			vertical := plate.Value
			for _, ratio := range []float64{0.1, 1, 10} {
				e, err := PopielChurchillVerticalCylinderNusselt(ra, pr, ratio)
				require(t, err == nil && e.Value > vertical, e, err)
				vertical = e.Value
				small, err := PopielChurchillVerticalCylinderNusselt(float32(ra), float32(pr), float32(ratio))
				require(t, err == nil, err)
				requireNear(t, float64(small.Value), e.Value, 1e-5)
			}
		}
	}
	e, err := KuehnGoldsteinHorizontalCylinderNusselt(float32(1e12), 0.7)
	require(t, err == nil && isFinite(e.Value) && e.Value > 0 && e.InRange(), e, err)
}
