// Package htconv calculates convection heat-transfer correlations.
//
// The package is a port of the Rust crate ricemath-ht-conv. It has 54 public
// functions. They cover internal flow, flat plates, cylinders and spheres in
// cross flow, natural convection, enclosures, annuli and tube banks.
//
// The package is pure Go. It uses the standard library only. It has no cgo
// and no other module.
//
// Inputs and outputs are dimensionless groups, such as Reynolds, Prandtl and
// Rayleigh numbers, and ratios of lengths. Form the groups with one consistent
// set of units. Each function documents its characteristic length.
//
// # Types
//
// [Float] allows float32 and float64. Most functions return [Estimate]. An
// Estimate holds a Value and an OutOfRange flag. Use [Estimate.InRange] to
// test the flag. Use [Estimate.Checked] to get an error for a flagged result.
// [HeatFlow] and [TubeLayout] are the enumerations.
//
// # Errors
//
// A function returns an error and not a panic. Use errors.Is with
// [ErrInvalidInput], [ErrNoValue] or [ErrOutOfRange]. Use errors.As with
// [InvalidInputError], [NoValueError] or [OutOfRangeError] to read fields.
//
// # Examples
//
// The examples in example_test.go show a call and an error check.
// See also https://github.com/ricemath/ricemath-ht-conv/blob/HEAD/docs/go.md.
package htconv
