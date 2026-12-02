package htconv

// SiederTateTurbulentNusselt returns dimensionless Nu = 0.027 re^0.8 cbrt(pr) viscosityRatio^0.14.
// Nonpositive/nonfinite inputs give InvalidInputError; invalid Nu gives NoValueError.
func SiederTateTurbulentNusselt[T Float](re, pr, viscosityRatio T) (Estimate[T], error) {
	if err := checkPlate(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("viscosity_ratio", viscosityRatio, false); err != nil {
		return Estimate[T]{}, err
	}
	nu := T(T(T(0.027)*powf(re, T(0.8)))*cbrt(pr)) * powf(viscosityRatio, T(0.14))
	return rangeCheck[T]{}.atLeast("re", re, 1e4).within("pr", pr, 0.7, 16700).value(nu)
}

// ColburnNusselt returns dimensionless Nu = 0.023 re^0.8 cbrt(pr).
// Nonpositive/nonfinite inputs give InvalidInputError; invalid Nu gives NoValueError.
func ColburnNusselt[T Float](re, pr T) (Estimate[T], error) {
	if err := checkPlate(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	nu := T(T(0.023)*powf(re, T(0.8))) * cbrt(pr)
	return rangeCheck[T]{}.atLeast("re", re, 1e4).within("pr", pr, 0.7, 160).value(nu)
}

// PetukhovNusselt returns dimensionless Nu = (fd/8) re pr / (1.07 + 12.7 sqrt(fd/8) (pr^(2/3)-1)).
// Nonpositive/nonfinite inputs give InvalidInputError; invalid denominator/Nu gives NoValueError.
func PetukhovNusselt[T Float](re, pr, fd T) (Estimate[T], error) {
	if err := checkPlate(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("fd", fd, false); err != nil {
		return Estimate[T]{}, err
	}
	f8 := fd / T(8)
	pr23m1 := expM1(T(2.0/3.0) * ln(pr))
	den := T(1.07) + T(T(T(12.7)*sqrt(f8))*pr23m1)
	if den > 0 {
		return rangeCheck[T]{}.within("re", re, 1e4, 5e6).within("pr", pr, 0.5, 2000).value(T(T(f8*re)*pr) / den)
	}
	return rangeCheck[T]{}.value(0)
}

// SebanShimazakiNusselt returns dimensionless Nu = 5 + 0.025 pe^0.8.
// Negative/nonfinite pe gives InvalidInputError; invalid Nu gives NoValueError.
func SebanShimazakiNusselt[T Float](pe T) (Estimate[T], error) { return liquidMetal(pe, 5, 0.025, 0.8) }

// SkupinskiNusselt returns dimensionless Nu = 4.82 + 0.0185 pe^0.827.
// Negative/nonfinite pe gives InvalidInputError; invalid Nu gives NoValueError.
func SkupinskiNusselt[T Float](pe T) (Estimate[T], error) {
	return liquidMetal(pe, 4.82, 0.0185, 0.827)
}

// LyonNusselt returns dimensionless Nu = 7 + 0.025 pe^0.8.
// Negative/nonfinite pe gives InvalidInputError; invalid Nu gives NoValueError.
func LyonNusselt[T Float](pe T) (Estimate[T], error) { return liquidMetal(pe, 7, 0.025, 0.8) }

func liquidMetal[T Float](pe T, a, b, p float64) (Estimate[T], error) {
	if err := checkInput("pe", pe, true); err != nil {
		return Estimate[T]{}, err
	}
	return rangeCheck[T]{}.within("pe", pe, 100, 1e4).value(T(a) + T(T(b)*powf(pe, T(p))))
}
