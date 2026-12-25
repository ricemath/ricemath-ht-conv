package htconv

import (
	"errors"
	"math"
	"testing"
)

type plateCase struct {
	name   string
	plain  func(x []float64) (float64, error)
	u      func(x, s []float64) (Uncertain[float64], error)
	p      func(x, s []float64, c [][]float64) (Uncertain[float64], error)
	x      []float64
	badArg []float64
}

func uncertainPlateCases() []plateCase {
	two := func(name string, f func(re, pr float64) (Estimate[float64], error),
		u func(re, pr Measured[float64]) (Uncertain[float64], error),
		p func(v, s []float64, c [][]float64) (Uncertain[float64], error), x []float64,
	) plateCase {
		return plateCase{
			name,
			func(x []float64) (float64, error) { e, err := f(x[0], x[1]); return e.Value, err },
			func(x, s []float64) (Uncertain[float64], error) {
				return u(Measured[float64]{x[0], s[0]}, Measured[float64]{x[1], s[1]})
			}, p, x,
			[]float64{-1, 1},
		}
	}
	one := func(name string, f func(float64) (float64, error),
		u func(Measured[float64]) (Uncertain[float64], error),
		p func(v, s []float64, c [][]float64) (Uncertain[float64], error), x []float64,
	) plateCase {
		return plateCase{
			name, func(x []float64) (float64, error) { return f(x[0]) },
			func(x, s []float64) (Uncertain[float64], error) { return u(Measured[float64]{x[0], s[0]}) }, p, x,
			[]float64{1.5},
		}
	}
	return []plateCase{
		two("laminar local", FlatPlateLaminarLocalNusselt[float64], FlatPlateLaminarLocalNusseltU[float64], FlatPlateLaminarLocalNusseltPropagate[float64], []float64{1e4, 0.9}),
		two("laminar average", FlatPlateLaminarAverageNusselt[float64], FlatPlateLaminarAverageNusseltU[float64], FlatPlateLaminarAverageNusseltPropagate[float64], []float64{1e4, 0.9}),
		two("turbulent local", FlatPlateTurbulentLocalNusselt[float64], FlatPlateTurbulentLocalNusseltU[float64], FlatPlateTurbulentLocalNusseltPropagate[float64], []float64{1e7, 3}),
		two("laminar flux", FlatPlateLaminarHeatFluxLocalNusselt[float64], FlatPlateLaminarHeatFluxLocalNusseltU[float64], FlatPlateLaminarHeatFluxLocalNusseltPropagate[float64], []float64{1e4, 0.9}),
		two("turbulent flux", FlatPlateTurbulentHeatFluxLocalNusselt[float64], FlatPlateTurbulentHeatFluxLocalNusseltU[float64], FlatPlateTurbulentHeatFluxLocalNusseltPropagate[float64], []float64{1e7, 3}),
		two("churchill ozoe", ChurchillOzoeFlatPlateLocalNusselt[float64], ChurchillOzoeFlatPlateLocalNusseltU[float64], ChurchillOzoeFlatPlateLocalNusseltPropagate[float64], []float64{1e4, 0.02}),
		two("churchill ozoe flux", ChurchillOzoeHeatFluxLocalNusselt[float64], ChurchillOzoeHeatFluxLocalNusseltU[float64], ChurchillOzoeHeatFluxLocalNusseltPropagate[float64], []float64{1e4, 0.02}),
		{
			"mixed",
			func(x []float64) (float64, error) {
				e, err := FlatPlateMixedAverageNusselt(x[0], x[1], x[2])
				return e.Value, err
			},
			func(x, s []float64) (Uncertain[float64], error) {
				return FlatPlateMixedAverageNusseltU(Measured[float64]{x[0], s[0]}, Measured[float64]{x[1], s[1]}, Measured[float64]{x[2], s[2]})
			}, FlatPlateMixedAverageNusseltPropagate[float64],
			[]float64{1e7, 3, 5e5},
			[]float64{1e7, -1, 5e5},
		},
		one("unheated laminar", UnheatedStartLaminarFactor[float64], UnheatedStartLaminarFactorU[float64], UnheatedStartLaminarFactorPropagate[float64], []float64{0.4}),
		one("unheated turbulent", UnheatedStartTurbulentFactor[float64], UnheatedStartTurbulentFactorU[float64], UnheatedStartTurbulentFactorPropagate[float64], []float64{0.4}),
	}
}

// Given each flat-plate function, when U and Propagate run, then the nominal bits match the plain call,
// exact inputs give zero std_dev, nil and identity correlation agree, and the gradient matches a central difference.
func TestUncertainPlateFunctions(t *testing.T) {
	for _, c := range uncertainPlateCases() {
		n := len(c.x)
		zero := make([]float64, n)
		sd := make([]float64, n)
		id := make([][]float64, n)
		for i := range sd {
			sd[i] = 0.01 * c.x[i]
			id[i] = make([]float64, n)
			id[i][i] = 1
		}
		want, err := c.plain(c.x)
		if err != nil {
			t.Fatal(c.name, err)
		}
		ex, err := c.u(c.x, zero)
		if err != nil || ex.StdDev != 0 || math.Float64bits(ex.Value) != math.Float64bits(want) {
			t.Fatalf("%s exact: %v %v", c.name, ex, err)
		}
		a, err1 := c.u(c.x, sd)
		b, err2 := c.p(c.x, sd, id)
		d, err3 := c.p(c.x, sd, nil)
		if err1 != nil || err2 != nil || err3 != nil || a.StdDev != b.StdDev || b.StdDev != d.StdDev || a.StdDev <= 0 {
			t.Fatalf("%s: %v %v %v", c.name, err1, err2, err3)
		}
		for i := range c.x {
			h := 1e-6 * c.x[i]
			hi, lo := append([]float64(nil), c.x...), append([]float64(nil), c.x...)
			hi[i] += h
			lo[i] -= h
			fh, herr := c.plain(hi)
			fl, lerr := c.plain(lo)
			if herr != nil || lerr != nil {
				t.Fatal(herr, lerr)
			}
			fd := (fh - fl) / (2 * h)
			if math.Abs(a.Gradient[i]-fd) > 1e-5*math.Abs(fd)+1e-12 {
				t.Errorf("%s gradient[%d] = %v, difference %v", c.name, i, a.Gradient[i], fd)
			}
		}
		// A plain-call error is kept, and a wrong slice length is an input error.
		_, err = c.u(c.badArg, sd)
		var in *InvalidInputError
		if !errors.As(err, &in) {
			t.Errorf("%s: want InvalidInputError, got %v", c.name, err)
		}
		if _, err = c.p(c.x[:n-1], sd[:n-1], nil); !errors.As(err, &in) {
			t.Errorf("%s: short slice: %v", c.name, err)
		}
	}
}

// Given a std_dev that is negative, when U runs, then a BadStdDevError names the input.
func TestUncertainPlateBadStdDev(t *testing.T) {
	_, err := FlatPlateLaminarLocalNusseltU(Measured[float64]{1e4, 1}, Measured[float64]{0.9, -1})
	var bs *BadStdDevError
	if !errors.As(err, &bs) || bs.Input != "pr" {
		t.Fatalf("got %v", err)
	}
}
