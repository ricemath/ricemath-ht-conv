package htconv

import "math"

var errLength = &InvalidInputError{Name: "values", Reason: "length must match the inputs of the function"}

// callUncertain runs one plain call and propagates the uncertainty of its inputs.
// grad returns the full gradient of the output at the nominal point, in input order.
func callUncertain[T Float](
	names []string, vals, sds []T, corr [][]T, strict bool,
	est func() (Estimate[T], error),
	plain func([]float64) (Estimate[float64], error),
	grad func(x []float64) []float64,
) (Uncertain[T], error) {
	if len(vals) != len(names) || len(sds) != len(names) {
		return Uncertain[T]{}, errLength
	}
	e, err := est()
	if err != nil {
		return Uncertain[T]{}, err
	}
	out, err := Propagate([]Estimate[T]{e}, names, vals, sds, corr, strict, plain,
		func(x []float64, _ [][]float64) ([]Analysis, error) { return []Analysis{Single(grad(x))}, nil })
	if err != nil {
		return Uncertain[T]{}, err
	}
	return out[0], nil
}

func toEst[T Float](v T, err error) (Estimate[T], error) { return Estimate[T]{Value: v}, err }

// plateCall propagates a two-input (re, pr) correlation of the form
// value = f(re, pr). The gradient is reExp*value/re and prExp(pr)*value/pr.
func plateCall[T Float](f func(re, pr T) (Estimate[T], error), f64 func(re, pr float64) (Estimate[float64], error), v, s []T, c [][]T, reExp float64, prExp func(pr float64) float64) (Uncertain[T], error) {
	if len(v) != 2 {
		return Uncertain[T]{}, errLength
	}
	return callUncertain([]string{"re", "pr"}, v, s, c, true,
		func() (Estimate[T], error) { return f(v[0], v[1]) },
		func(x []float64) (Estimate[float64], error) { return f64(x[0], x[1]) },
		func(x []float64) []float64 {
			e, err := f64(x[0], x[1])
			if err != nil {
				return []float64{0, 0}
			}
			nu := float64(e.Value)
			return []float64{reExp * nu / x[0], prExp(x[1]) * nu / x[1]}
		})
}

func third(float64) float64 { return 1.0 / 3 }

// churchillExp is d ln(value) / d ln(pr) for a factor (1+w^2)^(-1/4) with
// w^2 = (0.0468/pr)^(2/3) (sign -1) or (pr/0.0207)^(2/3) (sign +1).
func churchillExp(base, sign float64) func(float64) float64 {
	return func(pr float64) float64 {
		w2 := math.Pow(pr/0.0207, 2.0/3.0)
		if sign < 0 {
			w2 = math.Pow(0.0468/pr, 2.0/3.0)
		}
		return base - 0.25*sign*(2.0/3.0)*w2/(1+w2)
	}
}

// numCall propagates the uncertainty of a function by its numerical gradient: the
// slope of the plain float64 calculation with respect to each input, by a
// Romberg-extrapolated central difference on a relative step. A slope that the
// plain call cannot evaluate (an error at both sides) is NaN, so the output is
// unavailable when that input has a standard deviation.
func numCall[T Float](
	names []string, vals, sds []T, corr [][]T,
	est func() (Estimate[T], error),
	plain func([]float64) (Estimate[float64], error),
) (Uncertain[T], error) {
	return callUncertain(names, vals, sds, corr, true, est, plain,
		func(x []float64) []float64 { return numGrad(x, plain) })
}

func numGrad(x []float64, plain func([]float64) (Estimate[float64], error)) []float64 {
	g := make([]float64, len(x))
	y := append([]float64(nil), x...)
	at := func(i int, v float64) (float64, bool) {
		y[i] = v
		e, err := plain(y)
		y[i] = x[i]
		return float64(e.Value), err == nil && !math.IsNaN(float64(e.Value))
	}
	for i := range x {
		h0 := 1e-2 * math.Abs(x[i])
		if h0 == 0 {
			h0 = 1e-4
		}
		g[i] = romberg(x[i], h0, func(v float64) (float64, bool) { return at(i, v) })
	}
	return g
}

// romberg estimates the derivative at x from a table of central differences with
// the step halved four times; at a domain edge it uses one-sided differences.
func romberg(x, h float64, f func(float64) (float64, bool)) float64 {
	for _, side := range []float64{0, 1, -1} {
		var t [5][5]float64
		ok := true
		step := h
		for k := 0; k < 5 && ok; k++ {
			var a, b float64
			var oka, okb bool
			if side == 0 {
				a, oka = f(x + step)
				b, okb = f(x - step)
				t[k][0] = (a - b) / (2 * step)
			} else {
				a, oka = f(x + side*step)
				b, okb = f(x + side*step/2)
				t[k][0] = side * (-3*f0(f, x) + 4*b - a) / step
				if _, ok0 := f(x); !ok0 {
					okb = false
				}
			}
			ok = oka && okb
			step /= 2
		}
		if !ok {
			continue
		}
		for j := 1; j < 5; j++ {
			p := math.Pow(4, float64(j))
			for k := j; k < 5; k++ {
				t[k][j] = (p*t[k][j-1] - t[k-1][j-1]) / (p - 1)
			}
		}
		return t[4][4]
	}
	return math.NaN()
}

func f0(f func(float64) (float64, bool), x float64) float64 { v, _ := f(x); return v }
