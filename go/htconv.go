// Package htconv provides convection heat-transfer correlations, porting the
// Rust crate ricemath-ht-conv in this repository. Inputs and outputs are
// dimensionless groups (Reynolds, Prandtl, Rayleigh numbers and ratios of lengths).
// Form groups using one consistent set of units; each function documents its
// characteristic length.
package htconv

// Version is the version of the corresponding Rust crate.
const Version = "0.1.1"

// Float permits both floating-point widths and types with those underlying types.
type Float interface{ ~float32 | ~float64 }
