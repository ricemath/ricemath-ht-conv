//! Natural convection between concentric cylinders and between concentric spheres: the
//! Raithby-Hollands effective conductivity ratio `k_eff / k`.
//!
//! Row: `CONCENTRIC-ANNULI`. Spec: `spec/annulus.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), functions
//! `concentric_cylinders_conductivity_ratio` and
//! `concentric_spheres_conductivity_ratio`.
//!
//! `ra` is the Rayleigh number on the gap `L = (Do - Di) / 2`; `diameter_ratio` is
//! `Do / Di`. The heat rate is that of conduction through the gap with `k_eff` in place of
//! `k`. Method (the tolerance factors of the fixture rows were measured for this operation
//! order, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`, `pow` is [`Float::powf`],
//! `sqrt` and `ln` are the [`Float`] methods):
//!
//! ```text
//! both:       x = (r - 1) * c(0.5);  q = sqrt(sqrt(pr / (c(0.861) + pr)))      (r = diameter_ratio)
//! cylinders:  s = 1 + pow(r, c(-0.6))
//!             nu = (((c(0.386) * q) * ln(r)) * sqrt(sqrt(ra))) / (pow(x, c(0.75)) * pow(s, c(1.25)))
//!             ra_c = ((l2 * l2) / ((x * x * x) * ((s2 * s2) * s))) * ra,  l2 = ln(r) * ln(r), s2 = s * s
//! spheres:    s = 1 + pow(r, c(-1.4))
//!             nu = ((c(0.74) * q) * sqrt(sqrt(x * ra))) / (r * pow(s, c(1.25)))
//!             ra_s = (x / ((r2 * r2) * ((s2 * s2) * s))) * ra,  r2 = r * r, s2 = s * s
//! ```
//!
//! Validity ranges, on the effective Rayleigh numbers: cylinders `1e2 <= Ra_c <= 1e7`,
//! spheres `1e2 <= Ra_s <= 1e4`. The flag names `"ra"`. `ra = 0` gives `Error::NoValue`.

use crate::error::{Error, check_input};
use crate::estimate::{Estimate, Range};
use crate::float::Float;
use crate::uncertain::uncertain_smooth;

/// Rejects a diameter ratio that is not finite and greater than 1.
fn check_diameter_ratio<T: Float>(diameter_ratio: T) -> Result<(), Error> {
    if diameter_ratio.is_finite() && diameter_ratio > T::ONE {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "diameter_ratio",
            reason: "must be finite and greater than 1",
        })
    }
}

/// `(Pr / (0.861 + Pr))^(1/4)`, as `sqrt(sqrt(...))`.
fn pr_quarter<T: Float>(pr: T) -> T {
    (pr / (T::from_f64(0.861) + pr)).sqrt().sqrt()
}

/// The effective conductivity ratio `k_eff / k` between concentric cylinders,
/// `0.386 (Pr / (0.861 + Pr))^(1/4) Ra_c^(1/4)`.
///
/// `Ra_c = ln(Do/Di)^4 Ra_L / (L^3 (Di^(-3/5) + Do^(-3/5))^5)`, with the gap
/// `L = (Do - Di) / 2` as the characteristic length of `ra` (`Ra_L`) and `Di = 1`,
/// `Do = diameter_ratio`. The heat rate equals conduction through that gap with `k_eff`
/// in place of `k`.
///
/// # Usage
///
/// Use for natural convection in the gap between long concentric cylinders; use
/// [`concentric_spheres_conductivity_ratio`] for concentric spheres.
/// All inputs are dimensionless: `ra` (on the gap) finite and `>= 0`, `pr` finite and `> 0`,
/// `diameter_ratio` `= Do / Di` finite and `> 1`. Works with `f32` and `f64`.
/// Validity range: `1e2 <= Ra_c <= 1e7`, else the flag names `"ra"`.
/// Common mistakes: basing `ra` on a diameter instead of the gap, or passing `Di / Do`.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ra"`, `"pr"` or `"diameter_ratio"` when an input is outside
/// its domain; [`Error::NoValue`] when `ra = 0` (the ratio is 0, which is not greater
/// than 0) or the result is otherwise not finite and positive.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::concentric_cylinders_conductivity_ratio;
///
/// fn main() -> Result<(), ricemath_ht_conv::Error> {
///     // Air-like Pr, Do/Di = 2, Rayleigh number on the gap 1e5.
///     let ratio = concentric_cylinders_conductivity_ratio(1e5_f64, 0.7, 2.0)?;
///     assert!((ratio.value - 3.476).abs() < 1e-3);
///     assert!(ratio.in_range());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`concentric_spheres_conductivity_ratio`]: the same ratio for concentric spheres.
/// - [`catton_vertical_enclosure_nusselt`](crate::catton_vertical_enclosure_nusselt):
///   natural convection in a plane vertical cavity.
/// - Reading aid, not a source: [natural convection](https://en.wikipedia.org/wiki/Natural_convection) on English Wikipedia.
///
/// # References
///
/// - Raithby and Hollands (1975), missing (not read).
/// - Method inside the function: [docs/methods/annulus.md#concentric_cylinders_conductivity_ratio](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/annulus.md#concentric_cylinders_conductivity_ratio).
/// - Status: not complete: no source with a locator was read.
pub fn concentric_cylinders_conductivity_ratio<T: Float>(
    ra: T,
    pr: T,
    diameter_ratio: T,
) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    check_input("pr", pr, false)?;
    check_diameter_ratio(diameter_ratio)?;
    let r = diameter_ratio;
    let x = (r - T::ONE) * T::from_f64(0.5);
    let q = pr_quarter(pr);
    let s = T::ONE + r.powf(T::from_f64(-0.6));
    let nu = (((T::from_f64(0.386) * q) * r.ln()) * ra.sqrt().sqrt())
        / (x.powf(T::from_f64(0.75)) * s.powf(T::from_f64(1.25)));
    let l2 = r.ln() * r.ln();
    let s2 = s * s;
    let ra_c = ((l2 * l2) / ((x * x * x) * ((s2 * s2) * s))) * ra;
    Range::new().within("ra", ra_c, 1e2, 1e7).value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(
                concentric_cylinders_conductivity_ratio::<f64>(
                    ra.to_f64(),
                    pr.to_f64(),
                    diameter_ratio.to_f64(),
                )?
                .value,
            )
        } else {
            nu
        },
    )
}

/// The effective conductivity ratio `k_eff / k` between concentric spheres,
/// `0.74 (Pr / (0.861 + Pr))^(1/4) Ra_s^(1/4)`.
///
/// `Ra_s = L Ra_L / ((Di Do)^4 (Di^(-7/5) + Do^(-7/5))^5)`, with the gap
/// `L = (Do - Di) / 2` as the characteristic length of `ra` (`Ra_L`) and `Di = 1`,
/// `Do = diameter_ratio`. The heat rate equals conduction through that gap with `k_eff`
/// in place of `k`.
///
/// # Usage
///
/// Use for natural convection in the gap between concentric spheres; use
/// [`concentric_cylinders_conductivity_ratio`] for concentric cylinders.
/// All inputs are dimensionless: `ra` (on the gap) finite and `>= 0`, `pr` finite and `> 0`,
/// `diameter_ratio` `= Do / Di` finite and `> 1`. Works with `f32` and `f64`.
/// Validity range: `1e2 <= Ra_s <= 1e4`, else the flag names `"ra"`.
/// Common mistakes: basing `ra` on a diameter instead of the gap, or passing `Di / Do`.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ra"`, `"pr"` or `"diameter_ratio"` when an input is outside
/// its domain; [`Error::NoValue`] when `ra = 0` (the ratio is 0, which is not greater
/// than 0) or the result is otherwise not finite and positive.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::concentric_spheres_conductivity_ratio;
///
/// fn main() -> Result<(), ricemath_ht_conv::Error> {
///     // Air-like Pr, Do/Di = 2, Rayleigh number on the gap 1e5.
///     let ratio = concentric_spheres_conductivity_ratio(1e5_f64, 0.7, 2.0)?;
///     assert!((ratio.value - 3.030).abs() < 1e-3);
///     assert!(ratio.in_range());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`concentric_cylinders_conductivity_ratio`]: the same ratio for concentric cylinders.
/// - [`churchill_sphere_natural_nusselt`](crate::churchill_sphere_natural_nusselt):
///   natural convection from a single sphere in open fluid.
/// - Reading aid, not a source: [natural convection](https://en.wikipedia.org/wiki/Natural_convection) on English Wikipedia.
///
/// # References
///
/// - Raithby and Hollands (1975), missing (not read).
/// - Method inside the function: [docs/methods/annulus.md#concentric_spheres_conductivity_ratio](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/annulus.md#concentric_spheres_conductivity_ratio).
/// - Status: not complete: no source with a locator was read.
pub fn concentric_spheres_conductivity_ratio<T: Float>(
    ra: T,
    pr: T,
    diameter_ratio: T,
) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    check_input("pr", pr, false)?;
    check_diameter_ratio(diameter_ratio)?;
    let r = diameter_ratio;
    let x = (r - T::ONE) * T::from_f64(0.5);
    let q = pr_quarter(pr);
    let s = T::ONE + r.powf(T::from_f64(-1.4));
    let nu = ((T::from_f64(0.74) * q) * (x * ra).sqrt().sqrt()) / (r * s.powf(T::from_f64(1.25)));
    let r2 = r * r;
    let s2 = s * s;
    let ra_s = (x / ((r2 * r2) * ((s2 * s2) * s))) * ra;
    Range::new().within("ra", ra_s, 1e2, 1e4).value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(
                concentric_spheres_conductivity_ratio::<f64>(
                    ra.to_f64(),
                    pr.to_f64(),
                    diameter_ratio.to_f64(),
                )?
                .value,
            )
        } else {
            nu
        },
    )
}

uncertain_smooth!(
    concentric_cylinders_conductivity_ratio_u,
    concentric_cylinders_conductivity_ratio_propagate,
    concentric_cylinders_conductivity_ratio,
    3,
    [ra, pr, diameter_ratio]
);
uncertain_smooth!(
    concentric_spheres_conductivity_ratio_u,
    concentric_spheres_conductivity_ratio_propagate,
    concentric_spheres_conductivity_ratio,
    3,
    [ra, pr, diameter_ratio]
);

#[rustfmt::skip]
#[path = "generated/annulus.rs"]
mod forms;
pub use forms::*;
