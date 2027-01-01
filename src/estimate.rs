//! The result type of every function: the value and its validity-range flag.
//!
//! Design point C4 (`PLAN.md`). A correlation is a fit to measurements over a stated range of
//! its inputs. Each function computes the value also outside that range (an extrapolation)
//! and names the first input outside it in [`Estimate::out_of_range`]. The caller decides:
//! read [`Estimate::value`], or call [`Estimate::checked`] to turn the flag into
//! [`Error::OutOfRange`].

use crate::error::Error;
use crate::float::Float;

/// A value of a correlation and its validity-range flag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Estimate<T> {
    /// The value of the correlation (finite and greater than 0; fin area helpers also allow 0).
    pub value: T,
    /// `None` when every input is inside the validity range of the correlation; else the
    /// name of the first input (in the order of the arguments, then the derived groups such
    /// as `"pe"` or `"gz"`) that is outside it.
    pub out_of_range: Option<&'static str>,
}

impl<T: Float> Estimate<T> {
    /// True when every input is inside the validity range of the correlation.
    ///
    /// # Usage
    ///
    /// Use to branch on range validity while keeping the estimate; use [`Estimate::checked`]
    /// to turn an out-of-range input into an error.
    /// It takes no input besides the estimate.
    /// Common mistake: reading [`Estimate::value`] without looking at the flag.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_ht_conv::{Estimate, HeatFlow, dittus_boelter_nusselt};
    ///
    /// fn main() -> Result<(), ricemath_ht_conv::Error> {
    ///     let nu: Estimate<f64> = dittus_boelter_nusselt(5e4, 3.0, HeatFlow::ToFluid)?;
    ///     assert!(nu.in_range());
    ///     println!("{:?}", nu.in_range());
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// - [`Estimate::checked`]: returns the value or [`Error::OutOfRange`].
    /// - [`Estimate::out_of_range`]: the name of the first input outside the range.
    #[must_use]
    pub fn in_range(&self) -> bool {
        self.out_of_range.is_none()
    }

    /// The value when every input is inside the validity range.
    ///
    /// # Usage
    ///
    /// Use when an extrapolated value must not be accepted; use [`Estimate::in_range`] to only
    /// test the flag, or read [`Estimate::value`] to accept the extrapolation.
    /// It takes no input besides the estimate.
    /// Common mistake: expecting it to reject invalid inputs; those already fail in the
    /// function that makes the estimate.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] with the name of the first input outside the range.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_ht_conv::{Error, Estimate, HeatFlow, dittus_boelter_nusselt};
    /// let inside = dittus_boelter_nusselt(5e4_f64, 3.0, HeatFlow::ToFluid).unwrap();
    /// assert!(inside.checked().is_ok());
    /// // Re = 2000 is laminar: the value exists, but the correlation does not hold there.
    /// let outside: Estimate<f64> =
    ///     dittus_boelter_nusselt(2000.0, 3.0, HeatFlow::ToFluid).unwrap();
    /// assert_eq!(outside.checked(), Err(Error::OutOfRange { name: "re" }));
    /// println!("{:?}", outside);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Estimate::in_range`]: a boolean test of the same flag.
    /// - [`Estimate::value`]: the value, in range or not.
    pub fn checked(self) -> Result<T, Error> {
        match self.out_of_range {
            None => Ok(self.value),
            Some(name) => Err(Error::OutOfRange { name }),
        }
    }
}

/// The validity-range check of a function (crate-internal): it keeps the first name whose
/// value is outside its bounds. A bound is written as an `f64` and rounded to `T`; a value
/// that is NaN fails every bound.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Range {
    first: Option<&'static str>,
}

impl Range {
    /// No input is outside its range yet.
    pub(crate) const fn new() -> Self {
        Self { first: None }
    }

    /// Keeps `name` when `v < lo` and no earlier name is kept.
    pub(crate) fn at_least<T: Float>(self, name: &'static str, v: T, lo: f64) -> Self {
        let inside = v >= T::from_f64(lo);
        if self.first.is_none() && !inside {
            Self { first: Some(name) }
        } else {
            self
        }
    }

    /// Keeps `name` when `v > hi` and no earlier name is kept.
    pub(crate) fn at_most<T: Float>(self, name: &'static str, v: T, hi: f64) -> Self {
        let inside = v <= T::from_f64(hi);
        if self.first.is_none() && !inside {
            Self { first: Some(name) }
        } else {
            self
        }
    }

    /// Keeps `name` when `v` is outside `[lo, hi]` and no earlier name is kept.
    pub(crate) fn within<T: Float>(self, name: &'static str, v: T, lo: f64, hi: f64) -> Self {
        self.at_least(name, v, lo).at_most(name, v, hi)
    }

    /// The result: `v` with the kept name, when `v` is finite and greater than 0; else
    /// [`Error::NoValue`].
    pub(crate) fn value<T: Float>(self, v: T) -> Result<Estimate<T>, Error> {
        if v.is_finite() && v > T::ZERO {
            Ok(Estimate {
                value: v,
                out_of_range: self.first,
            })
        } else {
            Err(Error::NoValue {
                reason: "the correlation gives no finite value greater than 0 here",
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Estimate, Range};
    use crate::error::Error;

    #[test]
    fn range_keeps_the_first_name() {
        let r = Range::new()
            .at_least("re", 10.0_f64, 100.0)
            .within("pr", -1.0_f64, 0.5, 2.0);
        assert_eq!(r.value(3.0_f64).map(|e| e.out_of_range), Ok(Some("re")));
        let r = Range::new()
            .within("re", 10.0_f32, 1.0, 100.0)
            .at_most("pr", 3.0_f32, 2.0);
        assert_eq!(r.value(1.0_f32).map(|e| e.out_of_range), Ok(Some("pr")));
        let r = Range::new().within("re", f64::NAN, 1.0, 2.0);
        assert_eq!(r.value(1.0_f64).map(|e| e.out_of_range), Ok(Some("re")));
        let r = Range::new().within("re", 1.0_f64, 1.0, 1.0);
        assert_eq!(r.value(1.0_f64).map(|e| e.out_of_range), Ok(None));
    }

    #[test]
    fn value_must_be_finite_and_positive() {
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                Range::new().value(bad),
                Err(Error::NoValue { .. })
            ));
        }
        assert!(Range::new().value(f32::MIN_POSITIVE).is_ok());
    }

    #[test]
    fn checked_and_in_range() {
        let e = Estimate {
            value: 2.0_f64,
            out_of_range: None,
        };
        assert!(e.in_range());
        assert_eq!(e.checked(), Ok(2.0));
        let e = Estimate {
            value: 2.0_f32,
            out_of_range: Some("ra"),
        };
        assert!(!e.in_range());
        assert_eq!(e.checked(), Err(Error::OutOfRange { name: "ra" }));
    }
}
