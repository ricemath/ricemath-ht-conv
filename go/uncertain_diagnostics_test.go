package htconv

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// Given an in-scope function with an invalid or out-of-range nominal input, when U and Propagate run,
// then the plain-call error is kept (errors.As), and a near-limit interval gives a warning with nil err.
func diagM(v, s float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: s} }

func TestUncertainDiagnosticsInvalidInput(t *testing.T) {
	m := diagM
	// Invalid nominal input: the same InvalidInputError as the plain call, naming the same input.
	_, plainErr := ZukauskasCylinderNusselt(-1.0, 1.0, 1.0)
	_, uErr := ZukauskasCylinderNusseltU(m(-1, 0.1), m(1, 0.1), m(1, 0.1))
	var in, pin *InvalidInputError
	if !errors.As(uErr, &in) || !errors.As(plainErr, &pin) || in.Name != "re" || *in != *pin || uErr.Error() != plainErr.Error() {
		t.Fatalf("invalid input: plain %v, U %v", plainErr, uErr)
	}
	_, pErr := ZukauskasCylinderNusseltPropagate([]float64{-1, 1, 1}, []float64{0.1, 0.1, 0.1}, nil)
	if !errors.As(pErr, &in) || in.Name != "re" {
		t.Fatalf("propagate invalid input: %v", pErr)
	}
}

func TestUncertainDiagnosticsStdDevAndCorrelation(t *testing.T) {
	m := diagM
	var in *InvalidInputError
	// Bad std_dev names the input in the wrong-valued position.
	_, err := ZukauskasCylinderNusseltU(m(100, 1), m(1, math.NaN()), m(1, 0))
	var bs *BadStdDevError
	if !errors.As(err, &bs) || bs.Input != "pr" {
		t.Fatalf("bad std_dev: %v", err)
	}

	// Wrong length and bad correlation matrix.
	if _, err = ZukauskasCylinderNusseltPropagate([]float64{100, 1}, []float64{1, 1}, nil); !errors.As(err, &in) {
		t.Fatalf("length: %v", err)
	}
	var bc *BadCorrelationError
	if _, err = ZukauskasCylinderNusseltPropagate([]float64{100, 1, 1}, []float64{1, 1, 1}, [][]float64{{1, 0}, {0, 1}}); !errors.As(err, &bc) {
		t.Fatalf("correlation: %v", err)
	}
}

func TestUncertainDiagnosticsWarningsAndRange(t *testing.T) {
	m := diagM
	// A +/- 2 sd interval that leaves the Re range [1, 1e6]: warning on re, nil err, nominal bits unchanged.
	plain, perr := ZukauskasCylinderNusselt(1.05, 1.0, 1.0)
	if perr != nil {
		t.Fatal(perr)
	}
	u, err := ZukauskasCylinderNusseltU(m(1.05, 0.05), m(1, 0), m(1, 0))
	if err != nil || u.Warning == nil || u.Warning.Kind != WarningNearLimit || u.Warning.Input != "re" || !strings.Contains(u.String(), "near_limit: re") {
		t.Fatalf("warning: %v %v", u, err)
	}
	if math.Float64bits(u.Value) != math.Float64bits(plain.Value) || !(u.StdDev > 0) {
		t.Fatalf("nominal bits or std_dev: %v vs %v", u, plain)
	}
	// Inputs well inside the range give no warning.
	if u, err = ZukauskasCylinderNusseltU(m(1000, 1), m(1, 0), m(1, 0)); err != nil || u.Warning != nil {
		t.Fatalf("unexpected warning: %v %v", u, err)
	}

	// A nominal range violation keeps the plain call's classification.
	if _, err = ChurchillBernsteinCylinderNusseltU(m(0.01, 0), m(1, 0)); err != nil {
		var oor *OutOfRangeError
		if !errors.As(err, &oor) {
			t.Fatalf("range error type: %v", err)
		}
	}
}
