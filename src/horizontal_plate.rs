//! Natural convection on a horizontal plate: the `McAdams` correlations for the hot surface
//! up and the hot surface down.
//!
//! Row `HORIZONTAL-PLATE-NATURAL`. Spec: `spec/horizontal_plate.yaml`.
//! Replay and property tests: `tests/horizontal_plate.rs`.
//!
//! Public functions (the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn horizontal_plate_upper_hot_nusselt<T: Float>(ra: T) -> Result<Estimate<T>, Error>
//! pub fn horizontal_plate_lower_hot_nusselt<T: Float>(ra: T) -> Result<Estimate<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. Each function returns `Result<Estimate<T>, Error>` (`crate::Estimate`,
//! `crate::Error`).
//!
//! Input, checked first with `crate::error::check_input("ra", ra, true)`: finite and at
//! least 0. `ra` is based on `L = A / P` (plate area over perimeter). `upper_hot`: the hot
//! surface faces up, or the cold surface faces down. `lower_hot`: the hot surface faces down,
//! or the cold surface faces up. `ra = 0` gives 0: `NoValue`.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`, `pow` is `Float::powf`,
//! `cbrt`, `sqrt`, `ln`, `ln_1p`, `exp_m1` are the `Float` methods):
//!
//! ```text
//! upper hot:  ra <= c(1e7):  nu = c(0.54) * sqrt(sqrt(ra));  else nu = c(0.15) * cbrt(ra)
//! lower hot:  nu = c(0.27) * sqrt(sqrt(ra))
//! ```
//!
//! Validity range: build it with `crate::estimate::Range` in the order given (`Range::new()`
//! then `.at_least(name, v, lo)`, `.at_most(name, v, hi)` or `.within(name, v, lo, hi)`, the
//! bounds as `f64` literals), and end with `.value(nu)`: it gives `Error::NoValue` when the
//! value is not finite or not greater than 0 (for example an overflow, or a NaN that the
//! method sets for a stated no-value case), else the `Estimate` with the flag.
//! Ranges: upper hot: `within("ra", ra, 1e4, 1e11)`. lower hot: `within("ra", ra, 1e5, 1e10)`.

use crate::error::{Error, check_input};
use crate::estimate::{Estimate, Range};
use crate::float::Float;
use crate::uncertain::{Analysis, gradient_of, near, uncertain_fn, uncertain_smooth};

/// The mean Nusselt number for a hot horizontal surface facing up (or a cold surface down).
///
/// The `McAdams` form is `Nu = 0.54 Ra^(1/4)` for `ra <= 1e7`, and
/// `Nu = 0.15 Ra^(1/3)` above it. The two forms have an upward jump at the transition.
/// # Usage
///
/// Use for a hot surface facing up or a cold surface facing down; for the other two cases
/// use [`horizontal_plate_lower_hot_nusselt`].
/// `ra` is dimensionless, based on `L = A / P` (plate area over perimeter), finite and
/// `>= 0`. Works with `f32` and `f64`.
/// Validity range: `1e4 <= ra <= 1e11`, else the flag `"ra"`.
/// Common mistakes: basing `ra` on the side length, or choosing the wrong surface direction.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"ra"` for negative or nonfinite inputs;
/// [`Error::NoValue`] when the result is not finite and positive, including `ra = 0`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::horizontal_plate_upper_hot_nusselt;
///
/// fn main() -> Result<(), ricemath_ht_conv::Error> {
///     let nu = horizontal_plate_upper_hot_nusselt(1e8_f64)?;
///     assert!((nu.value - 69.62).abs() < 0.01);
///     assert!(nu.in_range());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`horizontal_plate_lower_hot_nusselt`]: hot surface down or cold surface up.
/// - [`churchill_chu_vertical_plate_nusselt`](crate::churchill_chu_vertical_plate_nusselt):
///   a vertical plate.
/// - Reading aid, not a source: [natural convection](https://en.wikipedia.org/wiki/Natural_convection) on English Wikipedia.
///
/// # References
///
/// - Lloyd and Moran (1974), missing (not read).
/// - Method inside the function: [docs/methods/horizontal_plate.md#horizontal_plate_upper_hot_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/horizontal_plate.md#horizontal_plate_upper_hot_nusselt).
/// - Status: not complete: no source with a locator was read (Lloyd and Moran 1974 was not read).
pub fn horizontal_plate_upper_hot_nusselt<T: Float>(ra: T) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    let nu = if ra <= T::from_f64(1e7) {
        T::from_f64(0.54) * ra.sqrt().sqrt()
    } else {
        T::from_f64(0.15) * ra.cbrt()
    };
    Range::new().within("ra", ra, 1e4, 1e11).value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(horizontal_plate_upper_hot_nusselt::<f64>(ra.to_f64())?.value)
        } else {
            nu
        },
    )
}

/// The mean Nusselt number for a hot horizontal surface facing down (or a cold surface up).
///
/// The `McAdams` form is `Nu = 0.27 Ra^(1/4)`.
///
/// # Usage
///
/// Use for a hot surface facing down or a cold surface facing up; for the other two cases
/// use [`horizontal_plate_upper_hot_nusselt`].
/// `ra` is dimensionless, based on `L = A / P` (plate area over perimeter), finite and
/// `>= 0`. Works with `f32` and `f64`.
/// Validity range: `1e5 <= ra <= 1e10`, else the flag `"ra"`.
/// Common mistakes: basing `ra` on the side length, or choosing the wrong surface direction.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"ra"` for negative or nonfinite inputs;
/// [`Error::NoValue`] when the result is not finite and positive, including `ra = 0`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::horizontal_plate_lower_hot_nusselt;
///
/// fn main() -> Result<(), ricemath_ht_conv::Error> {
///     let nu = horizontal_plate_lower_hot_nusselt(1e8_f64)?;
///     assert!((nu.value - 27.0).abs() < 1e-12);
///     assert!(nu.in_range());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`horizontal_plate_upper_hot_nusselt`]: hot surface up or cold surface down.
/// - [`churchill_chu_vertical_plate_nusselt`](crate::churchill_chu_vertical_plate_nusselt):
///   a vertical plate.
/// - Reading aid, not a source: [natural convection](https://en.wikipedia.org/wiki/Natural_convection) on English Wikipedia.
///
/// # References
///
/// - Lloyd and Moran (1974), missing (not read).
/// - Method inside the function: [docs/methods/horizontal_plate.md#horizontal_plate_lower_hot_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/horizontal_plate.md#horizontal_plate_lower_hot_nusselt).
/// - Status: not complete: no source with a locator was read (Lloyd and Moran 1974 was not read).
pub fn horizontal_plate_lower_hot_nusselt<T: Float>(ra: T) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    let nu = T::from_f64(0.27) * ra.sqrt().sqrt();
    Range::new().within("ra", ra, 1e5, 1e10).value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(horizontal_plate_lower_hot_nusselt::<f64>(ra.to_f64())?.value)
        } else {
            nu
        },
    )
}

/// The upper-hot formula for `ra <= 1e7` (side 0) or above (side 1).
fn upper_side<T: Float>(ra: T, side: usize) -> T {
    if side == 0 {
        T::from_f64(0.54) * ra.sqrt().sqrt()
    } else {
        T::from_f64(0.15) * ra.cbrt()
    }
}

/// A jump at `ra = 1e7`: near it both sides are candidates and the engine decides.
fn upper_analysis(x: [f64; 1], cov: [[f64; 1]; 1]) -> Analysis<1> {
    let first = usize::from(x[0] > 1e7);
    let mut an = Analysis::empty();
    let mut sides = [first == 0, first == 1];
    if near(x[0], 1e7, libm::sqrt(cov[0][0])) {
        sides = [true, true];
        an.step = libm::fabs(upper_side(1e7_f64, 1) - upper_side(1e7_f64, 0));
        an.seam = Some("ra");
    }
    for (side, on) in sides.iter().enumerate() {
        if *on {
            an.push(gradient_of(&x, |d| upper_side(d[0], side)));
        }
    }
    an
}

uncertain_fn!(
    horizontal_plate_upper_hot_nusselt_u,
    horizontal_plate_upper_hot_nusselt_propagate,
    horizontal_plate_upper_hot_nusselt,
    1,
    [ra],
    |x, c| Ok(upper_analysis(*x, *c))
);
uncertain_smooth!(
    horizontal_plate_lower_hot_nusselt_u,
    horizontal_plate_lower_hot_nusselt_propagate,
    horizontal_plate_lower_hot_nusselt,
    1,
    [ra]
);

#[rustfmt::skip]
#[path = "generated/horizontal_plate.rs"]
mod forms;
pub use forms::*;
