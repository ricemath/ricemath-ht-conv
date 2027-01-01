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
    .value(if T::MANTISSA_DIGITS == 24 { T::from_f64(zukauskas_tube_bank_nusselt::<f64>(layout, re.to_f64(), pr.to_f64(), pr_wall.to_f64(), st_over_sl.to_f64())?.value) } else { nu })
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
    Range::new().value(if T::MANTISSA_DIGITS == 24 { T::from_f64(zukauskas_row_correction::<f64>(layout, rows)?.value) } else { row_factor(rows, table) })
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
   
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 17545 bytes)

#[rustfmt::skip]
#[path = "generated/tube_bank.rs"]
mod forms;
pub use forms::*;
