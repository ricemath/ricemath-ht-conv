package htconv

// ZukauskasTubeBankNusselt returns dimensionless Nu = C Re^m Pr^0.36
// (Pr/prWall)^0.25 for a bank of at least 20 rows, using the largest bank velocity.
// For fewer rows multiply by ZukauskasRowCorrection. All numeric inputs must be
// finite and positive (InvalidInputError); nonpositive or nonfinite Nu gives
// NoValueError. Extrapolations are flagged: Re [10,2e6], Pr [0.7,500], and
// aligned stOverSl >= 0.7. All inputs and the result are dimensionless.
func ZukauskasTubeBankNusselt[T Float](layout TubeLayout, re, pr, prWall, stOverSl T) (Estimate[T], error) {
	if err := checkInput("re", re, false); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("pr", pr, false); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("pr_wall", prWall, false); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("st_over_sl", stOverSl, false); err != nil {
		return Estimate[T]{}, err
	}
	coefficient, exponent := tubeBankCoefficients(layout, re, stOverSl)
	nu := T(T(coefficient*powf(re, T(exponent)))*powf(pr, T(0.36))) * sqrt(sqrt(pr/prWall))
	r := rangeCheck[T]{}.within("re", re, 10, 2e6).within("pr", pr, 0.7, 500)
	if layout == TubeLayoutAligned {
		r = r.atLeast("st_over_sl", stOverSl, 0.7)
	}
	return r.value(nu)
}

// The shared single-cylinder interval is selected before the layout tables.
func tubeBankCoefficients[T Float](layout TubeLayout, re, stOverSl T) (coefficient T, exponent float64) {
	if re >= T(100) && re < T(1000) {
		return T(0.51), 0.50
	}
	if layout == TubeLayoutAligned {
		switch {
		case re < T(100):
			return T(0.80), 0.40
		case re < T(2e5):
			return T(0.27), 0.63
		default:
			return T(0.021), 0.84
		}
	}
	return staggeredTubeBankCoefficients(re, stOverSl)
}

// Keep the staggered pitch power in the intermediate Reynolds interval only.
func staggeredTubeBankCoefficients[T Float](re, stOverSl T) (coefficient T, exponent float64) {
	switch {
	case re < T(100):
		return T(0.90), 0.40
	case re < T(2e5):
		if stOverSl < T(2) {
			return T(0.35) * powf(stOverSl, T(0.2)), 0.60
		}
		return T(0.40), 0.60
	default:
		return T(0.022), 0.84
	}
}

// ZukauskasRowCorrection returns the dimensionless multiplier for the mean
// tube-bank Nu: linear interpolation of the Zukauskas row table, or 1 for
// rows >= 20. Zero rows gives InvalidInputError named "rows"; valid row counts
// always yield a factor in (0,1] without a validity-range flag.
func ZukauskasRowCorrection[T Float](layout TubeLayout, rows uint32) (Estimate[T], error) {
	if rows == 0 {
		return Estimate[T]{}, &InvalidInputError{Name: "rows", Reason: "must be at least 1"}
	}
	if rows >= 20 {
		return rangeCheck[T]{}.value(T(1))
	}
	counts := [...]uint32{1, 2, 3, 4, 5, 7, 10, 13, 16, 20}
	factors := [...]float64{0.70, 0.80, 0.86, 0.90, 0.92, 0.95, 0.97, 0.98, 0.99, 1}
	if layout == TubeLayoutStaggered {
		factors = [...]float64{0.64, 0.76, 0.84, 0.89, 0.92, 0.95, 0.97, 0.98, 0.99, 1}
	}
	for i := 0; i < len(counts)-1; i++ {
		if counts[i] <= rows && rows < counts[i+1] {
			step := T(rows-counts[i]) / T(counts[i+1]-counts[i])
			start, end := T(factors[i]), T(factors[i+1])
			return rangeCheck[T]{}.value(start + T((end-start)*step))
		}
	}
	return rangeCheck[T]{}.value(T(1))
}

// TubeBankMaxVelocityRatio returns dimensionless Vmax/V, the smaller-gap ratio
// st/(st-1) or, for staggered tubes, st/(2*(sqrt(sl^2+(st/2)^2)-1)).
// stOverD must be finite and greater than 1; longitudinalPitch (slOverD) must be
// finite and positive. Staggered diagonal pitch must exceed the diameter.
// InvalidInputError names "st_over_d" or "sl_over_d" in that order;
// a nonpositive or nonfinite result gives NoValueError. There is no range flag.
func TubeBankMaxVelocityRatio[T Float](layout TubeLayout, stOverD, longitudinalPitch T) (Estimate[T], error) {
	if !isFinite(stOverD) || stOverD <= T(1) {
		return Estimate[T]{}, &InvalidInputError{Name: "st_over_d", Reason: "must be finite and greater than 1"}
	}
	if err := checkInput("sl_over_d", longitudinalPitch, false); err != nil {
		return Estimate[T]{}, err
	}
	gap := stOverD - T(1)
	if layout == TubeLayoutStaggered {
		halfTransverse := stOverD * T(0.5)
		diagonal := sqrt(T(longitudinalPitch*longitudinalPitch) + T(halfTransverse*halfTransverse))
		if diagonal <= T(1) {
			return Estimate[T]{}, &InvalidInputError{Name: "sl_over_d", Reason: "the diagonal pitch must be greater than the tube diameter"}
		}
		diagonalGap := T(2) * (diagonal - T(1))
		if diagonalGap < gap {
			gap = diagonalGap
		}
	}
	return rangeCheck[T]{}.value(stOverD / gap)
}
