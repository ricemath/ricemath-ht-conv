//! The error type of every function, and the shared input check.
//!
//! Design point C3 (`PLAN.md`). The check is crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain (for example a Reynolds
    /// number that is not greater than 0, or a diameter ratio that is not greater than 1).
    InvalidInput {
        /// The name of the argument (for example `"re"`, `"pr"`, `"fd"`, `"ra"`, `"rows"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the correlation gives no finite positive value there (for
    /// example the Gnielinski correlation at a Reynolds number of 1000 or less).
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// An input is outside the validity range of the correlation. Only
    /// [`Estimate::checked`](crate::Estimate::checked) gives this error: the functions
    /// themselves return the value with the flag.
    OutOfRange {
        /// The name of the first input (or derived group, for example `"pe"`) outside the
        /// range.
        name: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::OutOfRange { name } => {
                write!(f, "{name} is outside the validity range of the correlation")
            }
        }
    }
}

impl core::error::Error for Error {}

/// Checks an input: finite and greater than 0, or, with `zero_allowed`, finite and at least 0.
pub(crate) fn check_input<T: Float>(
    name: &'static str,
    v: T,
    zero_allowed: bool,
) -> Result<(), Error> {
    let ok = v.is_finite() && (v > T::ZERO || (zero_allowed && v >= T::ZERO));
    if ok {
        Ok(())
    } else if zero_allowed {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and at least 0",
        })
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and greater than 0",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_input};

    #[test]
    fn checks() {
        assert_eq!(check_input("re", 1e-300_f64, false), Ok(()));
        assert_eq!(check_input("ra", 0.0_f32, true), Ok(()));
        assert_eq!(check_input("ra", -0.0_f64, true), Ok(()));
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                check_input("re", bad, false),
                Err(Error::InvalidInput { name: "re", .. })
            ));
        }
        for bad in [-1e-30_f32, f32::NAN, f32::NEG_INFINITY] {
            assert!(matches!(
                check_input("ra", bad, true),
                Err(Error::InvalidInput { name: "ra", .. })
            ));
        }
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "re",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input re: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::OutOfRange { name: "pe" }.to_string(),
            "pe is outside the validity range of the correlation"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
