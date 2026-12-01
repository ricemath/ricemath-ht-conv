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
/// `ra` is finite and at least 0, `pr` is finite and greater than 0, and `diameter_ratio`
/// is finite and greater than 1. Validity range: `1e2 <= Ra_c <= 1e7` (the flag names
/// `"ra"`).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ra"`, `"pr"` or `"diameter_ratio"` when an input is outside
/// its domain; [`Error::NoValue`] when `ra = 0` (the ratio is 0, which is not greater
/// than 0).
///
/// # Example
///
/// ```
/// // Pr = 5, Do/Di = 2: the ratio scales as Ra^(1/4), so 16 times Ra doubles it.
/// let low = ricemath_ht_conv::annulus::concentric_cylinders_conductivity_ratio(
///     1e4_f64, 5.0, 2.0,
/// )
/// .unwrap();
/// let high = ricemath_ht_conv::annulus::concentric_cylinders_conductivity_ratio(
///     1.6e5_f64, 5.0, 2.0,
/// )
/// .unwrap();
/// assert!((high.value / low.value - 2.0).abs() <= 2.0 * 1e-12);
/// ```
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
    Range::new().within("ra", ra_c, 1e2, 1e7).value(nu)
}

/// The effective conductivity ratio `k_eff / k` between concentric spheres,
/// `0.74 (Pr / (0.861 + Pr))^(1/4) Ra_s^(1/4)`.
///
/// `Ra_s = L Ra_L / ((Di Do)^4 (Di^(-7/5) + Do^(-7/5))^5)`, with the gap
/// `L = (Do - Di) / 2` as the characteristic length of `ra` (`Ra_L`) and `Di = 1`,
/// `Do = diameter_ratio`. The heat rate equals conduction through that gap with `k_eff`
/// in place of `k`.
///
/// `ra` is finite and at least 0, `pr` is finite and greater than 0, and `diameter_ratio`
/// is finite and greater than 1. Validity range: `1e2 <= Ra_s <= 1e4` (the flag names
/// `"ra"`).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ra"`, `"pr"` or `"diameter_ratio"` when an input is outside
/// its domain; [`Error::NoValue`] when `ra = 0` (the ratio is 0, which is not greater
/// than 0).
///
/// # Example
///
/// ```
/// // Pr = 5, Do/Di = 2: the ratio scales as Ra^(1/4), so 16 times Ra doubles it.
/// let low =
///     ricemath_ht_conv::annulus::concentric_spheres_conductivity_ratio(1e4_f64, 5.0, 2.0)
///         .unwrap();
/// let high =
///     ricemath_ht_conv::annulus::concentric_spheres_conductivity_ratio(1.6e5_f64, 5.0, 2.0)
///         .unwrap();
/// assert!((high.value / low.value - 2.0).abs() <= 2.0 * 1e-12);
/// ```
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
    Range::new().within("ra", ra_s, 1e2, 1e4).value(nu)
}
