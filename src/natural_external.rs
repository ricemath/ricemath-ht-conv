//! Natural convection on a vertical plate, a horizontal cylinder and a sphere: the
//! Churchill-Chu and Churchill correlations.
//!
//! Row: `NATURAL-PLATE-CYLINDER-SPHERE`. Spec: `spec/natural_external.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), the four functions of this module.
//!
//! The mean Nusselt number `Nu = h L / k` of an isothermal body. `L` is the plate height, the
//! cylinder diameter or the sphere diameter; the fluid properties are taken at the film
//! temperature. `ra` is the Rayleigh number `g beta dT L^3 / (nu alpha)`. Method (design
//! point C7 of `PLAN.md`; the tolerance factors of the fixture rows were measured for this
//! operation order, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`, `pow` is
//! `Float::powf`):
//!
//! ```text
//! psi(a, e) = pow(1 + pow(c(a) / pr, c(0.5625)), c(e))      (0.5625 = 9/16)
//! plate:          t = c(0.825) + (c(0.387) * sqrt(cbrt(ra))) / psi(0.492, 8.0 / 27.0);  nu = t * t
//! plate laminar:  nu = c(0.68) + (c(0.670) * sqrt(sqrt(ra))) / psi(0.492, 4.0 / 9.0)
//! cylinder:       t = c(0.60) + (c(0.387) * sqrt(cbrt(ra))) / psi(0.559, 8.0 / 27.0);  nu = t * t
//! sphere:         nu = c(2.0) + (c(0.589) * sqrt(sqrt(ra))) / psi(0.469, 4.0 / 9.0)
//! ```
//!
//! Validity ranges (`Estimate::out_of_range`): plate `ra <= 1e12`; laminar plate `ra <= 1e9`;
//! cylinder `ra <= 1e12`; sphere `ra <= 1e11`, `pr >= 0.7`.

use crate::error::{Error, check_input};
use crate::estimate::{Estimate, Range};
use crate::float::Float;
use crate::uncertain::{
    Analysis, Measured, Propagated, Uncertain, UncertainError, engine, near, seed, uncertain_smooth,
};

// `(1 + (a / Pr)^(9/16))^e`. `0.5625` is `9/16`. The exponent is the `f64` quotient
// (`8/27` or `4/9`) converted with `from_f64`, the order the fixture tolerances use.
fn psi<T: Float>(pr: T, a: f64, exponent: f64) -> T {
    (T::ONE + (T::from_f64(a) / pr).powf(T::from_f64(0.5625))).powf(T::from_f64(exponent))
}

/// The mean Nusselt number of natural convection on an isothermal vertical plate,
/// `(0.825 + 0.387 Ra^(1/6) / (1 + (0.492/Pr)^(9/16))^(8/27))^2` (Churchill-Chu).
///
/// # Usage
///
/// Use for mean natural convection on an isothermal vertical plate across laminar and
/// turbulent flow; use [`churchill_chu_vertical_plate_laminar_nusselt`] for the laminar form.
/// Dimensionless inputs: finite `ra >= 0` and `pr > 0`; use properties at film temperature.
/// Use plate height for `Nu = h L / k` and `ra = g beta |delta_T| L^3 / (nu alpha)`.
/// Validity: `ra <= 1e12`; extrapolations are flagged.
/// Supply a Rayleigh number, not a Grashof number; `ra = 0` is allowed, `pr = 0` is not.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite inputs, negative `ra`, or nonpositive `pr`.
/// [`Error::NoValue`] if evaluation gives a non-finite or nonpositive result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::churchill_chu_vertical_plate_nusselt;
/// let nu = churchill_chu_vertical_plate_nusselt(1e6_f64, 0.7).unwrap();
/// assert!(nu.in_range());
/// // Positive buoyancy raises Nu above the zero-Rayleigh limit.
/// assert!(nu.value > 0.825 * 0.825);
/// ```
///
/// # See also
///
/// - [`churchill_chu_vertical_plate_laminar_nusselt`]: laminar plate form with a lower `ra` limit.
/// - [`churchill_chu_horizontal_cylinder_nusselt`]: horizontal cylinder geometry.
/// - Reading aid, not a source: [natural convection](https://en.wikipedia.org/wiki/Natural_convection) on English Wikipedia.
///
/// # References
///
/// - Churchill and Chu (1975), eq. (8.13b), p. 420 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read).
/// - Lienhard and Lienhard (2024), eq. (8.13b), p. 420 (read directly).
/// - Method inside the function: [docs/methods/natural_external.md#churchill_chu_vertical_plate_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#churchill_chu_vertical_plate_nusselt).
/// - Status: complete.
pub fn churchill_chu_vertical_plate_nusselt<T: Float>(ra: T, pr: T) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    check_input("pr", pr, false)?;
    let t =
        T::from_f64(0.825) + (T::from_f64(0.387) * ra.cbrt().sqrt()) / psi(pr, 0.492, 8.0 / 27.0);
    let nu = t * t;
    Range::new().at_most("ra", ra, 1e12).value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(
                churchill_chu_vertical_plate_nusselt::<f64>(ra.to_f64(), pr.to_f64())?.value,
            )
        } else {
            nu
        },
    )
}

/// The mean Nusselt number of laminar natural convection on an isothermal vertical plate,
/// `0.68 + 0.670 Ra^(1/4) / (1 + (0.492/Pr)^(9/16))^(4/9)` (Churchill-Chu).
///
/// # Usage
///
/// Use for mean laminar natural convection on an isothermal vertical plate; use
/// [`churchill_chu_vertical_plate_nusselt`] for the form covering higher Rayleigh numbers.
/// Dimensionless inputs: finite `ra >= 0` and `pr > 0`; use properties at film temperature.
/// Use plate height for `Nu = h L / k` and `ra = g beta |delta_T| L^3 / (nu alpha)`.
/// Validity: `ra <= 1e9`; extrapolations are flagged.
/// Supply a Rayleigh number, not a Grashof number; `ra = 0` is allowed, `pr = 0` is not.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite inputs, negative `ra`, or nonpositive `pr`.
/// [`Error::NoValue`] if evaluation gives a non-finite or nonpositive result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::churchill_chu_vertical_plate_laminar_nusselt;
/// let nu = churchill_chu_vertical_plate_laminar_nusselt(1e6_f64, 0.7).unwrap();
/// assert!(nu.in_range());
/// // Positive buoyancy raises Nu above the zero-Rayleigh limit.
/// assert!(nu.value > 0.68);
/// ```
///
/// # See also
///
/// - [`churchill_chu_vertical_plate_nusselt`]: covers laminar and turbulent plate flow.
/// - [`churchill_chu_horizontal_cylinder_nusselt`]: horizontal cylinder geometry.
/// - Reading aid, not a source: [natural convection](https://en.wikipedia.org/wiki/Natural_convection) on English Wikipedia.
///
/// # References
///
/// - Churchill and Chu (1975), eq. (8.13a), p. 419 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read).
/// - Lienhard and Lienhard (2024), eq. (8.13a), p. 419 (read directly).
/// - Method inside the function: [docs/methods/natural_external.md#churchill_chu_vertical_plate_laminar_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#churchill_chu_vertical_plate_laminar_nusselt).
/// - Status: complete.
pub fn churchill_chu_vertical_plate_laminar_nusselt<T: Float>(
    ra: T,
    pr: T,
) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    check_input("pr", pr, false)?;
    let nu =
        T::from_f64(0.68) + (T::from_f64(0.670) * ra.sqrt().sqrt()) / psi(pr, 0.492, 4.0 / 9.0);
    Range::new().at_most("ra", ra, 1e9).value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(
                churchill_chu_vertical_plate_laminar_nusselt::<f64>(ra.to_f64(), pr.to_f64())?
                    .value,
            )
        } else {
            nu
        },
    )
}

/// The mean Nusselt number of natural convection on an isothermal horizontal cylinder,
/// `(0.60 + 0.387 Ra^(1/6) / (1 + (0.559/Pr)^(9/16))^(8/27))^2` (Churchill-Chu).
///
/// # Usage
///
/// Use for mean natural convection on an isothermal horizontal cylinder; use
/// [`crate::churchill_bernstein_cylinder_nusselt`] for forced cross flow.
/// Dimensionless inputs: finite `ra >= 0` and `pr > 0`; use properties at film temperature.
/// Use cylinder diameter for `Nu = h L / k` and `ra = g beta |delta_T| L^3 / (nu alpha)`.
/// Validity: `ra <= 1e12`; extrapolations are flagged.
/// Supply a Rayleigh number, not a Grashof number; `ra = 0` is allowed, `pr = 0` is not.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite inputs, negative `ra`, or nonpositive `pr`.
/// [`Error::NoValue`] if evaluation gives a non-finite or nonpositive result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::churchill_chu_horizontal_cylinder_nusselt;
/// let nu = churchill_chu_horizontal_cylinder_nusselt(1e6_f64, 0.7).unwrap();
/// assert!(nu.in_range());
/// // Positive buoyancy raises Nu above the zero-Rayleigh limit.
/// assert!(nu.value > 0.60 * 0.60);
/// ```
///
/// # See also
///
/// - [`crate::churchill_bernstein_cylinder_nusselt`]: forced cross flow over a cylinder.
/// - [`churchill_sphere_natural_nusselt`]: natural convection on a sphere.
/// - Reading aid, not a source: [natural convection](https://en.wikipedia.org/wiki/Natural_convection) on English Wikipedia.
///
/// # References
///
/// - Churchill and Chu (1975), eq. (8.29), p. 430 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read).
/// - Lienhard and Lienhard (2024), eq. (8.29), p. 430 (read directly).
/// - Method inside the function: [docs/methods/natural_external.md#churchill_chu_horizontal_cylinder_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#churchill_chu_horizontal_cylinder_nusselt).
/// - Status: complete.
pub fn churchill_chu_horizontal_cylinder_nusselt<T: Float>(
    ra: T,
    pr: T,
) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    check_input("pr", pr, false)?;
    let t =
        T::from_f64(0.60) + (T::from_f64(0.387) * ra.cbrt().sqrt()) / psi(pr, 0.559, 8.0 / 27.0);
    let nu = t * t;
    Range::new().at_most("ra", ra, 1e12).value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(
                churchill_chu_horizontal_cylinder_nusselt::<f64>(ra.to_f64(), pr.to_f64())?.value,
            )
        } else {
            nu
        },
    )
}

/// The mean Nusselt number of natural convection on an isothermal sphere,
/// `2 + 0.589 Ra^(1/4) / (1 + (0.469/Pr)^(9/16))^(4/9)` (Churchill).
///
/// # Usage
///
/// Use for mean natural convection on an isothermal sphere; use
/// [`crate::whitaker_sphere_nusselt`] for forced flow over a sphere.
/// Dimensionless inputs: finite `ra >= 0` and `pr > 0`; use properties at film temperature.
/// Use sphere diameter for `Nu = h L / k` and `ra = g beta |delta_T| L^3 / (nu alpha)`.
/// Validity: `ra <= 1e11`, `pr >= 0.7`; extrapolations are flagged.
/// Supply a Rayleigh number, not a Grashof number; `ra = 0` is allowed, `pr = 0` is not.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite inputs, negative `ra`, or nonpositive `pr`.
/// [`Error::NoValue`] if evaluation gives a non-finite or nonpositive result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::churchill_sphere_natural_nusselt;
/// let nu = churchill_sphere_natural_nusselt(1e6_f64, 0.7).unwrap();
/// assert!(nu.in_range());
/// // Positive buoyancy raises Nu above the zero-Rayleigh limit.
/// assert!(nu.value > 2.0);
/// ```
///
/// # See also
///
/// - [`crate::whitaker_sphere_nusselt`]: forced convection on a sphere.
/// - [`churchill_chu_horizontal_cylinder_nusselt`]: natural convection on a horizontal cylinder.
/// - Reading aid, not a source: [natural convection](https://en.wikipedia.org/wiki/Natural_convection) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (8.33), p. 433 (read directly).
/// - Method inside the function: [docs/methods/natural_external.md#churchill_sphere_natural_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#churchill_sphere_natural_nusselt).
/// - Status: not complete: differs from the source: the book has 0.492 (eq. 8.33, p. 433); the crate has 0.469.
pub fn churchill_sphere_natural_nusselt<T: Float>(ra: T, pr: T) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    check_input("pr", pr, false)?;
    let nu = T::from_f64(2.0) + (T::from_f64(0.589) * ra.sqrt().sqrt()) / psi(pr, 0.469, 4.0 / 9.0);
    Range::new()
        .at_most("ra", ra, 1e11)
        .at_least("pr", pr, 0.7)
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(
                    churchill_sphere_natural_nusselt::<f64>(ra.to_f64(), pr.to_f64())?.value,
                )
            } else {
                nu
            },
        )
}

/// Combine forced and natural convection using the Churchill mixed-convection form.
///
/// `nu_forced` and `nu_natural` are finite and at least 0; `exponent` is finite and greater
/// than 0. Assisting flow uses the plus sign and opposing flow the minus sign. The validity
/// range is `3 <= exponent <= 4`.
///
/// # Usage
///
/// Use when `Ri` is near 1 and neither forced nor natural convection alone is enough. Get
/// `nu_forced` and `nu_natural` for the same surface and length scale. Set `assisting` to
/// `true` when buoyancy and the forced flow have the same direction, `false` otherwise.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite inputs, negative Nusselt numbers, or a nonpositive
/// exponent. [`Error::NoValue`] when opposing convection has no positive result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::natural_external::mixed_convection_nusselt;
/// let nu = mixed_convection_nusselt(10.0_f64, 5.0, 3.0, true).unwrap();
/// assert!(nu.in_range());
/// // Assisting buoyancy raises Nu above the forced value.
/// assert!(nu.value > 10.0);
/// ```
///
/// # See also
///
/// - [`richardson_number`]: the ratio that tells when to use a mixed correlation.
/// - Reading aid, not a source: [convection](https://en.wikipedia.org/wiki/Convection) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), missing (not read).
/// - Method inside the function: [docs/methods/natural_external.md#mixed_convection_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#mixed_convection_nusselt).
/// - Status: not complete: no source with a locator was read.
pub fn mixed_convection_nusselt<T: Float>(
    nu_forced: T,
    nu_natural: T,
    exponent: T,
    assisting: bool,
) -> Result<Estimate<T>, Error> {
    check_input("nu_forced", nu_forced, true)?;
    check_input("nu_natural", nu_natural, true)?;
    check_input("exponent", exponent, false)?;
    if nu_forced == T::ZERO {
        return Range::new().within("exponent", exponent, 3.0, 4.0).value(
            if T::MANTISSA_DIGITS == 24 && (nu_natural).is_finite() && (nu_natural) > T::ZERO {
                T::from_f64(
                    mixed_convection_nusselt::<f64>(
                        nu_forced.to_f64(),
                        nu_natural.to_f64(),
                        exponent.to_f64(),
                        assisting,
                    )?
                    .value,
                )
            } else {
                nu_natural
            },
        );
    }
    let ratio = nu_natural / nu_forced;
    let log_power = exponent * ratio.ln();
    let power = log_power.exp();
    if !assisting && power >= T::ONE {
        return Err(Error::NoValue {
            reason: "opposing mixed convection has no positive Nusselt number",
        });
    }
    let log_base = if assisting {
        power.ln_1p()
    } else {
        (-power).ln_1p()
    };
    let value = nu_forced * (log_base / exponent).exp();
    Range::new().within("exponent", exponent, 3.0, 4.0).value(
        if T::MANTISSA_DIGITS == 24 && (value).is_finite() && (value) > T::ZERO {
            T::from_f64(
                mixed_convection_nusselt::<f64>(
                    nu_forced.to_f64(),
                    nu_natural.to_f64(),
                    exponent.to_f64(),
                    assisting,
                )?
                .value,
            )
        } else {
            value
        },
    )
}

/// Richardson number `Ri = Gr / Re²`; `gr` is finite and at least 0 and `re` is finite and
/// greater than 0. The validity range is `0.1 <= Ri <= 10`.
///
/// # Usage
///
/// Use to judge whether buoyancy matters in forced flow: `Ri` near 1 means mixed convection.
/// `gr` is the Grashof number and `re` the Reynolds number, both with the same length scale and
/// properties. Values outside the validity range are flagged.
/// Precision: every operation, including the coefficients and powers, runs in the type of the
/// caller `T`; the `f32` call is evaluated in `f32` and is not the rounded `f64` result.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite inputs, negative `gr`, or nonpositive `re`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::natural_external::richardson_number;
/// let ri = richardson_number(1.0e6_f64, 1.0e3).unwrap();
/// assert!(ri.in_range());
/// assert!((ri.value - 1.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`mixed_convection_nusselt`]: combines forced and natural Nusselt numbers.
/// - Reading aid, not a source: [Richardson number](https://en.wikipedia.org/wiki/Richardson_number) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (8.45), p. 440 (read directly).
/// - Method inside the function: [docs/methods/natural_external.md#richardson_number](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#richardson_number).
/// - Status: complete.
pub fn richardson_number<T: Float>(gr: T, re: T) -> Result<Estimate<T>, Error> {
    richardson_lane(gr, re, gr / (re * re))
}

/// The checks and the range of `richardson_number`, for a quotient `ri` found by the caller.
pub(crate) fn richardson_lane<T: Float>(gr: T, re: T, ri: T) -> Result<Estimate<T>, Error> {
    check_input("gr", gr, true)?;
    check_input("re", re, false)?;
    Range::new().within("ri", ri, 0.1, 10.0).value(ri)
}

/// Mean Nusselt number on an isothermal vertical cylinder (Popiel-Churchill).
///
/// # Usage
///
/// Supply finite positive `ra`, `pr`, and `l_over_d` (height divided by diameter).
/// Use height for `Ra` and `Nu = h L / k` and properties at film temperature.
/// The plate value is multiplied by `1 + b (sqrt(32) (Ra/Pr)^(-1/4) L/D)^c`,
/// where `b = 0.0571322 + 0.20305 Pr^(-0.43)` and
/// `c = 0.9165 - 0.0043 sqrt(Pr) + 0.01333 ln(Pr) + 0.0004809/Pr`.
/// Validity: `ra <= 1e12`, `0.01 <= pr <= 100`; extrapolations are flagged in that order.
/// Spec and validation: `spec/natural_cylinders.yaml`.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite or nonpositive arguments, checked in order.
/// [`Error::NoValue`] if evaluation produces no finite positive value.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::natural_external::popiel_churchill_vertical_cylinder_nusselt;
/// let nu = popiel_churchill_vertical_cylinder_nusselt(1e6_f64, 0.7, 10.0).unwrap();
/// assert!(nu.in_range() && nu.value > 0.0);
/// ```
///
/// # See also
///
/// [`churchill_chu_vertical_plate_nusselt`]: the plate value used by the correction.
/// - Reading aid, not a source: [natural convection](https://en.wikipedia.org/wiki/Natural_convection) on English Wikipedia.
///
/// # References
///
/// - Popiel et al. (2007), missing (not read).
/// - Method inside the function: [docs/methods/natural_external.md#popiel_churchill_vertical_cylinder_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#popiel_churchill_vertical_cylinder_nusselt).
/// - Status: not complete: no source with a locator was read (Popiel et al. 2007 was not read).
pub fn popiel_churchill_vertical_cylinder_nusselt<T: Float>(
    ra: T,
    pr: T,
    l_over_d: T,
) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, false)?;
    check_input("pr", pr, false)?;
    check_input("l_over_d", l_over_d, false)?;
    let fp = churchill_chu_vertical_plate_nusselt(ra, pr)?.value;
    let gr = ra / pr;
    let b = T::from_f64(0.057_132_2) + T::from_f64(0.20305) * pr.powf(T::from_f64(-0.43));
    let c = T::from_f64(0.9165) - T::from_f64(0.0043) * pr.sqrt()
        + T::from_f64(0.01333) * pr.ln()
        + T::from_f64(0.000_480_9) / pr;
    let nu = fp
        * (T::ONE
            + b * (T::from_f64(32.0).sqrt() * gr.powf(T::from_f64(-0.25)) * l_over_d).powf(c));
    Range::new()
        .at_most("ra", ra, 1e12)
        .within("pr", pr, 0.01, 100.0)
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(
                    popiel_churchill_vertical_cylinder_nusselt::<f64>(
                        ra.to_f64(),
                        pr.to_f64(),
                        l_over_d.to_f64(),
                    )?
                    .value,
                )
            } else {
                nu
            },
        )
}

/// Mean Nusselt number on an isothermal horizontal cylinder (Kuehn-Goldstein).
///
/// # Usage
///
/// Supply finite positive `ra` and `pr`, with diameter as the length for `Ra` and
/// `Nu = h D / k` and properties at film temperature. No validity flag is applied.
/// Compute `p = 0.518 Ra^(1/4) (1 + (0.559/Pr)^0.6)^(-5/12)` and
/// `q = 0.1 cbrt(Ra)`, then `s = (p^15 + q^15)^(1/15)` and `Nu = 2/ln_1p(2/s)`.
/// Scaling the power sum by its larger term avoids overflow at large Rayleigh numbers.
/// Spec and validation: `spec/natural_cylinders.yaml`.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite or nonpositive inputs, checked in order.
/// [`Error::NoValue`] if evaluation produces no finite positive value.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::natural_external::kuehn_goldstein_horizontal_cylinder_nusselt;
/// let nu = kuehn_goldstein_horizontal_cylinder_nusselt(1e12_f32, 0.7).unwrap();
/// assert!(nu.in_range() && nu.value.is_finite() && nu.value > 0.0);
/// ```
///
/// # See also
///
/// [`churchill_chu_horizontal_cylinder_nusselt`]: another horizontal-cylinder form.
/// - Reading aid, not a source: [natural convection](https://en.wikipedia.org/wiki/Natural_convection) on English Wikipedia.
///
/// # References
///
/// - Kuehn and Goldstein (1976), missing (not read).
/// - Method inside the function: [docs/methods/natural_external.md#kuehn_goldstein_horizontal_cylinder_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#kuehn_goldstein_horizontal_cylinder_nusselt).
/// - Status: not complete: no source with a locator was read (Kuehn and Goldstein 1976 was not read).
pub fn kuehn_goldstein_horizontal_cylinder_nusselt<T: Float>(
    ra: T,
    pr: T,
) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, false)?;
    check_input("pr", pr, false)?;
    let p = T::from_f64(0.518)
        * ra.powf(T::from_f64(0.25))
        * (T::ONE + (T::from_f64(0.559) / pr).powf(T::from_f64(0.6)))
            .powf(T::from_f64(-5.0 / 12.0));
    let q = T::from_f64(0.1) * ra.cbrt();
    let (hi, lo) = if p > q { (p, q) } else { (q, p) };
    let s = hi * (T::ONE + (lo / hi).powf(T::from_f64(15.0))).powf(T::from_f64(1.0 / 15.0));
    Range::new().value(
        if T::MANTISSA_DIGITS == 24
            && (T::TWO / (T::TWO / s).ln_1p()).is_finite()
            && (T::TWO / (T::TWO / s).ln_1p()) > T::ZERO
        {
            T::from_f64(
                kuehn_goldstein_horizontal_cylinder_nusselt::<f64>(ra.to_f64(), pr.to_f64())?.value,
            )
        } else {
            T::TWO / (T::TWO / s).ln_1p()
        },
    )
}

uncertain_smooth!(
    churchill_chu_vertical_plate_nusselt_u,
    churchill_chu_vertical_plate_nusselt_propagate,
    churchill_chu_vertical_plate_nusselt,
    2,
    [ra, pr]
);
uncertain_smooth!(
    churchill_chu_vertical_plate_laminar_nusselt_u,
    churchill_chu_vertical_plate_laminar_nusselt_propagate,
    churchill_chu_vertical_plate_laminar_nusselt,
    2,
    [ra, pr]
);
uncertain_smooth!(
    churchill_chu_horizontal_cylinder_nusselt_u,
    churchill_chu_horizontal_cylinder_nusselt_propagate,
    churchill_chu_horizontal_cylinder_nusselt,
    2,
    [ra, pr]
);
uncertain_smooth!(
    churchill_sphere_natural_nusselt_u,
    churchill_sphere_natural_nusselt_propagate,
    churchill_sphere_natural_nusselt,
    2,
    [ra, pr]
);
uncertain_smooth!(
    richardson_number_u,
    richardson_number_propagate,
    richardson_number,
    2,
    [gr, re]
);
uncertain_smooth!(
    popiel_churchill_vertical_cylinder_nusselt_u,
    popiel_churchill_vertical_cylinder_nusselt_propagate,
    popiel_churchill_vertical_cylinder_nusselt,
    3,
    [ra, pr, l_over_d]
);
uncertain_smooth!(
    kuehn_goldstein_horizontal_cylinder_nusselt_u,
    kuehn_goldstein_horizontal_cylinder_nusselt_propagate,
    kuehn_goldstein_horizontal_cylinder_nusselt,
    2,
    [ra, pr]
);

/// The gradient of `mixed_convection_nusselt` at `x`, from the plain code on derivative numbers.
fn mixed_gradient(x: &[f64; 3], assisting: bool) -> Result<[f64; 3], Error> {
    let [nf, nn, ex] = seed(x);
    Ok(mixed_convection_nusselt(nf, nn, ex, assisting)?.value.g)
}

/// The seam of `mixed_convection_nusselt` is `nu_forced = 0`, where the returned value is
/// `nu_natural` and the formula is evaluated at 1e-30 on the other side. The step across the
/// seam is calculated at run time. When the formula has no value on the other side (opposing
/// flow), the step is infinite, so the output is unavailable.
fn mixed_analysis(
    x: &[f64; 3],
    cov: &[[f64; 3]; 3],
    assisting: bool,
) -> Result<Analysis<3>, Error> {
    const TINY: f64 = 1e-30;
    let mut an = Analysis::single(mixed_gradient(x, assisting)?);
    if near(x[0], 0.0, libm::sqrt(cov[0][0])) {
        let mut left = *x;
        left[0] = TINY;
        let mut right = *x;
        right[0] = 0.0;
        let step = match (
            mixed_convection_nusselt::<f64>(left[0], x[1], x[2], assisting),
            mixed_convection_nusselt::<f64>(right[0], x[1], x[2], assisting),
        ) {
            (Ok(l), Ok(r)) => libm::fabs(l.value - r.value),
            _ => f64::INFINITY,
        };
        let other = if x[0] == 0.0 { left } else { right };
        an.push(mixed_gradient(&other, assisting).unwrap_or([0.0; 3]));
        an.step = step;
        an.seam = Some("nu_forced");
    }
    Ok(an)
}

fn mixed_run<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    assisting: bool,
    strict: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let est = mixed_convection_nusselt(values[0], values[1], values[2], assisting)?;
    engine::<T, 3>(
        est,
        &["nu_forced", "nu_natural", "exponent"],
        values,
        std_devs,
        correlation,
        strict,
        &|y: [f64; 3]| mixed_convection_nusselt::<f64>(y[0], y[1], y[2], assisting),
        &|x: &[f64; 3], c: &[[f64; 3]; 3]| mixed_analysis(x, c, assisting),
    )
}

macro_rules! mixed_forms {
    ($u:ident, $propagate:ident) => {
        /// The same function for numbers with an uncertainty: one `Measured` for `nu_forced`,
        /// `nu_natural` and `exponent`, then the plain `assisting` flag. The value has the bits of the
        /// plain result.
        ///
        /// # Usage
        ///
        /// Use when the Nusselt numbers are measured. At `nu_forced` within 2 standard deviations of 0
        /// the formula changes: the result has the warning `near_limit` (a corner), and for opposing
        /// flow, which has no value on the other side, the output is unavailable.
        ///
        /// # Errors
        ///
        /// `UncertainError::Plain` with the error of the plain call, `BadStdDev`, or `Unavailable`.
        ///
        /// # Examples
        ///
        /// ```
        /// use ricemath_ht_conv::natural_external::mixed_convection_nusselt_u;
        /// use ricemath_ht_conv::Measured;
        /// let nf = Measured::new(50.0_f64, 1.0).unwrap();
        /// let nn = Measured::new(30.0_f64, 1.0).unwrap();
        /// let ex = Measured::exact(3.0_f64);
        /// let nu = mixed_convection_nusselt_u(nf, nn, ex, true).unwrap();
        /// assert!(nu.std_dev > 0.0);
        /// ```
        ///
        /// # See also
        ///
        /// - [`mixed_convection_nusselt`]: the plain call.
        /// - [`mixed_convection_nusselt_propagate`]: the lower-level form with the gradient.
        pub fn $u<T: Float>(
            nu_forced: Measured<T>,
            nu_natural: Measured<T>,
            exponent: Measured<T>,
            assisting: bool,
        ) -> Result<Uncertain<T>, UncertainError> {
            let values = [nu_forced.value(), nu_natural.value(), exponent.value()];
            let sds = [
                nu_forced.std_dev(),
                nu_natural.std_dev(),
                exponent.std_dev(),
            ];
            mixed_run(&values, &sds, None, assisting, false).map(|p| p.output)
        }

        /// The lower-level form of [`mixed_convection_nusselt_u`]: arrays of values and standard
        /// deviations, an optional correlation matrix, the plain `assisting` flag, and the full gradient.
        ///
        /// # Usage
        ///
        /// Use for arrays, linked inputs (symmetric matrix, diagonal 1, positive semidefinite), or the
        /// partial derivatives of all three inputs.
        ///
        /// # Errors
        ///
        /// As [`mixed_convection_nusselt_u`], and `BadCorrelation` for an invalid matrix.
        ///
        /// # Examples
        ///
        /// ```
        /// use ricemath_ht_conv::natural_external::mixed_convection_nusselt_propagate;
        /// let p = mixed_convection_nusselt_propagate(&[50.0_f64, 30.0, 3.0], &[0.0; 3], None, true)
        ///     .unwrap();
        /// assert_eq!(p.output.std_dev, 0.0);
        /// assert!(p.gradient[0] > 0.0);
        /// ```
        ///
        /// # See also
        ///
        /// - [`mixed_convection_nusselt_u`]: one `Measured` for each input.
        /// - [`mixed_convection_nusselt`]: the plain call.
        pub fn $propagate<T: Float>(
            values: &[T; 3],
            std_devs: &[T; 3],
            correlation: Option<&[[T; 3]; 3]>,
            assisting: bool,
        ) -> Result<Propagated<T, 3>, UncertainError> {
            mixed_run(values, std_devs, correlation, assisting, true)
        }
    };
}
mixed_forms!(
    mixed_convection_nusselt_u,
    mixed_convection_nusselt_propagate
);

#[rustfmt::skip]
#[path = "generated/natural_external.rs"]
mod forms;
pub use forms::*;
