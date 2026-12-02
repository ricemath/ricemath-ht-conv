package htconv

func checkPlate[T Float](re, pr T) error {
	if err := checkInput("re", re, false); err != nil {
		return err
	}
	return checkInput("pr", pr, false)
}

// FlatPlateLaminarLocalNusselt returns dimensionless Nu_x = 0.332 sqrt(re) cbrt(pr).
// Requires finite re, pr > 0 in order (InvalidInputError); invalid output gives NoValueError.
// Range: re <= 5e5, pr >= 0.6; re is based on distance from the leading edge.
func FlatPlateLaminarLocalNusselt[T Float](re, pr T) (Estimate[T], error) {
	if err := checkPlate(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	nu := T(T(0.332)*sqrt(re)) * cbrt(pr)
	return rangeCheck[T]{}.atMost("re", re, 5e5).atLeast("pr", pr, 0.6).value(nu)
}

// FlatPlateLaminarAverageNusselt returns dimensionless mean Nu_L = 0.664 sqrt(re) cbrt(pr).
// Requires finite re, pr > 0 in order (InvalidInputError); invalid output gives NoValueError.
// Range: re <= 5e5, pr >= 0.6; re is based on plate length.
func FlatPlateLaminarAverageNusselt[T Float](re, pr T) (Estimate[T], error) {
	if err := checkPlate(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	nu := T(T(0.664)*sqrt(re)) * cbrt(pr)
	return rangeCheck[T]{}.atMost("re", re, 5e5).atLeast("pr", pr, 0.6).value(nu)
}

// FlatPlateTurbulentLocalNusselt returns dimensionless Nu_x = 0.0296 re^0.8 cbrt(pr).
// Requires finite re, pr > 0 in order (InvalidInputError); invalid output gives NoValueError.
// Range: 5e5 <= re <= 1e8, 0.6 <= pr <= 60.
func FlatPlateTurbulentLocalNusselt[T Float](re, pr T) (Estimate[T], error) {
	if err := checkPlate(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	nu := T(T(0.0296)*powf(re, T(0.8))) * cbrt(pr)
	return rangeCheck[T]{}.within("re", re, 5e5, 1e8).within("pr", pr, 0.6, 60).value(nu)
}

// FlatPlateMixedAverageNusselt returns dimensionless Nu_L = (0.037 (re^0.8-reC^0.8)+0.664 sqrt(reC)) cbrt(pr).
// Requires finite re, pr, reC > 0 in order (InvalidInputError); invalid output gives NoValueError.
// The difference uses expm1 and log1p; range: reC <= re <= 1e8, 0.6 <= pr <= 60, 1e5 <= reC <= 3e6.
func FlatPlateMixedAverageNusselt[T Float](re, pr, reC T) (Estimate[T], error) {
	if err := checkPlate(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("re_c", reC, false); err != nil {
		return Estimate[T]{}, err
	}
	d := (re - reC) / reC
	diff := powf(reC, T(0.8)) * expM1(T(0.8)*ln1p(d))
	nu := T(T(T(0.037)*diff)+T(T(0.664)*sqrt(reC))) * cbrt(pr)
	return rangeCheck[T]{}.atLeast("re", re-reC, 0).atMost("re", re, 1e8).
		within("pr", pr, 0.6, 60).within("re_c", reC, 1e5, 3e6).value(nu)
}

// ChurchillOzoeFlatPlateLocalNusselt returns dimensionless Nu_x = 0.3387 sqrt(re) cbrt(pr) / (1+(0.0468/pr)^(2/3))^0.25.
// Requires finite re, pr > 0 in order (InvalidInputError); invalid output gives NoValueError.
// Range: re <= 5e5, re*pr >= 100 (flagged as pe).
func ChurchillOzoeFlatPlateLocalNusselt[T Float](re, pr T) (Estimate[T], error) {
	if err := checkPlate(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	w := cbrt(T(0.0468) / pr)
	nu := T(T(T(0.3387)*sqrt(re))*cbrt(pr)) / sqrt(sqrt(T(1+T(w*w))))
	return rangeCheck[T]{}.atMost("re", re, 5e5).atLeast("pe", re*pr, 100).value(nu)
}

// FlatPlateLaminarHeatFluxLocalNusselt returns dimensionless Nu_x = 0.453 sqrt(re) cbrt(pr) for uniform heat flux.
// Requires finite re, pr > 0 in order (InvalidInputError); invalid output gives NoValueError.
// Range: re < 5e5, pr >= 0.6; re takes precedence over pr in the range flag.
func FlatPlateLaminarHeatFluxLocalNusselt[T Float](re, pr T) (Estimate[T], error) {
	if err := checkPlate(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	nu := T(T(0.453)*sqrt(re)) * cbrt(pr)
	e, err := rangeCheck[T]{}.atLeast("pr", pr, 0.6).value(nu)
	if err != nil {
		return Estimate[T]{}, err
	}
	if re >= T(5e5) {
		e.OutOfRange = "re"
	}
	return e, nil
}

// FlatPlateTurbulentHeatFluxLocalNusselt returns dimensionless Nu_x = 0.0308 re^0.8 cbrt(pr) for uniform heat flux.
// Requires finite re, pr > 0 in order (InvalidInputError); invalid output gives NoValueError.
// Range: 5e5 <= re <= 1e8, 0.6 <= pr <= 60.
func FlatPlateTurbulentHeatFluxLocalNusselt[T Float](re, pr T) (Estimate[T], error) {
	if err := checkPlate(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	nu := T(T(0.0308)*powf(re, T(0.8))) * cbrt(pr)
	return rangeCheck[T]{}.within("re", re, 5e5, 1e8).within("pr", pr, 0.6, 60).value(nu)
}

// ChurchillOzoeHeatFluxLocalNusselt returns dimensionless Nu_x = 0.886 sqrt(re) sqrt(pr) / (1+(pr/0.0207)^(2/3))^0.25.
// Requires finite re, pr > 0 in order (InvalidInputError); invalid output gives NoValueError.
// Range: re <= 5e5, re*pr >= 100 (flagged as pe).
func ChurchillOzoeHeatFluxLocalNusselt[T Float](re, pr T) (Estimate[T], error) {
	if err := checkPlate(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	w := cbrt(pr / T(0.0207))
	nu := T(T(T(0.886)*sqrt(re))*sqrt(pr)) / sqrt(sqrt(T(1+T(w*w))))
	return rangeCheck[T]{}.atMost("re", re, 5e5).atLeast("pe", re*pr, 100).value(nu)
}

// UnheatedStartLaminarFactor returns dimensionless (1-xiOverX^0.75)^(-1/3).
// Requires finite 0 <= xiOverX < 1 (InvalidInputError); invalid output gives NoValueError.
func UnheatedStartLaminarFactor[T Float](xiOverX T) (T, error) {
	return unheatedFactor(xiOverX, 0.75, -1.0/3.0)
}

// UnheatedStartTurbulentFactor returns dimensionless (1-xiOverX^0.9)^(-1/9).
// Requires finite 0 <= xiOverX < 1 (InvalidInputError); invalid output gives NoValueError.
func UnheatedStartTurbulentFactor[T Float](xiOverX T) (T, error) {
	return unheatedFactor(xiOverX, 0.9, -1.0/9.0)
}

func unheatedFactor[T Float](r T, p, q float64) (T, error) {
	if err := checkInput("xi_over_x", r, true); err != nil {
		return 0, err
	}
	if r >= 1 {
		return 0, &InvalidInputError{Name: "xi_over_x", Reason: "must be less than 1"}
	}
	power := powf(r, T(p))
	// Near one, Pow rounding is amplified by the following subtraction.
	// Exp of the logarithm evaluates the same power more accurately in float64.
	if !is32[T]() && r > T(0.9) {
		power = exp(T(p) * ln(r))
	}
	f := powf(T(1-power), T(q))
	if isFinite(f) && f > 0 {
		return f, nil
	}
	return 0, &NoValueError{Reason: "factor is not finite and greater than zero"}
}
