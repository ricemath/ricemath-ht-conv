package htconv

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func okPlain(x []float64) (Estimate[float64], error) {
	e := Estimate[float64]{Value: 1}
	if x[0] > 10 {
		e.OutOfRange = "a"
	}
	return e, nil
}

func run(t *testing.T, vals, sds []float64, corr [][]float64, ans []Analysis) ([]Uncertain[float64], error) {
	t.Helper()
	names := []string{"a", "b"}[:len(vals)]
	ests := make([]Estimate[float64], len(ans))
	for i := range ests {
		ests[i] = Estimate[float64]{Value: 1}
	}
	return Propagate(ests, names, vals, sds, corr, false, okPlain,
		func([]float64, [][]float64) ([]Analysis, error) { return ans, nil })
}

// Given measured inputs and a gradient, when variance is calculated, then it matches the double sum.
func TestUncertainCorrelatedAndExact(t *testing.T) {
	g, u := []float64{2, -3}, []float64{0.5, 0.25}
	for _, r := range [][][]float64{nil, {{1, 0}, {0, 1}}, {{1, 0.6}, {0.6, 1}}} {
		want := 0.0
		for i := 0; i < 2; i++ {
			for j := 0; j < 2; j++ {
				c := 0.0
				switch {
				case r == nil && i == j:
					c = 1
				case r != nil:
					c = r[i][j]
				}
				want += g[i] * g[j] * u[i] * u[j] * c
			}
		}
		out, err := run(t, []float64{1, 1}, u, r, []Analysis{Single(g)})
		if err != nil || math.Abs(out[0].StdDev-math.Sqrt(want)) > 1e-15 {
			t.Fatalf("got %v %v want %v", out, err, math.Sqrt(want))
		}
	}
	out, err := run(t, []float64{1, 1}, []float64{0, 0}, nil, []Analysis{Single(g)})
	if err != nil || out[0].StdDev != 0 || len(out[0].Gradient) != 2 {
		t.Fatalf("exact: %v %v", out, err)
	}
	if _, err := run(t, []float64{1, 1}, u, [][]float64{{1, 2}, {2, 1}}, []Analysis{Single(g)}); err == nil {
		t.Fatal("bad correlation accepted")
	}
}

// Given overflowing variance terms, when uncertainty is propagated, then a zero deviation contributes nothing and a negative correlation keeps its finite spread.
func TestUncertainOverflowDoesNotBecomeZero(t *testing.T) {
	out, err := run(t, []float64{1, 1}, []float64{0, 1}, nil, []Analysis{Single([]float64{1e200, 1})})
	if err != nil || out[0].StdDev != 1 {
		t.Fatalf("zero deviation case: %v %v", out, err)
	}
	out, err = run(t, []float64{1, 1}, []float64{1, 1}, [][]float64{{1, -0.5}, {-0.5, 1}}, []Analysis{Single([]float64{1e200, 1e200})})
	if err != nil || math.Abs(out[0].StdDev/1e200-1) > 1e-12 {
		t.Fatalf("negative correlation case: %v %v", out, err)
	}
	out, err = run(t, []float64{1, 1}, []float64{1, 1}, nil, []Analysis{Single([]float64{2, 3})})
	if err != nil || out[0].StdDev != math.Sqrt(13) {
		t.Fatalf("ordinary case: %v %v", out, err)
	}
}

// Given an overflowing slope paired with zero deviation, when propagation runs, then it contributes nothing.
func TestUncertainOverflowZeroDeviation(t *testing.T) {
	out, err := run(t, []float64{1, 1}, []float64{0, 1}, nil, []Analysis{Single([]float64{1e200, 1})})
	if err != nil || out[0].StdDev != 1 {
		t.Fatalf("zero deviation case: %v %v", out, err)
	}
}

// Given a bad std_dev, when validation runs, then errors.As finds it and the text names std_dev.
func TestUncertainInvalidStdDev(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1.0, s)
		var b *BadStdDevError
		if !errors.As(err, &b) || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("%v: %v", s, err)
		}
		_, err = run(t, []float64{1}, []float64{s}, nil, []Analysis{Single([]float64{1})})
		if !errors.As(err, &b) || b.Input != "a" {
			t.Fatalf("%v: %v", s, err)
		}
	}
	if m, err := NewMeasured(1.0, 0); err != nil || m != Exact(1.0) {
		t.Fatal("exact")
	}
}

// Given a +/- 2 sd interval that leaves the range, when the result returns, then err is nil and near_limit names the input.
func TestUncertainRangeWarning(t *testing.T) {
	out, err := run(t, []float64{9}, []float64{1}, nil, []Analysis{Single([]float64{1})})
	if err != nil || out[0].Err != nil || out[0].Warning == nil {
		t.Fatalf("%v %v", out, err)
	}
	if !strings.Contains(out[0].Warning.String(), "near_limit: a") || !strings.Contains(out[0].String(), "near_limit: a") {
		t.Fatal(out[0].String())
	}
	out, err = run(t, []float64{1}, []float64{1}, nil, []Analysis{Single([]float64{1})})
	if err != nil {
		t.Fatal(err)
	}
	if out[0].Warning != nil {
		t.Fatal("unexpected warning")
	}
}

// Given seams, when step s <= 0.01 u, then the winning gradient scales by (u+s)/u; exact input does not divide by zero.
func TestUncertainCornerGradientsAndThreshold(t *testing.T) {
	an := Combinations("a", []int{2, 2}, 0.001, func(c []int) []float64 {
		return []float64{float64(1 + c[0]), float64(1 + 2*c[1])}
	})
	if len(an.Grads) != 4 {
		t.Fatalf("combinations %d", len(an.Grads))
	}
	r := [][]float64{{1, 0.5}, {0.5, 1}}
	out, err := run(t, []float64{1, 1}, []float64{1, 1}, r, []Analysis{an})
	if err != nil {
		t.Fatal(err)
	}
	u := math.Sqrt(4 + 9 + 2*0.5*6)
	if math.Abs(out[0].StdDev-(u+0.001)) > 1e-12 || math.Abs(out[0].Gradient[0]-2*(u+0.001)/u) > 1e-12 || out[0].Warning == nil || out[0].Warning.Input != "a" {
		t.Fatalf("%v", out[0])
	}
	out, err = run(t, []float64{1, 1}, []float64{0, 0}, nil, []Analysis{an})
	if err != nil || out[0].StdDev != 0 || out[0].Warning != nil || math.IsNaN(out[0].Gradient[0]) {
		t.Fatalf("exact %v %v", out, err)
	}
}

// Given a nearby seam with s > 0.01 u, when outputs are calculated, then the affected output is NaN with Err.
func TestUncertainJumpAvailability(t *testing.T) {
	jump := Analysis{Grads: [][]float64{{1}, {2}}, Step: 1, Seam: "a"}
	ok := Single([]float64{1})
	out, err := run(t, []float64{1}, []float64{1}, nil, []Analysis{jump, ok})
	var un *UnavailableError
	if err != nil || !math.IsNaN(out[0].StdDev) || !errors.As(out[0].Err, &un) || out[1].Err != nil || out[1].StdDev != 1 {
		t.Fatalf("%v %v", out, err)
	}
	_, err = run(t, []float64{1}, []float64{1}, nil, []Analysis{jump})
	if !errors.As(err, &un) {
		t.Fatalf("no error when no output remains: %v", err)
	}
	inf := Single([]float64{math.Inf(1)})
	if _, err = run(t, []float64{1}, []float64{1}, nil, []Analysis{inf}); !errors.As(err, &un) {
		t.Fatal("infinite slope")
	}
}
