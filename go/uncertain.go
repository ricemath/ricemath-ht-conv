package htconv

import (
	"math"
	"strconv"
)

// Measured is a number with a standard deviation in the unit of Value.
type Measured[T Float] struct{ Value, StdDev T }

// BadStdDevError reports a negative, infinite or NaN std_dev.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input " + e.Input + " is negative, infinite or NaN"
}

// BadCorrelationError reports an invalid correlation matrix.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// UnavailableError reports an output with no valid uncertainty.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// NewMeasured returns a Measured, or a *BadStdDevError for a bad stdDev.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if !isFinite(stdDev) || stdDev < 0 {
		return Measured[T]{}, &BadStdDevError{}
	}
	return Measured[T]{Value: value, StdDev: stdDev}, nil
}

// Exact returns a Measured with StdDev 0.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// WarningNearLimit is the only warning kind.
const WarningNearLimit = "near_limit"

// Warning names an input near a limit or a seam.
type Warning struct{ Kind, Input string }

// String returns "near_limit: <input>".
func (w Warning) String() string { return w.Kind + ": " + w.Input }

// Uncertain is one output with its standard deviation and full gradient.
// When Err is not nil the output is unavailable and StdDev is NaN.
type Uncertain[T Float] struct {
	Value, StdDev T
	Gradient      []T
	Warning       *Warning
	Err           error
}

// String formats the result as "v +/- s (warning: ...)", or with the error.
func (u Uncertain[T]) String() string {
	g := func(v T) string { return strconv.FormatFloat(toF64(v), 'g', -1, 64) }
	s := g(u.Value) + " +/- " + g(u.StdDev)
	if u.Err != nil {
		s += " (" + u.Err.Error() + ")"
	}
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Analysis holds the candidate complete gradients of one output (more than
// one means a seam is near), the largest step of the output across the near
// seams and the name of the first near seam.
type Analysis struct {
	Grads [][]float64
	Step  float64
	Seam  string
}

// Single is an Analysis with no seam.
func Single(g []float64) Analysis { return Analysis{Grads: [][]float64{g}} }

// Near reports whether x is within 2 standard deviations (sd > 0) of at.
func Near(x, at, sd float64) bool { return sd > 0 && math.Abs(x-at) <= 2*sd }

// Combinations compares every combination of sides of simultaneous seams:
// sides[i] is the number of sides of near seam i, and grad returns the
// complete gradient (all inputs, so linked inputs keep their correlation) for
// one choice of a side at each seam. step is the largest jump across a seam.
func Combinations(name string, sides []int, step float64, grad func(choice []int) []float64) Analysis {
	a := Analysis{Step: step, Seam: name}
	choice := make([]int, len(sides))
	for {
		a.Grads = append(a.Grads, grad(append([]int(nil), choice...)))
		i := 0
		for ; i < len(sides); i++ {
			choice[i]++
			if choice[i] < sides[i] {
				break
			}
			choice[i] = 0
		}
		if i == len(sides) {
			return a
		}
	}
}

func checkCorrelation(r [][]float64) error {
	n := len(r)
	bad := func(s string) error { return &BadCorrelationError{Reason: s} }
	for i := 0; i < n; i++ {
		if len(r[i]) != n {
			return bad("must be square")
		}
	}
	for i := 0; i < n; i++ {
		if r[i][i] != 1 {
			return bad("must have 1 on the diagonal")
		}
		for j := 0; j < n; j++ {
			if math.IsNaN(r[i][j]) || math.IsInf(r[i][j], 0) || r[i][j] != r[j][i] || math.Abs(r[i][j]) > 1 {
				return bad("must be symmetric with entries in [-1, 1]")
			}
		}
	}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		d := r[j][j]
		for k := 0; k < j; k++ {
			d -= l[j][k] * l[j][k]
		}
		if d < -1e-12 {
			return bad("must be positive semidefinite")
		}
		l[j][j] = math.Sqrt(math.Max(d, 0))
		for i := j + 1; i < n; i++ {
			s := r[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			if l[j][j] > 1e-9 {
				l[i][j] = s / l[j][j]
			} else if math.Abs(s) > 1e-9 {
				return bad("must be positive semidefinite")
			}
		}
	}
	return nil
}

// quad returns sqrt(sum g[i] g[j] cov[i][j]), with a negative sum as 0.
func quad(g []float64, cov [][]float64) float64 {
	s := 0.0
	for i := range g {
		for j := range g {
			if cov[i][j] != 0 && g[i] != 0 && g[j] != 0 {
				s += g[i] * g[j] * cov[i][j]
			}
		}
	}
	if !math.IsNaN(s) && !math.IsInf(s, 0) {
		return math.Sqrt(math.Max(s, 0))
	}
	sd := make([]float64, len(g))
	m := 0.0
	for i := range g {
		sd[i] = math.Sqrt(cov[i][i])
		if math.IsNaN(sd[i]) || math.IsInf(sd[i], 0) || math.IsNaN(g[i]) || math.IsInf(g[i], 0) {
			return math.NaN()
		}
		m = math.Max(m, math.Abs(g[i])*sd[i])
	}
	if math.IsInf(m, 0) || math.IsNaN(m) {
		return math.NaN()
	}
	t := 0.0
	for i := range g {
		for j := range g {
			if cov[i][j] != 0 && sd[i] > 0 && sd[j] > 0 {
				ui, uj := (g[i]/m)*sd[i], (g[j]/m)*sd[j]
				t += ui * uj * ((cov[i][j] / sd[i]) / sd[j])
			}
		}
	}
	return m * math.Sqrt(math.Max(t, 0))
}

func limitWarning(names []string, x, sd []float64, flag string, plain func([]float64) (Estimate[float64], error)) *Warning {
	if flag != "" {
		return &Warning{Kind: WarningNearLimit, Input: flag}
	}
	for i := range x {
		if sd[i] > 0 {
			for _, sign := range []float64{-2, 2} {
				y := append([]float64(nil), x...)
				y[i] += sign * sd[i]
				if e, err := plain(y); err != nil || !e.InRange() {
					return &Warning{Kind: WarningNearLimit, Input: names[i]}
				}
			}
		}
	}
	return nil
}

func buildCov[T Float](sd []float64, correlation [][]T) (cov [][]float64, exact bool, err error) {
	n := len(sd)
	r := make([][]float64, n)
	for i := range r {
		r[i] = make([]float64, n)
		r[i][i] = 1
	}
	if correlation != nil {
		if len(correlation) != n {
			return nil, false, &BadCorrelationError{Reason: "must be square"}
		}
		for i := range r {
			if len(correlation[i]) != n {
				return nil, false, &BadCorrelationError{Reason: "must be square"}
			}
			for j := range r[i] {
				r[i][j] = toF64(correlation[i][j])
			}
		}
		if err := checkCorrelation(r); err != nil {
			return nil, false, err
		}
	}
	cov = make([][]float64, n)
	exact = true
	for i := range cov {
		cov[i] = make([]float64, n)
		for j := range cov[i] {
			cov[i][j] = sd[i] * sd[j] * r[i][j]
		}
		if sd[i] != 0 {
			exact = false
		}
	}
	return cov, exact, nil
}

// Propagate is the shared work of every uncertain function. ests holds the
// plain results (one for each output), plain re-runs the plain function in
// float64 for the range check, and analyze returns one Analysis for each
// output at the nominal point and the covariance matrix. strict requires every
// slope to be finite, also for an exact input. correlation may be nil (the
// identity). An output with a jump or no finite slope gets NaN and Err; the
// call returns an error only when no output is available.
func Propagate[T Float](
	ests []Estimate[T], names []string, values, stdDevs []T, correlation [][]T, strict bool,
	plain func([]float64) (Estimate[float64], error),
	analyze func(x []float64, cov [][]float64) ([]Analysis, error),
) ([]Uncertain[T], error) {
	n := len(values)
	x := make([]float64, n)
	sd := make([]float64, n)
	for i := range x {
		x[i], sd[i] = toF64(values[i]), toF64(stdDevs[i])
		if math.IsNaN(sd[i]) || math.IsInf(sd[i], 0) || sd[i] < 0 {
			return nil, &BadStdDevError{Input: names[i]}
		}
	}
	cov, exact, err := buildCov(sd, correlation)
	if err != nil {
		return nil, err
	}
	ans, err := analyze(x, cov)
	if err != nil {
		return nil, err
	}
	out := make([]Uncertain[T], len(ests))
	live := 0
	for k, est := range ests {
		u, e := one(est, ans[k], names, x, sd, cov, exact, strict, plain)
		if e != nil {
			u = Uncertain[T]{Value: est.Value, StdDev: T(math.NaN()), Err: e}
		} else {
			live++
		}
		out[k] = u
	}
	if live == 0 {
		return nil, out[0].Err
	}
	return out, nil
}

func one[T Float](est Estimate[T], an Analysis, names []string, x, sd []float64, cov [][]float64, exact, strict bool,
	plain func([]float64) (Estimate[float64], error),
) (Uncertain[T], error) {
	best, u := 0, -1.0
	for k, g := range an.Grads {
		for i := range g {
			if (math.IsNaN(g[i]) || math.IsInf(g[i], 0)) && (strict || sd[i] > 0) {
				return Uncertain[T]{}, &UnavailableError{Reason: "no finite single slope with respect to an input"}
			}
		}
		s := 0.0
		if !exact {
			s = quad(g, cov)
		}
		if s > u {
			u, best = s, k
		}
	}
	grad := append([]float64(nil), an.Grads[best]...)
	std := math.Max(u, 0)
	warn := limitWarning(names, x, sd, est.OutOfRange, plain)
	if len(an.Grads) > 1 && !exact {
		if an.Step > 0.01*std {
			return Uncertain[T]{}, &UnavailableError{Reason: "the formula has a jump within 2 standard deviations of the nominal point"}
		}
		if std > 0 {
			total := std + an.Step
			f := total / std
			for i := range grad {
				grad[i] *= f
			}
			std = total
		}
		if warn == nil {
			in := an.Seam
			if in == "" {
				in = names[0]
			}
			warn = &Warning{Kind: WarningNearLimit, Input: in}
		}
	}
	g := make([]T, len(grad))
	for i := range g {
		g[i] = fromF64[T](grad[i])
	}
	return Uncertain[T]{Value: est.Value, StdDev: fromF64[T](std), Gradient: g, Warning: warn}, nil
}
