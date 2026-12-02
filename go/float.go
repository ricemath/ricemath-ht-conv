package htconv

import "math"

// abs is exact, and sqrt is correctly rounded (also after conversion to float32),
// matching libm for finite inputs. NaN payloads are not promised. The remaining
// math wrappers use Go algorithms rather than Rust libm; float32 calls compute
// in float64 before rounding. Correlations must agree within fixture tolerances,
// rather than requiring identical transcendental result bits.
func is32[T Float]() bool {
	v := float64(1 + 0x1p-24)
	return T(v) == 1
}

func epsilon[T Float]() T {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}

func fromF64[T Float](v float64) T { return T(v) }
func toF64[T Float](v T) float64   { return float64(v) }
func isNaN[T Float](v T) bool      { return math.IsNaN(float64(v)) }
func isFinite[T Float](v T) bool   { return !isNaN(v) && !math.IsInf(float64(v), 0) }
func abs[T Float](v T) T           { return T(math.Abs(float64(v))) }
func sqrt[T Float](v T) T          { return T(math.Sqrt(float64(v))) }
func cbrt[T Float](v T) T          { return T(math.Cbrt(float64(v))) }
func powf[T Float](v, p T) T       { return T(math.Pow(float64(v), float64(p))) }
func exp[T Float](v T) T           { return T(math.Exp(float64(v))) }
func expM1[T Float](v T) T         { return T(math.Expm1(float64(v))) }
func ln[T Float](v T) T            { return T(math.Log(float64(v))) }
func ln1p[T Float](v T) T          { return T(math.Log1p(float64(v))) }

func checkInput[T Float](name string, v T, zeroAllowed bool) error {
	if isFinite(v) && (v > 0 || (zeroAllowed && v >= 0)) {
		return nil
	}
	if zeroAllowed {
		return &InvalidInputError{Name: name, Reason: "must be finite and at least 0"}
	}
	return &InvalidInputError{Name: name, Reason: "must be finite and greater than 0"}
}
