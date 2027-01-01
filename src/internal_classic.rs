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
use crate::uncertain::uncertain_smooth;

/// The Nusselt number of the Sieder-Tate correlation for turbulent tube flow,
/// `0.027 Re^0.8 Pr^(1/3) (mu / mu_s)^0.14`.
///
/// # Usage
///
/// Use for turbulent tube flow with a bulk-to-wall viscosity correction; use
/// [`crate::colburn_nusselt`] when that correction is unnecessary.
/// All inputs are dimensionless and finite: `re > 0`, `pr > 0`, `viscosity_ratio > 0`.
/// Use inner diameter for `Nu = h D / k` and `re`, with bulk properties for `re` and `pr`.
/// Validity: `re >= 1e4`, `0.7 <= pr <= 16700`; extrapolations are flagged.
/// Supply `viscosity_ratio = mu_bulk / mu_wall`, keeping both viscosities in the same units.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite or nonpositive `re`, `pr`, or `viscosity_ratio`.
/// [`Error::NoValue`] if evaluation gives a non-finite or nonpositive result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::sieder_tate_turbulent_nusselt;
/// let nu = sieder_tate_turbulent_nusselt(1e5_f64, 1.0, 1.0).unwrap();
/// assert!(nu.in_range());
/// assert!(nu.value > 0.0);
/// ```
///
/// # See also
///
/// - [`crate::colburn_nusselt`]: turbulent form without a viscosity ratio.
/// - [`crate::sieder_tate_laminar_nusselt`]: thermal entry flow in the laminar regime.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Sieder and Tate (1936), eq. (7.40), p. 368 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read).
/// - Lienhard and Lienhard (2024), eq. (7.40), p. 368 (read directly).
/// - Method inside the function: [docs/methods/internal_classic.md#sieder_tate_turbulent_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_classic.md#sieder_tate_turbulent_nusselt).
/// - Status: not complete: the book has 0.023 (eq. 7.40, p. 368); the crate has 0.027.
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
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(
                    sieder_tate_turbulent_nusselt::<f64>(
                        re.to_f64(),
                        pr.to_f64(),
                        viscosity_ratio.to_f64(),
                    )?
                    .value,
                )
            } else {
                nu
            },
        )
}

/// The Nusselt number of the Colburn correlation, `0.023 Re^0.8 Pr^(1/3)`.
///
/// # Usage
///
/// Use for turbulent tube flow with bulk properties; use
/// [`sieder_tate_turbulent_nusselt`] for a bulk-to-wall viscosity correction.
/// Dimensionless `re` and `pr` must be finite and positive; use inner diameter for
/// `Nu = h D / k` and `re`, and evaluate properties at the mean bulk temperature.
/// Validity: `re >= 1e4`, `0.7 <= pr <= 160`; extrapolations are flagged.
/// Do not use the turbulent form for laminar flow; see [`crate::hausen_nusselt`].
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite or nonpositive `re` or `pr`.
/// [`Error::NoValue`] if evaluation gives a non-finite or nonpositive result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::colburn_nusselt;
/// let nu = colburn_nusselt(1e5_f64, 1.0).unwrap();
/// assert!(nu.in_range());
/// assert!(nu.value > 0.0);
/// ```
///
/// # See also
///
/// - [`sieder_tate_turbulent_nusselt`]: includes the viscosity ratio.
/// - [`crate::dittus_boelter_nusselt`]: selects a Prandtl exponent by heat-flow direction.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (7.39a), p. 368 (read directly).
/// - Method inside the function: [docs/methods/internal_classic.md#colburn_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_classic.md#colburn_nusselt).
/// - Status: complete.
pub fn colburn_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    let nu = (T::from_f64(0.023) * re.powf(T::from_f64(0.8))) * pr.cbrt();
    Range::new()
        .at_least("re", re, 1e4)
        .within("pr", pr, 0.7, 160.0)
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(colburn_nusselt::<f64>(re.to_f64(), pr.to_f64())?.value)
            } else {
                nu
            },
        )
}

/// The Nusselt number of the Petukhov correlation,
/// `(f/8) Re Pr / (1.07 + 12.7 (f/8)^(1/2) (Pr^(2/3) - 1))`.
///
/// # Usage
///
/// Use for turbulent tube flow with a supplied Darcy friction factor; compare
/// [`crate::gnielinski_nusselt`] for its `Re - 1000` numerator and different denominator.
/// Dimensionless `re`, `pr`, and `fd` must be finite and positive. Use inner diameter
/// for `Nu = h D / k` and `re`, and bulk properties for `re` and `pr`.
/// Validity: `1e4 <= re <= 5e6`, `0.5 <= pr <= 2000`; extrapolations are flagged.
/// Supply a Darcy factor, not a Fanning factor; [`crate::petukhov_friction_factor`]
/// provides it for a smooth tube.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite or nonpositive `re`, `pr`, or `fd`.
/// [`Error::NoValue`] for a nonpositive denominator (small `pr` with large `fd`),
/// or if evaluation gives a non-finite or nonpositive result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::{petukhov_friction_factor, petukhov_nusselt};
/// let fd = petukhov_friction_factor(1e5_f64).unwrap();
/// let nu = petukhov_nusselt(1e5_f64, 1.0, fd.value).unwrap();
/// assert!(nu.in_range());
/// assert!(nu.value > 0.0);
/// ```
///
/// # See also
///
/// - [`crate::petukhov_friction_factor`]: smooth-tube Darcy factor for `fd`.
/// - [`crate::gnielinski_nusselt`]: another friction-factor-based Nusselt correlation.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Petukhov (1970), missing (not read).
/// - Method inside the function: [docs/methods/internal_classic.md#petukhov_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_classic.md#petukhov_nusselt).
/// - Status: not complete: no source with a locator was read.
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
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(petukhov_nusselt::<f64>(re.to_f64(), pr.to_f64(), fd.to_f64())?.value)
            } else {
                nu
            },
        )
}

/// The Nusselt number of the Seban-Shimazaki correlation for liquid-metal turbulent tube flow
/// at constant wall temperature, `5.0 + 0.025 Pe^0.8`.
///
/// # Usage
///
/// Use for fully developed turbulent liquid-metal flow in a circular tube.
/// `Nu = h D / k` uses the inner diameter `D`. `pe` is the Peclet number `Re Pr` at the bulk
/// temperature (finite and at least 0). Properties are at the bulk temperature, fully developed
/// flow. Validity range: `100 <= pe <= 1e4`; extrapolations are flagged.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"pe"` for an input that is NaN, infinite or negative.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::internal_classic::seban_shimazaki_nusselt;
/// let nu = seban_shimazaki_nusselt(1000.0_f64).unwrap();
/// assert!(nu.in_range());
/// assert!(nu.value > 0.0);
/// ```
///
/// # See also
///
/// - [`skupinski_nusselt`]: constant-heat-flux correlation.
/// - [`lyon_nusselt`]: another constant-heat-flux correlation.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Seban and Shimazaki (1951), eq. (7.54), p. 377 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read).
/// - Lienhard and Lienhard (2024), eq. (7.54), p. 377 (read directly).
/// - Method inside the function: [docs/methods/internal_classic.md#seban_shimazaki_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_classic.md#seban_shimazaki_nusselt).
/// - Status: complete.
pub fn seban_shimazaki_nusselt<T: Float>(pe: T) -> Result<Estimate<T>, Error> {
    check_input("pe", pe, true)?;
    let nu = T::from_f64(5.0) + (T::from_f64(0.025) * pe.powf(T::from_f64(0.8)));
    Range::new().within("pe", pe, 100.0, 1e4).value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(seban_shimazaki_nusselt::<f64>(pe.to_f64())?.value)
        } else {
            nu
        },
    )
}

/// The Nusselt number of the Skupinski correlation for liquid-metal turbulent tube flow at
/// constant heat flux, `4.82 + 0.0185 Pe^0.827`.
///
/// # Usage
///
/// Use for fully developed turbulent liquid-metal flow in a circular tube.
/// `Nu = h D / k` uses the inner diameter `D`. `pe` is the Peclet number `Re Pr` at the bulk
/// temperature (finite and at least 0). Properties are at the bulk temperature, fully developed
/// flow. Validity range: `100 <= pe <= 1e4`; extrapolations are flagged.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"pe"` for an input that is NaN, infinite or negative.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::internal_classic::skupinski_nusselt;
/// let nu = skupinski_nusselt(1000.0_f64).unwrap();
/// assert!(nu.in_range());
/// assert!(nu.value > 0.0);
/// ```
///
/// # See also
///
/// - [`lyon_nusselt`]: another constant-heat-flux correlation.
/// - [`seban_shimazaki_nusselt`]: constant-wall-temperature correlation.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Skupinski et al. (1965), eq. (7.55), p. 378 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read).
/// - Lienhard and Lienhard (2024), eq. (7.55), p. 378 (read directly).
/// - Method inside the function: [docs/methods/internal_classic.md#skupinski_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_classic.md#skupinski_nusselt).
/// - Status: complete.
pub fn skupinski_nusselt<T: Float>(pe: T) -> Result<Estimate<T>, Error> {
    check_input("pe", pe, true)?;
    let nu = T::from_f64(4.82) + (T::from_f64(0.0185) * pe.powf(T::from_f64(0.827)));
    Range::new().within("pe", pe, 100.0, 1e4).value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(skupinski_nusselt::<f64>(pe.to_f64())?.value)
        } else {
            nu
        },
    )
}

/// The Nusselt number of the Lyon correlation for liquid-metal turbulent tube flow at constant
/// heat flux, `7.0 + 0.025 Pe^0.8`.
///
/// # Usage
///
/// Use for fully developed turbulent liquid-metal flow in a circular tube.
/// `Nu = h D / k` uses the inner diameter `D`. `pe` is the Peclet number `Re Pr` at the bulk
/// temperature (finite and at least 0). Properties are at the bulk temperature, fully developed
/// flow. Validity range: `100 <= pe <= 1e4`; extrapolations are flagged.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"pe"` for an input that is NaN, infinite or negative.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::internal_classic::lyon_nusselt;
/// let nu = lyon_nusselt(1000.0_f64).unwrap();
/// assert!(nu.in_range());
/// assert!(nu.value > 0.0);
/// ```
///
/// # See also
///
/// - [`skupinski_nusselt`]: another constant-heat-flux correlation.
/// - [`seban_shimazaki_nusselt`]: constant-wall-temperature correlation.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), missing (not read).
/// - Method inside the function: [docs/methods/internal_classic.md#lyon_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_classic.md#lyon_nusselt).
/// - Status: not complete: no source with a locator was read.
pub fn lyon_nusselt<T: Float>(pe: T) -> Result<Estimate<T>, Error> {
    check_input("pe", pe, true)?;
    let nu = T::from_f64(7.0) + (T::from_f64(0.025) * pe.powf(T::from_f64(0.8)));
    Range::new().within("pe", pe, 100.0, 1e4).value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(lyon_nusselt::<f64>(pe.to_f64())?.value)
        } else {
            nu
        },
    )
}

uncertain_smooth!(
    sieder_tate_turbulent_nusselt_u,
    sieder_tate_turbulent_nusselt_propagate,
    sieder_tate_turbulent_nusselt,
    3,
    [re, pr, viscosity_ratio]
);
uncertain_smooth!(
    colburn_nusselt_u,
    colburn_nusselt_propagate,
    colburn_nusselt,
    2,
    [re, pr]
);
uncertain_smooth!(
    petukhov_nusselt_u,
    petukhov_nusselt_propagate,
    petukhov_nusselt,
    3,
    [re, pr, fd]
);
uncertain_smooth!(
    seban_shimazaki_nusselt_u,
    seban_shimazaki_nusselt_propagate,
    seban_shimazaki_nusselt,
    1,
    [pe]
);
uncertain_smooth!(
    skupinski_nusselt_u,
    skupinski_nusselt_propagate,
    skupinski_nusselt,
    1,
    [pe]
);
uncertain_smooth!(
    lyon_nusselt_u,
    lyon_nusselt_propagate,
    lyon_nusselt,
    1,
    [pe]
);

#[rustfmt::skip]
#[path = "generated/internal_classic.rs"]
mod forms;
pub use forms::*;
