//! Natural convection in enclosures: horizontal layers heated from below (Hollands,
//! Globe-Dropkin) and vertical cavities (Catton, MacGregor-Emery).
//!
//! Row `ENCLOSURES`. Spec: `spec/enclosure.yaml`. Tests: `tests/enclosure.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn hollands_horizontal_enclosure_nusselt<T: Float>(ra: T) -> Result<Estimate<T>, Error>
//! pub fn globe_dropkin_horizontal_enclosure_nusselt<T: Float>(ra: T, pr: T) -> Result<Estimate<T>, Error>
//! pub fn catton_vertical_enclosure_nusselt<T: Float>(ra: T, pr: T, h_over_l: T) -> Result<Estimate<T>, Error>
//! pub fn macgregor_emery_vertical_enclosure_nusselt<T: Float>(ra: T, pr: T, h_over_l: T) -> Result<Estimate<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. Each function returns `Result<Estimate<T>, Error>` (`crate::Estimate`,
//! `crate::Error`).
//!
//! Inputs, checked first in the order of the arguments with `crate::error::check_input`:
//! `ra` finite and at least 0 (`zero_allowed = true`); `pr`, `h_over_l` finite and greater
//! than 0. `ra` is based on the gap `L` between the two plates at different temperatures;
//! `h_over_l` is the cavity height over the gap. `Nu = h L / k` (`q = h (T1 - T2)`). Hollands
//! is the form for air (no Prandtl input).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`, `pow` is `Float::powf`,
//! `cbrt`, `sqrt`, `ln`, `ln_1p`, `exp_m1` are the `Float` methods):
//!
//! ```text
//! hollands:  t1 = if ra > c(1708.0) { 1 - c(1708.0) / ra } else { 0 }
//!            t2 = cbrt(ra / c(5830.0)) - 1;  t2 > 0 or t2 = 0
//!            nu = (1 + c(1.44) * t1) + t2
//! globe-dropkin:  nu = (c(0.069) * cbrt(ra)) * pow(pr, c(0.074))
//! catton:   g = (pr / (c(0.2) + pr)) * ra
//!           h_over_l < c(2.0):  nu = c(0.18) * pow(g, c(0.29))
//!           else:               nu = (c(0.22) * pow(g, c(0.28))) / sqrt(sqrt(h_over_l))
//! macgregor-emery:  nu = ((c(0.42) * sqrt(sqrt(ra))) * pow(pr, c(0.012))) / pow(h_over_l, c(0.3))
//! ```
//!
//! Validity range: build it with `crate::estimate::Range` in the order given (`Range::new()`
//! then `.at_least(name, v, lo)`, `.at_most(name, v, hi)` or `.within(name, v, lo, hi)`, the
//! bounds as `f64` literals), and end with `.value(nu)`: it gives `Error::NoValue` when the
//! value is not finite or not greater than 0 (for example an overflow, or a NaN that the
//! method sets for a stated no-value case), else the `Estimate` with the flag.
//! Ranges: hollands: `at_most("ra", ra, 1e5)`. globe-dropkin: `within("ra", ra, 3e5, 7e9)`.
//! catton: `at_least("ra", g, 1e3)`, `at_most("ra", ra, 1e10)`, `within("pr", pr, 1e-3, 1e5)`,
//! `within("h_over_l", h_over_l, 1.0, 10.0)`. macgregor-emery: `within("ra", ra, 1e4, 1e7)`,
//! `within("pr", pr, 1.0, 2e4)`, `within("h_over_l", h_over_l, 10.0, 40.0)`.
//!
//! `ra = 0` gives `NoValue` for globe-dropkin, catton and macgregor-emery (the value 0), and 1
//! for hollands (conduction only).

use crate::error::{Error, check_input};
use crate::estimate::{Estimate, Range};
use crate::float::Float;

/// Hollands' horizontal air-layer Nusselt number,
/// `1 + 1.44 [1 - 1708/Ra]+ + [(Ra/5830)^(1/3) - 1]+`, where `[x]+ = max(x, 0)`.
///
/// The characteristic length is the gap between the plates, heated from below.
/// `ra` must be finite and at least 0. Validity range: `ra <= 1e5` (air).
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `ra`; [`Error::NoValue`] if the computed value
/// is not finite and positive.
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::enclosure::hollands_horizontal_enclosure_nusselt;
/// let nu = hollands_horizontal_enclosure_nusselt(1708.0_f64).unwrap();
/// assert_eq!(nu.value, 1.0);
/// ```
pub fn hollands_horizontal_enclosure_nusselt<T: Float>(ra: T) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    let t1 = if ra > T::from_f64(1708.0) {
        T::ONE - T::from_f64(1708.0) / ra
    } else {
        T::ZERO
    };
    let t2 = (ra / T::from_f64(5830.0)).cbrt() - T::ONE;
    let t2 = if t2 > T::ZERO { t2 } else { T::ZERO };
    let nu = (T::ONE + T::from_f64(1.44) * t1) + t2;
    Range::new().at_most("ra", ra, 1e5).value(nu)
}

/// Globe-Dropkin's horizontal enclosure Nusselt number, `0.069 Ra^(1/3) Pr^0.074`.
///
/// The characteristic length is the gap between the plates, heated from below.
/// `ra` must be finite and at least 0; `pr` must be finite and greater than 0.
/// Validity range: `3e5 <= ra <= 7e9`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `ra` or `pr`, checked in that order;
/// [`Error::NoValue`] if the value is not finite and positive, including `ra = 0`.
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::enclosure::globe_dropkin_horizontal_enclosure_nusselt;
/// let nu = globe_dropkin_horizontal_enclosure_nusselt(1e6_f64, 1.0).unwrap();
/// assert!((nu.value - 6.9).abs() < 1e-12);
/// ```
pub fn globe_dropkin_horizontal_enclosure_nusselt<T: Float>(
    ra: T,
    pr: T,
) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    check_input("pr", pr, false)?;
    let nu = (T::from_f64(0.069) * ra.cbrt()) * pr.powf(T::from_f64(0.074));
    Range::new().within("ra", ra, 3e5, 7e9).value(nu)
}

/// Catton's vertical cavity Nusselt number, with `g = (Pr/(0.2 + Pr)) Ra`:
/// `0.18 g^0.29` for `H/L < 2`, otherwise `0.22 g^0.28 / (H/L)^(1/4)`.
///
/// The characteristic length is the gap `L` between the plates at different temperatures;
/// `h_over_l` is the cavity height divided by that gap. `ra` must be finite and at least 0;
/// `pr` and `h_over_l` must be finite and greater than 0.
/// Validity range: `g >= 1e3`, `ra <= 1e10`, `1e-3 <= pr <= 1e5`, `1 <= h_over_l <= 10`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid inputs, checked in argument order;
/// [`Error::NoValue`] if the value is not finite and positive, including `ra = 0`.
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::enclosure::catton_vertical_enclosure_nusselt;
/// let nu = catton_vertical_enclosure_nusselt(1e6_f64, 1.0, 1.0).unwrap();
/// assert!(nu.value > 9.0 && nu.value < 10.0);
/// assert!(nu.in_range());
/// ```
pub fn catton_vertical_enclosure_nusselt<T: Float>(
    ra: T,
    pr: T,
    h_over_l: T,
) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    check_input("pr", pr, false)?;
    check_input("h_over_l", h_over_l, false)?;
    let g = (pr / (T::from_f64(0.2) + pr)) * ra;
    let nu = if h_over_l < T::from_f64(2.0) {
        T::from_f64(0.18) * g.powf(T::from_f64(0.29))
    } else {
        (T::from_f64(0.22) * g.powf(T::from_f64(0.28))) / h_over_l.sqrt().sqrt()
    };
    Range::new()
        .at_least("ra", g, 1e3)
        .at_most("ra", ra, 1e10)
        .within("pr", pr, 1e-3, 1e5)
        .within("h_over_l", h_over_l, 1.0, 10.0)
        .value(nu)
}

/// MacGregor-Emery's vertical cavity Nusselt number, `0.42 Ra^(1/4) Pr^0.012 / (H/L)^0.3`.
///
/// The characteristic length is the gap `L` between the plates at different temperatures;
/// `h_over_l` is the cavity height divided by that gap. `ra` must be finite and at least 0;
/// `pr` and `h_over_l` must be finite and greater than 0.
/// Validity range: `1e4 <= ra <= 1e7`, `1 <= pr <= 2e4`, `10 <= h_over_l <= 40`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid inputs, checked in argument order;
/// [`Error::NoValue`] if the value is not finite and positive, including `ra = 0`.
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::enclosure::macgregor_emery_vertical_enclosure_nusselt;
/// let nu = macgregor_emery_vertical_enclosure_nusselt(1e4_f64, 1.0, 10.0).unwrap();
/// assert!(nu.value > 2.1 && nu.value < 2.11);
/// assert!(nu.in_range());
/// ```
pub fn macgregor_emery_vertical_enclosure_nusselt<T: Float>(
    ra: T,
    pr: T,
    h_over_l: T,
) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    check_input("pr", pr, false)?;
    check_input("h_over_l", h_over_l, false)?;
    let nu = ((T::from_f64(0.42) * ra.sqrt().sqrt()) * pr.powf(T::from_f64(0.012)))
        / h_over_l.powf(T::from_f64(0.3));
    Range::new()
        .within("ra", ra, 1e4, 1e7)
        .within("pr", pr, 1.0, 2e4)
        .within("h_over_l", h_over_l, 10.0, 40.0)
        .value(nu)
}
