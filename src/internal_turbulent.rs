//! Turbulent tube flow: Dittus-Boelter and Gnielinski heat transfer, Petukhov smooth-tube
//! friction, and Colebrook, Haaland and Swamee-Jain rough-tube Darcy friction factors.
//!
//! Row: seed. Spec: `spec/internal_turbulent.yaml`. Fixture rows: `tests/fixtures/values.tsv`
//! (and the `_f32` twin), functions `dittus_boelter_nusselt`, `gnielinski_nusselt` and
//! `petukhov_friction_factor`.
//!
//! The Nusselt number `Nu = h D / k` is based on the inner diameter `D`; the Reynolds number
//! `Re = rho u D / mu` on the mean velocity; the fluid properties are taken at the mean bulk
//! temperature. `fd` is the Darcy friction factor (`64 / Re` in laminar flow), not the
//! Fanning factor. Method (design point C7 of `PLAN.md`; the tolerance factors of the fixture
//! rows were measured for this operation order, `tools/oracle/mirror.py`):
//!
//! ```text
//! Dittus-Boelter:  Nu = (0.023 * pow(Re, 0.8)) * pow(Pr, n),  n = 0.4 (ToFluid), 0.3 (FromFluid)
//! Gnielinski:      f8 = fd / 8;  num = (f8 * (Re - 1000)) * Pr
//!                  den = 1 + (12.7 * sqrt(f8)) * exp_m1((2/3) * ln(Pr))
//!                  num <= 0 or den <= 0: NoValue;  Nu = num / den
//! Petukhov:        b = 0.790 * ln(Re) - 1.64;  b <= 0: NoValue;  fd = 1 / (b * b)
//! ```
//!
//! `exp_m1((2/3) ln Pr)` is `Pr^(2/3) - 1` without the cancellation of the textbook form at
//! `Pr` near 1. Validity ranges (`Estimate::out_of_range`): Dittus-Boelter `re >= 1e4`,
//! `0.6 <= pr <= 160`; Gnielinski `3000 <= re <= 5e6`, `0.5 <= pr <= 2000`; Petukhov
//! `3000 <= re <= 5e6`.

use crate::error::{Error, check_input};
use crate::estimate::{Estimate, Range};
use crate::float::Float;
use crate::kinds::HeatFlow;
use crate::uncertain::{
    Analysis, Dual, Measured, Propagated, Uncertain, UncertainError, engine, seed, uncertain_fn,
    uncertain_smooth,
};

/// The Nusselt number of the Dittus-Boelter correlation, `0.023 Re^0.8 Pr^n`.
///
/// # Usage
///
/// Use for fully developed turbulent flow in a smooth circular tube; use
/// [`gnielinski_nusselt`] when supplying a Darcy friction factor.
/// Dimensionless `re` and `pr` must be finite and positive; use the inner diameter
/// for `re` and `Nu = h D / k`, and properties at the mean bulk temperature.
/// Validity: `re >= 1e4`, `0.6 <= pr <= 160`, with tube length at least 10 diameters
/// (not an input). Input-range extrapolations are flagged.
/// Precision: the coefficients and both powers are evaluated in `f64` and rounded once to the
/// caller type (D2.23), so the `f32` result is the correctly rounded `f64` value.
/// `heat_flow` selects `0.4` for heating the fluid and `0.3` for cooling it;
/// choose the direction relative to the fluid, not the wall.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite or nonpositive `re` or `pr`.
/// [`Error::NoValue`] if evaluation gives a non-finite or nonpositive result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::{dittus_boelter_nusselt, HeatFlow};
/// let nu = dittus_boelter_nusselt(1e5_f64, 1.0, HeatFlow::ToFluid).unwrap();
/// assert!(nu.in_range());
/// assert!(nu.value > 0.0);
/// ```
///
/// # See also
///
/// - [`gnielinski_nusselt`]: uses a Darcy friction factor and extends to lower `re`.
/// - [`crate::sieder_tate_turbulent_nusselt`]: includes bulk-to-wall viscosity effects.
/// - Reading aid, not a source: [Dittus–Boelter equation](https://en.wikipedia.org/wiki/Dittus–Boelter_equation) on English Wikipedia.
///
/// # References
///
/// - Dittus and Boelter (1985), missing (not read).
/// - Lienhard and Lienhard (2024), eq. (7.39b), p. 368 (read directly).
/// - Method inside the function: [docs/methods/internal_turbulent.md#dittus_boelter_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_turbulent.md#dittus_boelter_nusselt).
/// - Status: not complete: the book has 0.0243; the crate has 0.023.
pub fn dittus_boelter_nusselt<T: Float>(
    re: T,
    pr: T,
    heat_flow: HeatFlow,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    // D2.23: the published coefficients are f64; evaluate in f64 (same operation order as the
    // method above) and round once to `T`.
    let n = match heat_flow {
        HeatFlow::ToFluid => 0.4_f64,
        HeatFlow::FromFluid => 0.3_f64,
    };
    let nu64 = 0.023_f64
        * <f64 as Float>::powf(re.to_f64(), 0.8_f64)
        * <f64 as Float>::powf(pr.to_f64(), n);
    let nu = T::from_f64(nu64);
    Range::new()
        .at_least("re", re, 1e4)
        .within("pr", pr, 0.6, 160.0)
        .value(nu)
}

/// The Nusselt number of the Gnielinski correlation,
/// `(f/8) (Re - 1000) Pr / (1 + 12.7 (f/8)^(1/2) (Pr^(2/3) - 1))`.
///
/// # Usage
///
/// Use for fully developed turbulent smooth-tube flow with a Darcy friction factor;
/// use [`dittus_boelter_nusselt`] when no friction factor is supplied.
/// Dimensionless `re`, `pr`, and `fd` must be finite and positive. Use inner diameter
/// for `re` and `Nu = h D / k`, and bulk properties for `re` and `pr`.
/// Validity: `3000 <= re <= 5e6`, `0.5 <= pr <= 2000`; extrapolations are flagged.
/// Supply the Darcy factor, not the Fanning factor; [`petukhov_friction_factor`] provides it.
/// `re <= 1000` gives no positive value rather than an extrapolation.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite or nonpositive `re`, `pr`, or `fd`.
/// [`Error::NoValue`] when `re <= 1000`, the denominator is nonpositive (small `pr`
/// with large `fd`), or evaluation gives a non-finite or nonpositive result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::gnielinski_nusselt;
/// let nu = gnielinski_nusselt(9000.0_f64, 1.0, 0.04).unwrap();
/// assert_eq!(nu.value, 40.0);
/// assert!(nu.in_range());
/// ```
///
/// # See also
///
/// - [`petukhov_friction_factor`]: smooth-tube Darcy factor for `fd`.
/// - [`crate::petukhov_nusselt`]: different numerator and denominator using the same inputs.
/// - [`dittus_boelter_nusselt`]: needs no friction factor.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (7.41), p. 369 (read directly).
/// - Gnielinski (1976), eq. (7.41), p. 369 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read).
/// - Method inside the function: [docs/methods/internal_turbulent.md#gnielinski_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_turbulent.md#gnielinski_nusselt).
/// - Status: complete.
pub fn gnielinski_nusselt<T: Float>(re: T, pr: T, fd: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    check_input("fd", fd, false)?;
    let f8 = fd / T::from_f64(8.0);
    let num = f8 * (re - T::from_f64(1000.0)) * pr;
    let pr23m1 = (T::from_f64(2.0 / 3.0) * pr.ln()).exp_m1();
    let den = T::ONE + T::from_f64(12.7) * f8.sqrt() * pr23m1;
    let nu = if num > T::ZERO && den > T::ZERO {
        num / den
    } else {
        T::NAN
    };
    Range::new()
        .within("re", re, 3000.0, 5e6)
        .within("pr", pr, 0.5, 2000.0)
        .value(if T::MANTISSA_DIGITS == 24 { T::from_f64(gnielinski_nusselt::<f64>(re.to_f64(), pr.to_f64(), fd.to_f64())?.value) } else { nu })
}

/// The Darcy friction factor of a smooth tube by Petukhov, `(0.790 ln Re - 1.64)^-2`.
///
/// # Usage
///
/// Use to obtain the Darcy friction factor for a smooth tube, for example as input
/// to [`gnielinski_nusselt`] or [`crate::petukhov_nusselt`].
/// `re` is dimensionless, finite, and positive, based on inner diameter and mean velocity
/// with properties at the mean bulk temperature. The output is dimensionless.
/// Validity: `3000 <= re <= 5e6`; extrapolations are flagged.
/// Do not substitute this Darcy factor directly into a formula expecting a Fanning factor;
/// `0.790 ln(re) - 1.64 <= 0` gives no value.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite or nonpositive `re`.
/// [`Error::NoValue`] when `0.790 ln(re) - 1.64 <= 0`, or if the result is non-finite
/// or nonpositive.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::{gnielinski_nusselt, petukhov_friction_factor};
/// let fd = petukhov_friction_factor(1e5_f64).unwrap();
/// assert!(fd.in_range());
/// let nu = gnielinski_nusselt(1e5_f64, 1.0, fd.value).unwrap();
/// assert!(nu.in_range());
/// ```
///
/// # See also
///
/// - [`gnielinski_nusselt`]: converts `re`, `pr`, and a Darcy factor to a Nusselt number.
/// - [`crate::petukhov_nusselt`]: another Nusselt correlation using a Darcy factor.
/// - Reading aid, not a source: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (7.42), p. 369 (read directly).
/// - Petukhov (1970), eq. (7.42), p. 369 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read).
/// - Method inside the function: [docs/methods/internal_turbulent.md#petukhov_friction_factor](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_turbulent.md#petukhov_friction_factor).
/// - Status: complete.
pub fn petukhov_friction_factor<T: Float>(re: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    let b = T::from_f64(0.790) * re.ln() - T::from_f64(1.64);
    let fd = if b > T::ZERO {
        T::ONE / (b * b)
    } else {
        T::NAN
    };
    Range::new().within("re", re, 3000.0, 5e6).value(if T::MANTISSA_DIGITS == 24 { T::from_f64(petukhov_friction_factor::<f64>(re.to_f64())?.value) } else { fd })
}

/// Haaland Darcy friction factor, using relative roughness `epsilon / D`.
///
/// # Usage
///
/// Use for an explicit Darcy friction factor of a rough circular tube.
/// `re` is dimensionless, finite and positive; `rel_roughness` is `epsilon / D`,
/// finite and not negative. Range: `4000 <= re <= 1e8`, `0 <= rel_roughness <= 0.05`;
/// extrapolations are flagged.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or negative roughness;
/// [`Error::NoValue`] if no positive finite factor exists.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::internal_turbulent::haaland_friction_factor;
/// let fd = haaland_friction_factor(1e5_f64, 0.001).unwrap();
/// assert!(fd.in_range());
/// assert!(fd.value > 0.0 && fd.value < 0.1);
/// ```
///
/// # See also
///
/// - [`colebrook_friction_factor`]: implicit equation this approximates.
/// - [`swamee_jain_friction_factor`]: another explicit approximation.
/// - Reading aid, not a source: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (7.50), p. 373 (read directly).
/// - Method inside the function: [docs/methods/internal_turbulent.md#haaland_friction_factor](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_turbulent.md#haaland_friction_factor).
/// - Status: complete.
pub fn haaland_friction_factor<T: Float>(re: T, rel_roughness: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("rel_roughness", rel_roughness, true)?;
    let y = -T::from_f64(1.8)
        * (((rel_roughness / T::from_f64(3.7)).powf(T::from_f64(1.11)) + T::from_f64(6.9) / re)
            .ln()
            / T::from_f64(10.0).ln());
    Range::new()
        .within("re", re, 4000.0, 1e8)
        .within("rel_roughness", rel_roughness, 0.0, 0.05)
        .value(if T::MANTISSA_DIGITS == 24 { T::from_f64(haaland_friction_factor::<f64>(re.to_f64(), rel_roughness.to_f64())?.value) } else { T::ONE / (y * y) })
}

/// Swamee-Jain Darcy friction factor, using relative roughness `epsilon / D`.
///
/// # Usage
///
/// Use for an explicit Darcy friction factor of a
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 12937 bytes)

#[rustfmt::skip]
#[path = "generated/internal_turbulent.rs"]
mod forms;
pub use forms::*;
