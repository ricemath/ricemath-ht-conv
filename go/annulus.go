package htconv

func checkAnnulus[T Float](ra, pr, diameterRatio T) error {
	if err := checkInput("ra", ra, true); err != nil {
		return err
	}
	if err := checkInput("pr", pr, false); err != nil {
		return err
	}
	if !isFinite(diameterRatio) || diameterRatio <= 1 {
		return &InvalidInputError{Name: "diameter_ratio", Reason: "must be finite and greater than 1"}
	}
	return nil
}

// ConcentricCylindersConductivityRatio returns dimensionless k_eff/k =
// 0.386 (Pr/(0.861+Pr))^(1/4) Ra_c^(1/4), for gap-based ra and Do/Di.
// Ra_c = ln(r)^4 ra / (x^3 (1+r^-0.6)^5), x=(r-1)/2.
// Inputs are checked in order: ra finite and nonnegative, pr finite and positive,
// diameterRatio finite and greater than one; failures return InvalidInputError.
// Zero ra or a nonfinite/nonpositive result returns NoValueError.
// The range flag names ra unless 1e2 <= Ra_c <= 1e7.
func ConcentricCylindersConductivityRatio[T Float](ra, pr, diameterRatio T) (Estimate[T], error) {
	if err := checkAnnulus(ra, pr, diameterRatio); err != nil {
		return Estimate[T]{}, err
	}
	r := diameterRatio
	x := T((r - 1) * T(0.5))
	q := sqrt(sqrt(pr / T(T(0.861)+pr)))
	s := T(1 + powf(r, T(-0.6)))
	nu := T(T(T(T(0.386)*q)*ln(r))*sqrt(sqrt(ra))) / (powf(x, T(0.75)) * powf(s, T(1.25)))
	l2 := ln(r) * ln(r)
	s2 := s * s
	effective := ((l2 * l2) / (T(x*x*x) * T(T(s2*s2)*s))) * ra
	return rangeCheck[T]{}.within("ra", effective, 1e2, 1e7).value(nu)
}

// ConcentricSpheresConductivityRatio returns dimensionless k_eff/k =
// 0.74 (Pr/(0.861+Pr))^(1/4) Ra_s^(1/4), for gap-based ra and r=Do/Di.
// Ra_s = x ra / (r^4 (1+r^-1.4)^5), x=(r-1)/2.
// Inputs are checked in order: ra finite and nonnegative, pr finite and positive,
// diameterRatio finite and greater than one; failures return InvalidInputError.
// Zero ra or a nonfinite/nonpositive result returns NoValueError.
// The range flag names ra unless 1e2 <= Ra_s <= 1e4.
func ConcentricSpheresConductivityRatio[T Float](ra, pr, diameterRatio T) (Estimate[T], error) {
	if err := checkAnnulus(ra, pr, diameterRatio); err != nil {
		return Estimate[T]{}, err
	}
	r := diameterRatio
	x := T((r - 1) * T(0.5))
	q := sqrt(sqrt(pr / T(T(0.861)+pr)))
	s := T(1 + powf(r, T(-1.4)))
	nu := T(T(T(0.74)*q)*sqrt(sqrt(x*ra))) / (r * powf(s, T(1.25)))
	r2 := r * r
	s2 := s * s
	effective := (x / T(T(r2*r2)*T(T(s2*s2)*s))) * ra
	return rangeCheck[T]{}.within("ra", effective, 1e2, 1e4).value(nu)
}
