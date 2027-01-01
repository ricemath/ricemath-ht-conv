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
use crate::uncertain::uncertain_smooth;

/// The laminar local Nusselt number, `Nu_x = 0.332 Re_x^(1/2) Pr^(1/3)`.
///
/// # Usage
///
/// Use for the local coefficient at one position in a laminar boundary layer; for the plate
/// mean use [`flat_plate_laminar_average_nusselt`].
/// `re` is `Re_x` (distance from the leading edge) and `pr` is at the film temperature of an
/// isothermal plate; both dimensionless, finite and `> 0`. Works with `f32` and `f64`.
/// Validity range: `re <= 5e5`, `pr >= 0.6`, else a range flag.
/// Common mistakes: passing `Re_L` and treating the result as the mean.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `re` or `pr`; [`Error::NoValue`] if the result
/// is not finite and greater than zero.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::flat_plate_laminar_local_nusselt;
///
/// fn main() -> Result<(), ricemath_ht_conv::Error> {
///     let nu = flat_plate_laminar_local_nusselt(1e5_f64, 0.7)?;
///     assert!((nu.value - 93.22).abs() < 0.01);
///     assert!(nu.in_range());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`flat_plate_laminar_average_nusselt`]: the mean over the length, twice the local form.
/// - [`churchill_ozoe_flat_plate_local_nusselt`]: local laminar form that also covers low `pr`.
/// - [`flat_plate_turbulent_local_nusselt`]: local value after transition.
/// - Reading aid, not a source: [boundary layer](https://en.wikipedia.org/wiki/Boundary_layer) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (6.58), p. 306 (read directly).
/// - Method inside the function: [docs/methods/flat_plate.md#flat_plate_laminar_local_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#flat_plate_laminar_local_nusselt).
/// - Status: complete.
pub fn flat_plate_laminar_local_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    let nu = (T::from_f64(0.332) * re.sqrt()) * pr.cbrt();
    Range::new()
        .at_most("re", re, 5e5)
        .at_least("pr", pr, 0.6)
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(
                    flat_plate_laminar_local_nusselt::<f64>(re.to_f64(), pr.to_f64())?.value,
                )
            } else {
                nu
            },
        )
}

/// The laminar mean Nusselt number, `Nu_L = 0.664 Re_L^(1/2) Pr^(1/3)`.
///
/// # Usage
///
/// Use for the mean coefficient of a plate that is laminar over its whole length; if it
/// passes transition use [`flat_plate_mixed_average_nusselt`].
/// `re` is `Re_L` (plate length) and `pr` is at the film temperature of an isothermal plate;
/// both dimensionless, finite and `> 0`. Works with `f32` and `f64`.
/// Validity range: `re <= 5e5`, `pr >= 0.6`, else a range flag.
/// Common mistakes: passing `Re_x` of a mid-plate point, or ignoring the flag.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `re` or `pr`; [`Error::NoValue`] if the result
/// is not finite and greater than zero.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::flat_plate_laminar_average_nusselt;
///
/// fn main() -> Result<(), ricemath_ht_conv::Error> {
///     let nu = flat_plate_laminar_average_nusselt(1e5_f64, 0.7)?;
///     assert!((nu.value - 186.44).abs() < 0.01);
///     assert!(nu.in_range());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`flat_plate_laminar_local_nusselt`]: the local value at one position.
/// - [`flat_plate_mixed_average_nusselt`]: the mean with a turbulent downstream part.
/// - Reading aid, not a source: [boundary layer](https://en.wikipedia.org/wiki/Boundary_layer) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (6.68), p. 309 (read directly).
/// - Method inside the function: [docs/methods/flat_plate.md#flat_plate_laminar_average_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#flat_plate_laminar_average_nusselt).
/// - Status: complete.
pub fn flat_plate_laminar_average_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    let nu = (T::from_f64(0.664) * re.sqrt()) * pr.cbrt();
    Range::new()
        .at_most("re", re, 5e5)
        .at_least("pr", pr, 0.6)
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(
                    flat_plate_laminar_average_nusselt::<f64>(re.to_f64(), pr.to_f64())?.value,
                )
            } else {
                nu
            },
        )
}

/// The turbulent local Nusselt number, `Nu_x = 0.0296 Re_x^0.8 Pr^(1/3)`.
///
/// # Usage
///
/// Use for the local coefficient in a turbulent boundary layer; for the mean of a plate with
/// a laminar start use [`flat_plate_mixed_average_nusselt`].
/// `re` is `Re_x` (distance from the leading edge) and `pr` is at the film temperature of an
/// isothermal plate; both dimensionless, finite and `> 0`. Works with `f32` and `f64`.
/// Validity range: `5e5 <= re <= 1e8`, `0.6 <= pr <= 60`, else a range flag.
/// Common mistakes: using it for laminar `re`, or reading the local value as a mean.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `re` or `pr`; [`Error::NoValue`] if the result
/// is not finite and greater than zero.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::flat_plate_turbulent_local_nusselt;
///
/// fn main() -> Result<(), ricemath_ht_conv::Error> {
///     let nu = flat_plate_turbulent_local_nusselt(1e6_f64, 0.7)?;
///     assert!((nu.value - 1658.28).abs() < 0.01);
///     assert!(nu.in_range());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`flat_plate_laminar_local_nusselt`]: local value before transition.
/// - [`flat_plate_mixed_average_nusselt`]: the mean over laminar and turbulent parts.
/// - Reading aid, not a source: [boundary layer](https://en.wikipedia.org/wiki/Boundary_layer) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (6.112), p. 326 (read directly).
/// - Method inside the function: [docs/methods/flat_plate.md#flat_plate_turbulent_local_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#flat_plate_turbulent_local_nusselt).
/// - Status: not complete: the book has Pr^0.6 (eq. 6.112); the crate has Pr^(1/3).
pub fn flat_plate_turbulent_local_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    let nu = (T::from_f64(0.0296) * re.powf(T::from_f64(0.8))) * pr.cbrt();
    Range::new()
        .within("re", re, 5e5, 1e8)
        .within("pr", pr, 0.6, 60.0)
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(
                    flat_plate_turbulent_local_nusselt::<f64>(re.to_f64(), pr.to_f64())?.value,
                )
            } else {
                nu
            },
        )
}

/// The mixed mean Nusselt number, `Nu_L = (0.037 Re_L^0.8 - A) Pr^(1/3)`,
/// where `A = 0.037 re_c^0.8 - 0.664 re_c^(1/2)`.
///
/// The difference in powers is evaluated with `ln_1p` and `exp_m1`.
///
/// # Usage
///
/// Use for the plate mean when the flow turns turbulent partway; for an all-laminar plate
/// use [`flat_plate_laminar_average_nusselt`].
/// `re` is `Re_L` (plate length), `re_c` the transition Reynolds number (often 5e5), `pr` at
/// the film temperature; isothermal plate; all dimensionless, finite and `> 0`.
/// Validity: `re_c <= re <= 1e8`, `0.6 <= pr <= 60`, `1e5 <= re_c <= 3e6` (first flag).
/// Works with `f32` and `f64`.
/// Common mistakes: swapping `pr` and `re_c`, or using `re` far below `re_c` (no value).
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `re`, `pr` or `re_c`, checked in that order;
/// [`Error::NoValue`] if the result is not finite and greater than zero, including far below
/// transition.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::flat_plate_mixed_average_nusselt;
///
/// fn main() -> Result<(), ricemath_ht_conv::Error> {
///     let nu = flat_plate_mixed_average_nusselt(1e6_f64, 0.7, 5e5)?;
///     assert!((nu.value - 1299.20).abs() < 0.01);
///     assert!(nu.in_range());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`flat_plate_laminar_average_nusselt`]: the mean of a fully laminar plate.
/// - [`flat_plate_turbulent_local_nusselt`]: the local turbulent value.
/// - Reading aid, not a source: [boundary layer](https://en.wikipedia.org/wiki/Boundary_layer) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), missing (not read).
/// - Method inside the function: [docs/methods/flat_plate.md#flat_plate_mixed_average_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#flat_plate_mixed_average_nusselt).
/// - Status: not complete: no source with a locator was read.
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
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(
                    flat_plate_mixed_average_nusselt::<f64>(
                        re.to_f64(),
                        pr.to_f64(),
                        re_c.to_f64(),
                    )?
                    .value,
                )
            } else {
                nu
            },
        )
}

/// The Churchill-Ozoe laminar local Nusselt number,
/// `Nu_x = 0.3387 Re_x^(1/2) Pr^(1/3) / (1 + (0.0468/Pr)^(2/3))^(1/4)`.
///
/// # Usage
///
/// Use for the local laminar value over a wide range of `pr`, including low `pr`; for
/// `pr >= 0.6` the simpler [`flat_plate_laminar_local_nusselt`] also applies.
/// `re` is `Re_x` (distance from the leading edge) and `pr` is at the film temperature of an
/// isothermal plate; both dimensionless, finite and `> 0`. Works with `f32` and `f64`.
/// Validity: `re <= 5e5`, `re * pr >= 100` (flag `"pe"`); no separate `pr` restriction.
/// Common mistakes: reading the local value as the plate mean, or passing `Re_L` for it.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `re` or `pr`; [`Error::NoValue`] if the result
/// is not finite and greater than zero.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::churchill_ozoe_flat_plate_local_nusselt;
///
/// fn main() -> Result<(), ricemath_ht_conv::Error> {
///     let nu = churchill_ozoe_flat_plate_local_nusselt(1e5_f64, 0.7)?;
///     assert!((nu.value - 91.54).abs() < 0.01);
///     assert!(nu.in_range());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`flat_plate_laminar_local_nusselt`]: the simpler local form for `pr >= 0.6`.
/// - [`flat_plate_laminar_average_nusselt`]: the laminar mean over the length.
/// - Reading aid, not a source: [boundary layer](https://en.wikipedia.org/wiki/Boundary_layer) on English Wikipedia.
///
/// # References
///
/// - Churchill and Ozoe (1973), eq. (6.63), p. 308 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read).
/// - Lienhard and Lienhard (2024), eq. (6.63), p. 308 (read directly).
/// - Method inside the function: [docs/methods/flat_plate.md#churchill_ozoe_flat_plate_local_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#churchill_ozoe_flat_plate_local_nusselt).
/// - Status: complete.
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
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(
                    churchill_ozoe_flat_plate_local_nusselt::<f64>(re.to_f64(), pr.to_f64())?.value,
                )
            } else {
                nu
            },
        )
}

/// The laminar local Nusselt number for a uniform wall heat flux, `Nu_x = 0.453 Re_x^(1/2) Pr^(1/3)`.
///
/// # Usage
///
/// Use for the local coefficient at one position of a laminar plate with uniform heat flux.
/// `re` is `Re_x` and `pr` is at the film temperature; both finite and `> 0`. Works with `f32`
/// and `f64`. Validity range: `re < 5e5`, `pr >= 0.6`, else a range flag.
/// Common mistakes: using it for an isothermal plate.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `re` or `pr`; [`Error::NoValue`] if the result
/// is not finite and greater than zero.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::flat_plate::flat_plate_laminar_heat_flux_local_nusselt;
///
/// let nu = flat_plate_laminar_heat_flux_local_nusselt(1e5_f64, 0.7)?;
/// assert!((nu.value - 127.2).abs() < 0.1);
/// assert!(nu.in_range());
/// # Ok::<(), ricemath_ht_conv::Error>(())
/// ```
///
/// # See also
///
/// - [`flat_plate_laminar_local_nusselt`]: the isothermal form.
/// - [`churchill_ozoe_heat_flux_local_nusselt`]: the form for every Prandtl number.
/// - Reading aid, not a source: [boundary layer](https://en.wikipedia.org/wiki/Boundary_layer) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (6.71) (read directly).
/// - Method inside the function: [docs/methods/flat_plate.md#flat_plate_laminar_heat_flux_local_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#flat_plate_laminar_heat_flux_local_nusselt).
/// - Status: not complete: the book has 0.4587 (eq. 6.71); the crate has 0.453.
pub fn flat_plate_laminar_heat_flux_local_nusselt<T: Float>(
    re: T,
    pr: T,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    let nu = (T::from_f64(0.453) * re.sqrt()) * pr.cbrt();
    let mut estimate = Range::new().at_least("pr", pr, 0.6).value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(
                flat_plate_laminar_heat_flux_local_nusselt::<f64>(re.to_f64(), pr.to_f64())?.value,
            )
        } else {
            nu
        },
    )?;
    if re >= T::from_f64(5e5) {
        estimate.out_of_range = Some("re");
    }
    Ok(estimate)
}

/// The turbulent local Nusselt number for a uniform wall heat flux,
/// `Nu_x = 0.0308 Re_x^(4/5) Pr^(1/3)`.
///
/// # Usage
///
/// Use for the local coefficient of a turbulent plate with uniform heat flux.
/// `re` is `Re_x` and `pr` is at the film temperature; both finite and `> 0`. Works with `f32`
/// and `f64`. Validity range: `5e5 <= re <= 1e8`, `0.6 <= pr <= 60`, else a range flag.
/// Common mistakes: using it for laminar `re`.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `re` or `pr`; [`Error::NoValue`] if the result
/// is not finite and greater than zero.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::flat_plate::flat_plate_turbulent_heat_flux_local_nusselt;
///
/// let nu = flat_plate_turbulent_heat_flux_local_nusselt(1e6_f64, 0.7)?;
/// assert!((nu.value - 1725.4).abs() < 0.5);
/// assert!(nu.in_range());
/// # Ok::<(), ricemath_ht_conv::Error>(())
/// ```
///
/// # See also
///
/// - [`flat_plate_turbulent_local_nusselt`]: the isothermal form.
/// - [`flat_plate_laminar_heat_flux_local_nusselt`]: the laminar form.
/// - Reading aid, not a source: [boundary layer](https://en.wikipedia.org/wiki/Boundary_layer) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), missing (not read).
/// - Method inside the function: [docs/methods/flat_plate.md#flat_plate_turbulent_heat_flux_local_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#flat_plate_turbulent_heat_flux_local_nusselt).
/// - Status: not complete: no source with a locator was read.
pub fn flat_plate_turbulent_heat_flux_local_nusselt<T: Float>(
    re: T,
    pr: T,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    let nu = (T::from_f64(0.0308) * re.powf(T::from_f64(0.8))) * pr.cbrt();
    Range::new()
        .within("re", re, 5e5, 1e8)
        .within("pr", pr, 0.6, 60.0)
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(
                    flat_plate_turbulent_heat_flux_local_nusselt::<f64>(re.to_f64(), pr.to_f64())?
                        .value,
                )
            } else {
                nu
            },
        )
}

/// The Churchill-Ozoe local Nusselt number for a uniform wall heat flux,
/// `Nu_x = 0.886 Re_x^(1/2) Pr^(1/2) / (1 + (Pr/0.0207)^(2/3))^(1/4)`.
///
/// # Usage
///
/// Use for the local laminar value with uniform heat flux over a wide range of `pr`.
/// `re` is `Re_x` and `pr` is at the film temperature; both finite and `> 0`. Works with `f32`
/// and `f64`. Validity: `re <= 5e5`, `re * pr >= 100` (flag `"pe"`).
/// Common mistakes: passing `Re_L` for it.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `re` or `pr`; [`Error::NoValue`] if the result
/// is not finite and greater than zero.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::flat_plate::churchill_ozoe_heat_flux_local_nusselt;
///
/// let nu = churchill_ozoe_heat_flux_local_nusselt(1e5_f64, 0.7)?;
/// assert!(nu.value > 100.0 && nu.value < 140.0);
/// assert!(nu.in_range());
/// # Ok::<(), ricemath_ht_conv::Error>(())
/// ```
///
/// # See also
///
/// - [`churchill_ozoe_flat_plate_local_nusselt`]: the isothermal form.
/// - [`flat_plate_laminar_heat_flux_local_nusselt`]: the simpler form for `pr >= 0.6`.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Churchill and Ozoe (1973), missing (not read).
/// - Method inside the function: [docs/methods/flat_plate.md#churchill_ozoe_heat_flux_local_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#churchill_ozoe_heat_flux_local_nusselt).
/// - Status: not complete: no source with a locator was read.
pub fn churchill_ozoe_heat_flux_local_nusselt<T: Float>(
    re: T,
    pr: T,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    let w = (pr / T::from_f64(0.0207)).cbrt();
    let nu = ((T::from_f64(0.886) * re.sqrt()) * pr.sqrt()) / (T::ONE + w * w).sqrt().sqrt();
    Range::new()
        .at_most("re", re, 5e5)
        .at_least("pe", re * pr, 100.0)
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(
                    churchill_ozoe_heat_flux_local_nusselt::<f64>(re.to_f64(), pr.to_f64())?.value,
                )
            } else {
                nu
            },
        )
}

/// The laminar correction factor for an unheated starting length,
/// `(1 - r^(3/4))^(-1/3)` with `r = xi/x`.
///
/// # Usage
///
/// Multiply a laminar local Nusselt number by it when the wall is unheated for `xi` from the
/// leading edge. `xi_over_x` is `xi/x`, finite, `>= 0` and `< 1`. Works with `f32` and `f64`.
/// Common mistakes: passing `x/xi`.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `xi_over_x` not finite, below 0 or at least 1;
/// [`Error::NoValue`] if the result is not finite and greater than zero.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::flat_plate::unheated_start_laminar_factor;
///
/// assert_eq!(unheated_start_laminar_factor(0.0_f64), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`unheated_start_turbulent_factor`]: the turbulent factor.
/// - Reading aid, not a source: [boundary layer](https://en.wikipedia.org/wiki/Boundary_layer) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (6.64), p. 308 (read directly).
/// - Method inside the function: [docs/methods/flat_plate.md#unheated_start_laminar_factor](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#unheated_start_laminar_factor).
/// - Status: complete.
pub fn unheated_start_laminar_factor<T: Float>(xi_over_x: T) -> Result<T, Error> {
    let value = { unheated_factor(xi_over_x, 0.75, -1.0 / 3.0) }?;
    Ok(if T::MANTISSA_DIGITS == 24 {
        T::from_f64(unheated_start_laminar_factor::<f64>(xi_over_x.to_f64())?)
    } else {
        value
    })
}

/// The turbulent correction factor for an unheated starting length,
/// `(1 - r^(9/10))^(-1/9)` with `r = xi/x`.
///
/// # Usage
///
/// Multiply a turbulent local Nusselt number by it when the wall is unheated for `xi` from
/// the leading edge. `xi_over_x` is `xi/x`, finite, `>= 0` and `< 1`. Works with `f32` and
/// `f64`. Common mistakes: passing `x/xi`.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `xi_over_x` not finite, below 0 or at least 1;
/// [`Error::NoValue`] if the result is not finite and greater than zero.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::flat_plate::unheated_start_turbulent_factor;
///
/// assert_eq!(unheated_start_turbulent_factor(0.0_f64), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`unheated_start_laminar_factor`]: the laminar factor.
/// - Reading aid, not a source: [boundary layer](https://en.wikipedia.org/wiki/Boundary_layer) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), missing (not read).
/// - Method inside the function: [docs/methods/flat_plate.md#unheated_start_turbulent_factor](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#unheated_start_turbulent_factor).
/// - Status: not complete: no source with a locator was read.
pub fn unheated_start_turbulent_factor<T: Float>(xi_over_x: T) -> Result<T, Error> {
    let value = { unheated_factor(xi_over_x, 0.9, -1.0 / 9.0) }?;
    Ok(if T::MANTISSA_DIGITS == 24 {
        T::from_f64(unheated_start_turbulent_factor::<f64>(xi_over_x.to_f64())?)
    } else {
        value
    })
}

/// `(1 - r^p)^q` after the input check of `xi_over_x`.
fn unheated_factor<T: Float>(r: T, p: f64, q: f64) -> Result<T, Error> {
    check_input("xi_over_x", r, true)?;
    if r >= T::ONE {
        return Err(Error::InvalidInput {
            name: "xi_over_x",
            reason: "must be less than 1",
        });
    }
    let f = (T::ONE - r.powf(T::from_f64(p))).powf(T::from_f64(q));
    if f.is_finite() && f > T::ZERO {
        Ok(f)
    } else {
        Err(Error::NoValue {
            reason: "factor is not finite and greater than zero",
        })
    }
}

uncertain_smooth!(
    flat_plate_laminar_local_nusselt_u,
    flat_plate_laminar_local_nusselt_propagate,
    flat_plate_laminar_local_nusselt,
    2,
    [re, pr]
);
uncertain_smooth!(
    flat_plate_laminar_average_nusselt_u,
    flat_plate_laminar_average_nusselt_propagate,
    flat_plate_laminar_average_nusselt,
    2,
    [re, pr]
);
uncertain_smooth!(
    flat_plate_turbulent_local_nusselt_u,
    flat_plate_turbulent_local_nusselt_propagate,
    flat_plate_turbulent_local_nusselt,
    2,
    [re, pr]
);
uncertain_smooth!(
    flat_plate_mixed_average_nusselt_u,
    flat_plate_mixed_average_nusselt_propagate,
    flat_plate_mixed_average_nusselt,
    3,
    [re, pr, re_c]
);
uncertain_smooth!(
    churchill_ozoe_flat_plate_local_nusselt_u,
    churchill_ozoe_flat_plate_local_nusselt_propagate,
    churchill_ozoe_flat_plate_local_nusselt,
    2,
    [re, pr]
);
uncertain_smooth!(
    flat_plate_laminar_heat_flux_local_nusselt_u,
    flat_plate_laminar_heat_flux_local_nusselt_propagate,
    flat_plate_laminar_heat_flux_local_nusselt,
    2,
    [re, pr]
);
uncertain_smooth!(
    flat_plate_turbulent_heat_flux_local_nusselt_u,
    flat_plate_turbulent_heat_flux_local_nusselt_propagate,
    flat_plate_turbulent_heat_flux_local_nusselt,
    2,
    [re, pr]
);
uncertain_smooth!(
    churchill_ozoe_heat_flux_local_nusselt_u,
    churchill_ozoe_heat_flux_local_nusselt_propagate,
    churchill_ozoe_heat_flux_local_nusselt,
    2,
    [re, pr]
);

/// The unheated-start factors as an `Estimate`, so that the shared engine can run them.
fn unheated_estimate<T: Float>(factor: Result<T, Error>) -> Result<Estimate<T>, Error> {
    factor.map(|value| Estimate {
        value,
        out_of_range: None,
    })
}
fn unheated_start_laminar_factor_estimate<T: Float>(xi_over_x: T) -> Result<Estimate<T>, Error> {
    unheated_estimate(unheated_start_laminar_factor(xi_over_x))
}
fn unheated_start_turbulent_factor_estimate<T: Float>(xi_over_x: T) -> Result<Estimate<T>, Error> {
    unheated_estimate(unheated_start_turbulent_factor(xi_over_x))
}
uncertain_smooth!(
    unheated_start_laminar_factor_u,
    unheated_start_laminar_factor_propagate,
    unheated_start_laminar_factor_estimate,
    1,
    [xi_over_x]
);
uncertain_smooth!(
    unheated_start_turbulent_factor_u,
    unheated_start_turbulent_factor_propagate,
    unheated_start_turbulent_factor_estimate,
    1,
    [xi_over_x]
);

#[rustfmt::skip]
#[path = "generated/flat_plate.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutation_tests {
    use super::unheated_factor;
    use crate::Error;

    /// Given an underflowed factor, the helper must reject zero even though it is finite.
    #[test]
    fn unheated_factor_rejects_zero() {
        assert!(matches!(
            unheated_factor(0.5_f64, f64::MIN_POSITIVE, 1.0),
            Err(Error::NoValue { .. })
        ));
    }

    /// Given an overflowing factor, positivity alone must not admit infinity.
    #[test]
    fn unheated_factor_rejects_infinity() {
        assert!(matches!(
            unheated_factor(0.5_f64, 1.0, -f64::MAX),
            Err(Error::NoValue { .. })
        ));
    }
}
