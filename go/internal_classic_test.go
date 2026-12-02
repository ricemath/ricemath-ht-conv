package htconv

import (
	"errors"
	"math"
	"testing"
)

func replayClassic[T Float](t *testing.T) {
	t.Helper()
	replayConvection(t, []convectionCase[T]{
		{"sieder_tate_turbulent_nusselt", SiederTateTurbulentNusselt[T], [4]int{120, 12, 72, 108}},
		{"colburn_nusselt", func(r, p, _ T) (Estimate[T], error) { return ColburnNusselt(r, p) }, [4]int{56, 8, 32, 48}},
		{"petukhov_nusselt", PetukhovNusselt[T], [4]int{208, 40, 108, 0}},
	})
	replayLiquidMetal[T](t)
}

func TestColburnNusseltReplay(t *testing.T) { replayClassic[float64](t); replayClassic[float32](t) }

func replayLiquidMetal[T Float](t *testing.T) {
	t.Helper()
	path, raw := replayFixture[T]("../tests/data/liquid_metal")
	rows := append([][]string{raw.Columns}, raw.Rows...)
	for _, r := range rows {
		e, err := callLiquidMetal(r[0], T(num(r[2])))
		if r[5] != "-" {
			require(t, !(!replayError(r[5], err)), r, err)
			continue
		}
		require(t, !(err != nil), r, err)
		requireNear(t, float64(e.Value), num(r[3]), 16*float64(epsilon[T]()))
		flag := r[4]
		if flag == "in" {
			flag = ""
		}
		require(t, !(e.OutOfRange != flag), r, e)
	}
	require(t, !(len(rows) != 48), path, len(rows))
	t.Logf("%s: replayed %d rows", path, len(rows))
}

func callLiquidMetal[T Float](name string, pe T) (Estimate[T], error) {
	return map[string]func(T) (Estimate[T], error){
		"seban_shimazaki_nusselt": SebanShimazakiNusselt[T],
		"skupinski_nusselt":       SkupinskiNusselt[T],
		"lyon_nusselt":            LyonNusselt[T],
	}[name](pe)
}

func TestPetukhovNusseltAndColburnNusseltProperties(t *testing.T) {
	c, ce := ColburnNusselt(1e5, 5.0)
	s, se := SiederTateTurbulentNusselt(1e5, 5.0, 1.0)
	two, te := SiederTateTurbulentNusselt(1e5, 5.0, 2.0)
	p, pe := PetukhovNusselt(1e5, 1.0, 0.02)
	require(t, !(ce != nil || se != nil || te != nil || pe != nil), ce, se, te, pe)
	requireNear(t, c.Value/s.Value, 0.023/0.027, 1e-12)
	requireNear(t, two.Value/s.Value, math.Pow(2, 0.14), 1e-12)
	requireNear(t, p.Value, 0.02/8*1e5/1.07, 1e-12)
	_, err := PetukhovNusselt(1e5, 7.0, 0.0)
	require(t, !(!replayError("InvalidInput:fd", err)), err)

}

func TestLyonNusseltSebanShimazakiNusseltProperties(t *testing.T) {
	for i, name := range []string{"seban_shimazaki_nusselt", "skupinski_nusselt", "lyon_nusselt"} {
		constant := []float64{5, 4.82, 7}[i]
		a, ae := callLiquidMetal(name, 0.0)
		b, be := callLiquidMetal(name, float32(0))
		require(t, !(ae != nil || be != nil || a.Value != constant || b.Value != float32(constant)), a, b, ae, be)

	}
	for _, pe := range []float64{100, 1000, 5000, 1e4} {
		l, le := LyonNusselt(pe)
		s, se := SkupinskiNusselt(pe)
		require(t, !(le != nil || se != nil || l.Value <= s.Value), l, s, le, se)
	}
	_, err := PetukhovNusselt(1e5, 1e-12, 8.0)
	require(t, !(!errors.Is(err, ErrNoValue)), err)
}
