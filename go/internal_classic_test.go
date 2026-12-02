package htconv

import (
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
