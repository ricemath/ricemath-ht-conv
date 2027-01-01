//! Forced cross flow over a single cylinder (Churchill-Bernstein, Zukauskas) and flow over
//! a sphere (Whitaker).
//!
//! Row `CYLINDER-AND-SPHERE`. Spec: `spec/cylinder_sphere.yaml`.
//! Tests: `tests/cylinder_sphere.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn churchill_bernstein_cylinder_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error>
//! pub fn zukauskas_cylinder_nusselt<T: Float>(re: T, pr: T, pr_wall: T) -> Result<Estimate<T>, Error>
//! pub fn whitaker_sphere_nusselt<T: Float>(re: T, pr: T, viscosity_ratio: T) -> Result<Estimate<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. Each function returns `Result<Estimate<T>, Error>` (`crate::Estimate`,
//! `crate::Error`).
//!
//! Inputs, checked first in the order of the arguments with
//! `crate::error::check_input(name, v, false)`: every argument finite and greater than 0.
//! `re` and `Nu` are based on the diameter. `pr_wall` is the Prandtl number at the wall
//! temperature; `viscosity_ratio` is `mu_free_stream / mu_wall`. The mean Nusselt number.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`, `pow` is `Float::powf`,
//! `cbrt`, `sqrt`, `ln`, `ln_1p`, `exp_m1` are the `Float` methods):
//!
//! ```text
//! churchill-bernstein:  a = (c(0.62) * sqrt(re)) * cbrt(pr);  w = cbrt(c(0.4) / pr)
//!                       den = sqrt(sqrt(1 + w * w))
//!                       f = pow(1 + pow(re / c(282000.0), c(0.625)), c(0.8))
//!                       nu = c(0.3) + (a / den) * f
//! zukauskas:  (C, m) = (0.75, 0.4) if re < 40;  (0.51, 0.5) if re < 1000;
//!             (0.26, 0.6) if re < 2e5;  else (0.076, 0.7)   (each compared as re < c(bound))
//!             n = c(0.37) if pr <= c(10.0) else c(0.36)
//!             nu = ((c(C) * pow(re, c(m))) * pow(pr, n)) * sqrt(sqrt(pr / pr_wall))
//! whitaker:   r13 = cbrt(re);  inner = c(0.4) * sqrt(re) + c(0.06) * (r13 * r13)
//!             nu = c(2.0) + (inner * pow(pr, c(0.4))) * sqrt(sqrt(viscosity_ratio))
//! ```
//!
//! Validity range: build it with `crate::estimate::Range` in the order given (`Range::new()`
//! then `.at_least(name, v, lo)`, `.at_most(name, v, hi)` or `.within(name, v, lo, hi)`, the
//! bounds as `f64` literals), and end with `.value(nu)`: it gives `Error::NoValue` when the
//! value is not finite or not greater than 0 (for example an overflow, or a NaN that the
//! method sets for a stated no-value case), else the `Estimate` with the flag.
//! Ranges: churchill-bernstein: `at_least("pe", re * pr, 0.2)`. zukauskas:
//! `within("re", re, 1.0, 1e6)`, `within("pr", pr, 0.7, 500)`. whitaker:
//! `within("re", re, 3.5, 7.6e4)`, `within("pr", pr, 0.71, 380)`,
//! `within("viscosity_ratio", viscosity_ratio, 1.0, 3.2)`.
//!
//! A Reynolds number at a table bound (40, 1000, 2e5) takes the row above the bound.

use crate::error::{Error, check_input};
use crate::estimate::{Estimate, Range};
use crate::float::Float;
use crate::uncertain::{Analysis, gradient_of, near, uncertain_fn, uncertain_smooth};

/// The mean Churchill-Bernstein cylinder Nusselt number,
/// `0.3 + 0.62 Re^(1/2) Pr^(1/3) / (1 + (0.4/Pr)^(2/3))^(1/4)`
/// `* (1 + (Re/282000)^(5/8))^(4/5)`.
///
/// # Usage
///
/// Use for forced cross flow over a cylinder when no wall Prandtl number is needed; use
/// [`zukauskas_cylinder_nusselt`] to correct for wall-temperature property variation.
/// `re` (on the cylinder diameter) and `pr` are dimensionless, finite and `> 0`.
/// Works with `f32` and `f64`. Validity range: `re * pr >= 0.2`, else the flag `"pe"`.
/// Common mistakes: basing `re` on the radius or length, or ignoring the flag.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `re` or `pr`, checked in that order;
/// [`Error::NoValue`] if the computed value is not finite or positive.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::churchill_bernstein_cylinder_nusselt;
///
/// fn main() -> Result<(), ricemath_ht_conv::Error> {
///     let nu = churchill_bernstein_cylinder_nusselt(1e4_f64, 0.7)?;
///     assert!((nu.value - 53.33).abs() < 0.01);
///     assert!(nu.in_range());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`zukauskas_cylinder_nusselt`]: power-law table with a wall Prandtl correction.
/// - [`whitaker_sphere_nusselt`]: forced flow over a sphere.
/// - [`churchill_chu_horizontal_cylinder_nusselt`](crate::churchill_chu_horizontal_cylinder_nusselt):
///   natural convection from a horizontal cylinder.
/// - Reading aid, not a source: [Churchill–Bernstein equation](https://en.wikipedia.org/wiki/Churchill–Bernstein_equation) on English Wikipedia.
///
/// # References
///
/// - Churchill and Bernstein (1977), eq. (7.65), p. 390 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read).
/// - Lienhard and Lienhard (2024), eq. (7.65), p. 390 (read directly).
/// - Method inside the function: [docs/methods/cylinder_sphere.md#churchill_bernstein_cylinder_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/cylinder_sphere.md#churchill_bernstein_cylinder_nusselt).
/// - Status: complete.
pub fn churchill_bernstein_cylinder_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    let a = (T::from_f64(0.62) * re.sqrt()) * pr.cbrt();
    let w = (T::from_f64(0.4) / pr).cbrt();
    let den = (T::ONE + w * w).sqrt().sqrt();
    let f =
        (T::ONE + (re / T::from_f64(282_000.0)).powf(T::from_f64(0.625))).powf(T::from_f64(0.8));
    let nu = T::from_f64(0.3) + (a / den) * f;
    Range::new().at_least("pe", re * pr, 0.2).value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(
                churchill_bernstein_cylinder_nusselt::<f64>(re.to_f64(), pr.to_f64())?.value,
            )
        } else {
            nu
        },
    )
}

/// The mean Zukauskas cylinder Nusselt number, `C Re^m Pr^n (Pr/Pr_wall)^(1/4)`.
///
/// The `(C, m)` pairs are `(0.75, 0.4)` below `re = 40`, `(0.51, 0.5)` below
/// `1000`, `(0.26, 0.6)` below `2e5`, and `(0.076, 0.7)` thereafter. Each bound
/// belongs to the next row. The exponent `n` is `0.37` for `pr <= 10`, else `0.36`.
///
/// # Usage
///
/// Use for cross flow over a cylinder when the wall Prandtl number matters; else
/// [`churchill_bernstein_cylinder_nusselt`] needs only `re` and `pr`.
/// `re` (on the diameter), `pr` and `pr_wall` (at the wall temperature) are dimensionless,
/// finite and `> 0`. Works with `f32` and `f64`.
/// Validity range, flagged in this order: `1 <= re <= 1e6`, `0.7 <= pr <= 500`.
/// Common mistakes: swapping `pr` and `pr_wall`, or expecting continuity at table bounds.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid argument, checked in argument order;
/// [`Error::NoValue`] if the computed value is not finite or positive.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::zukauskas_cylinder_nusselt;
///
/// fn main() -> Result<(), ricemath_ht_conv::Error> {
///     let nu = zukauskas_cylinder_nusselt(1e4_f64, 0.7, 0.7)?;
///     assert!((nu.value - 57.23).abs() < 0.01);
///     assert!(nu.in_range());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`churchill_bernstein_cylinder_nusselt`]: one smooth form, no wall property.
/// - [`zukauskas_tube_bank_nusselt`](crate::zukauskas_tube_bank_nusselt): a bank of tubes.
/// - [`whitaker_sphere_nusselt`]: forced flow over a sphere.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Žukauskas (1972), missing (not read).
/// - Method inside the function: [docs/methods/cylinder_sphere.md#zukauskas_cylinder_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/cylinder_sphere.md#zukauskas_cylinder_nusselt).
/// - Status: not complete: no source with a locator was read.
pub fn zukauskas_cylinder_nusselt<T: Float>(
    re: T,
    pr: T,
    pr_wall: T,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    check_input("pr_wall", pr_wall, false)?;
    let (c, m) = if re < T::from_f64(40.0) {
        (0.75, 0.4)
    } else if re < T::from_f64(1000.0) {
        (0.51, 0.5)
    } else if re < T::from_f64(2e5) {
        (0.26, 0.6)
    } else {
        (0.076, 0.7)
    };
    let n = T::from_f64(if pr <= T::from_f64(10.0) { 0.37 } else { 0.36 });
    let nu =
        ((T::from_f64(c) * re.powf(T::from_f64(m))) * pr.powf(n)) * (pr / pr_wall).sqrt().sqrt();
    Range::new()
        .within("re", re, 1.0, 1e6)
        .within("pr", pr, 0.7, 500.0)
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(
                    zukauskas_cylinder_nusselt::<f64>(re.to_f64(), pr.to_f64(), pr_wall.to_f64())?
                        .value,
                )
            } else {
                nu
            },
        )
}

/// The mean Whitaker sphere Nusselt number,
/// `2 + (0.4 Re^(1/2) + 0.06 Re^(2/3)) Pr^0.4 viscosity_ratio^(1/4)`.
///
/// # Usage
///
/// Use for forced flow over a single sphere; use
/// [`churchill_bernstein_cylinder_nusselt`] for a cylinder in cross flow.
/// `re` (on the sphere diameter), `pr` and `viscosity_ratio` are dimensionless, finite and
/// `> 0`; `viscosity_ratio` is `mu_free_stream / mu_wall`. Works with `f32` and `f64`.
/// Validity, flagged in order: `3.5 <= re <= 7.6e4`, `0.71 <= pr <= 380`,
/// `1 <= viscosity_ratio <= 3.2`.
/// Common mistake: passing `mu_wall / mu_free_stream` (the inverse ratio).
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid argument, checked in argument order;
/// [`Error::NoValue`] if the computed value is not finite or positive.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::whitaker_sphere_nusselt;
///
/// fn main() -> Result<(), ricemath_ht_conv::Error> {
///     let nu = whitaker_sphere_nusselt(1e4_f64, 0.71, 1.0)?;
///     assert!((nu.value - 61.16).abs() < 0.01);
///     assert!(nu.in_range());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`churchill_bernstein_cylinder_nusselt`]: forced cross flow over a cylinder.
/// - [`churchill_sphere_natural_nusselt`](crate::churchill_sphere_natural_nusselt):
///   a sphere in natural convection.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Whitaker (1972), missing (not read).
/// - Method inside the function: [docs/methods/cylinder_sphere.md#whitaker_sphere_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/cylinder_sphere.md#whitaker_sphere_nusselt).
/// - Status: not complete: no source with a locator was read.
pub fn whitaker_sphere_nusselt<T: Float>(
    re: T,
    pr: T,
    viscosity_ratio: T,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    check_input("viscosity_ratio", viscosity_ratio, false)?;
    let r13 = re.cbrt();
    let inner = T::from_f64(0.4) * re.sqrt() + T::from_f64(0.06) * (r13 * r13);
    let nu = T::TWO + (inner * pr.powf(T::from_f64(0.4))) * viscosity_ratio.sqrt().sqrt();
    Range::new()
        .within("re", re, 3.5, 7.6e4)
        .within("pr", pr, 0.71, 380.0)
        .within("viscosity_ratio", viscosity_ratio, 1.0, 3.2)
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(
                    whitaker_sphere_nusselt::<f64>(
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

/// The mean Fand cylinder Nusselt number,
/// `(0.35 + 0.34 Re^0.5 + 0.15 Re^0.58) Pr^0.3`.
/// # Usage
/// Use for forced cross flow over a cylinder with `f32` or `f64` inputs.
/// `re` is based on diameter; `pr` is dimensionless. Both must be finite and positive.
/// Valid for `0.1 <= re <= 1e5`; extrapolation sets the `"re"` flag.
/// Common mistake: using the radius for `re`.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
/// # Errors
/// [`Error::InvalidInput`] for invalid arguments, checked in signature order;
/// [`Error::NoValue`] if the result is not finite and positive.
/// # Examples
/// ```
/// use ricemath_ht_conv::cylinder_sphere::fand_cylinder_nusselt;
/// assert!(fand_cylinder_nusselt(1e4_f64, 7.0).unwrap().in_range());
/// ```
/// # See also
/// [`perkins_leppert_cylinder_nusselt`] for a viscosity correction.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Fand (1965), missing (not read).
/// - Method inside the function: [docs/methods/cylinder_sphere.md#fand_cylinder_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/cylinder_sphere.md#fand_cylinder_nusselt).
/// - Status: not complete: no source with a locator was read.
pub fn fand_cylinder_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    let nu = (T::from_f64(0.35)
        + T::from_f64(0.34) * re.sqrt()
        + T::from_f64(0.15) * re.powf(T::from_f64(0.58)))
        * pr.powf(T::from_f64(0.3));
    Range::new().within("re", re, 0.1, 1e5).value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(fand_cylinder_nusselt::<f64>(re.to_f64(), pr.to_f64())?.value)
        } else {
            nu
        },
    )
}
/// The mean Perkins-Leppert (1964) cylinder Nusselt number,
/// `(0.31 Re^0.5 + 0.11 Re^0.67) Pr^0.4 viscosity_ratio^0.25`.
/// # Usage
/// Use for forced cross flow with `viscosity_ratio = mu_free_stream / mu_wall`.
/// All inputs are dimensionless, finite and positive; `re` uses diameter.
/// Supports `f32` and `f64`. Ranges: `2e3 <= re <= 1.2e5`, `1 <= pr <= 7`;
/// the first exceeded range sets `"re"` or `"pr"`.
/// Common mistake: reversing the viscosity ratio.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
/// # Errors
/// [`Error::InvalidInput`] for invalid arguments, checked in signature order;
/// [`Error::NoValue`] if the result is not finite and positive.
/// # Examples
/// ```
/// use ricemath_ht_conv::cylinder_sphere::perkins_leppert_cylinder_nusselt;
/// assert!(perkins_leppert_cylinder_nusselt(1e4_f32, 7.0, 1.5).unwrap().in_range());
/// ```
/// # See also
/// [`whitaker_sphere_nusselt`] uses the same viscosity ratio for a sphere.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Perkins and Leppert (1964), missing (not read).
/// - Method inside the function: [docs/methods/cylinder_sphere.md#perkins_leppert_cylinder_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/cylinder_sphere.md#perkins_leppert_cylinder_nusselt).
/// - Status: not complete: no source with a locator was read.
pub fn perkins_leppert_cylinder_nusselt<T: Float>(
    re: T,
    pr: T,
    viscosity_ratio: T,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    check_input("viscosity_ratio", viscosity_ratio, false)?;
    let nu = (T::from_f64(0.31) * re.sqrt() + T::from_f64(0.11) * re.powf(T::from_f64(0.67)))
        * pr.powf(T::from_f64(0.4))
        * viscosity_ratio.sqrt().sqrt();
    Range::new()
        .within("re", re, 2e3, 1.2e5)
        .within("pr", pr, 1.0, 7.0)
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(
                    perkins_leppert_cylinder_nusselt::<f64>(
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
/// The mean Sanitjai-Goldstein cylinder Nusselt number.
/// # Usage
/// Use for forced cross flow with finite, positive, dimensionless `re` and `pr`.
/// `re` uses diameter. Supports `f32` and `f64`. Validity ranges:
/// `2e3 <= re <= 9e4`, `0.7 <= pr <= 176`; first exceeded range flags `"re"` or `"pr"`.
/// Computes `6.5^-5 exp(-re/1000)` directly to avoid a growing exponential.
/// Common mistake: ignoring the range flag when extrapolating.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
/// # Errors
/// [`Error::InvalidInput`] for invalid arguments, checked in signature order;
/// [`Error::NoValue`] if the result is not finite and positive.
/// # Examples
/// ```
/// use ricemath_ht_conv::cylinder_sphere::sanitjai_goldstein_cylinder_nusselt;
/// let nu = sanitjai_goldstein_cylinder_nusselt(1e5_f64, 0.7).unwrap();
/// assert_eq!(nu.out_of_range, Some("re"));
/// ```
/// # See also
/// [`fand_cylinder_nusselt`] for another cylinder cross-flow form.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Sanitjai and Goldstein (2004), missing (not read).
/// - Method inside the function: [docs/methods/cylinder_sphere.md#sanitjai_goldstein_cylinder_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/cylinder_sphere.md#sanitjai_goldstein_cylinder_nusselt).
/// - Status: not complete: no source with a locator was read.
pub fn sanitjai_goldstein_cylinder_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    let blend = T::from_f64(6.5).powf(T::from_f64(-5.0)) * (-re / T::from_f64(1000.0)).exp()
        + (T::from_f64(0.031) * re.powf(T::from_f64(0.8))).powf(T::from_f64(-5.0));
    let nu = T::from_f64(0.446) * re.sqrt() * pr.powf(T::from_f64(0.35))
        + T::from_f64(0.528) * blend.powf(T::from_f64(-0.2)) * pr.powf(T::from_f64(0.42));
    Range::new()
        .within("re", re, 2e3, 9e4)
        .within("pr", pr, 0.7, 176.0)
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(
                    sanitjai_goldstein_cylinder_nusselt::<f64>(re.to_f64(), pr.to_f64())?.value,
                )
            } else {
                nu
            },
        )
}

uncertain_smooth!(
    churchill_bernstein_cylinder_nusselt_u,
    churchill_bernstein_cylinder_nusselt_propagate,
    churchill_bernstein_cylinder_nusselt,
    2,
    [re, pr]
);
uncertain_smooth!(
    whitaker_sphere_nusselt_u,
    whitaker_sphere_nusselt_propagate,
    whitaker_sphere_nusselt,
    3,
    [re, pr, viscosity_ratio]
);
uncertain_smooth!(
    fand_cylinder_nusselt_u,
    fand_cylinder_nusselt_propagate,
    fand_cylinder_nusselt,
    2,
    [re, pr]
);
uncertain_smooth!(
    perkins_leppert_cylinder_nusselt_u,
    perkins_leppert_cylinder_nusselt_propagate,
    perkins_leppert_cylinder_nusselt,
    3,
    [re, pr, viscosity_ratio]
);
uncertain_smooth!(
    sanitjai_goldstein_cylinder_nusselt_u,
    sanitjai_goldstein_cylinder_nusselt_propagate,
    sanitjai_goldstein_cylinder_nusselt,
    2,
    [re, pr]
);

/// The Zukauskas formula on one side of each seam: `re_side` 0 to 3 (the table row) and
/// `n_side` 0 (`pr <= 10`) or 1.
fn zukauskas_side<T: Float>(re: T, pr: T, pr_wall: T, re_side: usize, n_side: usize) -> T {
    let (c, m) = match re_side {
        0 => (0.75, 0.4),
        1 => (0.51, 0.5),
        2 => (0.26, 0.6),
        _ => (0.076, 0.7),
    };
    let n = T::from_f64(if n_side == 0 { 0.37 } else { 0.36 });
    ((T::from_f64(c) * re.powf(T::from_f64(m))) * pr.powf(n)) * (pr / pr_wall).sqrt().sqrt()
}

const ZUKAUSKAS_RE_SEAMS: [f64; 3] = [40.0, 1000.0, 2e5];

fn zukauskas_analysis(x: &[f64; 3], cov: &[[f64; 3]; 3]) -> Analysis<3> {
    let [re, pr, pw] = *x;
    let re0 = ZUKAUSKAS_RE_SEAMS.iter().filter(|a| re >= **a).count();
    let n0 = usize::from(pr > 10.0);
    let (sre, spr) = (libm::sqrt(cov[0][0]), libm::sqrt(cov[1][1]));
    let mut re_set = [false; 4];
    let mut n_set = [false; 2];
    if let Some(slot) = re_set.get_mut(re0) {
        *slot = true;
    }
    if let Some(slot) = n_set.get_mut(n0) {
        *slot = true;
    }
    let mut an = Analysis::empty();
    for (k, at) in ZUKAUSKAS_RE_SEAMS.iter().enumerate() {
        if near(re, *at, sre) {
            for slot in re_set.iter_mut().skip(k).take(2) {
                *slot = true;
            }
            let s = zukauskas_side(*at, pr, pw, k + 1, n0) - zukauskas_side(*at, pr, pw, k, n0);
            an.step = an.step.max(libm::fabs(s));
            an.seam = Some("re");
        }
    }
    if near(pr, 10.0, spr) {
        n_set = [true, true];
        let s = zukauskas_side(re, 10.0, pw, re0, 1) - zukauskas_side(re, 10.0, pw, re0, 0);
        an.step = an.step.max(libm::fabs(s));
        an.seam = Some("pr");
    }
    for (r, r_on) in re_set.iter().enumerate() {
        for (n, n_on) in n_set.iter().enumerate() {
            if *r_on && *n_on {
                an.push(gradient_of(x, |d| zukauskas_side(d[0], d[1], d[2], r, n)));
            }
        }
    }
    an
}

uncertain_fn!(
    zukauskas_cylinder_nusselt_u,
    zukauskas_cylinder_nusselt_propagate,
    zukauskas_cylinder_nusselt,
    3,
    [re, pr, pr_wall],
    |x, c| Ok(zukauskas_analysis(x, c))
);

#[rustfmt::skip]
#[path = "generated/cylinder_sphere.rs"]
mod forms;
pub use forms::*;
