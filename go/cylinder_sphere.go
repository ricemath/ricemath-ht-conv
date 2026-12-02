package htconv

func checkCrossFlow[T Float](re, pr T) error {
	if err := checkInput("re", re, false); err != nil {
		return err
	}
	return checkInput("pr", pr, false)
}

// ChurchillBernsteinCylinderNusselt returns dimensionless mean Nu = 0.3 + 0.62 Re^0.5 Pr^(1/3)
// / (1+(0.4/Pr)^(2/3))^0.25 * (1+(Re/282000)^0.625)^0.8; range Re*Pr >= 0.2.
// Finite positive inputs are checked in order (InvalidInputError); invalid Nu gives NoValueError.
func ChurchillBernsteinCylinderNusselt[T Float](re, pr T) (Estimate[T], error) {
	if err := checkCrossFlow(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	a := T(T(0.62)*sqrt(re)) * cbrt(pr)
	w := cbrt(T(0.4) / pr)
	den := sqrt(sqrt(T(1 + T(w*w))))
	f := powf(T(1+powf(re/T(282000), T(0.625))), T(0.8))
	nu := T(0.3) + T((a/den)*f)
	return rangeCheck[T]{}.atLeast("pe", re*pr, 0.2).value(nu)
}

// ZukauskasCylinderNusselt returns dimensionless mean Nu = C Re^m Pr^n (Pr/prWall)^0.25.
// (C,m)=(0.75,0.4),(0.51,0.5),(0.26,0.6),(0.076,0.7) at Re bounds 40,1000,2e5;
// n=0.37 for Pr <= 10, else 0.36. Ranges: Re [1,1e6], Pr [0.7,500].
// Finite positive inputs are checked in order (InvalidInputError); invalid Nu gives NoValueError.
func ZukauskasCylinderNusselt[T Float](re, pr, prWall T) (Estimate[T], error) {
	if err := checkCrossFlow(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("pr_wall", prWall, false); err != nil {
		return Estimate[T]{}, err
	}
	c, m := 0.076, 0.7
	switch {
	case re < T(40):
		c, m = 0.75, 0.4
	case re < T(1000):
		c, m = 0.51, 0.5
	case re < T(2e5):
		c, m = 0.26, 0.6
	}
	n := T(0.36)
	if pr <= T(10) {
		n = T(0.37)
	}
	nu := T(T(T(c)*powf(re, T(m)))*powf(pr, n)) * sqrt(sqrt(pr/prWall))
	return rangeCheck[T]{}.within("re", re, 1, 1e6).within("pr", pr, 0.7, 500).value(nu)
}

// WhitakerSphereNusselt returns dimensionless mean Nu = 2+(0.4 Re^0.5+0.06 Re^(2/3))
// Pr^0.4 viscosityRatio^0.25. Ranges: Re [3.5,7.6e4], Pr [0.71,380], viscosityRatio [1,3.2].
// Finite positive inputs are checked in order (InvalidInputError); invalid Nu gives NoValueError.
func WhitakerSphereNusselt[T Float](re, pr, viscosityRatio T) (Estimate[T], error) {
	if err := checkCrossFlow(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("viscosity_ratio", viscosityRatio, false); err != nil {
		return Estimate[T]{}, err
	}
	r13 := cbrt(re)
	inner := T(T(0.4)*sqrt(re)) + T(T(0.06)*T(r13*r13))
	nu := T(2) + T(T(inner*powf(pr, T(0.4)))*sqrt(sqrt(viscosityRatio)))
	return rangeCheck[T]{}.within("re", re, 3.5, 7.6e4).within("pr", pr, 0.71, 380).within("viscosity_ratio", viscosityRatio, 1, 3.2).value(nu)
}

// FandCylinderNusselt returns dimensionless mean Nu = (0.35+0.34 Re^0.5+0.15 Re^0.58) Pr^0.3.
// The range is Re [0.1,1e5].
// Finite positive inputs are checked in order (InvalidInputError); invalid Nu gives NoValueError.
func FandCylinderNusselt[T Float](re, pr T) (Estimate[T], error) {
	if err := checkCrossFlow(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	inner := T(T(0.35)+T(T(0.34)*sqrt(re))) + T(T(0.15)*powf(re, T(0.58)))
	nu := inner * powf(pr, T(0.3))
	return rangeCheck[T]{}.within("re", re, 0.1, 1e5).value(nu)
}

// PerkinsLeppertCylinderNusselt returns dimensionless mean Nu = (0.31 Re^0.5+0.11 Re^0.67)
// Pr^0.4 viscosityRatio^0.25. Ranges: Re [2e3,1.2e5], Pr [1,7].
// Finite positive inputs are checked in order (InvalidInputError); invalid Nu gives NoValueError.
func PerkinsLeppertCylinderNusselt[T Float](re, pr, viscosityRatio T) (Estimate[T], error) {
	if err := checkCrossFlow(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("viscosity_ratio", viscosityRatio, false); err != nil {
		return Estimate[T]{}, err
	}
	inner := T(T(0.31)*sqrt(re)) + T(T(0.11)*powf(re, T(0.67)))
	nu := T(inner*powf(pr, T(0.4))) * sqrt(sqrt(viscosityRatio))
	return rangeCheck[T]{}.within("re", re, 2e3, 1.2e5).within("pr", pr, 1, 7).value(nu)
}

// SanitjaiGoldsteinCylinderNusselt returns dimensionless mean Nu = 0.446 Re^0.5 Pr^0.35 + 0.528 B^-0.2 Pr^0.42,
// B=6.5^-5 exp(-Re/1000)+(0.031 Re^0.8)^-5. Ranges: Re [2e3,9e4], Pr [0.7,176].
// Finite positive inputs are checked in order (InvalidInputError); invalid Nu gives NoValueError.
func SanitjaiGoldsteinCylinderNusselt[T Float](re, pr T) (Estimate[T], error) {
	if err := checkCrossFlow(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	blend := T(powf(T(6.5), T(-5))*exp(-re/T(1000))) + powf(T(T(0.031)*powf(re, T(0.8))), T(-5))
	nu := T(T(T(0.446)*sqrt(re))*powf(pr, T(0.35))) + T(T(T(0.528)*powf(blend, T(-0.2)))*powf(pr, T(0.42)))
	return rangeCheck[T]{}.within("re", re, 2e3, 9e4).within("pr", pr, 0.7, 176).value(nu)
}
