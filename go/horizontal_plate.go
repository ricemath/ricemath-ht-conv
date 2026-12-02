package htconv

// HorizontalPlateUpperHotNusselt returns dimensionless Nu = 0.54 Ra^0.25 for
// ra <= 1e7, otherwise 0.15 cbrt(ra), for a hot surface facing up. Rayleigh
// number uses L = area/perimeter. Negative or nonfinite ra gives InvalidInputError;
// a nonpositive or nonfinite result gives NoValueError. Range: 1e4 <= ra <= 1e11.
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

// HorizontalPlateLowerHotNusselt returns dimensionless Nu = 0.27 Ra^0.25 for
// a hot surface facing down. Rayleigh number uses L = area/perimeter. Negative
// or nonfinite ra gives InvalidInputError; a nonpositive or nonfinite result
// gives NoValueError. Range: 1e5 <= ra <= 1e10.
func HorizontalPlateLowerHotNusselt[T Float](ra T) (Estimate[T], error) {
	if err := checkInput("ra", ra, true); err != nil {
		return Estimate[T]{}, err
	}
	return rangeCheck[T]{}.within("ra", ra, 1e5, 1e10).value(T(0.27) * sqrt(sqrt(ra)))
}
