package htconv

func checkLaminar[T Float](re, pr, dOverL T) error {
	if err := checkPlate(re, pr); err != nil {
		return err
	}
	return checkInput("d_over_l", dOverL, true)
}

// HausenNusselt returns dimensionless mean Nu = 3.66 + 0.0668 Gz /
// (1 + 0.04 Gz^(2/3)), Gz = (dOverL*re)*pr, at constant wall temperature.
// Finite re, pr > 0 and dOverL >= 0 are checked in order (InvalidInputError);
// nonfinite/nonpositive output gives NoValueError. Range: re <= 2300.
func HausenNusselt[T Float](re, pr, dOverL T) (Estimate[T], error) {
	if err := checkLaminar(re, pr, dOverL); err != nil {
		return Estimate[T]{}, err
	}
	gz := T(dOverL*re) * pr
	g13 := cbrt(gz)
	nu := T(3.66) + T(T(T(0.0668)*gz)/T(1+T(T(0.04)*T(g13*g13))))
	return rangeCheck[T]{}.atMost("re", re, 2300).value(nu)
}

// SiederTateLaminarNusselt returns dimensionless mean Nu = 1.86 cbrt(Gz)
// viscosityRatio^0.14, Gz = (dOverL*re)*pr, at constant wall temperature.
// Finite re, pr > 0, dOverL >= 0, viscosityRatio > 0 are checked in order
// (InvalidInputError); nonfinite/nonpositive output gives NoValueError.
// Range: re <= 2300, 0.48 <= pr <= 16700, 0.0044 <= viscosityRatio <= 9.75,
// and cbrt(Gz)*viscosityRatio^0.14 >= 2 (flag gz).
func SiederTateLaminarNusselt[T Float](re, pr, dOverL, viscosityRatio T) (Estimate[T], error) {
	if err := checkLaminar(re, pr, dOverL); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("viscosity_ratio", viscosityRatio, false); err != nil {
		return Estimate[T]{}, err
	}
	g := cbrt(T(dOverL*re)*pr) * powf(viscosityRatio, T(0.14))
	return rangeCheck[T]{}.atMost("re", re, 2300).within("pr", pr, 0.48, 16700).within("viscosity_ratio", viscosityRatio, 0.0044, 9.75).atLeast("gz", g, 2).value(T(1.86) * g)
}

// VdiLaminarMeanNusseltT returns dimensionless mean Nu = cbrt(3.66^3 + 0.7^3
// + (1.615 cbrt(Gz)-0.7)^3 + ((2/(1+22 pr))^(1/6) sqrt(Gz))^3),
// Gz = (re*pr)*dOverL, at constant wall temperature. Finite re, pr > 0 and
// dOverL >= 0 are checked in order (InvalidInputError); invalid output gives
// NoValueError. Range: re <= 2300, 0.1 <= pr <= 1000.
func VdiLaminarMeanNusseltT[T Float](re, pr, dOverL T) (Estimate[T], error) {
	if err := checkLaminar(re, pr, dOverL); err != nil {
		return Estimate[T]{}, err
	}
	gz := T(re*pr) * dOverL
	a := T(T(1.615)*cbrt(gz)) - T(0.7)
	b := powf(T(2)/T(1+T(T(22)*pr)), T(1)/T(6)) * sqrt(gz)
	sum := T(T(T(T(T(3.66)*T(3.66))*T(3.66))+T(T(T(0.7)*T(0.7))*T(0.7)))+T(T(a*a)*a)) + T(T(b*b)*b)
	return rangeCheck[T]{}.atMost("re", re, 2300).within("pr", pr, 0.1, 1000).value(cbrt(sum))
}

// ShahEntryMeanNusseltT returns dimensionless mean Nu at constant wall temperature.
// For x = 1/Gz, Gz = (re*pr)*dOverL: 1.615 cbrt(Gz)-0.7 at x <= 0.005,
// 1.615 cbrt(Gz)-0.2 at x < 0.03, otherwise 3.657 + 0.0499 Gz.
// Finite re, pr > 0 and dOverL >= 0 are checked in order (InvalidInputError);
// invalid output gives NoValueError. Range: re <= 2300.
func ShahEntryMeanNusseltT[T Float](re, pr, dOverL T) (Estimate[T], error) {
	if err := checkLaminar(re, pr, dOverL); err != nil {
		return Estimate[T]{}, err
	}
	gz := T(re*pr) * dOverL
	x := T(1) / gz
	var nu T
	switch {
	case x <= T(0.005):
		nu = T(T(1.615)*cbrt(gz)) - T(0.7)
	case x < T(0.03):
		nu = T(T(1.615)*cbrt(gz)) - T(0.2)
	default:
		nu = T(3.657) + T(T(0.0499)*gz)
	}
	return rangeCheck[T]{}.atMost("re", re, 2300).value(nu)
}

// ShahLondonRectangularNusseltT returns dimensionless fully developed Nu =
// 7.541 (1-2.610 a+4.970 a^2-5.119 a^3+2.702 a^4-0.548 a^5), a = aspect,
// for constant wall temperature. Nonfinite aspect or aspect outside [0,1]
// gives InvalidInputError; nonfinite/nonpositive output gives NoValueError.
func ShahLondonRectangularNusseltT[T Float](aspect T) (Estimate[T], error) {
	return rectangularNusselt(aspect, 7.541, -2.610, 4.970, -5.119, 2.702, -0.548)
}

// ShahLondonRectangularNusseltH1 returns dimensionless fully developed Nu =
// 8.235 (1-2.0421 a+3.0853 a^2-2.4765 a^3+1.0578 a^4-0.1861 a^5), a = aspect,
// for uniform axial heat flux and uniform peripheral wall temperature.
// Nonfinite aspect or aspect outside [0,1] gives InvalidInputError;
// nonfinite/nonpositive output gives NoValueError.
func ShahLondonRectangularNusseltH1[T Float](aspect T) (Estimate[T], error) {
	return rectangularNusselt(aspect, 8.235, -2.0421, 3.0853, -2.4765, 1.0578, -0.1861)
}

func rectangularNusselt[T Float](a T, f, c1, c2, c3, c4, c5 float64) (Estimate[T], error) {
	if err := checkInput("aspect", a, true); err != nil {
		return Estimate[T]{}, err
	}
	if a > 1 {
		return Estimate[T]{}, &InvalidInputError{Name: "aspect", Reason: "must be at most 1"}
	}
	p := T(c4) + T(a*T(c5))
	p = T(c3) + T(a*p)
	p = T(c2) + T(a*p)
	p = T(c1) + T(a*p)
	return rangeCheck[T]{}.value(T(f) * T(1+T(a*p)))
}

// RectangularHydraulicDiameter returns 2*width*height/(width+height), in the
// same length unit as both inputs. Finite positive width and height are checked
// in order (InvalidInputError); nonfinite/nonpositive output gives NoValueError.
func RectangularHydraulicDiameter[T Float](width, height T) (T, error) {
	if err := checkInput("width", width, false); err != nil {
		return 0, err
	}
	if err := checkInput("height", height, false); err != nil {
		return 0, err
	}
	v := T(T(T(2)*width)*height) / T(width+height)
	if isFinite(v) && v > 0 {
		return v, nil
	}
	return 0, &NoValueError{Reason: "hydraulic diameter is not finite and positive"}
}
