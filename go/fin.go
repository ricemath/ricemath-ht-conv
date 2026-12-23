package htconv

import "math"

func finEfficiency[T Float](ml, tip T) (Estimate[T], error) {
	if err := checkInput("ml", ml, true); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("tip_parameter", tip, true); err != nil {
		return Estimate[T]{}, err
	}
	if ml == 0 {
		return rangeCheck[T]{}.value(1)
	}
	e := expM1(-(2 * ml))
	t := -e / (2 + e)
	var value T
	switch {
	case tip == 0:
		value = t / ml
	case tip >= ml:
		value = ((1 + t/tip) / (1 + ml/tip)) / (1 + T(tip*t))
	default:
		value = ((t/ml + tip/ml) / (1 + tip/ml)) / (1 + T(tip*t))
	}
	return rangeCheck[T]{}.value(value)
}

// StraightFinEfficiencyAdiabaticTip returns dimensionless lateral-area efficiency for finite ml=m*L >= 0.
func StraightFinEfficiencyAdiabaticTip[T Float](ml T) (Estimate[T], error) {
	return finEfficiency(ml, 0)
}

// StraightFinEfficiencyConvectiveTip includes tip heat transfer; ml and tipParameter=h_tip/(m*k) are finite and nonnegative.
func StraightFinEfficiencyConvectiveTip[T Float](ml, tipParameter T) (Estimate[T], error) {
	return finEfficiency(ml, tipParameter)
}

// PinFinEfficiencyAdiabaticTip uses ml=L*sqrt(4*h/(k*diameter)), finite and nonnegative.
func PinFinEfficiencyAdiabaticTip[T Float](ml T) (Estimate[T], error) { return finEfficiency(ml, 0) }

// PinFinEfficiencyConvectiveTip includes the circular tip with dimensionless nonnegative inputs.
func PinFinEfficiencyConvectiveTip[T Float](ml, tipParameter T) (Estimate[T], error) {
	return finEfficiency(ml, tipParameter)
}

func finNonnegative[T Float](v T) (Estimate[T], error) {
	if isFinite(v) && v >= 0 {
		return Estimate[T]{Value: v}, nil
	}
	return Estimate[T]{}, &NoValueError{Reason: "the result is not finite and nonnegative"}
}

// CorrectedFinLength returns length+A_tip/P in the common length unit; both inputs may be zero.
func CorrectedFinLength[T Float](length, areaOverPerimeter T) (Estimate[T], error) {
	if err := checkInput("length", length, true); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("area_over_perimeter", areaOverPerimeter, true); err != nil {
		return Estimate[T]{}, err
	}
	return finNonnegative(length + areaOverPerimeter)
}

// OverallSurfaceEfficiency returns dimensionless efficiency, including zero; areas use the same squared-length unit.
func OverallSurfaceEfficiency[T Float](finEfficiency, finArea, totalArea T) (Estimate[T], error) {
	if err := checkInput("fin_efficiency", finEfficiency, true); err != nil {
		return Estimate[T]{}, err
	}
	if finEfficiency > 1 {
		return Estimate[T]{}, &InvalidInputError{Name: "fin_efficiency", Reason: "must be at most 1"}
	}
	if err := checkInput("fin_area", finArea, true); err != nil {
		return Estimate[T]{}, err
	}
	if isFinite(totalArea) && totalArea > 0 && finArea > totalArea {
		return Estimate[T]{}, &InvalidInputError{Name: "fin_area", Reason: "must not exceed total_area"}
	}
	if err := checkInput("total_area", totalArea, false); err != nil {
		return Estimate[T]{}, err
	}
	return finNonnegative((totalArea-finArea)/totalArea + T((finArea/totalArea)*finEfficiency))
}

// AnnularFinEfficiencyAdiabaticTip returns efficiency of both faces; innerMr>0 and outerMr>=innerMr are finite.
func AnnularFinEfficiencyAdiabaticTip[T Float](innerMr, outerMr T) (Estimate[T], error) {
	return AnnularFinEfficiencyConvectiveTip(innerMr, outerMr, 0)
}

// AnnularFinEfficiencyConvectiveTip includes the rim; tipParameter=h_tip/(m*k) is finite and nonnegative.
func AnnularFinEfficiencyConvectiveTip[T Float](innerMr, outerMr, tipParameter T) (Estimate[T], error) {
	if err := checkInput("inner_mr", innerMr, false); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("outer_mr", outerMr, false); err != nil {
		return Estimate[T]{}, err
	}
	if outerMr < innerMr {
		return Estimate[T]{}, &InvalidInputError{Name: "outer_mr", Reason: "must be at least inner_mr"}
	}
	if err := checkInput("tip_parameter", tipParameter, true); err != nil {
		return Estimate[T]{}, err
	}
	if innerMr == outerMr {
		return rangeCheck[T]{}.value(1)
	}
	xi, xo, b := float64(innerMr), float64(outerMr), float64(tipParameter)
	delta := xo - xi
	area := float64(delta*(0.5+float64(0.5*(xo/xi)))) + float64(b*(xo/xi))
	var value float64
	if delta < 0.01 && delta < 0.01*xo {
		value = annularShort(xo, delta, b, area)
	} else {
		i0, i1, k0, k1 := finScaled(xi)
		i0o, i1o, k0o, k1o := finScaled(xo)
		var c, d float64
		if b > 1 {
			c, d = k1o/b-k0o, i1o/b+i0o
		} else {
			c, d = k1o-float64(b*k0o), i1o+float64(b*i0o)
		}
		decay := math.Exp(-2 * delta)
		value = ((float64(d*k1) - float64(c*i1*decay)) / (float64(d*k0) + float64(c*i0*decay))) / area
	}
	return rangeCheck[T]{}.value(T(value))
}

func annularShort(xo, delta, b, area float64) float64 {
	if delta*delta == 0 && b == 0 {
		return 1
	}
	z := -delta / xo
	previous := 0.0
	current := 1.0
	next := b * delta
	if b > 1 {
		current = 1 / b
		next = delta
	}
	value := current + next
	weighted := next
	for j := 0.0; j < 40; j++ {
		term := (float64(delta*delta*(current+float64(z*previous))) - float64((j+1)*(j+1)*z*next)) / ((j + 2) * (j + 1))
		value += term
		weighted += float64((j + 2) * term)
		previous, current, next = current, next, term
	}
	return (weighted / (delta * area)) / value
}

// Scaled Bessel series and backward continuation follow src/bessel_mod.rs.
func finAsymptotic(x, order float64, growing bool) float64 {
	term, sum := 1.0, 1.0
	for j := 1.0; j <= 128; j++ {
		odd := float64(2*j) - 1
		sign := 1.0
		if growing {
			sign = -1
		}
		next := term * (sign * (float64(4*order*order) - float64(odd*odd)) / (8 * j)) / x
		if math.Abs(next) > math.Abs(term) {
			break
		}
		term = next
		sum += term
		if math.Abs(term) <= 0x1p-52*math.Abs(sum)/4 {
			break
		}
	}
	root := math.Sqrt(x)
	if growing {
		return (sum / math.Sqrt(2*math.Pi)) / root
	}
	return (sum * math.Sqrt(math.Pi/2)) / root
}

func finISeries(x float64, order int) float64 {
	term := 1.0
	if order != 0 {
		term = x / 2
	}
	sum := term
	for j := 1; j <= 256; j++ {
		divisor := float64(j) * float64(j+order)
		term *= (x / 2) * (x / 2) / divisor
		sum += term
		if term <= 0x1p-52*sum/4 {
			break
		}
	}
	return sum * math.Exp(-x)
}

func finScaled(target float64) (scaledI0, scaledI1, scaledK0, scaledK1 float64) {
	if target >= 32 {
		return finAsymptotic(target, 0, true), finAsymptotic(target, 1, true), finAsymptotic(target, 0, false), finAsymptotic(target, 1, false)
	}
	x := 32.0
	f := finAsymptotic(x, 0, false)
	k1 := finAsymptotic(x, 1, false)
	for x > target {
		next := math.Max(x*(7.0/8.0), target)
		if next >= x {
			next = target
		}
		z := (next - x) / x
		previous := f
		current := x * (f - k1)
		value := previous + float64(current*z)
		derivative := current
		power := z
		for j := 0.0; j < 80; j++ {
			coefficient := (float64(x*(float64(2*j)+1)*previous) - float64((j+1)*(j+1-float64(2*x))*current)) / ((j + 2) * (j + 1))
			derivative += float64((j + 2) * coefficient * power)
			power *= z
			value += float64(coefficient * power)
			previous, current = current, coefficient
		}
		f = value
		k1 = f - derivative/x
		x = next
	}
	return finISeries(target, 0), finISeries(target, 1), f, k1
}
