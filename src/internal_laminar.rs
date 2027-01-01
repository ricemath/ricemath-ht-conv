//! Laminar flow in a circular tube with a thermal entry length: the Hausen and the
//! Sieder-Tate correlations.
//!
//! Row `INTERNAL-LAMINAR-ENTRY`. Spec: `spec/internal_laminar.yaml`.
//! Replay and property tests: `tests/internal_laminar.rs`.
//!
//! Function signatures (the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn hausen_nusselt<T: Float>(re: T, pr: T, d_over_l: T) -> Result<Estimate<T>, Error>
//! pub fn sieder_tate_laminar_nusselt<T: Float>(re: T, pr: T, d_over_l: T, viscosity_ratio: T) -> Result<Estimate<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. Each function returns `Result<Estimate<T>, Error>` (`crate::Estimate`,
//! `crate::Error`).
//!
//! Inputs, checked first in the order of the arguments with
//! `crate::error::check_input(name, v, zero_allowed)`: `re`, `pr` and `viscosity_ratio`
//! finite and greater than 0 (`zero_allowed = false`); `d_over_l` finite and at least 0
//! (`zero_allowed = true`). `d_over_l` is the inner diameter over the tube length,
//! `viscosity_ratio` is `mu_bulk / mu_wall`. Both give the mean Nusselt number over the length
//! for a constant wall temperature; the Hausen form assumes a developed velocity profile.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`, `pow` is `Float::powf`,
//! `cbrt`, `sqrt`, `ln`, `ln_1p`, `exp_m1` are the `Float` methods):
//!
//! ```text
//! hausen:       gz = (d_over_l * re) * pr;  g13 = cbrt(gz)
//!               nu = c(3.66) + (c(0.0668) * gz) / (1 + c(0.04) * (g13 * g13))
//! sieder_tate:  g = cbrt((d_over_l * re) * pr) * pow(viscosity_ratio, c(0.14))
//!               nu = c(1.86) * g          (d_over_l = 0 gives 0: NoValue)
//! ```
//!
//! Validity range: build it with `crate::estimate::Range` in the order given (`Range::new()`
//! then `.at_least(name, v, lo)`, `.at_most(name, v, hi)` or `.within(name, v, lo, hi)`, the
//! bounds as `f64` literals), and end with `.value(nu)`: it gives `Error::NoValue` when the
//! value is not finite or not greater than 0 (for example an overflow, or a NaN that the
//! method sets for a stated no-value case), else the `Estimate` with the flag.
//! Ranges: `hausen_nusselt`: `at_most("re", re, 2300)`. `sieder_tate_laminar_nusselt`:
//! `at_most("re", re, 2300)`, `within("pr", pr, 0.48, 16700)`,
//! `within("viscosity_ratio", viscosity_ratio, 0.0044, 9.75)`, `at_least("gz", g, 2.0)`.
//!
//! Property: `hausen_nusselt` at `d_over_l = 0` is 3.66 (the fully developed value).

use crate::error::{Error, check_input};
use crate::estimate::{Estimate, Range};
use crate::float::Float;
use crate::uncertain::{Analysis, near, seed, uncertain_fn, uncertain_smooth};

/// The mean Hausen Nusselt number, `3.66 + 0.0668 Gz / (1 + 0.04 Gz^(2/3))`,
/// where `Gz = (D/L) Re Pr`.
///
/// # Usage
///
/// Use for mean laminar thermal entry flow with a developed velocity profile and
/// constant wall temperature; use [`sieder_tate_laminar_nusselt`] for a viscosity correction.
/// Inputs are dimensionless: finite `re > 0`, `pr > 0`, and `d_over_l = D/L >= 0`.
/// Use inner diameter `D` for `re` and `Nu = h D / k`, and consistent units for `D/L`.
/// Validity: `re <= 2300`; extrapolations are flagged.
/// At `d_over_l = 0`, this returns the fully developed limit `3.66`; the
/// Sieder-Tate entry form has no positive value at that limit.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite inputs, nonpositive `re` or `pr`,
/// or negative `d_over_l`.
/// [`Error::NoValue`] if evaluation gives a non-finite or nonpositive result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::hausen_nusselt;
/// let nu = hausen_nusselt(1000.0_f64, 1.0, 0.0).unwrap();
/// assert_eq!(nu.value, 3.66);
/// assert!(nu.in_range());
/// ```
///
/// # See also
///
/// - [`sieder_tate_laminar_nusselt`]: includes the bulk-to-wall viscosity ratio.
/// - [`crate::colburn_nusselt`]: turbulent tube flow instead of laminar entry flow.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), missing (not read).
/// - Method inside the function: [docs/methods/internal_laminar.md#hausen_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_laminar.md#hausen_nusselt).
/// - Status: not complete: no source with a locator was read.
pub fn hausen_nusselt<T: Float>(re: T, pr: T, d_over_l: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    check_input("d_over_l", d_over_l, true)?;
    let gz = (d_over_l * re) * pr;
    let g13 = gz.cbrt();
    let nu =
        T::from_f64(3.66) + (T::from_f64(0.0668) * gz) / (T::ONE + T::from_f64(0.04) * (g13 * g13));
    Range::new().at_most("re", re, 2300.0).value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(hausen_nusselt::<f64>(re.to_f64(), pr.to_f64(), d_over_l.to_f64())?.value)
        } else {
            nu
        },
    )
}

/// The mean Sieder-Tate Nusselt number, `1.86 Gz^(1/3) (mu_bulk/mu_wall)^0.14`,
/// where `Gz = (D/L) Re Pr`, for a constant wall temperature.
///
/// # Usage
///
/// Use for mean laminar thermal entry flow at constant wall temperature with a
/// viscosity correction; use [`hausen_nusselt`] for the fully developed limit.
/// All inputs are dimensionless and finite: `re > 0`, `pr > 0`, `d_over_l = D/L >= 0`,
/// `viscosity_ratio = mu_bulk / mu_wall > 0`. Use inner diameter for `re` and `Nu = h D / k`.
/// Validity: `re <= 2300`, `0.48 <= pr <= 16700`, `0.0044 <= viscosity_ratio <= 9.75`,
/// and `Gz^(1/3) viscosity_ratio^0.14 >= 2`, where `Gz = (D/L) re pr` (flag `"gz"`).
/// Extrapolations are flagged. Keep ratio units consistent; `d_over_l = 0` gives no value.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite inputs, nonpositive `re`, `pr`, or
/// `viscosity_ratio`, or negative `d_over_l`.
/// [`Error::NoValue`] at `d_over_l = 0`, or for a non-finite or nonpositive result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::sieder_tate_laminar_nusselt;
/// let nu = sieder_tate_laminar_nusselt(1000.0_f64, 1.0, 0.008, 1.0).unwrap();
/// assert!(nu.in_range());
/// assert!(nu.value > 0.0);
/// ```
///
/// # See also
///
/// - [`hausen_nusselt`]: developed velocity profile and a finite fully developed limit.
/// - [`crate::sieder_tate_turbulent_nusselt`]: viscosity-corrected turbulent tube flow.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Sieder and Tate (1936), missing (not read).
/// - Method inside the function: [docs/methods/internal_laminar.md#sieder_tate_laminar_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_laminar.md#sieder_tate_laminar_nusselt).
/// - Status: not complete: no source with a locator was read.
pub fn sieder_tate_laminar_nusselt<T: Float>(
    re: T,
    pr: T,
    d_over_l: T,
    viscosity_ratio: T,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    check_input("d_over_l", d_over_l, true)?;
    check_input("viscosity_ratio", viscosity_ratio, false)?;
    let g = ((d_over_l * re) * pr).cbrt() * viscosity_ratio.powf(T::from_f64(0.14));
    let nu = T::from_f64(1.86) * g;
    Range::new()
        .at_most("re", re, 2300.0)
        .within("pr", pr, 0.48, 16700.0)
        .within("viscosity_ratio", viscosity_ratio, 0.0044, 9.75)
        .at_least("gz", g, 2.0)
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(
                    sieder_tate_laminar_nusselt::<f64>(
                        re.to_f64(),
                        pr.to_f64(),
                        d_over_l.to_f64(),
                        viscosity_ratio.to_f64(),
                    )?
                    .value,
                )
            } else {
                nu
            },
        )
}

// only a paid standard; closed by the owner's decision of 2026-12-25.
/// The mean VDI Nusselt number of laminar tube flow with a developing velocity profile and a
/// constant wall temperature.
///
/// # Usage
///
/// Use for the mean Nusselt number over the tube length in laminar flow that develops its
/// velocity and temperature profiles together. With `Gz = Re Pr D/L`:
/// `Nu = (3.66^3 + 0.7^3 + (1.615 Gz^(1/3) - 0.7)^3 + ((2/(1 + 22 Pr))^(1/6) Gz^(1/2))^3)^(1/3)`.
/// Inputs are dimensionless: finite `re > 0`, `pr > 0`, `d_over_l = D/L >= 0`.
/// Validity: `re <= 2300` (flag `"re"`), `0.1 <= pr <= 1000` (flag `"pr"`).
/// At `d_over_l = 0` the value is the fully developed limit `3.66`.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite inputs, nonpositive `re` or `pr`, or negative
/// `d_over_l`. [`Error::NoValue`] if the result is not finite and positive.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::internal_laminar::vdi_laminar_mean_nusselt_t;
/// let nu = vdi_laminar_mean_nusselt_t(1000.0_f64, 7.0, 1.0 / 14.0).unwrap();
/// assert!((nu.value - 14.579).abs() < 1e-3);
/// assert!(nu.in_range());
/// ```
///
/// # See also
///
/// - [`hausen_nusselt`]: developed velocity profile, thermal entry only.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), missing (not read).
/// - Method inside the function: [docs/methods/internal_laminar.md#vdi_laminar_mean_nusselt_t](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_laminar.md#vdi_laminar_mean_nusselt_t).
/// - Status: not complete: only a paid standard; closed by the owner's decision of 2026-12-25.
pub fn vdi_laminar_mean_nusselt_t<T: Float>(
    re: T,
    pr: T,
    d_over_l: T,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    check_input("d_over_l", d_over_l, true)?;
    let c = T::from_f64;
    let gz = (re * pr) * d_over_l;
    let a = c(1.615) * gz.cbrt() - c(0.7);
    let b = (c(2.0) / (T::ONE + c(22.0) * pr)).powf(c(1.0) / c(6.0)) * gz.sqrt();
    let sum = c(3.66) * c(3.66) * c(3.66) + c(0.7) * c(0.7) * c(0.7) + a * a * a + b * b * b;
    let nu = sum.cbrt();
    Range::new()
        .at_most("re", re, 2300.0)
        .within("pr", pr, 0.1, 1000.0)
        .value(
            if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
                T::from_f64(
                    vdi_laminar_mean_nusselt_t::<f64>(re.to_f64(), pr.to_f64(), d_over_l.to_f64())?
                        .value,
                )
            } else {
                nu
            },
        )
}

/// Shah mean Nusselt number of laminar thermal entry flow at constant wall temperature.
///
/// # Usage
///
/// Developed velocity profile, inner diameter for `Re` and `Nu`; dimensionless finite
/// `re > 0`, `pr > 0`, `d_over_l = D/L >= 0`. With `Gz = (re * pr) * d_over_l`, `x = 1/Gz`:
/// `1.615 cbrt(Gz) - 0.7` for `x <= 0.005`, `1.615 cbrt(Gz) - 0.2` for
/// `0.005 < x < 0.03`, and `3.657 + 0.0499 Gz` otherwise.
/// Pieces have small jumps. Validity: `re <= 2300`, extrapolation flagged as `"re"`.
/// At `d_over_l = 0`, the fully developed value is `3.657` (`x = infinity`).
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite inputs, nonpositive `re` or `pr`, or negative
/// `d_over_l`. [`Error::NoValue`] if evaluation gives no finite positive value.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::internal_laminar::shah_entry_mean_nusselt_t;
/// let nu = shah_entry_mean_nusselt_t(1000.0_f64, 7.0, 0.0).unwrap();
/// assert_eq!(nu.value, 3.657);
/// ```
///
/// # See also
///
/// - [`vdi_laminar_mean_nusselt_t`]: developing velocity and temperature profiles.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), missing (not read).
/// - Method inside the function: [docs/methods/internal_laminar.md#shah_entry_mean_nusselt_t](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_laminar.md#shah_entry_mean_nusselt_t).
/// - Status: not complete: no source with a locator was read.
pub fn shah_entry_mean_nusselt_t<T: Float>(
    re: T,
    pr: T,
    d_over_l: T,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    check_input("d_over_l", d_over_l, true)?;
    let gz = (re * pr) * d_over_l;
    let x = T::ONE / gz;
    let c = T::from_f64;
    let nu = if x <= c(0.005) {
        c(1.615) * gz.cbrt() - c(0.7)
    } else if x < c(0.03) {
        c(1.615) * gz.cbrt() - c(0.2)
    } else {
        c(3.657) + c(0.0499) * gz
    };
    Range::new().at_most("re", re, 2300.0).value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(
                shah_entry_mean_nusselt_t::<f64>(re.to_f64(), pr.to_f64(), d_over_l.to_f64())?
                    .value,
            )
        } else {
            nu
        },
    )
}

/// Fully developed laminar rectangular duct Nusselt number using the Shah-London T form.
///
/// # Usage
///
/// Use for fully developed laminar flow in a rectangular duct at constant wall temperature.
/// `aspect` is the short side over the long side, finite and in `[0, 1]`. `Nu = h D / k` uses
/// the hydraulic diameter of the duct.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `aspect`, or `aspect` outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::internal_laminar::shah_london_rectangular_nusselt_t;
/// let nu = shah_london_rectangular_nusselt_t(1.0_f64).unwrap();
/// assert!(nu.in_range());
/// assert!(nu.value > 0.0);
/// ```
///
/// # See also
///
/// - [`shah_london_rectangular_nusselt_h1`]: the constant-heat-flux form.
/// - [`rectangular_hydraulic_diameter`]: the length scale for `Nu` and `Re`.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), missing (not read).
/// - Method inside the function: [docs/methods/internal_laminar.md#shah_london_rectangular_nusselt_t](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_laminar.md#shah_london_rectangular_nusselt_t).
/// - Status: not complete: no source with a locator was read.
pub fn shah_london_rectangular_nusselt_t<T: Float>(aspect: T) -> Result<Estimate<T>, Error> {
    check_input("aspect", aspect, true)?;
    if aspect > T::ONE {
        return Err(Error::InvalidInput {
            name: "aspect",
            reason: "must be at most 1",
        });
    }
    let a = aspect;
    let poly = T::from_f64(-0.548);
    let poly = T::from_f64(2.702) + a * poly;
    let poly = T::from_f64(-5.119) + a * poly;
    let poly = T::from_f64(4.970) + a * poly;
    let poly = T::from_f64(-2.610) + a * poly;
    let nu = T::from_f64(7.541) * (T::ONE + a * poly);
    Range::new().value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(shah_london_rectangular_nusselt_t::<f64>(aspect.to_f64())?.value)
        } else {
            nu
        },
    )
}

/// Fully developed laminar rectangular duct Nusselt number using the Shah-London H1 form.
///
/// # Usage
///
/// Use for fully developed laminar flow in a rectangular duct with constant axial heat flux and
/// constant peripheral wall temperature. `aspect` is the short side over the long side, finite
/// and in `[0, 1]`. `Nu = h D / k` uses the hydraulic diameter of the duct.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `aspect`, or `aspect` outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::internal_laminar::shah_london_rectangular_nusselt_h1;
/// let nu = shah_london_rectangular_nusselt_h1(1.0_f64).unwrap();
/// assert!(nu.in_range());
/// assert!(nu.value > 0.0);
/// ```
///
/// # See also
///
/// - [`shah_london_rectangular_nusselt_t`]: the constant-wall-temperature form.
/// - [`rectangular_hydraulic_diameter`]: the length scale for `Nu` and `Re`.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), missing (not read).
/// - Method inside the function: [docs/methods/internal_laminar.md#shah_london_rectangular_nusselt_h1](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_laminar.md#shah_london_rectangular_nusselt_h1).
/// - Status: not complete: no source with a locator was read.
pub fn shah_london_rectangular_nusselt_h1<T: Float>(aspect: T) -> Result<Estimate<T>, Error> {
    check_input("aspect", aspect, true)?;
    if aspect > T::ONE {
        return Err(Error::InvalidInput {
            name: "aspect",
            reason: "must be at most 1",
        });
    }
    let a = aspect;
    let poly = T::from_f64(-0.1861);
    let poly = T::from_f64(1.0578) + a * poly;
    let poly = T::from_f64(-2.4765) + a * poly;
    let poly = T::from_f64(3.0853) + a * poly;
    let poly = T::from_f64(-2.0421) + a * poly;
    let nu = T::from_f64(8.235) * (T::ONE + a * poly);
    Range::new().value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(shah_london_rectangular_nusselt_h1::<f64>(aspect.to_f64())?.value)
        } else {
            nu
        },
    )
}

/// Hydraulic diameter of a rectangular duct, `2 width height / (width + height)`.
///
/// # Usage
///
/// Use to get the length scale for `Re` and `Nu = h D / k` in a rectangular duct. `width` and
/// `height` are finite and greater than 0, in the same length unit; the result has that unit.
/// The order of `width` and `height` does not matter.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite or nonpositive `width` or `height`;
/// [`Error::NoValue`] when the result is not finite and positive.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::internal_laminar::rectangular_hydraulic_diameter;
/// // A square duct has a hydraulic diameter equal to its side.
/// let d = rectangular_hydraulic_diameter(2.0_f64, 2.0).unwrap();
/// assert!((d - 2.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`shah_london_rectangular_nusselt_t`]: fully developed Nusselt number at constant wall
///   temperature.
/// - [`shah_london_rectangular_nusselt_h1`]: fully developed Nusselt number at constant heat flux.
/// - Reading aid, not a source: [hydraulic diameter](https://en.wikipedia.org/wiki/Hydraulic_diameter) on English Wikipedia.
///
/// # References
///
/// - Method inside the function: [docs/methods/internal_laminar.md#rectangular_hydraulic_diameter](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_laminar.md#rectangular_hydraulic_diameter).
/// - Status: complete.
pub fn rectangular_hydraulic_diameter<T: Float>(width: T, height: T) -> Result<T, Error> {
    check_input("width", width, false)?;
    check_input("height", height, false)?;
    let value = (T::TWO * width * height) / (width + height);
    if value.is_finite() && value > T::ZERO {
        Ok(if T::MANTISSA_DIGITS == 24 {
            T::from_f64(rectangular_hydraulic_diameter::<f64>(
                width.to_f64(),
                height.to_f64(),
            )?)
        } else {
            value
        })
    } else {
        Err(Error::NoValue {
            reason: "hydraulic diameter is not finite and positive",
        })
    }
}

uncertain_smooth!(
    hausen_nusselt_u,
    hausen_nusselt_propagate,
    hausen_nusselt,
    3,
    [re, pr, d_over_l]
);
uncertain_smooth!(
    sieder_tate_laminar_nusselt_u,
    sieder_tate_laminar_nusselt_propagate,
    sieder_tate_laminar_nusselt,
    4,
    [re, pr, d_over_l, viscosity_ratio]
);
uncertain_smooth!(
    vdi_laminar_mean_nusselt_t_u,
    vdi_laminar_mean_nusselt_t_propagate,
    vdi_laminar_mean_nusselt_t,
    3,
    [re, pr, d_over_l]
);
uncertain_smooth!(
    shah_london_rectangular_nusselt_t_u,
    shah_london_rectangular_nusselt_t_propagate,
    shah_london_rectangular_nusselt_t,
    1,
    [aspect]
);
uncertain_smooth!(
    shah_london_rectangular_nusselt_h1_u,
    shah_london_rectangular_nusselt_h1_propagate,
    shah_london_rectangular_nusselt_h1,
    1,
    [aspect]
);

/// The hydraulic diameter as an `Estimate`, so that the shared engine can run it.
fn rectangular_hydraulic_diameter_estimate<T: Float>(
    width: T,
    height: T,
) -> Result<Estimate<T>, Error> {
    rectangular_hydraulic_diameter(width, height).map(|value| Estimate {
        value,
        out_of_range: None,
    })
}
uncertain_smooth!(
    rectangular_hydraulic_diameter_u,
    rectangular_hydraulic_diameter_propagate,
    rectangular_hydraulic_diameter_estimate,
    2,
    [width, height]
);

/// One of the three forms of the Shah entry correlation as a function of `gz`.
fn shah_branch<T: Float>(gz: T, branch: usize) -> T {
    let c = T::from_f64;
    match branch {
        0 => c(1.615) * gz.cbrt() - c(0.7),
        1 => c(1.615) * gz.cbrt() - c(0.2),
        _ => c(3.657) + c(0.0499) * gz,
    }
}

/// The seams of `shah_entry_mean_nusselt_t` are at `gz = 200` and `gz = 1/0.03`, both jumps
/// (the step is 0.5 and 0.32). The standard deviation of `gz` decides whether a seam is near.
/// Every branch that a near seam joins gets its full gradient, and the step is the largest
/// step across a near seam.
fn shah_entry_analysis(x: &[f64; 3], cov: &[[f64; 3]; 3]) -> Analysis<3> {
    let d = seed(x);
    let gz = (d[0] * d[1]) * d[2];
    let sd = {
        let mut s = 0.0;
        for (gi, row) in gz.g.iter().zip(cov.iter()) {
            for (gj, cij) in gz.g.iter().zip(row.iter()) {
                if gi.is_finite() && gj.is_finite() {
                    s += gi * gj * cij;
                }
            }
        }
        libm::sqrt(s.max(0.0))
    };
    let seams = [(200.0, 0, 1), (1.0 / 0.03, 1, 2)];
    let own = if 1.0 / gz.v <= 0.005 {
        0
    } else if 1.0 / gz.v < 0.03 {
        1
    } else {
        2
    };
    let mut used = [false; 3];
    if let Some(u) = used.get_mut(own) {
        *u = true;
    }
    let mut an = Analysis::empty();
    an.push(shah_branch(gz, own).g);
    for (at, lo, hi) in seams {
        if near(gz.v, at, sd) {
            for b in [lo, hi] {
                if let Some(u) = used.get_mut(b) {
                    if !*u {
                        *u = true;
                        an.push(shah_branch(gz, b).g);
                    }
                }
            }
            let step = libm::fabs(shah_branch(at, lo) - shah_branch(at, hi));
            an.step = an.step.max(step);
            an.seam = Some("d_over_l");
        }
    }
    an
}

uncertain_fn!(
    shah_entry_mean_nusselt_t_u,
    shah_entry_mean_nusselt_t_propagate,
    shah_entry_mean_nusselt_t,
    3,
    [re, pr, d_over_l],
    |x, c| Ok(shah_entry_analysis(x, c))
);

#[rustfmt::skip]
#[path = "generated/internal_laminar.rs"]
mod forms;
pub use forms::*;
