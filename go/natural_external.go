package htconv

func naturalPsi[T Float](pr T, a, exponent float64) T {
	return powf(T(1)+powf(T(a)/pr, T(0.5625)), T(exponent))
}

func checkNatural[T Float](ra, pr T, zeroAllowed bool) error {
	if err := checkInput("ra", ra, zeroAllowed); err != nil {
		return err
	}
	return checkInput("pr", pr, false)
}

// ChurchillChuVerticalPlateNusselt returns dimensionless Nu =
// [0.825+0.387 ra^(1/6)/(1+(0.492/pr)^(9/16))^(8/27)]^2.
// Negative/nonfinite ra or nonpositive/nonfinite pr gives InvalidInputError; invalid Nu gives NoValueError.
func ChurchillChuVerticalPlateNusselt[T Float](ra, pr T) (Estimate[T], error) {
	if err := checkNatural(ra, pr, true); err != nil {
		return Estimate[T]{}, err
	}
	v := T(0.825) + (T(0.387)*sqrt(cbrt(ra)))/naturalPsi(pr, 0.492, 8.0/27.0)
	return rangeCheck[T]{}.atMost("ra", ra, 1e12).value(v * v)
}

// ChurchillChuVerticalPlateLaminarNusselt returns dimensionless Nu =
// 0.68+0.670 ra^(1/4)/(1+(0.492/pr)^(9/16))^(4/9).
// Negative/nonfinite ra or nonpositive/nonfinite pr gives InvalidInputError; invalid Nu gives NoValueError.
func ChurchillChuVerticalPlateLaminarNusselt[T Float](ra, pr T) (Estimate[T], error) {
	if err := checkNatural(ra, pr, true); err != nil {
		return Estimate[T]{}, err
	}
	nu := T(0.68) + (T(0.670)*sqrt(sqrt(ra)))/naturalPsi(pr, 0.492, 4.0/9.0)
	return rangeCheck[T]{}.atMost("ra", ra, 1e9).value(nu)
}

// ChurchillChuHorizontalCylinderNusselt returns dimensionless Nu =
// [0.60+0.387 ra^(1/6)/(1+(0.559/pr)^(9/16))^(8/27)]^2.
// Negative/nonfinite ra or nonpositive/nonfinite pr gives InvalidInputError; invalid Nu gives NoValueError.
func ChurchillChuHorizontalCylinderNusselt[T Float](ra, pr T) (Estimate[T], error) {
	if err := checkNatural(ra, pr, true); err != nil {
		return Estimate[T]{}, err
	}
	v := T(0.60) + (T(0.387)*sqrt(cbrt(ra)))/naturalPsi(pr, 0.559, 8.0/27.0)
	return rangeCheck[T]{}.atMost("ra", ra, 1e12).value(v * v)
}

// ChurchillSphereNaturalNusselt returns dimensionless Nu =
// 2+0.589 ra^(1/4)/(1+(0.469/pr)^(9/16))^(4/9).
// Negative/nonfinite ra or nonpositive/nonfinite pr gives InvalidInputError; invalid Nu gives NoValueError.
func ChurchillSphereNaturalNusselt[T Float](ra, pr T) (Estimate[T], error) {
	if err := checkNatural(ra, pr, true); err != nil {
		return Estimate[T]{}, err
	}
	nu := T(2) + (T(0.589)*sqrt(sqrt(ra)))/naturalPsi(pr, 0.469, 4.0/9.0)
	return rangeCheck[T]{}.atMost("ra", ra, 1e11).atLeast("pr", pr, 0.7).value(nu)
}

// MixedConvectionNusselt returns dimensionless Nu = (nuForced^exponent +/- nuNatural^exponent)^(1/exponent).
// Assisting selects addition. Negative/nonfinite Nu inputs or nonpositive/nonfinite exponent gives
// InvalidInputError; opposing cancellation or invalid Nu gives NoValueError.
func MixedConvectionNusselt[T Float](nuForced, nuNatural, exponent T, assisting bool) (Estimate[T], error) {
	if err := checkInput("nu_forced", nuForced, true); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("nu_natural", nuNatural, true); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("exponent", exponent, false); err != nil {
		return Estimate[T]{}, err
	}
	r := rangeCheck[T]{}.within("exponent", exponent, 3, 4)
	if nuForced == 0 {
		return r.value(nuNatural)
	}
	ratio := nuNatural / nuForced
	logPower := exponent * ln(ratio)
	power := exp(logPower)
	if !assisting && power >= 1 {
		return Estimate[T]{}, &NoValueError{Reason: "opposing mixed convection has no positive Nusselt number"}
	}
	logBase := ln1p(power)
	if !assisting {
		logBase = ln1p(-power)
	}
	return r.value(nuForced * exp(logBase/exponent))
}

// RichardsonNumber returns dimensionless ri = gr/(re*re), flagged outside 0.1..10.
// Negative/nonfinite gr or nonpositive/nonfinite re gives InvalidInputError; invalid ri gives NoValueError.
func RichardsonNumber[T Float](gr, re T) (Estimate[T], error) {
	if err := checkInput("gr", gr, true); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("re", re, false); err != nil {
		return Estimate[T]{}, err
	}
	ri := gr / (re * re)
	return rangeCheck[T]{}.within("ri", ri, 0.1, 10).value(ri)
}

// PopielChurchillVerticalCylinderNusselt returns dimensionless Nu = NuPlate [1+b(sqrt(32)(ra/pr)^(-1/4)lOverD)^c],
// b = 0.0571322+0.20305 pr^-0.43, c = 0.9165-0.0043 sqrt(pr)+0.01333 ln(pr)+0.0004809/pr.
// Nonpositive/nonfinite inputs give InvalidInputError; invalid Nu gives NoValueError.
func PopielChurchillVerticalCylinderNusselt[T Float](ra, pr, lOverD T) (Estimate[T], error) {
	if err := checkNatural(ra, pr, false); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("l_over_d", lOverD, false); err != nil {
		return Estimate[T]{}, err
	}
	fp, err := ChurchillChuVerticalPlateNusselt(ra, pr)
	if err != nil {
		return Estimate[T]{}, err
	}
	gr := ra / pr
	b := T(0.0571322) + T(T(0.20305)*powf(pr, T(-0.43)))
	c := T(T(T(0.9165)-T(T(0.0043)*sqrt(pr)))+T(T(0.01333)*ln(pr))) + T(0.0004809)/pr
	nu := fp.Value * (T(1) + T(b*powf(T(sqrt(T(32))*powf(gr, T(-0.25)))*lOverD, c)))
	return rangeCheck[T]{}.atMost("ra", ra, 1e12).within("pr", pr, 0.01, 100).value(nu)
}

// KuehnGoldsteinHorizontalCylinderNusselt returns dimensionless Nu = 2/ln(1+2/s),
// s = (p^15+q^15)^(1/15), p = 0.518 ra^0.25 (1+(0.559/pr)^0.6)^(-5/12), q = 0.1 ra^(1/3).
// Nonpositive/nonfinite ra or pr gives InvalidInputError; invalid Nu gives NoValueError.
func KuehnGoldsteinHorizontalCylinderNusselt[T Float](ra, pr T) (Estimate[T], error) {
	if err := checkNatural(ra, pr, false); err != nil {
		return Estimate[T]{}, err
	}
	p := T(T(0.518)*powf(ra, T(0.25))) * powf(T(1)+powf(T(0.559)/pr, T(0.6)), T(-5.0/12.0))
	q := T(0.1) * cbrt(ra)
	hi, lo := q, p
	if p > q {
		hi, lo = p, q
	}
	s := hi * powf(T(1)+powf(lo/hi, T(15)), T(1.0/15.0))
	return rangeCheck[T]{}.value(T(2) / ln1p(T(2)/s))
}
