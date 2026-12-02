package htconv

// HorizontalPlateUpperHotNusselt returns dimensionless Nu = 0.54 Ra^0.25 (ra <= 1e7), else 0.15 cbrt(ra).
// Negative/nonfinite ra gives InvalidInputError; nonpositive/nonfinite Nu gives NoValueError.
func HorizontalPlateUpperHotNusselt[T Float](ra T) (Estimate[T], error) {
	if err := checkInput("ra", ra, true); err != nil {
		return Estimate[T]{}, err
	}
	var nu T
	if ra <= T(1e7) {
		nu = T(0.54) * sqrt(sqrt(ra))
	} else {
		nu = T(0.15) * cbrt(ra)
	}
	return rangeCheck[T]{}.within("ra", ra, 1e4, 1e11).value(nu)
}

// HorizontalPlateLowerHotNusselt returns dimensionless Nu = 0.27 Ra^0.25.
// Negative/nonfinite ra gives InvalidInputError; nonpositive/nonfinite Nu gives NoValueError.
func HorizontalPlateLowerHotNusselt[T Float](ra T) (Estimate[T], error) {
	if err := checkInput("ra", ra, true); err != nil {
		return Estimate[T]{}, err
	}
	return rangeCheck[T]{}.within("ra", ra, 1e5, 1e10).value(T(0.27) * sqrt(sqrt(ra)))
}
