package htconv

import (
	"errors"
	"math"
	"testing"
)

func replayClassic[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		name                   string
		f                      func(string, []T) (Estimate[T], error)
		rows, errors, flags, x int
	}{
		{"sieder_tate_turbulent_nusselt", func(_ string, a []T) (Estimate[T], error) { return SiederTateTurbulentNusselt(a[0], a[1], a[2]) }, 120, 12, 72, 108},
		{"colburn_nusselt", func(_ string, a []T) (Estimate[T], error) { return ColburnNusselt(a[0], a[1]) }, 56, 8, 32, 48},
		{"petukhov_nusselt", func(_ string, a []T) (Estimate[T], error) { return PetukhovNusselt(a[0], a[1], a[2]) }, 208, 40, 108, 0},
	} {
		r := replay(t, c.name, c.f)
		if r.rows != c.rows || r.errorRows != c.errors || r.flaggedRows != c.flags || r.xRows != c.x {
			t.Fatal(c.name, r)
		}
	}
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
			if !replayError(r[5], err) {
				t.Fatal(r, err)
			}
			continue
		}
		if err != nil {
			t.Fatal(r, err)
		}
		requireNear(t, float64(e.Value), num(r[3]), 16*float64(epsilon[T]()))
		flag := r[4]
		if flag == "in" {
			flag = ""
		}
		if e.OutOfRange != flag {
			t.Fatal(r, e)
		}
	}
	if len(rows) != 48 {
		t.Fatal(path, len(rows))
	}
	t.Logf("%s: replayed %d rows", path, len(rows))
}

func callLiquidMetal[T Float](name string, pe T) (Estimate[T], error) {
	switch name {
	case "seban_shimazaki_nusselt":
		return SebanShimazakiNusselt(pe)
	case "skupinski_nusselt":
		return SkupinskiNusselt(pe)
	case "lyon_nusselt":
		return LyonNusselt(pe)
	}
	panic(name)
}

func TestPetukhovNusseltAndColburnNusseltProperties(t *testing.T) {
	c, ce := ColburnNusselt(1e5, 5.0)
	s, se := SiederTateTurbulentNusselt(1e5, 5.0, 1.0)
	two, te := SiederTateTurbulentNusselt(1e5, 5.0, 2.0)
	p, pe := PetukhovNusselt(1e5, 1.0, 0.02)
	if ce != nil || se != nil || te != nil || pe != nil {
		t.Fatal(ce, se, te, pe)
	}
	requireNear(t, c.Value/s.Value, 0.023/0.027, 1e-12)
	requireNear(t, two.Value/s.Value, math.Pow(2, 0.14), 1e-12)
	requireNear(t, p.Value, 0.02/8*1e5/1.07, 1e-12)
	_, err := PetukhovNusselt(1e5, 7.0, 0.0)
	if !replayError("InvalidInput:fd", err) {
		t.Fatal(err)
	}
	for _, a := range [][2]float32{{1e4, 0.7}, {1e5, 5}, {2e5, 50}} {
		for _, pair := range []struct {
			f32 func(float32, float32) (Estimate[float32], error)
			f64 func(float64, float64) (Estimate[float64], error)
		}{
			{ColburnNusselt[float32], ColburnNusselt[float64]},
			{func(r, p float32) (Estimate[float32], error) { return SiederTateTurbulentNusselt(r, p, float32(1.5)) }, func(r, p float64) (Estimate[float64], error) { return SiederTateTurbulentNusselt(r, p, 1.5) }},
			{func(r, p float32) (Estimate[float32], error) { return PetukhovNusselt(r, p, float32(0.02)) }, func(r, p float64) (Estimate[float64], error) { return PetukhovNusselt(r, p, float64(float32(0.02))) }},
		} {
			s, se := pair.f32(a[0], a[1])
			d, de := pair.f64(float64(a[0]), float64(a[1]))
			if se != nil || de != nil {
				t.Fatal(se, de)
			}
			requireNear(t, float64(s.Value), d.Value, 32*0x1p-23)
		}
	}
}

func TestLyonNusseltSebanShimazakiNusseltProperties(t *testing.T) {
	for i, name := range []string{"seban_shimazaki_nusselt", "skupinski_nusselt", "lyon_nusselt"} {
		constant := []float64{5, 4.82, 7}[i]
		a, ae := callLiquidMetal(name, 0.0)
		b, be := callLiquidMetal(name, float32(0))
		if ae != nil || be != nil || a.Value != constant || b.Value != float32(constant) {
			t.Fatal(a, b, ae, be)
		}
		for _, pe := range []float32{100, 1000, 9999.5} {
			s, se := callLiquidMetal(name, pe)
			d, de := callLiquidMetal(name, float64(pe))
			if se != nil || de != nil {
				t.Fatal(se, de)
			}
			requireNear(t, float64(s.Value), d.Value, 1e-5)
		}
	}
	for _, pe := range []float64{100, 1000, 5000, 1e4} {
		l, le := LyonNusselt(pe)
		s, se := SkupinskiNusselt(pe)
		if le != nil || se != nil || l.Value <= s.Value {
			t.Fatal(l, s, le, se)
		}
	}
	_, err := PetukhovNusselt(1e5, 1e-12, 8.0)
	if !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}
