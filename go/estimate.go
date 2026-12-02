package htconv

// Estimate holds a dimensionless correlation value and its validity-range flag.
// Correlations reject invalid inputs and nonpositive or nonfinite results before
// constructing it; Checked turns an extrapolation flag into ErrOutOfRange.
type Estimate[T Float] struct {
	// Value is the dimensionless correlation result, finite and greater than zero.
	Value T
	// OutOfRange names the first input outside its validity range, or is empty.
	OutOfRange string
}

// InRange reports OutOfRange == ""; it has no unit and returns no error.
func (e Estimate[T]) InRange() bool { return e.OutOfRange == "" }

// Checked returns the dimensionless Value when InRange is true, or zero and
// an OutOfRangeError naming the first input outside its validity range.
func (e Estimate[T]) Checked() (T, error) {
	if e.OutOfRange != "" {
		return 0, &OutOfRangeError{Name: e.OutOfRange}
	}
	return e.Value, nil
}

// rangeCheck keeps the first failed bound; the zero value starts with none.
// Bounds round from float64 to T before comparison, and NaN fails each bound.
type rangeCheck[T Float] struct{ first string }

func (r rangeCheck[T]) atLeast(name string, v T, lo float64) rangeCheck[T] {
	inside := v >= fromF64[T](lo)
	if r.first == "" && !inside {
		r.first = name
	}
	return r
}

func (r rangeCheck[T]) atMost(name string, v T, hi float64) rangeCheck[T] {
	inside := v <= fromF64[T](hi)
	if r.first == "" && !inside {
		r.first = name
	}
	return r
}

func (r rangeCheck[T]) within(name string, v T, lo, hi float64) rangeCheck[T] {
	return r.atLeast(name, v, lo).atMost(name, v, hi)
}

func (r rangeCheck[T]) value(v T) (Estimate[T], error) {
	if isFinite(v) && v > 0 {
		return Estimate[T]{Value: v, OutOfRange: r.first}, nil
	}
	return Estimate[T]{}, &NoValueError{Reason: "the correlation gives no finite value greater than 0 here"}
}
