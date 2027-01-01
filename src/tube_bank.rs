//! Cross flow over a bank of tubes: the Zukauskas correlation, its row correction, and the
//! ratio of the largest velocity in the bank to the approach velocity.
//!
//! Status: implemented. Row `TUBE-BANK` wrote this module and its test file `tests/tube_bank.rs`,
//! and sets `status: implemented` in `spec/tube_bank.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn zukauskas_tube_bank_nusselt<T: Float>(layout: TubeLayout, re: T, pr: T, pr_wall: T, st_over_sl: T) -> Result<Estimate<T>, Error>
//! pub fn zukauskas_row_correction<T: Float>(layout: TubeLayout, rows: u32) -> Result<Estimate<T>, Error>
//! pub fn tube_bank_max_velocity_ratio<T: Float>(layout: TubeLayout, st_over_d: T, sl_over_d: T) -> Result<Estimate<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. Each function returns `Result<Estimate<T>, Error>` (`crate::Estimate`,
//! `crate::Error`).
//!
//! Inputs, checked first in the order of the arguments: `re`, `pr`, `pr_wall`, `st_over_sl`,
//! `sl_over_d` with `crate::error::check_input(name, v, false)` (finite and greater than 0);
//! `rows` at least 1, else `Error::InvalidInput { name: "rows", reason: "must be at least 1" }`;
//! `st_over_d` finite and greater than 1, else `Error::InvalidInput { name: "st_over_d", .. }`;
//! for `TubeLayout::Staggered` then `sd` (below) greater than 1, else
//! `Error::InvalidInput { name: "sl_over_d", .. }` (the tubes overlap on the diagonal).
//! `re` is based on the tube diameter and the largest velocity in the bank; `pr_wall` is the
//! Prandtl number at the wall temperature; `st_over_sl` is the transverse over the
//! longitudinal pitch; `st_over_d`, `sl_over_d` are the pitches over the tube diameter. The
//! Nusselt number is the mean of a bank of 20 rows or more; `zukauskas_row_correction` is
//! the factor for fewer rows (its value is 1 from 20 rows).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`, `pow` is `Float::powf`,
//! `cbrt`, `sqrt`, `ln`, `ln_1p`, `exp_m1` are the `Float` methods):
//!
//! ```text
//! bank: (C, m) by re (each compared as re < c(bound)):
//!   re < 100:   Aligned (0.80, 0.40), Staggered (0.90, 0.40)
//!   re < 1000:  both (0.51, 0.50)   (the bank as single cylinders; PLAN.md, adjustment 4)
//!   re < 2e5:   Aligned (0.27, 0.63);  Staggered: st_over_sl < c(2.0):
//!               C = c(0.35) * pow(st_over_sl, c(0.2)), else C = c(0.40);  m = 0.60
//!   else:       Aligned (0.021, 0.84), Staggered (0.022, 0.84)
//!   nu = ((C * pow(re, c(m))) * pow(pr, c(0.36))) * sqrt(sqrt(pr / pr_wall))
//! rows: N = [1, 2, 3, 4, 5, 7, 10, 13, 16, 20]
//!       Aligned   [0.70, 0.80, 0.86, 0.90, 0.92, 0.95, 0.97, 0.98, 0.99, 1.0]
//!       Staggered [0.64, 0.76, 0.84, 0.89, 0.92, 0.95, 0.97, 0.98, 0.99, 1.0]
//!       rows >= 20: 1;  else i with N[i] <= rows < N[i+1]:
//!       v = c(v0) + (c(v1) - c(v0)) * (T(rows - N[i]) / T(N[i+1] - N[i]))
//!       (T(n) = T::from_f64(f64::from(n)); no indexing: iterate over the pairs)
//! ratio: Aligned: st / (st - 1)
//!        Staggered: h = st * c(0.5);  sd = sqrt(sl * sl + h * h)
//!        2 * (sd - 1) < st - 1:  st / (2 * (sd - 1));  else st / (st - 1)
//! ```
//!
//! Validity range: build it with `crate::estimate::Range` in the order given (`Range::new()`
//! then `.at_least(name, v, lo)`, `.at_most(name, v, hi)` or `.within(name, v, lo, hi)`, the
//! bounds as `f64` literals), and end with `.value(nu)`: it gives `Error::NoValue` when the
//! value is not finite or not greater than 0 (for example an overflow, or a NaN that the
//! method sets for a stated no-value case), else the `Estimate` with the flag.
//! Ranges: bank: `within("re", re, 10, 2e6)`, `within("pr", pr, 0.7, 500)`, and for
//! `TubeLayout::Aligned` `at_least("st_over_sl", st_over_sl, 0.7)`. `zukauskas_row_correction`
//! and `tube_bank_max_velocity_ratio` have no range: `Range::new().value(v)`.
//!
//! The fixture column `variant` holds the layout (`aligned`, `staggered`), and for
//! `zukauskas_row_correction` also the rows (`aligned/7`). A match on `TubeLayout` inside the
//! crate needs no wildcard arm.

use crate::error::{Error, check_input};
use crate::estimate::{Estimate, Range};
use crate::float::Float;
use crate::kinds::TubeLayout;
use crate::uncertain::{
    Analysis, Dual, Measured, Propagated, Uncertain, UncertainError, engine, near, seed,
};

/// Row counts and factors of the Zukauskas correction (aligned). Pairs, not an indexed table.
const ALIGNED_ROWS: [(u32, f64); 10] = [
    (1, 0.70),
    (2, 0.80),
    (3, 0.86),
    (4, 0.90),
    (5, 0.92),
    (7, 0.95),
    (10, 0.97),
    (13, 0.98),
    (16, 0.99),
    (20, 1.0),
];

/// Row counts and factors of the Zukauskas correction (staggered).
const STAGGERED_ROWS: [(u32, f64); 10] = [
    (1, 0.64),
    (2, 0.76),
    (3, 0.84),
    (4, 0.89),
    (5, 0.92),
    (7, 0.95),
    (10, 0.97),
    (13, 0.98),
    (16, 0.99),
    (20, 1.0),
];

/// The mean Nusselt number of a tube bank in cross flow (Zukauskas),
/// `C Re^m Pr^0.36 (Pr/Pr_wall)^(1/4)`.
///
/// # Usage
///
/// Use for mean cross flow over a bank of at least 20 rows; multiply by
/// [`zukauskas_row_correction`] for fewer rows. Choose aligned or staggered `layout`.
/// All numeric inputs are dimensionless, finite, and positive: `re`, `pr`, `pr_wall`, `st_over_sl`.
/// Use tube diameter for `Nu = h D / k` and `re`, and the largest bank velocity for `re`.
/// `pr` and `pr_wall` use bulk and wall temperatures; `st_over_sl = S_T/S_L` is a pitch ratio.
/// Validity: `10 <= re <= 2e6`, `0.7 <= pr <= 500`, and aligned `st_over_sl >= 0.7`;
/// extrapolations are flagged. Do not use approach velocity to form `re`; get its multiplier
/// from [`tube_bank_max_velocity_ratio`].
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite or nonpositive `re`, `pr`, `pr_wall`, or `st_over_sl`.
/// [`Error::NoValue`] if evaluation gives a non-finite or nonpositive result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::{zukauskas_tube_bank_nusselt, TubeLayout};
/// let nu = zukauskas_tube_bank_nusselt(TubeLayout::Aligned, 1e4_f64, 0.7, 0.7, 1.0).unwrap();
/// assert!(nu.in_range());
/// assert!(nu.value > 0.0);
/// ```
///
/// # See also
///
/// - [`zukauskas_row_correction`]: multiplier for banks with fewer than 20 rows.
/// - [`tube_bank_max_velocity_ratio`]: converts approach velocity to the velocity used in `re`.
/// - [`crate::zukauskas_cylinder_nusselt`]: single cylinder instead of a tube bank.
/// - Reading aid, not a source: [heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), eqs. (7.72), p. 393, and (7.73a-h), p. 395 (read directly).
/// - Žukauskas (1972), missing (not read).
/// - Method inside the function: [docs/methods/tube_bank.md#zukauskas_tube_bank_nusselt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/tube_bank.md#zukauskas_tube_bank_nusselt).
/// - Status: not complete: the book differs below Re 1e3 (0.52, 0.71 Re^0.5; crate 0.51) and above 2e5 (0.033, 0.031 (pitch ratio)^0.2 Re^0.8; crate 0.021, 0.022 Re^0.84).
pub fn zukauskas_tube_bank_nusselt<T: Float>(
    layout: TubeLayout,
    re: T,
    pr: T,
    pr_wall: T,
    st_over_sl: T,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    check_input("pr_wall", pr_wall, false)?;
    check_input("st_over_sl", st_over_sl, false)?;
    let (coefficient, exponent) = bank_coefficients(layout, re, st_over_sl);
    let nu = ((coefficient * re.powf(T::from_f64(exponent))) * pr.powf(T::from_f64(0.36)))
        * (pr / pr_wall).sqrt().sqrt();
    let range = Range::new()
        .within("re", re, 10.0, 2e6)
        .within("pr", pr, 0.7, 500.0);
    match layout {
        TubeLayout::Aligned => range.at_least("st_over_sl", st_over_sl, 0.7),
        TubeLayout::Staggered => range,
    }
    .value(
        if T::MANTISSA_DIGITS == 24 && (nu).is_finite() && (nu) > T::ZERO {
            T::from_f64(
                zukauskas_tube_bank_nusselt::<f64>(
                    layout,
                    re.to_f64(),
                    pr.to_f64(),
                    pr_wall.to_f64(),
                    st_over_sl.to_f64(),
                )?
                .value,
            )
        } else {
            nu
        },
    )
}

/// `C` and `m` by Reynolds number and layout, using strict upper bounds.
fn bank_coefficients<T: Float>(layout: TubeLayout, re: T, st_over_sl: T) -> (T, f64) {
    let aligned = layout == TubeLayout::Aligned;
    if re < T::from_f64(100.0) {
        (T::from_f64(if aligned { 0.80 } else { 0.90 }), 0.40)
    } else if re < T::from_f64(1000.0) {
        (T::from_f64(0.51), 0.50)
    } else if re < T::from_f64(2e5) {
        if aligned {
            (T::from_f64(0.27), 0.63)
        } else {
            (staggered_mid_c(st_over_sl), 0.60)
        }
    } else {
        (T::from_f64(if aligned { 0.021 } else { 0.022 }), 0.84)
    }
}

/// `C` of a staggered bank for `1000 <= re < 2e5`: `0.35 (S_T/S_L)^0.2` below 2, else `0.40`.
fn staggered_mid_c<T: Float>(st_over_sl: T) -> T {
    if st_over_sl < T::from_f64(2.0) {
        T::from_f64(0.35) * st_over_sl.powf(T::from_f64(0.2))
    } else {
        T::from_f64(0.40)
    }
}

/// The correction for a tube bank with fewer than 20 rows (Zukauskas). It is 1 from 20 rows.
///
/// # Usage
///
/// Multiply [`zukauskas_tube_bank_nusselt`] by this dimensionless factor for fewer
/// than 20 rows; do not use the factor alone as a Nusselt number.
/// Choose aligned or staggered `layout`; `rows` is an integer count of at least 1.
/// Intermediate counts use linear interpolation in the module's row table.
/// The factor is 1 for `rows >= 20`; there is no validity-range flag or characteristic length.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"rows"` when `rows == 0`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::{zukauskas_row_correction, zukauskas_tube_bank_nusselt, TubeLayout};
/// let nu = zukauskas_tube_bank_nusselt(TubeLayout::Aligned, 1e4_f64, 0.7, 0.7, 1.0).unwrap();
/// let correction = zukauskas_row_correction::<f64>(TubeLayout::Aligned, 1).unwrap();
/// assert_eq!(correction.value, 0.70);
/// assert!(nu.value * correction.value < nu.value);
/// ```
///
/// # See also
///
/// - [`zukauskas_tube_bank_nusselt`]: uncorrected Nusselt number for at least 20 rows.
/// - [`tube_bank_max_velocity_ratio`]: geometry helper for the bank Reynolds number.
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Žukauskas (1972), missing (not read).
/// - Method inside the function: [docs/methods/tube_bank.md#zukauskas_row_correction](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/tube_bank.md#zukauskas_row_correction).
/// - Status: not complete: no source with a locator was read.
pub fn zukauskas_row_correction<T: Float>(
    layout: TubeLayout,
    rows: u32,
) -> Result<Estimate<T>, Error> {
    if rows == 0 {
        return Err(Error::InvalidInput {
            name: "rows",
            reason: "must be at least 1",
        });
    }
    let table = match layout {
        TubeLayout::Aligned => &ALIGNED_ROWS[..],
        TubeLayout::Staggered => &STAGGERED_ROWS[..],
    };
    Range::new().value(
        if T::MANTISSA_DIGITS == 24
            && (row_factor::<T>(rows, table)).is_finite()
            && (row_factor::<T>(rows, table)) > T::ZERO
        {
            T::from_f64(zukauskas_row_correction::<f64>(layout, rows)?.value)
        } else {
            row_factor::<T>(rows, table)
        },
    )
}

/// Linear interpolation over consecutive table pairs. `rows >= 20` is 1.
fn row_factor<T: Float>(rows: u32, table: &[(u32, f64)]) -> T {
    if rows >= 20 {
        return T::from_f64(1.0);
    }
    for (&(left_rows, left_factor), &(right_rows, right_factor)) in
        table.iter().zip(table.iter().skip(1))
    {
        if left_rows <= rows && rows < right_rows {
            // Divide before multiplying, preserving the specified operation order.
            let step = T::from_f64(f64::from(rows - left_rows))
                / T::from_f64(f64::from(right_rows - left_rows));
            let start = T::from_f64(left_factor);
            let end = T::from_f64(right_factor);
            return start + (end - start) * step;
        }
    }
    T::from_f64(1.0)
}

/// The largest velocity in a tube bank over the approach velocity, `V_max / V`.
///
/// # Usage
///
/// Use to convert approach velocity to the largest bank velocity before forming `re`
/// for [`zukauskas_tube_bank_nusselt`]; this is a velocity ratio, not a Nusselt number.
/// Choose aligned or staggered `layout`. Inputs are dimensionless pitch ratios:
/// finite `st_over_d = S_T/D > 1` and `longitudinal_pitch = S_L/D > 0` (error name `"sl_over_d"`).
/// For staggered tubes, `S_D/D = sqrt((S_L/D)^2 + (S_T/(2D))^2) > 1` is also required;
/// touching or overlapping diagonal tubes are rejected. Keep pitch and diameter units consistent.
/// The output is `V_max/V`; there is no validity range.
/// Precision: coefficient-based values are evaluated in `f64` and rounded once to `T`.
/// Input validation and validity-range comparisons use the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `st_over_d` or `st_over_d <= 1`,
/// non-finite or nonpositive `longitudinal_pitch` (name `"sl_over_d"`), or staggered
/// `S_D/D <= 1` (name `"sl_over_d"`).
/// [`Error::NoValue`] if evaluation gives a non-finite or nonpositive result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::{tube_bank_max_velocity_ratio, TubeLayout};
/// let ratio = tube_bank_max_velocity_ratio(TubeLayout::Aligned, 2.0_f64, 2.0).unwrap();
/// assert_eq!(ratio.value, 2.0);
/// assert!(ratio.in_range());
/// ```
///
/// # See also
///
/// - [`zukauskas_tube_bank_nusselt`]: uses Reynolds number based on the largest bank velocity.
/// - [`zukauskas_row_correction`]: corrects the Nusselt number for a finite row count.
/// - Reading aid, not a source: [heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger) on English Wikipedia.
///
/// # References
///
/// - Method inside the function: [docs/methods/tube_bank.md#tube_bank_max_velocity_ratio](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/tube_bank.md#tube_bank_max_velocity_ratio).
/// - Status: complete.
pub fn tube_bank_max_velocity_ratio<T: Float>(
    layout: TubeLayout,
    st_over_d: T,
    longitudinal_pitch: T,
) -> Result<Estimate<T>, Error> {
    if !(st_over_d.is_finite() && st_over_d > T::ONE) {
        return Err(Error::InvalidInput {
            name: "st_over_d",
            reason: "must be finite and greater than 1",
        });
    }
    check_input("sl_over_d", longitudinal_pitch, false)?;
    let ratio = match layout {
        TubeLayout::Aligned => st_over_d / (st_over_d - T::ONE),
        TubeLayout::Staggered => staggered_ratio(st_over_d, longitudinal_pitch)?,
    };
    Range::new().value(
        if T::MANTISSA_DIGITS == 24 && (ratio).is_finite() && (ratio) > T::ZERO {
            T::from_f64(
                tube_bank_max_velocity_ratio::<f64>(
                    layout,
                    st_over_d.to_f64(),
                    longitudinal_pitch.to_f64(),
                )?
                .value,
            )
        } else {
            ratio
        },
    )
}

/// `V_max / V` of a staggered bank, or an error when the tubes overlap on the diagonal.
fn staggered_ratio<T: Float>(st_over_d: T, longitudinal_pitch: T) -> Result<T, Error> {
    let half_transverse = st_over_d * T::from_f64(0.5);
    let diagonal =
        (longitudinal_pitch * longitudinal_pitch + half_transverse * half_transverse).sqrt();
    if diagonal > T::ONE {
        Ok(narrowest_gap_ratio(st_over_d, diagonal))
    } else {
        Err(Error::InvalidInput {
            name: "sl_over_d",
            reason: "the diagonal pitch must be greater than the tube diameter",
        })
    }
}

/// `S_T / (2 (S_D - D))` when that gap is smaller, otherwise `S_T / (S_T - D)`.
fn narrowest_gap_ratio<T: Float>(st_over_d: T, diagonal: T) -> T {
    let transverse_gap = st_over_d - T::ONE;
    let diagonal_gap = T::from_f64(2.0) * (diagonal - T::ONE);
    if diagonal_gap < transverse_gap {
        st_over_d / diagonal_gap
    } else {
        st_over_d / transverse_gap
    }
}

/// One of the formulas of the Zukauskas bank: `region` is the Reynolds range (0: below 100,
/// 1: below 1000, 2: below 2e5, 3: above), and `low` selects `st_over_sl < 2` in region 2 of a
/// staggered bank. The operation order is that of the plain function.
fn bank_branch<D: Float>(
    layout: TubeLayout,
    re: D,
    pr: D,
    pr_wall: D,
    st_over_sl: D,
    region: usize,
    low: bool,
) -> D {
    let c = D::from_f64;
    let aligned = layout == TubeLayout::Aligned;
    let (coefficient, exponent) = match region {
        0 => (c(if aligned { 0.80 } else { 0.90 }), 0.40),
        1 => (c(0.51), 0.50),
        2 if aligned => (c(0.27), 0.63),
        2 if low => (c(0.35) * st_over_sl.powf(c(0.2)), 0.60),
        2 => (c(0.40), 0.60),
        _ => (c(if aligned { 0.021 } else { 0.022 }), 0.84),
    };
    ((coefficient * re.powf(c(exponent))) * pr.powf(c(0.36))) * (pr / pr_wall).sqrt().sqrt()
}

/// The Reynolds range of `re`, with strict upper bounds as in the plain function.
fn bank_region(re: f64) -> usize {
    if re < 100.0 {
        0
    } else if re < 1000.0 {
        1
    } else if re < 2e5 {
        2
    } else {
        3
    }
}

/// The seams of `zukauskas_tube_bank_nusselt`: `re` at 100, 1000 and 2e5, and (staggered, region
/// 2) `st_over_sl` at 2. Each formula that a near seam joins gets its full gradient, so all
/// combinations of sides are compared; the step is the largest step across a near seam,
/// calculated at the seam point.
fn bank_analysis(layout: TubeLayout, x: &[f64; 4], cov: &[[f64; 4]; 4]) -> Analysis<4> {
    let [re, pr, pr_wall, st] = seed(x);
    let own_low = x[3] < 2.0;
    let sd_re = libm::sqrt(cov[0][0]);
    let sd_st = libm::sqrt(cov[3][3]);
    let mut regions = [false; 4];
    if let Some(r) = regions.get_mut(bank_region(x[0])) {
        *r = true;
    }
    let mut step = 0.0_f64;
    let mut seam = None;
    for (k, at) in [100.0, 1000.0, 2e5].into_iter().enumerate() {
        if near(x[0], at, sd_re) {
            for r in [k, k + 1] {
                if let Some(f) = regions.get_mut(r) {
                    *f = true;
                }
            }
            let f = |r| bank_branch::<f64>(layout, at, x[1], x[2], x[3], r, own_low);
            step = step.max(libm::fabs(f(k) - f(k + 1)));
            seam = Some("re");
        }
    }
    let staggered = layout == TubeLayout::Staggered;
    let st_near = staggered && regions[2] && near(x[3], 2.0, sd_st);
    if st_near {
        let f = |low| bank_branch::<f64>(layout, x[0], x[1], x[2], 2.0, 2, low);
        step = step.max(libm::fabs(f(true) - f(false)));
        seam = seam.or(Some("st_over_sl"));
    }
    let mut an = Analysis::empty();
    for (r, on) in regions.iter().enumerate() {
        if !on {
            continue;
        }
        if st_near && r == 2 {
            for low in [true, false] {
                an.push(bank_branch(layout, re, pr, pr_wall, st, r, low).g);
            }
        } else {
            an.push(bank_branch(layout, re, pr, pr_wall, st, r, own_low).g);
        }
    }
    an.step = step;
    an.seam = seam;
    an
}

fn bank_run<T: Float>(
    layout: TubeLayout,
    values: &[T; 4],
    std_devs: &[T; 4],
    correlation: Option<&[[T; 4]; 4]>,
    strict: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let est = zukauskas_tube_bank_nusselt(layout, values[0], values[1], values[2], values[3])?;
    engine::<T, 4>(
        est,
        &["re", "pr", "pr_wall", "st_over_sl"],
        values,
        std_devs,
        correlation,
        strict,
        &|y: [f64; 4]| zukauskas_tube_bank_nusselt::<f64>(layout, y[0], y[1], y[2], y[3]),
        &|x: &[f64; 4], c: &[[f64; 4]; 4]| Ok(bank_analysis(layout, x, c)),
    )
}

macro_rules! bank_forms {
    ($u:ident, $propagate:ident) => {
    /// The same function for numbers with an uncertainty: the plain `layout`, then one `Measured`
    /// for `re`, `pr`, `pr_wall` and `st_over_sl`. The value has the bits of the plain result.
    ///
    /// # Usage
    ///
    /// Use when the inputs are measured. Where the coefficient changes (`re` at 100, 1000 and 2e5,
    /// and `st_over_sl` at 2 for a staggered bank) within 2 standard deviations, the result has
    /// the warning `near_limit` if the step is small, and the output is unavailable if the step is
    /// larger than 0.01 of the standard deviation.
    ///
    /// # Errors
    ///
    /// `UncertainError::Plain` with the error of the plain call, `BadStdDev`, or `Unavailable`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_ht_conv::tube_bank::zukauskas_tube_bank_nusselt_u;
    /// use ricemath_ht_conv::{Measured, TubeLayout};
    /// let re = Measured::new(1e4_f64, 100.0).unwrap();
    /// let pr = Measured::new(0.7_f64, 0.01).unwrap();
    /// let pw = Measured::exact(0.7_f64);
    /// let st = Measured::exact(1.5_f64);
    /// let nu = zukauskas_tube_bank_nusselt_u(TubeLayout::Aligned, re, pr, pw, st).unwrap();
    /// assert!(nu.std_dev > 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`zukauskas_tube_bank_nusselt`]: the plain call.
    /// - [`zukauskas_tube_bank_nusselt_propagate`]: the lower-level form with the gradient.
    pub fn $u<T: Float>(
        layout: TubeLayout,
        re: Measured<T>,
        pr: Measured<T>,
        pr_wall: Measured<T>,
        st_over_sl: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError> {
        let values = [re.value(), pr.value(), pr_wall.value(), st_over_sl.value()];
        let sds = [
            re.std_dev(),
            pr.std_dev(),
            pr_wall.std_dev(),
            st_over_sl.std_dev(),
        ];
        bank_run(layout, &values, &sds, None, false).map(|p| p.output)
    }

    /// The lower-level form of [`zukauskas_tube_bank_nusselt_u`]: the plain `layout`, arrays of
    /// values and standard deviations, an optional correlation matrix, and the full gradient.
    ///
    /// # Usage
    ///
    /// Use for arrays, linked inputs (symmetric matrix, diagonal 1, positive semidefinite), or the
    /// partial derivatives of all four inputs.
    ///
    /// # Errors
    ///
    /// As [`zukauskas_tube_bank_nusselt_u`], and `BadCorrelation` for an invalid matrix.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_ht_conv::tube_bank::zukauskas_tube_bank_nusselt_propagate;
    /// use ricemath_ht_conv::TubeLayout;
    /// let p = zukauskas_tube_bank_nusselt_propagate(
    ///     TubeLayout::Aligned,
    ///     &[1e4_f64, 0.7, 0.7, 1.5],
    ///     &[0.0; 4],
    ///     None,
    /// )
    /// .unwrap();
    /// assert_eq!(p.output.std_dev, 0.0);
    /// assert!(p.gradient[0] > 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`zukauskas_tube_bank_nusselt_u`]: one `Measured` for each input.
    /// - [`zukauskas_tube_bank_nusselt`]: the plain call.
    pub fn $propagate<T: Float>(
        layout: TubeLayout,
        values: &[T; 4],
        std_devs: &[T; 4],
        correlation: Option<&[[T; 4]; 4]>,
    ) -> Result<Propagated<T, 4>, UncertainError> {
        bank_run(layout, values, std_devs, correlation, true)
    }
    };
}
bank_forms!(
    zukauskas_tube_bank_nusselt_u,
    zukauskas_tube_bank_nusselt_propagate
);

/// The gradients of `V_max / V`. A staggered bank takes the smaller gap of two, so the seam
/// (the two gaps are equal) joins two forms with the same value: a corner of step 0.
fn velocity_analysis(layout: TubeLayout, x: &[f64; 2], cov: &[[f64; 2]; 2]) -> Analysis<2> {
    let [st, sl] = seed(x);
    let one = <Dual<2> as Float>::ONE;
    let c = <Dual<2> as Float>::from_f64;
    let transverse_gap = st - one;
    if layout == TubeLayout::Aligned {
        return Analysis::single((st / transverse_gap).g);
    }
    let half = st * c(0.5);
    let diagonal = (sl * sl + half * half).sqrt();
    let diagonal_gap = c(2.0) * (diagonal - one);
    let by_diagonal = st / diagonal_gap;
    let by_transverse = st / transverse_gap;
    let own = if diagonal_gap < transverse_gap {
        by_diagonal
    } else {
        by_transverse
    };
    let mut an = Analysis::single(own.g);
    let gap = diagonal_gap - transverse_gap;
    let mut var = 0.0;
    for (gi, row) in gap.g.iter().zip(cov.iter()) {
        for (gj, cij) in gap.g.iter().zip(row.iter()) {
            if gi.is_finite() && gj.is_finite() {
                var += gi * gj * cij;
            }
        }
    }
    if near(gap.v, 0.0, libm::sqrt(var.max(0.0))) {
        an.push(if diagonal_gap < transverse_gap {
            by_transverse.g
        } else {
            by_diagonal.g
        });
        an.seam = Some("longitudinal_pitch");
    }
    an
}

fn velocity_run<T: Float>(
    layout: TubeLayout,
    values: &[T; 2],
    std_devs: &[T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let est = tube_bank_max_velocity_ratio(layout, values[0], values[1])?;
    engine::<T, 2>(
        est,
        &["st_over_d", "longitudinal_pitch"],
        values,
        std_devs,
        correlation,
        strict,
        &|y: [f64; 2]| tube_bank_max_velocity_ratio::<f64>(layout, y[0], y[1]),
        &|x: &[f64; 2], c: &[[f64; 2]; 2]| Ok(velocity_analysis(layout, x, c)),
    )
}

macro_rules! velocity_forms {
    ($u:ident, $propagate:ident) => {
        /// The same function for numbers with an uncertainty: the plain `layout`, then one `Measured`
        /// for `st_over_d` and `longitudinal_pitch`. The value has the bits of the plain result.
        ///
        /// # Usage
        ///
        /// Use when the pitch ratios are measured. A staggered bank changes form where the diagonal
        /// gap equals the transverse gap; within 2 standard deviations the result has the warning
        /// `near_limit` (a corner, the step is 0). `st_over_d` near 1 is also flagged.
        ///
        /// # Errors
        ///
        /// `UncertainError::Plain` with the error of the plain call, `BadStdDev`, or `Unavailable`.
        ///
        /// # Examples
        ///
        /// ```
        /// use ricemath_ht_conv::tube_bank::tube_bank_max_velocity_ratio_u;
        /// use ricemath_ht_conv::{Measured, TubeLayout};
        /// let st = Measured::new(2.0_f64, 0.01).unwrap();
        /// let sl = Measured::new(2.0_f64, 0.01).unwrap();
        /// let r = tube_bank_max_velocity_ratio_u(TubeLayout::Aligned, st, sl).unwrap();
        /// assert!(r.std_dev > 0.0);
        /// ```
        ///
        /// # See also
        ///
        /// - [`tube_bank_max_velocity_ratio`]: the plain call.
        /// - [`tube_bank_max_velocity_ratio_propagate`]: the lower-level form with the gradient.
        pub fn $u<T: Float>(
            layout: TubeLayout,
            st_over_d: Measured<T>,
            longitudinal_pitch: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            let values = [st_over_d.value(), longitudinal_pitch.value()];
            let sds = [st_over_d.std_dev(), longitudinal_pitch.std_dev()];
            velocity_run(layout, &values, &sds, None, false).map(|p| p.output)
        }

        /// The lower-level form of [`tube_bank_max_velocity_ratio_u`]: the plain `layout`, arrays of
        /// values and standard deviations, an optional correlation matrix, and the full gradient.
        ///
        /// # Usage
        ///
        /// Use for arrays, linked inputs (symmetric matrix, diagonal 1, positive semidefinite), or the
        /// partial derivatives of both inputs.
        ///
        /// # Errors
        ///
        /// As [`tube_bank_max_velocity_ratio_u`], and `BadCorrelation` for an invalid matrix.
        ///
        /// # Examples
        ///
        /// ```
        /// use ricemath_ht_conv::tube_bank::tube_bank_max_velocity_ratio_propagate;
        /// use ricemath_ht_conv::TubeLayout;
        /// let p = tube_bank_max_velocity_ratio_propagate(TubeLayout::Aligned, &[2.0_f64, 2.0], &[0.0; 2], None)
        ///     .unwrap();
        /// assert_eq!(p.output.std_dev, 0.0);
        /// assert!(p.gradient[0] < 0.0);
        /// ```
        ///
        /// # See also
        ///
        /// - [`tube_bank_max_velocity_ratio_u`]: one `Measured` for each input.
        /// - [`tube_bank_max_velocity_ratio`]: the plain call.
        pub fn $propagate<T: Float>(
            layout: TubeLayout,
            values: &[T; 2],
            std_devs: &[T; 2],
            correlation: Option<&[[T; 2]; 2]>,
        ) -> Result<Propagated<T, 2>, UncertainError> {
            velocity_run(layout, values, std_devs, correlation, true)
        }
    };
}
velocity_forms!(
    tube_bank_max_velocity_ratio_u,
    tube_bank_max_velocity_ratio_propagate
);

#[rustfmt::skip]
#[path = "generated/tube_bank.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::row_factor;

    /// A row count equal to the last table entry (below 20) is past every interval, so the
    /// result is 1, not the last factor. This kills `rows < right_rows` to `<=`.
    #[test]
    fn row_count_at_last_entry_of_short_table_is_one() {
        let table = [(1, 0.5), (3, 0.75)];
        assert_eq!(row_factor::<f64>(3, &table).to_bits(), 1.0_f64.to_bits());
        assert_eq!(row_factor::<f32>(3, &table).to_bits(), 1.0_f32.to_bits());
    }

    /// Inside the interval the value is the linear interpolation: halfway gives 0.625.
    #[test]
    fn row_count_inside_interval_interpolates() {
        let table = [(1, 0.5), (3, 0.75)];
        assert_eq!(row_factor::<f64>(1, &table).to_bits(), 0.5_f64.to_bits());
        assert_eq!(row_factor::<f64>(2, &table).to_bits(), 0.625_f64.to_bits());
    }
}
