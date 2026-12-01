//! Laminar flow in a circular tube with a thermal entry length: the Hausen and the
//! Sieder-Tate correlations.
//!
//! Row `INTERNAL-LAMINAR-ENTRY`. Spec: `spec/internal_laminar.yaml`.
//! Replay and property tests: `tests/internal_laminar.rs`.
//!
//! Function signatures (the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn hausen_nusselt<T: Float>(re: T, pr: T, d_over_l: T) -> Result<Estimate<T>, Error>
//! pub fn sieder_tate_laminar_nusselt<T: Float>(re: T, pr: T, d_over_l: T, viscosity_ratio: T) -> Result<Estimate<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. Each function returns `Result<Estimate<T>, Error>` (`crate::Estimate`,
//! `crate::Error`).
//!
//! Inputs, checked first in the order of the arguments with
//! `crate::error::check_input(name, v, zero_allowed)`: `re`, `pr` and `viscosity_ratio`
//! finite and greater than 0 (`zero_allowed = false`); `d_over_l` finite and at least 0
//! (`zero_allowed = true`). `d_over_l` is the inner diameter over the tube length,
//! `viscosity_ratio` is `mu_bulk / mu_wall`. Both give the mean Nusselt number over the length
//! for a constant wall temperature; the Hausen form assumes a developed velocity profile.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`, `pow` is `Float::powf`,
//! `cbrt`, `sqrt`, `ln`, `ln_1p`, `exp_m1` are the `Float` methods):
//!
//! ```text
//! hausen:       gz = (d_over_l * re) * pr;  g13 = cbrt(gz)
//!               nu = c(3.66) + (c(0.0668) * gz) / (1 + c(0.04) * (g13 * g13))
//! sieder_tate:  g = cbrt((d_over_l * re) * pr) * pow(viscosity_ratio, c(0.14))
//!               nu = c(1.86) * g          (d_over_l = 0 gives 0: NoValue)
//! ```
//!
//! Validity range: build it with `crate::estimate::Range` in the order given (`Range::new()`
//! then `.at_least(name, v, lo)`, `.at_most(name, v, hi)` or `.within(name, v, lo, hi)`, the
//! bounds as `f64` literals), and end with `.value(nu)`: it gives `Error::NoValue` when the
//! value is not finite or not greater than 0 (for example an overflow, or a NaN that the
//! method sets for a stated no-value case), else the `Estimate` with the flag.
//! Ranges: `hausen_nusselt`: `at_most("re", re, 2300)`. `sieder_tate_laminar_nusselt`:
//! `at_most("re", re, 2300)`, `within("pr", pr, 0.48, 16700)`,
//! `within("viscosity_ratio", viscosity_ratio, 0.0044, 9.75)`, `at_least("gz", g, 2.0)`.
//!
//! Property: `hausen_nusselt` at `d_over_l = 0` is 3.66 (the fully developed value).

use crate::error::{Error, check_input};
use crate::estimate::{Estimate, Range};
use crate::float::Float;

/// The mean Hausen Nusselt number, `3.66 + 0.0668 Gz / (1 + 0.04 Gz^(2/3))`,
/// where `Gz = (D/L) Re Pr`.
///
/// The characteristic length of `Nu = h D / k` and `re` is the inner tube diameter `D`.
/// This form assumes a developed velocity profile and constant wall temperature.
/// `re` and `pr` must be finite and greater than zero; `d_over_l = D/L` must be
/// finite and at least zero. Validity range: `re <= 2300`; extrapolations are flagged.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain, checked in argument order;
/// [`Error::NoValue`] if the computed value is not finite and greater than zero.
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::internal_laminar::hausen_nusselt;
/// // Zero diameter-to-length ratio gives the fully developed limit.
/// let nu = hausen_nusselt(1000.0_f64, 1.0, 0.0).unwrap();
/// assert_eq!(nu.value, 3.66);
/// assert!(nu.in_range());
/// ```
pub fn hausen_nusselt<T: Float>(re: T, pr: T, d_over_l: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    check_input("d_over_l", d_over_l, true)?;
    let gz = (d_over_l * re) * pr;
    let g13 = gz.cbrt();
    let nu =
        T::from_f64(3.66) + (T::from_f64(0.0668) * gz) / (T::ONE + T::from_f64(0.04) * (g13 * g13));
    Range::new().at_most("re", re, 2300.0).value(nu)
}

/// The mean Sieder-Tate Nusselt number, `1.86 Gz^(1/3) (mu_bulk/mu_wall)^0.14`,
/// where `Gz = (D/L) Re Pr`, for a constant wall temperature.
///
/// The characteristic length of `Nu = h D / k` and `re` is the inner tube diameter `D`.
/// `re`, `pr`, and `viscosity_ratio = mu_bulk/mu_wall` must be finite and greater than
/// zero; `d_over_l = D/L` must be finite and at least zero. Validity ranges, checked
/// in order: `re <= 2300`, `0.48 <= pr <= 16700`, `0.0044 <= viscosity_ratio <= 9.75`,
/// and `Gz^(1/3) viscosity_ratio^0.14 >= 2` (flag name `"gz"`).
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain, checked in argument order;
/// [`Error::NoValue`] if the computed value is not finite and greater than zero,
/// including when `d_over_l = 0`.
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::internal_laminar::sieder_tate_laminar_nusselt;
/// // Gz = 8 and viscosity ratio = 1 give Nu = 1.86 * 2.
/// let nu = sieder_tate_laminar_nusselt(1000.0_f64, 1.0, 0.008, 1.0).unwrap();
/// assert!((nu.value - 3.72).abs() < 1e-12);
/// assert!(nu.in_range());
/// ```
pub fn sieder_tate_laminar_nusselt<T: Float>(
    re: T,
    pr: T,
    d_over_l: T,
    viscosity_ratio: T,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    check_input("d_over_l", d_over_l, true)?;
    check_input("viscosity_ratio", viscosity_ratio, false)?;
    let g = ((d_over_l * re) * pr).cbrt() * viscosity_ratio.powf(T::from_f64(0.14));
    let nu = T::from_f64(1.86) * g;
    Range::new()
        .at_most("re", re, 2300.0)
        .within("pr", pr, 0.48, 16700.0)
        .within("viscosity_ratio", viscosity_ratio, 0.0044, 9.75)
        .at_least("gz", g, 2.0)
        .value(nu)
}

/// Fully developed laminar rectangular duct Nusselt number using the Shah-London T form.
pub fn shah_london_rectangular_nusselt_t<T: Float>(aspect: T) -> Result<Estimate<T>, Error> {
    check_input("aspect", aspect, true)?;
    if aspect > T::ONE {
        return Err(Error::InvalidInput {
            name: "aspect",
            reason: "must be at most 1",
        });
    }
    let a = aspect;
    let poly = T::from_f64(-0.548);
    let poly = T::from_f64(2.702) + a * poly;
    let poly = T::from_f64(-5.119) + a * poly;
    let poly = T::from_f64(4.970) + a * poly;
    let poly = T::from_f64(-2.610) + a * poly;
    let nu = T::from_f64(7.541) * (T::ONE + a * poly);
    Range::new().value(nu)
}

/// Fully developed laminar rectangular duct Nusselt number using the Shah-London H1 form.
pub fn shah_london_rectangular_nusselt_h1<T: Float>(aspect: T) -> Result<Estimate<T>, Error> {
    check_input("aspect", aspect, true)?;
    if aspect > T::ONE {
        return Err(Error::InvalidInput {
            name: "aspect",
            reason: "must be at most 1",
        });
    }
    let a = aspect;
    let poly = T::from_f64(-0.1861);
    let poly = T::from_f64(1.0578) + a * poly;
    let poly = T::from_f64(-2.4765) + a * poly;
    let poly = T::from_f64(3.0853) + a * poly;
    let poly = T::from_f64(-2.0421) + a * poly;
    let nu = T::from_f64(8.235) * (T::ONE + a * poly);
    Range::new().value(nu)
}

/// Hydraulic diameter of a rectangular duct, `2 width height / (width + height)`.
pub fn rectangular_hydraulic_diameter<T: Float>(width: T, height: T) -> Result<T, Error> {
    check_input("width", width, false)?;
    check_input("height", height, false)?;
    let value = (T::TWO * width * height) / (width + height);
    if value.is_finite() && value > T::ZERO {
        Ok(value)
    } else {
        Err(Error::NoValue {
            reason: "hydraulic diameter is not finite and positive",
        })
    }
}
