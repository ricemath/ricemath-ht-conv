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

// ConcentricCylindersConductivityRatio returns dimensionless k_eff/k = 0.386 (Pr/(0.861+Pr))^0.25 Ra_c^0.25,
// where Ra_c = ln(r)^4 ra / (((r-1)/2)^3 (1+r^-0.6)^5), r=Do/Di; range Ra_c [1e2,1e7].
// Inputs must be finite: ra >= 0, pr > 0, r > 1 (InvalidInputError); invalid results give NoValueError.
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

// ConcentricSpheresConductivityRatio returns dimensionless k_eff/k = 0.74 (Pr/(0.861+Pr))^0.25 Ra_s^0.25,
// where Ra_s = ((r-1)/2) ra / (r^4 (1+r^-1.4)^5), r=Do/Di; range Ra_s [1e2,1e4].
// Inputs must be finite: ra >= 0, pr > 0, r > 1 (InvalidInputError); invalid results give NoValueError.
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
