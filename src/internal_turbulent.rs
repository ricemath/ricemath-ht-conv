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
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(gnielinski_nusselt::<f64>(re.to_f64(), pr.to_f64(), fd.to_f64())?.value)
            } else {
                nu
            },
        )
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
    Range::new().within("re", re, 3000.0, 5e6).value(
        if T::MANTISSA_DIGITS == 24 && (fd).is_finite() && (fd) > T::ZERO {
            T::from_f64(petukhov_friction_factor::<f64>(re.to_f64())?.value)
        } else {
            fd
        },
    )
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
        .value(
            if T::MANTISSA_DIGITS == 24
                && (T::ONE / (y * y)).is_finite()
                && (T::ONE / (y * y)) > T::ZERO
            {
                T::from_f64(
                    haaland_friction_factor::<f64>(re.to_f64(), rel_roughness.to_f64())?.value,
                )
            } else {
                T::ONE / (y * y)
            },
        )
}

/// Swamee-Jain Darcy friction factor, using relative roughness `epsilon / D`.
///
/// # Usage
///
/// Use for an explicit Darcy friction factor of a rough circular tube.
/// `re` is dimensionless, finite and positive; `rel_roughness` is `epsilon / D`,
/// finite and not negative. Range: `5000 <= re <= 1e8`, `1e-6 <= rel_roughness <= 0.05`;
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
/// use ricemath_ht_conv::internal_turbulent::swamee_jain_friction_factor;
/// let fd = swamee_jain_friction_factor(1e5_f64, 0.001).unwrap();
/// assert!(fd.in_range());
/// assert!(fd.value > 0.0 && fd.value < 0.1);
/// ```
///
/// # See also
///
/// - [`colebrook_friction_factor`]: implicit equation this approximates.
/// - [`haaland_friction_factor`]: another explicit approximation.
/// - Reading aid, not a source: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), missing (not read).
/// - Method inside the function: [docs/methods/internal_turbulent.md#swamee_jain_friction_factor](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_turbulent.md#swamee_jain_friction_factor).
/// - Status: not complete: no source with a locator was read.
pub fn swamee_jain_friction_factor<T: Float>(
    re: T,
    rel_roughness: T,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("rel_roughness", rel_roughness, true)?;
    let b = (rel_roughness / T::from_f64(3.7) + T::from_f64(5.74) / re.powf(T::from_f64(0.9))).ln()
        / T::from_f64(10.0).ln();
    Range::new()
        .within("re", re, 5000.0, 1e8)
        .within("rel_roughness", rel_roughness, 1e-6, 0.05)
        .value(
            if T::MANTISSA_DIGITS == 24
                && (T::from_f64(0.25) / (b * b)).is_finite()
                && (T::from_f64(0.25) / (b * b)) > T::ZERO
            {
                T::from_f64(
                    swamee_jain_friction_factor::<f64>(re.to_f64(), rel_roughness.to_f64())?.value,
                )
            } else {
                T::from_f64(0.25) / (b * b)
            },
        )
}

/// Colebrook Darcy friction factor, using relative roughness `epsilon / D`.
///
/// # Usage
///
/// Use for the Darcy friction factor of a rough circular tube in turbulent flow.
/// `re` is dimensionless, finite and positive; `rel_roughness` is `epsilon / D`,
/// finite and not negative. Range: `4000 <= re <= 1e8`, `0 <= rel_roughness <= 0.05`;
/// extrapolations are flagged. Newton iteration solves
/// `y + 2 ln(rr/3.7 + 2.51*y/re)/ln(10) = 0` from Haaland's `y`, stopping at
/// `abs(dy) <= 4*EPSILON*y` within 50 steps. The result is a Darcy factor, not Fanning.
/// Precision: every operation, including the coefficients and powers, runs in the type of the
/// caller `T`; the `f32` call is evaluated in `f32` and is not the rounded `f64` result.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or negative roughness;
/// [`Error::NoValue`] for failed convergence or no positive finite factor.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::internal_turbulent::colebrook_friction_factor;
/// let fd = colebrook_friction_factor(1e5_f64, 0.001).unwrap();
/// assert!(fd.in_range());
/// assert!(fd.value > 0.0 && fd.value < 0.1);
/// ```
///
/// # See also
///
/// - [`haaland_friction_factor`]: explicit approximation of the same factor.
/// - [`swamee_jain_friction_factor`]: another explicit approximation.
/// - Reading aid, not a source: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), missing (not read).
/// - Method inside the function: [docs/methods/internal_turbulent.md#colebrook_friction_factor](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_turbulent.md#colebrook_friction_factor).
/// - Status: not complete: no source with a locator was read.
pub fn colebrook_friction_factor<T: Float>(re: T, rel_roughness: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("rel_roughness", rel_roughness, true)?;
    let mut y = -T::from_f64(1.8)
        * (((rel_roughness / T::from_f64(3.7)).powf(T::from_f64(1.11)) + T::from_f64(6.9) / re)
            .ln()
            / T::from_f64(10.0).ln());
    let l10 = T::from_f64(10.0).ln();
    for _ in 0..50 {
        let a = rel_roughness / T::from_f64(3.7) + T::from_f64(2.51) * y / re;
        let dy = (y + T::TWO * (a.ln() / l10))
            / (T::ONE + (T::TWO * (T::from_f64(2.51) / re)) / (l10 * a));
        y = y - dy;
        if dy.abs() <= T::from_f64(4.0) * T::EPSILON * y && y > T::ZERO && y.is_finite() {
            return Range::new()
                .within("re", re, 4000.0, 1e8)
                .within("rel_roughness", rel_roughness, 0.0, 0.05)
                .value(T::ONE / (y * y));
        }
    }
    Err(Error::NoValue {
        reason: "Colebrook iteration did not converge",
    })
}

uncertain_smooth!(
    gnielinski_nusselt_u,
    gnielinski_nusselt_propagate,
    gnielinski_nusselt,
    3,
    [re, pr, fd]
);
uncertain_smooth!(
    petukhov_friction_factor_u,
    petukhov_friction_factor_propagate,
    petukhov_friction_factor,
    1,
    [re]
);

/// The shared work of the two Dittus-Boelter forms. The heat-flow direction is a choice of the
/// caller and stays plain.
fn dittus_boelter_run<T: Float>(
    values: &[T; 2],
    std_devs: &[T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    heat_flow: HeatFlow,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let est = dittus_boelter_nusselt(values[0], values[1], heat_flow)?;
    let n = match heat_flow {
        HeatFlow::ToFluid => 0.4_f64,
        HeatFlow::FromFluid => 0.3_f64,
    };
    engine::<T, 2>(
        est,
        &["re", "pr"],
        values,
        std_devs,
        correlation,
        strict,
        &|y: [f64; 2]| dittus_boelter_nusselt::<f64>(y[0], y[1], heat_flow),
        &|x: &[f64; 2], _c: &[[f64; 2]; 2]| {
            let [re, pr] = seed(x);
            let nu = (<Dual<2>>::from_f64(0.023) * re.powf(Float::from_f64(0.8)))
                * pr.powf(Float::from_f64(n));
            Ok(Analysis::single(nu.g))
        },
    )
}

/// The two public forms of the Dittus-Boelter correlation for numbers with an uncertainty.
macro_rules! dittus_boelter_forms {
    ($u:ident, $propagate:ident) => {
        /// The same function for numbers with an uncertainty: one `Measured` for `re` and for `pr`,
        /// then the plain `heat_flow`. The value has the bits of the plain result.
        ///
        /// # Usage
        ///
        /// Use when `re` and `pr` are measured numbers with a standard deviation; the plain
        /// [`dittus_boelter_nusselt`] stays the call for exact inputs. `heat_flow` is a choice of the
        /// caller, not a measured number. A warning `near_limit` names the input whose range of
        /// validity is within 2 standard deviations.
        ///
        /// # Errors
        ///
        /// `UncertainError::Plain` with the error of the plain call, or `BadStdDev`.
        ///
        /// # Examples
        ///
        /// ```
        /// use ricemath_ht_conv::internal_turbulent::dittus_boelter_nusselt_u;
        /// use ricemath_ht_conv::{HeatFlow, Measured};
        /// let re = Measured::new(1e5_f64, 1e3).unwrap();
        /// let pr = Measured::new(4.0_f64, 0.1).unwrap();
        /// let nu = dittus_boelter_nusselt_u(re, pr, HeatFlow::ToFluid).unwrap();
        /// assert!(nu.std_dev > 0.0);
        /// ```
        ///
        /// # See also
        ///
        /// - [`dittus_boelter_nusselt`]: the plain call.
        /// - [`dittus_boelter_nusselt_propagate`]: the lower-level form with the gradient.
        pub fn $u<T: Float>(
            re: Measured<T>,
            pr: Measured<T>,
            heat_flow: HeatFlow,
        ) -> Result<Uncertain<T>, UncertainError> {
            let values = [re.value(), pr.value()];
            let sds = [re.std_dev(), pr.std_dev()];
            dittus_boelter_run(&values, &sds, None, heat_flow, false).map(|p| p.output)
        }

        /// The lower-level form of [`dittus_boelter_nusselt_u`]: arrays of values and standard
        /// deviations, an optional correlation matrix, the plain `heat_flow`, and the full gradient.
        ///
        /// # Usage
        ///
        /// Use for arrays of values and standard deviations, linked inputs (a symmetric correlation
        /// matrix with diagonal 1, positive semidefinite), or the partial derivatives of both inputs.
        ///
        /// # Errors
        ///
        /// As [`dittus_boelter_nusselt_u`], and `BadCorrelation` for an invalid matrix.
        ///
        /// # Examples
        ///
        /// ```
        /// use ricemath_ht_conv::internal_turbulent::dittus_boelter_nusselt_propagate;
        /// use ricemath_ht_conv::HeatFlow;
        /// let p = dittus_boelter_nusselt_propagate(&[1e5_f64, 4.0], &[0.0, 0.0], None, HeatFlow::ToFluid)
        ///     .unwrap();
        /// assert_eq!(p.output.std_dev, 0.0);
        /// assert!(p.gradient[0] > 0.0);
        /// ```
        ///
        /// # See also
        ///
        /// - [`dittus_boelter_nusselt_u`]: one `Measured` for each input.
        /// - [`dittus_boelter_nusselt`]: the plain call.
        pub fn $propagate<T: Float>(
            values: &[T; 2],
            std_devs: &[T; 2],
            correlation: Option<&[[T; 2]; 2]>,
            heat_flow: HeatFlow,
        ) -> Result<Propagated<T, 2>, UncertainError> {
            dittus_boelter_run(values, std_devs, correlation, heat_flow, true)
        }
    };
}
dittus_boelter_forms!(dittus_boelter_nusselt_u, dittus_boelter_nusselt_propagate);

uncertain_smooth!(
    haaland_friction_factor_u,
    haaland_friction_factor_propagate,
    haaland_friction_factor,
    2,
    [re, rel_roughness]
);
uncertain_smooth!(
    swamee_jain_friction_factor_u,
    swamee_jain_friction_factor_propagate,
    swamee_jain_friction_factor,
    2,
    [re, rel_roughness]
);

/// The gradient of the Colebrook factor `fd = 1 / y^2`. `y` solves
/// `F(y, re, rr) = y + 2 log10(rr/3.7 + 2.51 y / re) = 0`, so the implicit derivative is
/// `dy/dx = -F_x / F_y` (never a derivative of the Newton loop), and `d fd = -2 / y^3 dy`.
fn colebrook_gradient(x: &[f64; 2]) -> Result<[f64; 2], Error> {
    let fd = colebrook_friction_factor::<f64>(x[0], x[1])?.value;
    let yv = 1.0 / libm::sqrt(fd);
    let [re, rr] = seed(x);
    let y = <Dual<2> as Float>::from_f64(yv);
    let c = <Dual<2> as Float>::from_f64;
    let l10 = c(10.0).ln();
    let a = rr / c(3.7) + c(2.51) * y / re;
    let f = y + c(2.0) * (a.ln() / l10);
    let fy = 1.0 + 2.0 * 2.51 / (x[0] * libm::log(10.0) * a.v);
    let mut g = [0.0; 2];
    for (gi, fx) in g.iter_mut().zip(f.g) {
        *gi = -2.0 / (yv * yv * yv) * (-fx / fy);
    }
    Ok(g)
}
uncertain_fn!(
    colebrook_friction_factor_u,
    colebrook_friction_factor_propagate,
    colebrook_friction_factor,
    2,
    [re, rel_roughness],
    |x: &[f64; 2], _c: &[[f64; 2]; 2]| -> Result<Analysis<2>, Error> {
        Ok(Analysis::single(colebrook_gradient(x)?))
    }
);

#[rustfmt::skip]
#[path = "generated/internal_turbulent.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{dittus_boelter_nusselt, gnielinski_nusselt, petukhov_friction_factor};
    use crate::error::Error;
    use crate::kinds::HeatFlow;

    #[test]
    fn heat_flow_selects_the_exponent() {
        let up = dittus_boelter_nusselt(1e5_f64, 4.0, HeatFlow::ToFluid).unwrap();
        let down = dittus_boelter_nusselt(1e5_f64, 4.0, HeatFlow::FromFluid).unwrap();
        // Pr^0.4 / Pr^0.3 = Pr^0.1, and 4^0.1 = 2^0.2.
        let ratio = up.value / down.value;
        assert!((ratio - 1.148_698_354_997_035).abs() < 1e-14);
    }

    #[test]
    fn no_value_and_errors() {
        assert!(matches!(
            gnielinski_nusselt(1000.0_f64, 1.0, 0.03),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            gnielinski_nusselt(1e4_f32, 0.001, 4.0),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            petukhov_friction_factor(7.0_f64),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            gnielinski_nusselt(1e4_f64, 0.7, -0.03),
            Err(Error::InvalidInput { name: "fd", .. })
        ));
        assert!(matches!(
            dittus_boelter_nusselt(f32::NAN, 0.7, HeatFlow::FromFluid),
            Err(Error::InvalidInput { name: "re", .. })
        ));
    }

    #[test]
    fn range_flags() {
        let nu = gnielinski_nusselt(2000.0_f64, 0.7, 0.05).unwrap();
        assert_eq!(nu.out_of_range, Some("re"));
        let nu = gnielinski_nusselt(1e4_f64, 0.1, 0.03).unwrap();
        assert_eq!(nu.out_of_range, Some("pr"));
        let f = petukhov_friction_factor(5e6_f32).unwrap();
        assert_eq!(f.out_of_range, None);
    }
}
