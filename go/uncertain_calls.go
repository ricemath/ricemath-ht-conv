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
			e, _ := f64(x[0], x[1])
			nu := float64(e.Value)
			return []float64{reExp * nu / x[0], prExp(x[1]) * nu / x[1]}
		})
}

func cst(c float64) func(float64) float64 { return func(float64) float64 { return c } }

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
