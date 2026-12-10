package htconv

// Version is the version of the corresponding Rust crate.
const Version = "0.1.1"

// Float permits both floating-point widths and types with those underlying types.
type Float interface{ ~float32 | ~float64 }
