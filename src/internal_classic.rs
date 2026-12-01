//! Turbulent flow in a circular tube: the Sieder-Tate, Colburn and Petukhov correlations.
//!
//! Row: `INTERNAL-SIEDER-TATE-COLBURN-PETUKHOV`. Spec: `spec/internal_classic.yaml`.
//! Fixture rows: `tests/fixtures/values.tsv` (and the `_f32` twin), functions
//! `sieder_tate_turbulent_nusselt`, `colburn_nusselt` and `petukhov_nusselt`.
//!
//! The Nusselt number `Nu = h D / k` is based on the inner diameter `D`; the Reynolds number
//! `Re = rho u D / mu` on the mean velocity. Properties are at the mean bulk temperature,
//! except the Sieder-Tate viscosity ratio `mu / mu_s` (bulk over the wall). `fd` is the Darcy
//! friction factor. Method (design point C7 of `PLAN.md`; the tolerance factors of the fixture
//! rows were measured for this operation order, `tools/oracle/mirror.py`; `c(x)` is
//! `T::from_f64(x)`):
//!
//! ```text
//! sieder_tate:  nu = ((c(0.027) * pow(re, c(0.8))) * cbrt(pr)) * pow(viscosity_ratio, c(0.14))
//! colburn:      nu = (c(0.023) * pow(re, c(0.8))) * cbrt(pr)
//! petukhov:     f8 = fd / c(8.0)
//!               den = c(1.07) + (c(12.7) * sqrt(f8)) * exp_m1(c(2.0 / 3.0) * ln(pr))
//!               den <= 0: nu = NaN (NoValue);  else nu = ((f8 * re) * pr) / den
//! ```
//!
//! `exp_m1((2/3) ln Pr)` is `Pr^(2/3) - 1` without the cancellation of the textbook form at
//! `Pr` near 1. Validity ranges (`Estimate::out_of_range`): Sieder-Tate `re >= 1e4`,
//! `0.7 <= pr <= 16700`; Colburn `re >= 1e4`, `0.7 <= pr <= 160`; Petukhov
//! `1e4 <= re <= 5e6`, `0.5 <= pr <= 2000`.

use crate::error::{Error, check_input};
use crate::estimate::{Estimate, Range};
use crate::float::Float;

/// The Nusselt number of the Sieder-Tate correlation for turbulent tube flow,
/// `0.027 Re^0.8 Pr^(1/3) (mu / mu_s)^0.14`.
///
/// `Nu = h D / k` and `re = rho u D / mu` use the inner diameter `D`. `re` and `pr` are the
/// Reynolds and Prandtl numbers at the mean bulk temperature, and `viscosity_ratio` is
/// `mu / mu_s` (each finite and greater than 0). Validity range: `re >= 1e4`,
/// `0.7 <= pr <= 16700`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"`, `"pr"` or `"viscosity_ratio"` for an input outside its
/// domain.
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::internal_classic::sieder_tate_turbulent_nusselt;
/// // Re = 1e5, Pr = 1, mu/mu_s = 1: 0.027 * 1e4 = 270.
/// let nu = sieder_tate_turbulent_nusselt(1e5_f64, 1.0, 1.0).unwrap();
/// assert!((nu.value - 270.0).abs() < 1e-12);
/// assert!(nu.in_range());
/// ```
pub fn sieder_tate_turbulent_nusselt<T: Float>(
    re: T,
    pr: T,
    viscosity_ratio: T,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    check_input("viscosity_ratio", viscosity_ratio, false)?;
    let nu = ((T::from_f64(0.027) * re.powf(T::from_f64(0.8))) * pr.cbrt())
        * viscosity_ratio.powf(T::from_f64(0.14));
    Range::new()
        .at_least("re", re, 1e4)
        .within("pr", pr, 0.7, 16700.0)
        .value(nu)
}

/// The Nusselt number of the Colburn correlation, `0.023 Re^0.8 Pr^(1/3)`.
///
/// `Nu = h D / k` and `re = rho u D / mu` use the inner diameter `D`. `re` and `pr` are the
/// Reynolds and Prandtl numbers at the mean bulk temperature (each finite and greater than 0).
/// Validity range: `re >= 1e4`, `0.7 <= pr <= 160`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"` or `"pr"` for an input outside its domain.
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::internal_classic::colburn_nusselt;
/// // Re = 1e5, Pr = 1: 0.023 * 1e4 = 230.
/// let nu = colburn_nusselt(1e5_f64, 1.0).unwrap();
/// assert!((nu.value - 230.0).abs() < 1e-12);
/// assert!(nu.in_range());
/// ```
pub fn colburn_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    let nu = (T::from_f64(0.023) * re.powf(T::from_f64(0.8))) * pr.cbrt();
    Range::new()
        .at_least("re", re, 1e4)
        .within("pr", pr, 0.7, 160.0)
        .value(nu)
}

/// The Nusselt number of the Petukhov correlation,
/// `(f/8) Re Pr / (1.07 + 12.7 (f/8)^(1/2) (Pr^(2/3) - 1))`.
///
/// `Nu = h D / k` and `re = rho u D / mu` use the inner diameter `D`. `re`, `pr` and the Darcy
/// friction factor `fd` are finite and greater than 0 (for a smooth tube, `fd` from
/// [`petukhov_friction_factor`](crate::internal_turbulent::petukhov_friction_factor)).
/// `Pr^(2/3) - 1` is `exp_m1((2/3) ln Pr)`. Validity range: `1e4 <= re <= 5e6`,
/// `0.5 <= pr <= 2000`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"`, `"pr"` or `"fd"` for an input outside its domain;
/// [`Error::NoValue`] when the denominator is not greater than 0 (a small `pr` with a large
/// `fd`).
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::internal_classic::petukhov_nusselt;
/// // Pr = 1: Pr^(2/3) - 1 = 0, so Nu = (f/8) Re / 1.07.
/// let nu = petukhov_nusselt(1e5_f64, 1.0, 0.02).unwrap();
/// let want = 0.02 / 8.0 * 1e5 / 1.07;
/// assert!((nu.value - want).abs() <= 1e-12 * want);
/// assert!(nu.in_range());
/// ```
pub fn petukhov_nusselt<T: Float>(re: T, pr: T, fd: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    check_input("fd", fd, false)?;
    let f8 = fd / T::from_f64(8.0);
    let pr23m1 = (T::from_f64(2.0 / 3.0) * pr.ln()).exp_m1();
    let den = T::from_f64(1.07) + (T::from_f64(12.7) * f8.sqrt()) * pr23m1;
    let nu = if den > T::ZERO {
        ((f8 * re) * pr) / den
    } else {
        T::NAN
    };
    Range::new()
        .within("re", re, 1e4, 5e6)
        .within("pr", pr, 0.5, 2000.0)
        .value(nu)
}

/// The Nusselt number of the Seban-Shimazaki correlation for liquid-metal turbulent tube flow
/// at constant wall temperature, `5.0 + 0.025 Pe^0.8`.
///
/// `Nu = h D / k` uses the inner diameter `D`. `pe` is the Peclet number `Re Pr` at the bulk
/// temperature (finite and at least 0). Properties are at the bulk temperature, fully developed
/// flow. Validity range: `100 <= pe <= 1e4`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"pe"` for an input that is NaN, infinite or negative.
pub fn seban_shimazaki_nusselt<T: Float>(pe: T) -> Result<Estimate<T>, Error> {
    check_input("pe", pe, true)?;
    let nu = T::from_f64(5.0) + (T::from_f64(0.025) * pe.powf(T::from_f64(0.8)));
    Range::new().within("pe", pe, 100.0, 1e4).value(nu)
}

/// The Nusselt number of the Skupinski correlation for liquid-metal turbulent tube flow at
/// constant heat flux, `4.82 + 0.0185 Pe^0.827`.
///
/// `Nu = h D / k` uses the inner diameter `D`. `pe` is the Peclet number `Re Pr` at the bulk
/// temperature (finite and at least 0). Properties are at the bulk temperature, fully developed
/// flow. Validity range: `100 <= pe <= 1e4`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"pe"` for an input that is NaN, infinite or negative.
pub fn skupinski_nusselt<T: Float>(pe: T) -> Result<Estimate<T>, Error> {
    check_input("pe", pe, true)?;
    let nu = T::from_f64(4.82) + (T::from_f64(0.0185) * pe.powf(T::from_f64(0.827)));
    Range::new().within("pe", pe, 100.0, 1e4).value(nu)
}

/// The Nusselt number of the Lyon correlation for liquid-metal turbulent tube flow at constant
/// heat flux, `7.0 + 0.025 Pe^0.8`.
///
/// `Nu = h D / k` uses the inner diameter `D`. `pe` is the Peclet number `Re Pr` at the bulk
/// temperature (finite and at least 0). Properties are at the bulk temperature, fully developed
/// flow. Validity range: `100 <= pe <= 1e4`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"pe"` for an input that is NaN, infinite or negative.
pub fn lyon_nusselt<T: Float>(pe: T) -> Result<Estimate<T>, Error> {
    check_input("pe", pe, true)?;
    let nu = T::from_f64(7.0) + (T::from_f64(0.025) * pe.powf(T::from_f64(0.8)));
    Range::new().within("pe", pe, 100.0, 1e4).value(nu)
}
