package htconv

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func plateCases[T Float]() []convectionCase[T] {
	return []convectionCase[T]{
		{"flat_plate_laminar_local_nusselt", func(r, p, _ T) (Estimate[T], error) { return FlatPlateLaminarLocalNusselt(r, p) }, [4]int{44, 8, 20, 24}},
		{"flat_plate_laminar_average_nusselt", func(r, p, _ T) (Estimate[T], error) { return FlatPlateLaminarAverageNusselt(r, p) }, [4]int{44, 8, 20, 24}},
		{"flat_plate_turbulent_local_nusselt", func(r, p, _ T) (Estimate[T], error) { return FlatPlateTurbulentLocalNusselt(r, p) }, [4]int{50, 8, 30, 0}},
		{"flat_plate_mixed_average_nusselt", FlatPlateMixedAverageNusselt[T], [4]int{162, 57, 71, 0}},
		{"churchill_ozoe_flat_plate_local_nusselt", func(r, p, _ T) (Estimate[T], error) { return ChurchillOzoeFlatPlateLocalNusselt(r, p) }, [4]int{33, 8, 14, 25}},
	}
}

func TestChurchillOzoeFlatPlateLocalNusseltReplay(t *testing.T) {
	replayConvection(t, plateCases[float64]())
	replayConvection(t, plateCases[float32]())
}

// Given paired inputs, when correlations run, then independent ratios and limits hold.
func TestFlatPlateLaminarAverageNusseltRatiosAndLimits(t *testing.T) {
	for _, a := range [][2]float64{{1e3, 0.7}, {1e4, 2}, {5e5, 60}} {
		checkRatio(t, FlatPlateLaminarAverageNusselt[float64], FlatPlateLaminarLocalNusselt[float64], a, a, 2, 1e-12)
	}
	checkRatio(t, func(r, p float64) (Estimate[float64], error) { return FlatPlateMixedAverageNusselt(r, p, 5e5) }, FlatPlateLaminarAverageNusselt[float64], [2]float64{5e5, 2}, [2]float64{5e5, 2}, 1, 1e-9)
	checkRatio(t, FlatPlateTurbulentLocalNusselt[float64], FlatPlateTurbulentLocalNusselt[float64], [2]float64{1e7, 2}, [2]float64{1e6, 2}, math.Pow(10, 0.8), 1e-12)
	checkRatio(t, ChurchillOzoeFlatPlateLocalNusselt[float64], FlatPlateLaminarLocalNusselt[float64], [2]float64{1e4, 1e4}, [2]float64{1e4, 1e4}, 0.3387/0.332, 1e-3)
}

func checkRatio(t *testing.T, f, g func(float64, float64) (Estimate[float64], error), a, b [2]float64, want, tolerance float64) {
	t.Helper()
	x, ex := f(a[0], a[1])
	y, ey := g(b[0], b[1])
	if ex != nil || ey != nil || math.Abs(x.Value/y.Value/want-1) > tolerance {
		t.Fatalf("inputs %v %v: %v %v %v %v, want ratio %g", a, b, x, y, ex, ey, want)
	}
}

// Given Reynolds far below transition, when mixed runs, then no positive value exists.
func TestFlatPlateMixedAverageNusseltFarBelowTransitionHasNoValue(t *testing.T) {
	_, err := FlatPlateMixedAverageNusselt(1e4, 1, 5e5)
	if !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}

// Given several invalid inputs, when mixed runs, then the first argument error wins.
func TestFlatPlateMixedAverageNusseltInputsAreCheckedInArgumentOrder(t *testing.T) {
	for i, a := range [][3]float64{{-1, math.NaN(), 0}, {5e5, math.NaN(), 0}, {5e5, 1, 0}} {
		_, err := FlatPlateMixedAverageNusselt(a[0], a[1], a[2])
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != []string{"re", "pr", "re_c"}[i] {
			t.Fatalf("%v: %v", a, err)
		}
	}
}

func heatFluxCalls[T Float]() map[string]func(T, T) (Estimate[T], error) {
	return map[string]func(T, T) (Estimate[T], error){
		"flat_plate_laminar_heat_flux_local_nusselt":   FlatPlateLaminarHeatFluxLocalNusselt[T],
		"flat_plate_turbulent_heat_flux_local_nusselt": FlatPlateTurbulentHeatFluxLocalNusselt[T],
		"churchill_ozoe_heat_flux_local_nusselt":       ChurchillOzoeHeatFluxLocalNusselt[T],
		"unheated_start_laminar_factor": func(r, _ T) (Estimate[T], error) {
			v, e := UnheatedStartLaminarFactor(r)
			return Estimate[T]{Value: v}, e
		},
		"unheated_start_turbulent_factor": func(r, _ T) (Estimate[T], error) {
			v, e := UnheatedStartTurbulentFactor(r)
			return Estimate[T]{Value: v}, e
		},
	}
}

// Given generated heat-flux data, when both precisions replay, then all 190 rows match O and X.
func TestChurchillOzoeHeatFluxLocalNusseltGeneratedRowsBothPrecisions(t *testing.T) {
	heatFluxReplay[float64](t)
	heatFluxReplay[float32](t)
	for _, re := range []float64{1e3, 1e5} {
		for _, pr := range []float64{0.7, 7, 100} {
			checkRatio(t, FlatPlateLaminarHeatFluxLocalNusselt[float64], FlatPlateLaminarLocalNusselt[float64], [2]float64{re, pr}, [2]float64{re, pr}, 0.453/0.332, 8*epsilon[float64]())
		}
		for _, pr := range []float64{1, 3, 10, 30, 100} {
			checkRatio(t, ChurchillOzoeHeatFluxLocalNusselt[float64], FlatPlateLaminarHeatFluxLocalNusselt[float64], [2]float64{re, pr}, [2]float64{re, pr}, 1, 0.025)
		}
	}
	for _, call := range []func(float64) (float64, error){UnheatedStartLaminarFactor[float64], UnheatedStartTurbulentFactor[float64]} {
		prev, err := call(0)
		if err != nil || prev != 1 {
			t.Fatalf("unheated origin: %g %v", prev, err)
		}
		for _, r := range []float64{1e-6, 0.1, 0.5, 0.9, 0.999} {
			v, err := call(r)
			if err != nil || v <= prev {
				t.Fatalf("unheated rise: %g %g %v", r, v, err)
			}
			prev = v
		}
	}
}

func heatFluxReplay[T Float](t *testing.T) {
	t.Helper()
	path, table := replayFixture[T]("../tests/data/heat_flux_plate")
	calls := heatFluxCalls[T]()
	for _, row := range table.Rows {
		get := func(c string) string { return row[table.Col(c)] }
		name := get("function")
		call, ok := calls[name]
		if !ok {
			t.Fatalf("unknown function %s", name)
		}
		b := T(1)
		if get("a2") != "-" {
			b = T(num(get("a2")))
		}
		e, err := call(T(num(get("a1"))), b)
		if get("error") != "-" {
			if !replayError("InvalidInput:"+get("error"), err) {
				t.Errorf("%s %v: %v", path, row, err)
			}
			continue
		}
		if err != nil {
			t.Errorf("%s %v: %v", path, row, err)
			continue
		}
		bound := T(T(num(get("k")))*epsilon[T]()) * T(num(get("scale")))
		for _, route := range []string{"o", "x"} {
			if abs(e.Value-T(num(get(route)))) > bound {
				t.Errorf("%s %v route %s: %g bound %g", path, row, route, e.Value, bound)
			}
		}
		flag := get("range")
		if flag == "-" {
			flag = ""
		}
		if !strings.HasPrefix(name, "unheated_start_") && e.OutOfRange != flag {
			t.Errorf("%v: range %q want %q", row, e.OutOfRange, flag)
		}
	}
	if len(table.Rows) != 190 {
		t.Errorf("%s rows %d, want 190", path, len(table.Rows))
	}
	t.Logf("%s: replayed %d rows (values, O, X, errors and ranges)", path, len(table.Rows))
}
