//! Forced flow along a flat plate: laminar, turbulent and mixed boundary layers, and the
//! Churchill-Ozoe laminar form for every Prandtl number.
//!
//! Row `FLAT-PLATE`. Spec: `spec/flat_plate.yaml`; tests: `tests/flat_plate.rs`.
//!
//! Functions (the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn flat_plate_laminar_local_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error>
//! pub fn flat_plate_laminar_average_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error>
//! pub fn flat_plate_turbulent_local_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error>
//! pub fn flat_plate_mixed_average_nusselt<T: Float>(re: T, pr: T, re_c: T) -> Result<Estimate<T>, Error>
//! pub fn churchill_ozoe_flat_plate_local_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. Each function returns `Result<Estimate<T>, Error>` (`crate::Estimate`,
//! `crate::Error`).
//!
//! Inputs, checked first in the order of the arguments with
//! `crate::error::check_input(name, v, false)`: every argument finite and greater than 0. A
//! local function takes `re` = `Re_x` (the distance `x` from the leading edge) and gives
//! `Nu_x = h x / k`; an average function takes `re` = `Re_L` (the plate length `L`) and gives
//! the mean `Nu_L`. `re_c` is the Reynolds number of the transition (often 5e5). Isothermal
//! plate; properties at the film temperature.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`, `pow` is `Float::powf`,
//! `cbrt`, `sqrt`, `ln`, `ln_1p`, `exp_m1` are the `Float` methods):
//!
//! ```text
//! laminar local:    nu = (c(0.332) * sqrt(re)) * cbrt(pr)
//! laminar average:  nu = (c(0.664) * sqrt(re)) * cbrt(pr)
//! turbulent local:  nu = (c(0.0296) * pow(re, c(0.8))) * cbrt(pr)
//! mixed average:    d = (re - re_c) / re_c
//!                   diff = pow(re_c, c(0.8)) * exp_m1(c(0.8) * ln_1p(d))   (= Re^0.8 - Rc^0.8)
//!                   nu = (c(0.037) * diff + c(0.664) * sqrt(re_c)) * cbrt(pr)
//! churchill-ozoe:   w = cbrt(c(0.0468) / pr)
//!                   nu = ((c(0.3387) * sqrt(re)) * cbrt(pr)) / sqrt(sqrt(1 + w * w))
//! ```
//!
//! Validity range: build it with `crate::estimate::Range` in the order given (`Range::new()`
//! then `.at_least(name, v, lo)`, `.at_most(name, v, hi)` or `.within(name, v, lo, hi)`, the
//! bounds as `f64` literals), and end with `.value(nu)`: it gives `Error::NoValue` when the
//! value is not finite or not greater than 0 (for example an overflow, or a NaN that the
//! method sets for a stated no-value case), else the `Estimate` with the flag.
//! Ranges: both laminar functions: `at_most("re", re, 5e5)`, `at_least("pr", pr, 0.6)`.
//! turbulent local: `within("re", re, 5e5, 1e8)`, `within("pr", pr, 0.6, 60)`. mixed:
//! `at_least("re", re - re_c, 0.0)`, `at_most("re", re, 1e8)`, `within("pr", pr, 0.6, 60)`,
//! `within("re_c", re_c, 1e5, 3e6)`. churchill-ozoe: `at_most("re", re, 5e5)`,
//! `at_least("pe", re * pr, 100)`.
//!
//! The mixed form is the textbook `(0.037 Re^0.8 - A) Pr^(1/3)` with
//! `A = 0.037 Rc^0.8 - 0.664 Rc^(1/2)`, written so that `Re` near `Rc` does not cancel; it
//! gives `NoValue` when the value is not greater than 0 (a `re` far below `re_c`).

use crate::error::{Error, check_input};
use crate::estimate::{Estimate, Range};
use crate::float::Float;

/// The laminar local Nusselt number, `Nu_x = 0.332 Re_x^(1/2) Pr^(1/3)`.
///
/// The characteristic length is the distance `x` from the leading edge of an isothermal
/// plate; properties are at the film temperature. `re` and `pr` must be finite and greater
/// than zero. Validity range: `re <= 5e5`, `pr >= 0.6`; extrapolations carry a range flag.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `re` or `pr`; [`Error::NoValue`] if the result
/// is not finite and greater than zero.
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::flat_plate::flat_plate_laminar_local_nusselt;
/// let nu = flat_plate_laminar_local_nusselt(1e4_f64, 1.0).unwrap();
/// assert!((nu.value - 33.2).abs() < 1e-12);
/// ```
pub fn flat_plate_laminar_local_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    let nu = (T::from_f64(0.332) * re.sqrt()) * pr.cbrt();
    Range::new()
        .at_most("re", re, 5e5)
        .at_least("pr", pr, 0.6)
        .value(nu)
}

/// The laminar mean Nusselt number, `Nu_L = 0.664 Re_L^(1/2) Pr^(1/3)`.
///
/// The characteristic length is the isothermal plate length `L`; properties are at the film
/// temperature. `re` and `pr` must be finite and greater than zero. Validity range:
/// `re <= 5e5`, `pr >= 0.6`; extrapolations carry a range flag.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `re` or `pr`; [`Error::NoValue`] if the result
/// is not finite and greater than zero.
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::flat_plate::flat_plate_laminar_average_nusselt;
/// let nu = flat_plate_laminar_average_nusselt(1e4_f64, 1.0).unwrap();
/// assert!((nu.value - 66.4).abs() < 1e-12);
/// ```
pub fn flat_plate_laminar_average_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    let nu = (T::from_f64(0.664) * re.sqrt()) * pr.cbrt();
    Range::new()
        .at_most("re", re, 5e5)
        .at_least("pr", pr, 0.6)
        .value(nu)
}

/// The turbulent local Nusselt number, `Nu_x = 0.0296 Re_x^0.8 Pr^(1/3)`.
///
/// The characteristic length is the distance `x` from the leading edge of an isothermal
/// plate; properties are at the film temperature. `re` and `pr` must be finite and greater
/// than zero. Validity range: `5e5 <= re <= 1e8`, `0.6 <= pr <= 60`; extrapolations are flagged.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `re` or `pr`; [`Error::NoValue`] if the result
/// is not finite and greater than zero.
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::flat_plate::flat_plate_turbulent_local_nusselt;
/// let nu = flat_plate_turbulent_local_nusselt(1e5_f64, 1.0).unwrap();
/// assert!((nu.value - 296.0).abs() < 1e-10);
/// assert_eq!(nu.out_of_range, Some("re"));
/// ```
pub fn flat_plate_turbulent_local_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    let nu = (T::from_f64(0.0296) * re.powf(T::from_f64(0.8))) * pr.cbrt();
    Range::new()
        .within("re", re, 5e5, 1e8)
        .within("pr", pr, 0.6, 60.0)
        .value(nu)
}

/// The mixed mean Nusselt number, `Nu_L = (0.037 Re_L^0.8 - A) Pr^(1/3)`,
/// where `A = 0.037 re_c^0.8 - 0.664 re_c^(1/2)`.
///
/// The characteristic length is the isothermal plate length `L`; `re_c` is the transition
/// Reynolds number. Properties are at the film temperature. All inputs must be finite and
/// greater than zero. Validity range: `re_c <= re <= 1e8`, `0.6 <= pr <= 60`,
/// `1e5 <= re_c <= 3e6`; extrapolations carry the first range flag.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `re`, `pr` or `re_c`, checked in that order;
/// [`Error::NoValue`] if the result is not finite and greater than zero, including far below
/// transition. The difference in powers is evaluated with `ln_1p` and `exp_m1`.
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::flat_plate::flat_plate_mixed_average_nusselt;
/// // At transition, the mean is the laminar mean: 0.664 * sqrt(1e6).
/// let nu = flat_plate_mixed_average_nusselt(1e6_f64, 1.0, 1e6).unwrap();
/// assert!((nu.value - 664.0).abs() < 1e-12);
/// ```
pub fn flat_plate_mixed_average_nusselt<T: Float>(
    re: T,
    pr: T,
    re_c: T,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    check_input("re_c", re_c, false)?;
    let d = (re - re_c) / re_c;
    let diff = re_c.powf(T::from_f64(0.8)) * (T::from_f64(0.8) * d.ln_1p()).exp_m1();
    let nu = (T::from_f64(0.037) * diff + T::from_f64(0.664) * re_c.sqrt()) * pr.cbrt();
    Range::new()
        .at_least("re", re - re_c, 0.0)
        .at_most("re", re, 1e8)
        .within("pr", pr, 0.6, 60.0)
        .within("re_c", re_c, 1e5, 3e6)
        .value(nu)
}

/// The Churchill-Ozoe laminar local Nusselt number,
/// `Nu_x = 0.3387 Re_x^(1/2) Pr^(1/3) / (1 + (0.0468/Pr)^(2/3))^(1/4)`.
///
/// The characteristic length is the distance `x` from the leading edge of an isothermal
/// plate; properties are at the film temperature. `re` and `pr` must be finite and greater
/// than zero. Validity range: `re <= 5e5`, Peclet number `pe = re * pr >= 100`;
/// extrapolations carry a range flag. There is no separate Prandtl-number restriction.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `re` or `pr`; [`Error::NoValue`] if the result
/// is not finite and greater than zero.
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::flat_plate::churchill_ozoe_flat_plate_local_nusselt;
/// let nu = churchill_ozoe_flat_plate_local_nusselt(1e4_f64, 1.0).unwrap();
/// assert!(nu.value > 32.0 && nu.value < 34.0);
/// assert!(nu.in_range());
/// ```
pub fn churchill_ozoe_flat_plate_local_nusselt<T: Float>(
    re: T,
    pr: T,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    let w = (T::from_f64(0.0468) / pr).cbrt();
    let nu = ((T::from_f64(0.3387) * re.sqrt()) * pr.cbrt()) / (T::ONE + w * w).sqrt().sqrt();
    Range::new()
        .at_most("re", re, 5e5)
        .at_least("pe", re * pr, 100.0)
        .value(nu)
}
