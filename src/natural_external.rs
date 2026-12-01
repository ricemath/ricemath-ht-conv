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

// `(1 + (a / Pr)^(9/16))^e`. `0.5625` is `9/16`. The exponent is the `f64` quotient
// (`8/27` or `4/9`) converted with `from_f64`, the order the fixture tolerances use.
fn psi<T: Float>(pr: T, a: f64, exponent: f64) -> T {
    (T::ONE + (T::from_f64(a) / pr).powf(T::from_f64(0.5625))).powf(T::from_f64(exponent))
}

/// The mean Nusselt number of natural convection on an isothermal vertical plate,
/// `(0.825 + 0.387 Ra^(1/6) / (1 + (0.492/Pr)^(9/16))^(8/27))^2` (Churchill-Chu).
///
/// The characteristic length is the plate height. `ra` is the Rayleigh number (finite and
/// at least 0, so `ra = 0` is valid) and `pr` the Prandtl number (finite and greater than
/// 0). Validity range: `ra <= 1e12`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ra"` or `"pr"` for an input outside its domain.
///
/// # Example
///
/// ```
/// // Ra = 0: the Rayleigh term is 0, so Nu = 0.825^2 = 0.680625.
/// let nu = ricemath_ht_conv::natural_external::churchill_chu_vertical_plate_nusselt(0.0_f64, 0.7)
///     .unwrap();
/// assert!((nu.value - 0.680_625).abs() < 1e-15);
/// assert!(nu.in_range());
/// ```
pub fn churchill_chu_vertical_plate_nusselt<T: Float>(ra: T, pr: T) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    check_input("pr", pr, false)?;
    let t =
        T::from_f64(0.825) + (T::from_f64(0.387) * ra.cbrt().sqrt()) / psi(pr, 0.492, 8.0 / 27.0);
    let nu = t * t;
    Range::new().at_most("ra", ra, 1e12).value(nu)
}

/// The mean Nusselt number of laminar natural convection on an isothermal vertical plate,
/// `0.68 + 0.670 Ra^(1/4) / (1 + (0.492/Pr)^(9/16))^(4/9)` (Churchill-Chu).
///
/// The characteristic length is the plate height. `ra` is the Rayleigh number (finite and
/// at least 0, so `ra = 0` is valid) and `pr` the Prandtl number (finite and greater than
/// 0). Validity range: `ra <= 1e9`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ra"` or `"pr"` for an input outside its domain.
///
/// # Example
///
/// ```
/// // Ra = 0: the Rayleigh term is 0, so Nu = 0.68.
/// let nu =
///     ricemath_ht_conv::natural_external::churchill_chu_vertical_plate_laminar_nusselt(0.0_f64, 0.7)
///         .unwrap();
/// assert!((nu.value - 0.68).abs() < 1e-15);
/// assert!(nu.in_range());
/// ```
pub fn churchill_chu_vertical_plate_laminar_nusselt<T: Float>(
    ra: T,
    pr: T,
) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    check_input("pr", pr, false)?;
    let nu =
        T::from_f64(0.68) + (T::from_f64(0.670) * ra.sqrt().sqrt()) / psi(pr, 0.492, 4.0 / 9.0);
    Range::new().at_most("ra", ra, 1e9).value(nu)
}

/// The mean Nusselt number of natural convection on an isothermal horizontal cylinder,
/// `(0.60 + 0.387 Ra^(1/6) / (1 + (0.559/Pr)^(9/16))^(8/27))^2` (Churchill-Chu).
///
/// The characteristic length is the cylinder diameter. `ra` is the Rayleigh number (finite
/// and at least 0, so `ra = 0` is valid) and `pr` the Prandtl number (finite and greater
/// than 0). Validity range: `ra <= 1e12`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ra"` or `"pr"` for an input outside its domain.
///
/// # Example
///
/// ```
/// // Ra = 0: the Rayleigh term is 0, so Nu = 0.60^2 = 0.36.
/// let nu =
///     ricemath_ht_conv::natural_external::churchill_chu_horizontal_cylinder_nusselt(0.0_f64, 0.7)
///         .unwrap();
/// assert!((nu.value - 0.36).abs() < 1e-15);
/// assert!(nu.in_range());
/// ```
pub fn churchill_chu_horizontal_cylinder_nusselt<T: Float>(
    ra: T,
    pr: T,
) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    check_input("pr", pr, false)?;
    let t =
        T::from_f64(0.60) + (T::from_f64(0.387) * ra.cbrt().sqrt()) / psi(pr, 0.559, 8.0 / 27.0);
    let nu = t * t;
    Range::new().at_most("ra", ra, 1e12).value(nu)
}

/// The mean Nusselt number of natural convection on an isothermal sphere,
/// `2 + 0.589 Ra^(1/4) / (1 + (0.469/Pr)^(9/16))^(4/9)` (Churchill).
///
/// The characteristic length is the sphere diameter. `ra` is the Rayleigh number (finite and
/// at least 0, so `ra = 0` is valid) and `pr` the Prandtl number (finite and greater than
/// 0). Validity range: `ra <= 1e11` and `pr >= 0.7`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ra"` or `"pr"` for an input outside its domain.
///
/// # Example
///
/// ```
/// // Ra = 0: the Rayleigh term is 0, so Nu = 2.
/// let nu = ricemath_ht_conv::natural_external::churchill_sphere_natural_nusselt(0.0_f64, 0.7)
///     .unwrap();
/// assert!((nu.value - 2.0).abs() < 1e-15);
/// assert!(nu.in_range());
/// ```
pub fn churchill_sphere_natural_nusselt<T: Float>(ra: T, pr: T) -> Result<Estimate<T>, Error> {
    check_input("ra", ra, true)?;
    check_input("pr", pr, false)?;
    let nu = T::from_f64(2.0) + (T::from_f64(0.589) * ra.sqrt().sqrt()) / psi(pr, 0.469, 4.0 / 9.0);
    Range::new()
        .at_most("ra", ra, 1e11)
        .at_least("pr", pr, 0.7)
        .value(nu)
}

/// Combine forced and natural convection using the Churchill mixed-convection form.
///
/// `nu_forced` and `nu_natural` are finite and at least 0; `exponent` is finite and greater
/// than 0. Assisting flow uses the plus sign and opposing flow the minus sign. The validity
/// range is `3 <= exponent <= 4`.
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
        return Range::new().within("exponent", exponent, 3.0, 4.0).value(nu_natural);
    }
    let ratio = nu_natural / nu_forced;
    let log_power = exponent * ratio.ln();
    let power = log_power.exp();
    if !assisting && power >= T::ONE {
        return Err(Error::NoValue { reason: "opposing mixed convection has no positive Nusselt number" });
    }
    let log_base = if assisting { power.ln_1p() } else { (-power).ln_1p() };
    let value = nu_forced * (log_base / exponent).exp();
    Range::new().within("exponent", exponent, 3.0, 4.0).value(value)
}

/// Richardson number `Ri = Gr / Re²`; `gr` is finite and at least 0 and `re` is finite and
/// greater than 0. The validity range is `0.1 <= Ri <= 10`.
pub fn richardson_number<T: Float>(gr: T, re: T) -> Result<Estimate<T>, Error> {
    check_input("gr", gr, true)?;
    check_input("re", re, false)?;
    let ri = gr / (re * re);
    Range::new().within("ri", ri, 0.1, 10.0).value(ri)
}
