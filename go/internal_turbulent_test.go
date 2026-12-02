package htconv

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func successful[T Float](t *testing.T) func(Estimate[T], error) Estimate[T] {
	return func(e Estimate[T], err error) Estimate[T] {
		t.Helper()
		require(t, err == nil, err)
		return e
	}
}

func replayTurbulent[T Float](t *testing.T) {
	d := replay(t, "dittus_boelter_nusselt", func(v string, a []T) (Estimate[T], error) {
		h := HeatFlowToFluid
		if v == "from_fluid" {
			h = HeatFlowFromFluid
		}
		return DittusBoelterNusselt(a[0], a[1], h)
	})
	g, p := replay3(t, "gnielinski_nusselt", GnielinskiNusselt[T]), replay1(t, "petukhov_friction_factor", PetukhovFrictionFactor[T])
	require(t, d.rows+g.rows+p.rows == 818 && d.errorRows+g.errorRows+p.errorRows == 174, d, g, p)
	path, table := replayFixture[T]("../tests/data/rough_friction")
	for _, r := range table.Rows {
		if i := table.Col("error"); r[i] != "-" && r[i] != "NoValue" {
			r[i] = "InvalidInput:" + r[i]
		}
		if i := table.Col("range"); r[i] == "-" {
			r[i] = "in"
		}
	}
	total := 0
	for name, f := range map[string]func(T, T) (Estimate[T], error){"colebrook_friction_factor": ColebrookFrictionFactor[T], "haaland_friction_factor": HaalandFrictionFactor[T], "swamee_jain_friction_factor": SwameeJainFrictionFactor[T]} {
		r, failures := replayTable(table, name, func(_ string, a []T) (Estimate[T], error) { return f(a[0], a[1]) }, 1e-6)
		require(t, len(failures) == 0, strings.Join(failures, "\n"))
		total += r.rows
		t.Logf("%s %s: %+v", path, name, r)
	}
	require(t, total == 201, total)
}

// Given both precisions, when fixtures replay, then values, errors and range flags match.
func TestDittusBoelterNusseltGnielinskiNusseltColebrookFrictionFactorHaalandFrictionFactorReplay(t *testing.T) {
	replayTurbulent[float64](t)
	replayTurbulent[float32](t)
}

func TestDittusBoelterNusseltGnielinskiNusseltProperties(t *testing.T) {
	for _, pr := range []float64{0.7, 2, 7, 50} {
		checkRatio(t, func(r, p float64) (Estimate[float64], error) { return DittusBoelterNusselt(r, p, HeatFlowToFluid) }, func(r, p float64) (Estimate[float64], error) { return DittusBoelterNusselt(r, p, HeatFlowFromFluid) }, [2]float64{3e4, pr}, [2]float64{3e4, pr}, math.Pow(pr, 0.1), 8*0x1p-52)
	}
	for _, a := range [][2]float64{{4000, 0.04}, {1e5, 0.018}, {2e6, 0.01}} {
		requireNear(t, successful[float64](t)(GnielinskiNusselt(a[0], 1, a[1])).Value, a[1]/8*(a[0]-1000), 4*0x1p-52)
	}
	for _, a := range [][2]float64{{math.NaN(), 0.7}, {-1, math.NaN()}, {1e4, 0}, {1e4, math.Inf(1)}} {
		_, err := DittusBoelterNusselt(a[0], a[1], HeatFlowFromFluid)
		name := "pr"
		if !isFinite(a[0]) || a[0] <= 0 {
			name = "re"
		}
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == name, err)
	}
}

func TestColebrookFrictionFactorSmoothLimitApproximationsAndHeatTransfer(t *testing.T) {
	value := successful[float64](t)
	for _, re := range []float64{1e4, 1e5, 1e6} {
		requireNear(t, value(ColebrookFrictionFactor(re, 0)).Value, value(PetukhovFrictionFactor(re)).Value, 0.05)
		previous := 0.0
		for _, rr := range []float64{0, 1e-6, 1e-4, 0.01, 0.05} {
			fd := value(ColebrookFrictionFactor(re, rr))
			nu := value(GnielinskiNusselt(re, 7, fd.Value))
			require(t, nu.Value > previous, nu, previous)
			previous = nu.Value
			for _, f := range []func(float64, float64) (Estimate[float64], error){HaalandFrictionFactor[float64], SwameeJainFrictionFactor[float64]} {
				requireNear(t, value(f(re, rr)).Value, fd.Value, 0.03)
			}
		}
	}
}
