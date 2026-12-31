package htconv

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"
)

func phaseCall[T Float](name string, v []T) (Estimate[T], error) {
	f := Saturation[T]{v[0], v[1], v[2], v[3], v[4], v[5], v[6]}
	g, a, b, c := v[7], v[8], v[9], v[10]
	switch name {
	case "rohsenow_heat_flux":
		return RohsenowHeatFlux(f, g, a, b, c)
	case "rohsenow_excess_temperature":
		return RohsenowExcessTemperature(f, g, a, b, c)
	case "zuber_critical_heat_flux":
		return ZuberCriticalHeatFlux(f, g, a)
	case "zuber_large_plate_constant":
		return Estimate[T]{Value: ZuberLargePlateConstant[T]()}, nil
	case "nusselt_film_thickness":
		return NusseltFilmThickness(f, g, a, b)
	case "nusselt_film_local_coefficient":
		return NusseltFilmLocalCoefficient(f, g, a, b)
	case "nusselt_film_condensation_plate":
		return NusseltFilmCondensationPlate(f, g, a, b)
	case "condensate_flow_per_width":
		return CondensateFlowPerWidth(a, b, c, f.LatentHeat)
	case "film_reynolds_number":
		return FilmReynoldsNumber(a, f.LiquidViscosity)
	case "inclined_plate_gravity":
		return InclinedPlateGravity(g, a)
	}
	panic(name)
}

func phaseReplay[T Float](t *testing.T) {
	t.Helper()
	rows := 0
	seen := map[string]bool{}
	for _, line := range strings.Split(string(repoFile(t, "tests/data/phase_change/phase_change.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function") {
			continue
		}
		f := strings.Fields(line)
		n := make([]T, 13)
		for i := range n {
			x, err := strconv.ParseFloat(f[i+1], 64)
			if err != nil {
				t.Fatal(err)
			}
			n[i] = T(x)
		}
		got, err := phaseCall(f[0], n[:11])
		want, k := n[11], n[12]
		if err != nil || abs(got.Value-want) > k*epsilon[T]()*abs(want) {
			t.Fatalf("%s: %+v %v", line, got, err)
		}
		seen[f[0]] = true
		rows++
	}
	if rows < 90 || len(seen) != 10 {
		t.Fatalf("rows %d functions %d", rows, len(seen))
	}
}

// Given the 95 generated references, when both precisions run, then each value meets the Rust bound.
func TestPhaseChangeReplay(t *testing.T) { phaseReplay[float64](t); phaseReplay[float32](t) }

func waterFluid() Saturation[float64] {
	return Saturation[float64]{960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625}
}

// Given a water-like fluid, when inputs are invalid, then InvalidInputError names the argument.
func TestPhaseChangeInvalidInputs(t *testing.T) {
	w := waterFluid()
	nan := math.NaN()
	check := func(err error, name string) {
		t.Helper()
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == name, err)
	}
	_, err := RohsenowHeatFlux(w, 0.0, 0.015625, 1.0, 4.0)
	check(err, "g")
	_, err = RohsenowHeatFlux(w, 9.75, 0.015625, 1.0, nan)
	check(err, "delta_t")
	_, err = ZuberCriticalHeatFlux(w, 9.75, 0.0)
	check(err, "constant")
	_, err = NusseltFilmThickness(w, 9.75, 0.0, 4.0)
	check(err, "x")
	_, err = InclinedPlateGravity(9.75, math.Pi/2)
	check(err, "angle")
	w.VapourDensity = 1000
	_, err = NusseltFilmThickness(w, 9.75, 1.0, 4.0)
	check(err, "liquid_density")
}

// Given the plate and the Reynolds number, when the film is wavy, then the range flag names it.
func TestPhaseChangeWaveFlagAndScaling(t *testing.T) {
	re, err := FilmReynoldsNumber(20.0, 0.25)
	require(t, err == nil && re.OutOfRange == "film_reynolds_number", re, err)
	re, err = FilmReynoldsNumber(1.0, 0.25)
	require(t, err == nil && re.InRange(), re, err)
	a, errA := RohsenowHeatFlux(waterFluid(), 9.75, 0.015625, 1.0, 2.0)
	b, errB := RohsenowHeatFlux(waterFluid(), 9.75, 0.015625, 1.0, 4.0)
	require(t, errA == nil && errB == nil, errA, errB)
	requireNear(t, b.Value/a.Value, 8, 1e-12)
	requireNear(t, ZuberLargePlateConstant[float64](), math.Pi/24, 1e-15)
}

func ExampleRohsenowHeatFlux() {
	water := Saturation[float64]{960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625}
	q, err := RohsenowHeatFlux(water, 9.81, 0.013, 1.0, 10.0)
	fmt.Printf("%.12g %v\n", q.Value, err)
	// Output: 142031.200358 <nil>
}

func filmArgumentOrder[T Float](t *testing.T) {
	t.Helper()
	w := Saturation[T]{960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625}
	for _, name := range []string{"nusselt_film_thickness", "nusselt_film_local_coefficient", "nusselt_film_condensation_plate"} {
		v := []T{w.LiquidDensity, w.VapourDensity, w.LiquidViscosity, w.LiquidConductivity, w.LiquidHeatCapacity, w.LatentHeat, w.SurfaceTension, 9.75, 0, 0, 0}
		_, err := phaseCall(name, v)
		want := "x"
		if name == "nusselt_film_condensation_plate" {
			want = "length"
		}
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != want {
			t.Fatalf("%s: want %s, got %v", name, want, err)
		}
	}
}

// Given two invalid film arguments, when either precision runs, then signature order wins.
func TestFilmArgumentOrder(t *testing.T) {
	filmArgumentOrder[float64](t)
	filmArgumentOrder[float32](t)
}
