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
use crate::uncertain::{Analysis, gradient_of, near, uncertain_fn, uncertain_smooth};

/// Hollands' horizontal air-layer Nusselt number,
/// `1 + 1.44 [1 - 1708/Ra]+ + [(Ra/5830)^(1/3) - 1]+`, where `[x]+ = max(x, 0)`.
///
/// # Usage
///
/// Use for a horizontal air layer heated from below, including the conduction regime; for
/// other fluids at high `ra` use [`globe_dropkin_horizontal_enclosure_nusselt`].
/// `ra` is dimensionless, on the gap between the plates, finite and `>= 0`.
/// Works with `f32` and `f64`. Validity range: `ra <= 1e5`, else the flag `"ra"`.
/// `ra <= 1708` gives 1 (conduction only).
/// Common mistakes: using it for liquids (there is no `pr` input), or heating from above.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `ra`; [`Error::NoValue`] if the computed value
/// is not finite and positive.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::hollands_horizontal_enclosure_nusselt;
///
/// fn main() -> Result<(), ricemath_ht_conv::Error> {
///     let nu = hollands_horizontal_enclosure_nusselt(1e4_f64)?;
///     assert!((nu.value - 2.391).abs() < 1e-3);
///     assert!(nu.in_range());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`globe_dropkin_horizontal_enclosure_nusselt`]: higher `ra`, with a `pr` input.
/// - [`catton_vertical_enclosure_nusselt`]: a vertical cavity instead of a horizontal layer.
/// - Reading aid, not a source: [natural convection](https://en.wikipedia.org/wiki/Natural_convection) on English Wikipedia.
///
/// # References
///
/// - Hollands et al. (1976), missing (not read).
/// - Method inside the function: [docs/methods/enclosure.md#hollands_horizontal_enclosure_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/enclosure.md#hollands_horizontal_enclosure_nusselt).
/// - Status: not complete: no source with a locator was read.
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
    Range::new().at_most("ra", ra, 1e5).value(if T::MANTISSA_DIGITS == 24 { T::from_f64(hollands_horizontal_enclosure_nusselt::<f64>(ra.to_f64())?.value) } else { nu })
}

/// Globe-Dropkin's horizontal enclosure Nusselt number, `0.069 Ra^(1/3) Pr^0.074`.
///
/// # Usage
///
/// Use for a horizontal layer heated from below at high `ra`; for air at `ra <= 1e5` use
/// [`hollands_horizontal_enclosure_nusselt`].
/// `ra` (on the gap between the plates) is finite and `>= 0`; `pr` is finite and `> 0`;
/// both dimensionless. Works with `f32` and `f64`.
/// Validity range: `3e5 <= ra <= 7e9`, else the flag `"ra"`.
/// Common mistakes: basing `ra` on the plate width, or passing `ra = 0` (no value).
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `ra` or `pr`, checked in that order;
/// [`Error::NoValue`] if the value is not finite and positive, including `ra = 0`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::globe_dropkin_horizontal_enclosure_nusselt;
///
/// fn main() -> Result<(), ricemath_ht_conv::Error> {
///     let nu = globe_dropkin_horizontal_enclosure_nusselt(1e6_f64, 7.0)?;
///     assert!((nu.value - 7.969).abs() < 1e-3);
///     assert!(nu.in_range());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`hollands_horizontal_enclosure_nusselt`]: air layers at lower `ra`.
/// - [`horizontal_plate_upper_hot_nusselt`](crate::horizontal_plate_upper_hot_nusselt):
///   a single plate in open fluid instead of an enclosed layer.
/// - Reading aid, not a source: [natural convection](https://en.wikipedia.org/wiki/Natural_convection) on English Wikipedia.
///
/// # References
///
/// - Globe and Dropkin (1959), missing (not read).
/// - Method inside the function: [docs/methods/enclosure.md#globe_dropkin_horizontal_enclosure_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/enclosure.md#globe_dropkin_horizontal_enclosure_nusselt).
/// - Status: not complete: no source with a locator was read.
pub fn globe_dropkin_horizontal_enclosure_nusselt<T: Float>(
    ra: T,
    pr: T,
) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    check_input("pr", pr, false)?;
    let nu = (T::from_f64(0.069) * ra.cbrt()) * pr.powf(T::from_f64(0.074));
    Range::new().within("ra", ra, 3e5, 7e9).value(if T::MANTISSA_DIGITS == 24 { T::from_f64(globe_dropkin_horizontal_enclosure_nusselt::<f64>(ra.to_f64(), pr.to_f64())?.value) } else { nu })
}

/// Catton's vertical cavity Nusselt number, with `g = (Pr/(0.2 + Pr)) Ra`:
/// `0.18 g^0.29` for `H/L < 2`, otherwise `0.22 g^0.28 / (H/L)^(1/4)`.
///
/// # Usage
///
/// Use for a vertical cavity of aspect ratio 1 to 10; for taller cavities (10 to 40) use
/// [`macgregor_emery_vertical_enclosure_nusselt`].
/// Dimensionless: `ra` (on the gap `L` between the hot and cold plates) finite and `>= 0`;
/// `pr` and `h_over_l` (height over gap) finite and `> 0`. Works with `f32` and `f64`.
/// Validity: `g >= 1e3`, `ra <= 1e10`, `1e-3 <= pr <= 1e5`, `1 <= h_over_l <= 10`.
/// A `g` below its bound is flagged `"ra"`.
/// Common mistakes: passing `L / H` instead of `H / L`, or basing `ra` on the height.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid inputs, checked in argument order;
/// [`Error::NoValue`] if the value is not finite and positive, including `ra = 0`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::catton_vertical_enclosure_nusselt;
///
/// fn main() -> Result<(), ricemath_ht_conv::Error> {
///     let nu = catton_vertical_enclosure_nusselt(1e6_f64, 0.7, 5.0)?;
///     assert!((nu.value - 6.563).abs() < 1e-3);
///     assert!(nu.in_range());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`macgregor_emery_vertical_enclosure_nusselt`]: taller vertical cavities.
/// - [`hollands_horizontal_enclosure_nusselt`]: a horizontal air layer.
/// - [`churchill_chu_vertical_plate_nusselt`](crate::churchill_chu_vertical_plate_nusselt):
///   a single vertical plate in open fluid.
/// - Reading aid, not a source: [natural convection](https://en.wikipedia.org/wiki/Natural_convection) on English Wikipedia.
///
/// # References
///
/// - Catton (1978), missing (not read).
/// - Method inside the function: [docs/methods/enclosure.md#catton_vertical_enclosure_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/enclosure.md#catton_vertical_enclosure_nusselt).
/// - Status: not complete: no source with a locator was read.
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
        .value(if T::MANTISSA_DIGITS == 24 { T::from_f64(catton_vertical_enclosure_nusselt::<f64>(ra.to_f64(), pr.to_f64(), h_over_l.to_f64())?.value) } else { nu })
}

/// MacGregor-Emery's vertical cavity Nusselt number, `0.42 Ra^(1/4) Pr^0.012 / (H/L)^0.3`.
///
/// # Usage
///
/// Use for a tall vertical cavity (aspect ratio 10 to 40); for 1 to 10 use
/// [`catton_vertical_enclosure_nusselt`].
/// Dimensionless: `ra` (on the gap `L` between the hot and cold plates) finite and `>= 0`;
/// `pr` and `h_over_l` (height over gap) finite and `> 0`. Works with `f32` and `f64`.
/// Validity: `1e4 <= ra <= 1e7`, `1 <= pr <= 2e4`, `10 <= h_over_l <= 40`.
/// Common mistakes: passing `L / H`, or using it for gases with `pr < 1` (flagged).
/// Precision: every operation, including the coefficients and powers, runs in the type of the
/// caller `T`; the `f32` call is evaluated in `f32` and is not the rounded `f64` result.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid inputs, checked in argument order;
/// [`Error::NoValue`] if the value is not finite and positive, including `ra = 0`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::macgregor_emery_vertical_enclosure_nusselt;
///
/// fn main() -> Result<(), ricemath_ht_conv::Error
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 4700 bytes)

#[rustfmt::skip]
#[path = "generated/enclosure.rs"]
mod forms;
pub use forms::*;
