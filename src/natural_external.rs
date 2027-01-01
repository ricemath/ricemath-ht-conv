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
    Range::new().at_most("ra", ra, 1e12).value(if T::MANTISSA_DIGITS == 24 { T::from_f64(churchill_chu_vertical_plate_nusselt::<f64>(ra.to_f64(), pr.to_f64())?.value) } else { nu })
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
/// - Method inside the function: [docs/methods/natural_external.md#churchill_chu_vertical_plate_laminar_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#churchill_chu_vertical_plate_laminar_n <<cut 8 chars by kit>>
/// - Status: complete.
pub fn churchill_chu_vertical_plate_laminar_nusselt<T: Float>(
    ra: T,
    pr: T,
) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    check_input("pr", pr, false)?;
    let nu =
        T::from_f64(0.68) + (T::from_f64(0.670) * ra.sqrt().sqrt()) / psi(pr, 0.492, 4.0 / 9.0);
    Range::new().at_most("ra", ra, 1e9).value(if T::MANTISSA_DIGITS == 24 { T::from_f64(churchill_chu_vertical_plate_laminar_nusselt::<f64>(ra.to_f64(), pr.to_f64())?.value) } else { nu })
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
/// - Method inside the function: [docs/methods/natural_external.md#churchill_chu_horizontal_cylinder_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#churchill_chu_horizontal_cylinder_nusselt <<cut 2 chars by kit>>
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
    Range::new().at_most("ra", ra, 1e12).value(if T::MANTISSA_DIGITS == 24 { T::from_f64(churchill_chu_horizontal_cylinder_nusselt::<f64>(ra.to_f64(), pr.to_f64())?.value) } else { nu })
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
        .value(if T::MANTISSA_DIGITS == 24 { T::from_f64(churchill_sphere_natural_nusselt::<f64>(ra.to_f64(), pr.to_f64())?.value) } else { nu })
}

/// Combine forced an
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 16878 bytes)

#[rustfmt::skip]
#[path = "generated/natural_external.rs"]
mod forms;
pub use forms::*;
