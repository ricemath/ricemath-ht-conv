package htconv

import (
	"errors"
	"math"
	"testing"
)

func replayLaminar[T Float](t *testing.T) {
	t.Helper()
	h := replay3(t, "hausen_nusselt", HausenNusselt[T])
	s := replay(t, "sieder_tate_laminar_nusselt", func(_ string, a []T) (Estimate[T], error) { return SiederTateLaminarNusselt(a[0], a[1], a[2], a[3]) })
	require(t, !(h.rows != 155 || h.errorRows != 11 || h.flaggedRows != 48 || h.xRows != 120 || s.rows != 335 || s.errorRows != 95 || s.flaggedRows != 224 || s.xRows != 240), h, s)
	for _, stem := range []string{"laminar_entry_mean", "shah_entry_mean"} {
		replayEntry[T](t, stem)
	}
}

func TestHausenNusseltReplay(t *testing.T) { replayLaminar[float64](t); replayLaminar[float32](t) }

func replayEntry[T Float](t *testing.T, stem string) {
	t.Helper()
	path, table := replayFixture[T]("../tests/data/" + stem)
	for _, r := range table.Rows {
		get := func(name string) string { return r[table.Col(name)] }
		re, pr, dl := T(num(get("re"))), T(num(get("pr"))), T(num(get("d_over_l")))
		f := ShahEntryMeanNusseltT[T]
		if stem == "laminar_entry_mean" {
			f = VdiLaminarMeanNusseltT[T]
		}
		e, err := f(re, pr, dl)
		if want := get("error"); want != "-" {
			if want == "InvalidInput" {
				name := "d_over_l"
				for i, v := range []T{re, pr} {
					if !isFinite(v) || v <= 0 {
						name = []string{"re", "pr"}[i]
						break
					}
				}
				require(t, !(!replayError("InvalidInput:"+name, err)), r, err)
			} else if !replayError("InvalidInput:"+want, err) && (want != "NoValue" || !errors.Is(err, ErrNoValue)) {
				t.Fatal(r, err)
			}
			continue
		}
		require(t, !(err != nil), r, err)
		requireNear(t, float64(e.Value), num(get("o")), num(get("k"))*float64(epsilon[T]()))
		flag := get("range")
		if flag == "-" {
			flag = ""
		}
		require(t, !(e.OutOfRange != flag), r, e)
		if stem == "shah_entry_mean" && get("x") != "-" {
			requireNear(t, float64(e.Value), num(get("x")), 0.05)
		}
	}
	require(t, len(table.Rows) == map[string]int{"laminar_entry_mean": 148, "shah_entry_mean": 36}[stem], path, len(table.Rows))
	t.Logf("%s: replayed %d rows", path, len(table.Rows))
}

// Given rectangular geometry in either precision, when evaluated, then endpoints,
// symmetry, invalid arguments and overflow retain the Rust behavior.
func TestRectangularHydraulicDiameterBothPrecisions(t *testing.T) {
	rectangularProperties[float64](t)
	rectangularProperties[float32](t)
}

func rectangularProperties[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		f            func(T) (Estimate[T], error)
		zero, square float64
	}{
		{ShahLondonRectangularNusseltT[T], 7.541, 2.98},
		{ShahLondonRectangularNusseltH1[T], 8.235, 3.61},
	} {
		for _, a := range []T{0, 1} {
			e, err := c.f(a)
			want := [2]float64{c.zero, c.square}[int(a)]
			require(t, !(err != nil || !e.InRange() || math.Abs(float64(e.Value)-want) > 0.01), a, e, err)
		}
		for _, a := range []T{T(-0.1), T(1.1), T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
			_, err := c.f(a)
			require(t, !(!replayError("InvalidInput:aspect", err)), a, err)
		}
	}
	for _, a := range [][2]T{{2, 2}, {2, 4}, {4, 2}} {
		v, err := RectangularHydraulicDiameter(a[0], a[1])
		require(t, !(err != nil), err)
		requireNear(t, float64(v), 2*float64(a[0])*float64(a[1])/(float64(a[0])+float64(a[1])), 4*float64(epsilon[T]()))
	}
	for _, c := range []struct {
		w, h T
		name string
	}{{0, 0, "width"}, {1, 0, "height"}, {T(math.NaN()), -1, "width"}, {1, T(math.Inf(1)), "height"}} {
		_, err := RectangularHydraulicDiameter(c.w, c.h)
		require(t, !(!replayError("InvalidInput:"+c.name, err)), err)
	}
	large := T(math.MaxFloat32)
	if !is32[T]() {
		v := math.MaxFloat64
		large = T(v)
	}
	_, err := RectangularHydraulicDiameter(large, large)
	require(t, !(!errors.Is(err, ErrNoValue)), err)
}
