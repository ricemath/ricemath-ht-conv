package htconv

// DittusBoelterNusselt returns dimensionless Nu = 0.023 re^0.8 pr^n,
// with n = 0.4 for heating and 0.3 for cooling the fluid.
// Nonpositive/nonfinite re or pr gives InvalidInputError; invalid Nu gives NoValueError.
func DittusBoelterNusselt[T Float](re, pr T, heatFlow HeatFlow) (Estimate[T], error) {
	if err := checkPlate(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	n := T(0.4)
	if heatFlow == HeatFlowFromFluid {
		n = T(0.3)
	}
	nu := T(T(0.023)*powf(re, T(0.8))) * powf(pr, n)
	return rangeCheck[T]{}.atLeast("re", re, 1e4).within("pr", pr, 0.6, 160).value(nu)
}

// GnielinskiNusselt returns dimensionless Nu = (fd/8)(re-1000)pr /
// (1 + 12.7 sqrt(fd/8)(pr^(2/3)-1)), using the Darcy friction factor fd.
// Nonpositive/nonfinite inputs give InvalidInputError; invalid numerator, denominator or Nu gives NoValueError.
func GnielinskiNusselt[T Float](re, pr, fd T) (Estimate[T], error) {
	if err := checkPlate(re, pr); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("fd", fd, false); err != nil {
		return Estimate[T]{}, err
	}
	f8 := fd / T(8)
	num := T(f8*(re-T(1000))) * pr
	pr23m1 := expM1(T(2.0/3.0) * ln(pr))
	den := T(1) + T(T(T(12.7)*sqrt(f8))*pr23m1)
	nu := T(0)
	if num > 0 && den > 0 {
		nu = num / den
	}
	return rangeCheck[T]{}.within("re", re, 3000, 5e6).within("pr", pr, 0.5, 2000).value(nu)
}

// PetukhovFrictionFactor returns dimensionless Darcy fd = (0.790 ln(re)-1.64)^-2.
// Nonpositive/nonfinite re gives InvalidInputError; a nonpositive base or invalid fd gives NoValueError.
func PetukhovFrictionFactor[T Float](re T) (Estimate[T], error) {
	if err := checkInput("re", re, false); err != nil {
		return Estimate[T]{}, err
	}
	b := T(T(0.790)*ln(re)) - T(1.64)
	fd := T(0)
	if b > 0 {
		fd = T(1) / (b * b)
	}
	return rangeCheck[T]{}.within("re", re, 3000, 5e6).value(fd)
}

func checkRoughness[T Float](re, rr T) error {
	if err := checkInput("re", re, false); err != nil {
		return err
	}
	return checkInput("rel_roughness", rr, true)
}

func haalandY[T Float](re, rr T) T {
	return -T(1.8) * (ln(powf(rr/T(3.7), T(1.11))+T(6.9)/re) / ln(T(10)))
}

// HaalandFrictionFactor returns dimensionless Darcy fd = [-1.8 log10((relRoughness/3.7)^1.11+6.9/re)]^-2.
// Nonpositive/nonfinite re or negative/nonfinite roughness gives InvalidInputError; invalid fd gives NoValueError.
func HaalandFrictionFactor[T Float](re, relRoughness T) (Estimate[T], error) {
	if err := checkRoughness(re, relRoughness); err != nil {
		return Estimate[T]{}, err
	}
	y := haalandY(re, relRoughness)
	return rangeCheck[T]{}.within("re", re, 4000, 1e8).within("rel_roughness", relRoughness, 0, 0.05).value(T(1) / (y * y))
}

// SwameeJainFrictionFactor returns dimensionless Darcy fd = 0.25/log10(relRoughness/3.7+5.74/re^0.9)^2.
// Nonpositive/nonfinite re or negative/nonfinite roughness gives InvalidInputError; invalid fd gives NoValueError.
func SwameeJainFrictionFactor[T Float](re, relRoughness T) (Estimate[T], error) {
	if err := checkRoughness(re, relRoughness); err != nil {
		return Estimate[T]{}, err
	}
	b := ln(relRoughness/T(3.7)+T(5.74)/powf(re, T(0.9))) / ln(T(10))
	return rangeCheck[T]{}.within("re", re, 5000, 1e8).within("rel_roughness", relRoughness, 1e-6, 0.05).value(T(0.25) / (b * b))
}

// ColebrookFrictionFactor returns dimensionless Darcy fd = 1/y^2, solving
// y + 2 log10(relRoughness/3.7+2.51 y/re) = 0 by at most 50 Newton steps.
// Nonpositive/nonfinite re or negative/nonfinite roughness gives InvalidInputError;
// failed convergence or invalid fd gives NoValueError.
func ColebrookFrictionFactor[T Float](re, relRoughness T) (Estimate[T], error) {
	if err := checkRoughness(re, relRoughness); err != nil {
		return Estimate[T]{}, err
	}
	y := haalandY(re, relRoughness)
	l10 := ln(T(10))
	for i := 0; i < 50; i++ {
		a := relRoughness/T(3.7) + T(T(2.51)*y)/re
		dy := (y + T(T(2)*(ln(a)/l10))) / (T(1) + (T(2)*(T(2.51)/re))/(l10*a))
		y -= dy
		if abs(dy) <= T(T(4)*epsilon[T]())*y && y > 0 && isFinite(y) {
			return rangeCheck[T]{}.within("re", re, 4000, 1e8).within("rel_roughness", relRoughness, 0, 0.05).value(T(1) / (y * y))
		}
	}
	return Estimate[T]{}, &NoValueError{Reason: "Colebrook iteration did not converge"}
}
