package htconv

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func plateCases[T Float]() []struct {
	name   string
	call   func(T, T, T) (Estimate[T], error)
	counts [4]int
} {
	return []struct {
		name   string
		call   func(T, T, T) (Estimate[T], error)
		counts [4]int
	}{
		{"flat_plate_laminar_local_nusselt", func(r, p, _ T) (Estimate[T], error) { return FlatPlateLaminarLocalNusselt(r, p) }, [4]int{44, 8, 20, 24}},
		{"flat_plate_laminar_average_nusselt", func(r, p, _ T) (Estimate[T], error) { return FlatPlateLaminarAverageNusselt(r, p) }, [4]int{44, 8, 20, 24}},
		{"flat_plate_turbulent_local_nusselt", func(r, p, _ T) (Estimate[T], error) { return FlatPlateTurbulentLocalNusselt(r, p) }, [4]int{50, 8, 30, 0}},
		{"flat_plate_mixed_average_nusselt", FlatPlateMixedAverageNusselt[T], [4]int{162, 57, 71, 0}},
		{"churchill_ozoe_flat_plate_local_nusselt", func(r, p, _ T) (Estimate[T], error) { return ChurchillOzoeFlatPlateLocalNusselt(r, p) }, [4]int{33, 8, 14, 25}},
	}
}

// Given both float widths, when fixtures replay, then values, errors and flags match.
func TestChurchillOzoeFlatPlateLocalNusseltReplay(t *testing.T) {
	plateReplay[float64](t)
	plateReplay[float32](t)
}

func plateReplay[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range plateCases[T]() {
		r := replay(t, tc.name, func(_ string, a []T) (Estimate[T], error) {
			v := [3]T{}
			copy(v[:], a)
			return tc.call(v[0], v[1], v[2])
		})
		if got := [4]int{r.rows, r.errorRows, r.flaggedRows, r.xRows}; got != tc.counts {
			t.Errorf("%s counts %v, want %v", tc.name, got, tc.counts)
		}
	}
}

// Given laminar inputs, when local and average formulas run, then average is twice local.
func TestFlatPlateLaminarAverageNusseltMeanIsTwiceLocal(t *testing.T) {
	for _, a := range [][2]float64{{1e3, 0.7}, {1e4, 2}, {5e5, 60}} {
		l, el := FlatPlateLaminarLocalNusselt(a[0], a[1])
		m, em := FlatPlateLaminarAverageNusselt(a[0], a[1])
		if el != nil || em != nil || math.Abs(m.Value/l.Value-2) > 2e-12 {
			t.Fatalf("%v: %v %v %v %v", a, l, m, el, em)
		}
	}
}

// Given transition Reynolds, when the mixed formula runs, then it equals the laminar mean.
func TestFlatPlateMixedAverageNusseltAtTransitionIsLaminarMean(t *testing.T) {
	m, em := FlatPlateMixedAverageNusselt(5e5, 2, 5e5)
	l, el := FlatPlateLaminarAverageNusselt(5e5, 2)
	if em != nil || el != nil || math.Abs(m.Value/l.Value-1) > 1e-9 {
		t.Fatalf("%v %v %v %v", m, l, em, el)
	}
}

// Given a decade of Reynolds, when turbulent local runs, then it scales with Re^0.8.
func TestFlatPlateTurbulentLocalNusseltScalesWithReToFourFifths(t *testing.T) {
	l, el := FlatPlateTurbulentLocalNusselt(1e6, 2)
	h, eh := FlatPlateTurbulentLocalNusselt(1e7, 2)
	want := math.Pow(10, 0.8)
	if el != nil || eh != nil || math.Abs(h.Value/l.Value-want) > 1e-12*want {
		t.Fatalf("%v %v %v %v", l, h, el, eh)
	}
}

// Given large Prandtl, when Churchill-Ozoe runs, then its laminar coefficient limit holds.
func TestChurchillOzoeFlatPlateLocalNusseltLargePrandtlLimit(t *testing.T) {
	c, ec := ChurchillOzoeFlatPlateLocalNusselt(1e4, 1e4)
	l, el := FlatPlateLaminarLocalNusselt(1e4, 1e4)
	want := 0.3387 / 0.332
	if ec != nil || el != nil || math.Abs(c.Value/l.Value-want) > 1e-3*want {
		t.Fatalf("%v %v %v %v", c, l, ec, el)
	}
}

// Given Reynolds far below transition, when mixed runs, then no positive value exists.
func TestFlatPlateMixedAverageNusseltFarBelowTransitionHasNoValue(t *testing.T) {
	_, err := FlatPlateMixedAverageNusselt(1e4, 1, 5e5)
	if !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}

// Given rounded inputs, when both precisions run, then results agree within 32 f32 eps.
func TestFlatPlateLaminarLocalNusseltF32AgreesWithF64(t *testing.T) {
	single, double := plateCases[float32](), plateCases[float64]()
	for _, a := range [][3]float32{{5e5, 0.7, 5e5}, {2e6, 7, 3e5}} {
		for i, tc := range single {
			s, es := tc.call(a[0], a[1], a[2])
			d, ed := double[i].call(float64(a[0]), float64(a[1]), float64(a[2]))
			if es != nil || ed != nil || math.Abs(float64(s.Value)-d.Value) > 32*float64(epsilon[float32]())*d.Value {
				t.Fatalf("%s: %v %v %v %v", tc.name, s, d, es, ed)
			}
		}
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
			q, eq := FlatPlateLaminarHeatFluxLocalNusselt(re, pr)
			v, ev := FlatPlateLaminarLocalNusselt(re, pr)
			want := 0.453 / 0.332
			if eq != nil || ev != nil || math.Abs(q.Value/v.Value-want) > 8*epsilon[float64]()*want {
				t.Fatalf("heat-flux ratio: %v %v %v %v", q, v, eq, ev)
			}
		}
		for _, pr := range []float64{1, 3, 10, 30, 100} {
			c, ec := ChurchillOzoeHeatFluxLocalNusselt(re, pr)
			q, eq := FlatPlateLaminarHeatFluxLocalNusselt(re, pr)
			if ec != nil || eq != nil || math.Abs(c.Value/q.Value-1) >= 0.025 {
				t.Fatalf("heat-flux limit: %v %v %v %v", c, q, ec, eq)
			}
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
