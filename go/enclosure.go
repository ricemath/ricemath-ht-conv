package htconv

func checkEnclosure[T Float](ra, pr, hOverL T) error {
	if err := checkInput("ra", ra, true); err != nil {
		return err
	}
	if err := checkInput("pr", pr, false); err != nil {
		return err
	}
	return checkInput("h_over_l", hOverL, false)
}

// HollandsHorizontalEnclosureNusselt returns dimensionless Nu = 1+1.44[1-1708/ra]+ + [(ra/5830)^(1/3)-1]+.
// Requires finite ra >= 0 (InvalidInputError); nonpositive or nonfinite output gives NoValueError.
// For air heated from below; ra <= 1e5 is in range, and ra <= 1708 gives conduction only.
func HollandsHorizontalEnclosureNusselt[T Float](ra T) (Estimate[T], error) {
	if err := checkInput("ra", ra, true); err != nil {
		return Estimate[T]{}, err
	}
	t1 := T(0)
	if ra > T(1708) {
		t1 = 1 - T(1708)/ra
	}
	t2 := T(cbrt(ra/T(5830)) - 1)
	if t2 < 0 {
		t2 = 0
	}
	nu := T(1+T(T(1.44)*t1)) + t2
	return rangeCheck[T]{}.atMost("ra", ra, 1e5).value(nu)
}

// GlobeDropkinHorizontalEnclosureNusselt returns dimensionless Nu = 0.069 ra^(1/3) pr^0.074.
// Requires finite ra >= 0 and pr > 0, checked in order (InvalidInputError).
// Nonpositive or nonfinite output gives NoValueError; valid range is 3e5 <= ra <= 7e9.
func GlobeDropkinHorizontalEnclosureNusselt[T Float](ra, pr T) (Estimate[T], error) {
	if err := checkEnclosure(ra, pr, T(1)); err != nil {
		return Estimate[T]{}, err
	}
	nu := T(T(0.069)*cbrt(ra)) * powf(pr, T(0.074))
	return rangeCheck[T]{}.within("ra", ra, 3e5, 7e9).value(nu)
}

// CattonVerticalEnclosureNusselt returns dimensionless Nu = 0.18 g^0.29 for hOverL < 2,
// otherwise 0.22 g^0.28 / hOverL^0.25, where g = pr/(0.2+pr)*ra.
// Requires finite ra >= 0, pr > 0, hOverL > 0 in order (InvalidInputError); invalid output gives NoValueError.
// Range: g >= 1e3, ra <= 1e10, 1e-3 <= pr <= 1e5, 1 <= hOverL <= 10.
func CattonVerticalEnclosureNusselt[T Float](ra, pr, hOverL T) (Estimate[T], error) {
	if err := checkEnclosure(ra, pr, hOverL); err != nil {
		return Estimate[T]{}, err
	}
	g := (pr / T(T(0.2)+pr)) * ra
	nu := T(T(0.18) * powf(g, T(0.29)))
	if hOverL >= 2 {
		nu = T(T(0.22)*powf(g, T(0.28))) / sqrt(sqrt(hOverL))
	}
	return rangeCheck[T]{}.atLeast("ra", g, 1e3).atMost("ra", ra, 1e10).
		within("pr", pr, 1e-3, 1e5).within("h_over_l", hOverL, 1, 10).value(nu)
}

// MacgregorEmeryVerticalEnclosureNusselt returns dimensionless Nu = 0.42 ra^0.25 pr^0.012 / hOverL^0.3.
// Requires finite ra >= 0, pr > 0, hOverL > 0 in order (InvalidInputError); invalid output gives NoValueError.
// Range: 1e4 <= ra <= 1e7, 1 <= pr <= 2e4, 10 <= hOverL <= 40.
func MacgregorEmeryVerticalEnclosureNusselt[T Float](ra, pr, hOverL T) (Estimate[T], error) {
	if err := checkEnclosure(ra, pr, hOverL); err != nil {
		return Estimate[T]{}, err
	}
	nu := T(T(T(0.42)*sqrt(sqrt(ra)))*powf(pr, T(0.012))) / powf(hOverL, T(0.3))
	return rangeCheck[T]{}.within("ra", ra, 1e4, 1e7).within("pr", pr, 1, 2e4).
		within("h_over_l", hOverL, 10, 40).value(nu)
}
