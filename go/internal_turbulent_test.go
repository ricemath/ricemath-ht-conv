package htconv

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func replayTurbulent[T Float](t *testing.T) {
	t.Helper()
	d := replay(t, "dittus_boelter_nusselt", func(v string, a []T) (Estimate[T], error) {
		h := HeatFlowToFluid
		if v == "from_fluid" {
			h = HeatFlowFromFluid
		}
		return DittusBoelterNusselt(a[0], a[1], h)
	})
	g := replay3(t, "gnielinski_nusselt", GnielinskiNusselt[T])
	p := replay1(t, "petukhov_friction_factor", PetukhovFrictionFactor[T])
	require(t, [4]int{d.rows, d.errorRows, d.flaggedRows, d.xRows} == [4]int{208, 8, 116, 200}, d)
	require(t, [4]int{g.rows, g.errorRows, g.flaggedRows, g.xRows} == [4]int{588, 158, 280, 430}, g)
	require(t, [4]int{p.rows, p.errorRows, p.flaggedRows, p.xRows} == [4]int{22, 8, 9, 0}, p)
	path, table := replayFixture[T]("../tests/data/rough_friction")
	total := 0
	for name, f := range map[string]func(T, T) (Estimate[T], error){
		"colebrook_friction_factor": ColebrookFrictionFactor[T], "haaland_friction_factor": HaalandFrictionFactor[T], "swamee_jain_friction_factor": SwameeJainFrictionFactor[T],
	} {
		for _, row := range table.Rows {
			if row[table.Col("function")] != name {
				continue
			}
			i := table.Col("error")
			if row[i] != "-" && row[i] != "NoValue" {
				row[i] = "InvalidInput:" + row[i]
			}
			i = table.Col("range")
			if row[i] == "-" {
				row[i] = "in"
			}
		}
		r, failures := replayTable(table, name, func(_ string, a []T) (Estimate[T], error) { return f(a[0], a[1]) }, 1e-6)
		require(t, len(failures) == 0, strings.Join(failures, "\n"))
		require(t, r.xRows > 0, r)
		total += r.rows
		t.Logf("%s %s: %+v", path, name, r)
	}
	require(t, total == 201, total)
}

// Given both fixture precisions, when turbulent correlations run, then all values, errors and flags agree.
func TestDittusBoelterNusseltGnielinskiNusseltColebrookFrictionFactorHaalandFrictionFactorReplay(t *testing.T) {
	replayTurbulent[float64](t)
	replayTurbulent[float32](t)
}

func TestDittusBoelterNusseltHeatFlowAndGnielinskiNusseltProperties(t *testing.T) {
	for _, pr := range []float64{0.7, 2, 7, 50} {
		up, err := DittusBoelterNusselt(3e4, pr, HeatFlowToFluid)
		require(t, err == nil, err)
		down, err := DittusBoelterNusselt(3e4, pr, HeatFlowFromFluid)
		require(t, err == nil, err)
		requireNear(t, up.Value/down.Value, math.Pow(pr, 0.1), 8*0x1p-52)
	}
	for _, a := range [][2]float64{{4000, 0.04}, {1e5, 0.018}, {2e6, 0.01}} {
		e, err := GnielinskiNusselt(a[0], 1, a[1])
		require(t, err == nil, err)
		requireNear(t, e.Value, a[1]/8*(a[0]-1000), 4*0x1p-52)
	}
	for _, re := range []float64{2e4, 1e5} {
		for _, pr := range []float64{0.7, 3} {
			f, err := PetukhovFrictionFactor(re)
			require(t, err == nil, err)
			g, err := GnielinskiNusselt(re, pr, f.Value)
			require(t, err == nil, err)
			d, err := DittusBoelterNusselt(re, pr, HeatFlowToFluid)
			require(t, err == nil, err)
			require(t, math.Abs(g.Value/d.Value-1) < 0.15, g, d)
		}
	}
}

func TestDittusBoelterNusseltErrorsAndRanges(t *testing.T) {
	for _, a := range [][2]float64{{math.NaN(), 0.7}, {-1, math.NaN()}, {1e4, 0}, {1e4, math.Inf(1)}} {
		_, err := DittusBoelterNusselt(a[0], a[1], HeatFlowFromFluid)
		name := "pr"
		if !isFinite(a[0]) || a[0] <= 0 {
			name = "re"
		}
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == name, err)
	}
	for _, a := range []struct {
		re, pr float64
		flag   string
	}{{1e4, 0.6, ""}, {1e4, 160, ""}, {9999, 0.6, "re"}, {9999, 0.5, "re"}, {1e4, 161, "pr"}} {
		e, err := DittusBoelterNusselt(a.re, a.pr, HeatFlowToFluid)
		require(t, err == nil && e.OutOfRange == a.flag, e, err)
	}
	for _, a := range [][3]float64{{1000, 1, 0.03}, {1e4, 0.001, 4}} {
		_, err := GnielinskiNusselt(a[0], a[1], a[2])
		require(t, errors.Is(err, ErrNoValue), err)
	}
	for _, a := range []struct {
		re, pr, fd float64
		name       string
	}{{-1, math.NaN(), 0, "re"}, {1e4, math.Inf(1), 0, "pr"}, {1e4, 0.7, -0.03, "fd"}} {
		_, err := GnielinskiNusselt(a.re, a.pr, a.fd)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == a.name, err)
	}
	_, err := PetukhovFrictionFactor(7.0)
	require(t, errors.Is(err, ErrNoValue), err)
	e, err := PetukhovFrictionFactor(2999.0)
	require(t, err == nil, err)
	_, err = e.Checked()
	var outside *OutOfRangeError
	require(t, errors.As(err, &outside) && outside.Name == "re", err)
	for _, a := range []struct {
		re, pr, fd float64
		flag       string
	}{{2000, 0.7, 0.05, "re"}, {1e4, 0.1, 0.03, "pr"}, {5e6, 2000, 0.008, ""}} {
		e, err := GnielinskiNusselt(a.re, a.pr, a.fd)
		require(t, err == nil && e.OutOfRange == a.flag, e, err)
	}
	f, err := PetukhovFrictionFactor(float32(5e6))
	require(t, err == nil && f.InRange(), f, err)
}

func TestColebrookFrictionFactorSmoothLimitApproximationsAndHeatTransfer(t *testing.T) {
	_, err := ColebrookFrictionFactor(1e5, 4.0)
	require(t, errors.Is(err, ErrNoValue), err)
	_, err = HaalandFrictionFactor(6.9, 0.0)
	require(t, errors.Is(err, ErrNoValue), err)
	_, err = SwameeJainFrictionFactor(math.MaxFloat64, 3.7)
	require(t, errors.Is(err, ErrNoValue), err)
	for _, re := range []float64{1e4, 1e5, 1e6} {
		smooth, err := ColebrookFrictionFactor(re, 0)
		require(t, err == nil, err)
		petukhov, err := PetukhovFrictionFactor(re)
		require(t, err == nil, err)
		require(t, math.Abs(smooth.Value/petukhov.Value-1) < 0.05, smooth, petukhov)
		previous := 0.0
		for _, rr := range []float64{0, 1e-6, 1e-4, 0.01, 0.05} {
			fd, err := ColebrookFrictionFactor(re, rr)
			require(t, err == nil, err)
			nu, err := GnielinskiNusselt(re, 7, fd.Value)
			require(t, err == nil, err)
			require(t, nu.Value > previous, nu, previous)
			previous = nu.Value
			for _, f := range []func(float64, float64) (Estimate[float64], error){HaalandFrictionFactor[float64], SwameeJainFrictionFactor[float64]} {
				approx, err := f(re, rr)
				require(t, err == nil, err)
				require(t, math.Abs(approx.Value/fd.Value-1) < 0.03, approx, fd)
			}
		}
	}
}

func TestDittusBoelterNusseltF32AgreesWithF64(t *testing.T) {
	for _, re := range []float32{5e3, 3e4, 1e6} {
		for _, pr := range []float32{0.7, 5, 100} {
			r, p := float64(re), float64(pr)
			f, err := PetukhovFrictionFactor(re)
			require(t, err == nil, err)
			f64, err := PetukhovFrictionFactor(r)
			require(t, err == nil, err)
			requireNear(t, float64(f.Value), f64.Value, 32*0x1p-23)
			d, err := DittusBoelterNusselt(re, pr, HeatFlowFromFluid)
			require(t, err == nil, err)
			d64, err := DittusBoelterNusselt(r, p, HeatFlowFromFluid)
			require(t, err == nil, err)
			requireNear(t, float64(d.Value), d64.Value, 32*0x1p-23)
			g, err := GnielinskiNusselt(re, pr, f.Value)
			require(t, err == nil, err)
			g64, err := GnielinskiNusselt(r, p, float64(f.Value))
			require(t, err == nil, err)
			requireNear(t, float64(g.Value), g64.Value, 32*0x1p-23)
		}
	}
}
