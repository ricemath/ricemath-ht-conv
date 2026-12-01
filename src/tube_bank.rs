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
/// `C` and `m` depend on [`TubeLayout`] and on `re` (the table in the module doc). The
/// Nusselt number `Nu = h D / k` and the Reynolds number use the tube diameter `D`; `re` uses
/// the largest velocity in the bank. `pr` is the Prandtl number in the bulk and `pr_wall` the
/// Prandtl number at the wall. `st_over_sl` is the transverse pitch over the longitudinal
/// pitch. The value is the mean of a bank of 20 rows or more; fewer rows use
/// [`zukauskas_row_correction`].
///
/// Each of `re`, `pr`, `pr_wall` and `st_over_sl` is finite and greater than 0. Validity
/// range: `10 <= re <= 2e6`, `0.7 <= pr <= 500`, and for [`TubeLayout::Aligned`]
/// `st_over_sl >= 0.7`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain (`"re"`, `"pr"`, `"pr_wall"` or
/// `"st_over_sl"`). [`Error::NoValue`] when the correlation gives no finite value greater
/// than 0.
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::TubeLayout;
/// let nu = |pr: f64| {
///     ricemath_ht_conv::tube_bank::zukauskas_tube_bank_nusselt(
///         TubeLayout::Aligned, 1.0e4, pr, pr, 1.0,
///     )
///     .unwrap()
///     .value
/// };
/// // The wall ratio is 1, so the two values differ by Pr^0.36.
/// let ratio = nu(8.0) / nu(1.0);
/// let want = 8.0_f64.powf(0.36);
/// assert!((ratio - want).abs() <= 1e-12 * want);
/// ```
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
    let (coefficient, exponent) = match layout {
        TubeLayout::Aligned => aligned_cm(re),
        TubeLayout::Staggered => staggered_cm(re, st_over_sl),
    };
    let nu = ((coefficient * re.powf(T::from_f64(exponent))) * pr.powf(T::from_f64(0.36)))
        * (pr / pr_wall).sqrt().sqrt();
    bank_range(layout, re, pr, st_over_sl).value(nu)
}

/// `C` and `m` of an aligned bank. Each bound is `re < c(bound)`.
fn aligned_cm<T: Float>(re: T) -> (T, f64) {
    if re < T::from_f64(100.0) {
        (T::from_f64(0.80), 0.40)
    } else if re < T::from_f64(1000.0) {
        (T::from_f64(0.51), 0.50)
    } else if re < T::from_f64(2e5) {
        (T::from_f64(0.27), 0.63)
    } else {
        (T::from_f64(0.021), 0.84)
    }
}

/// `C` and `m` of a staggered bank. For `1000 <= re < 2e5`, `C` depends on `st_over_sl`.
fn staggered_cm<T: Float>(re: T, st_over_sl: T) -> (T, f64) {
    if re < T::from_f64(100.0) {
        (T::from_f64(0.90), 0.40)
    } else if re < T::from_f64(1000.0) {
        (T::from_f64(0.51), 0.50)
    } else if re < T::from_f64(2e5) {
        (staggered_mid_c(st_over_sl), 0.60)
    } else {
        (T::from_f64(0.022), 0.84)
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

/// Validity range of the bank, in the order of the module doc.
fn bank_range<T: Float>(layout: TubeLayout, re: T, pr: T, st_over_sl: T) -> Range {
    let range = Range::new()
        .within("re", re, 10.0, 2e6)
        .within("pr", pr, 0.7, 500.0);
    match layout {
        TubeLayout::Aligned => range.at_least("st_over_sl", st_over_sl, 0.7),
        TubeLayout::Staggered => range,
    }
}

/// The correction for a tube bank with fewer than 20 rows (Zukauskas). It is 1 from 20 rows.
///
/// The factor multiplies [`zukauskas_tube_bank_nusselt`]. It is dimensionless, so it has no
/// characteristic length of its own. `rows` is the number of rows and is at least 1. Between
/// two counts of the table in the module doc the factor is linear in `rows`. There is no
/// validity range.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"rows"` when `rows` is 0.
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::TubeLayout;
/// let c = ricemath_ht_conv::tube_bank::zukauskas_row_correction::<f64>(TubeLayout::Aligned, 1)
///     .unwrap();
/// assert!((c.value - 0.70).abs() < 1e-15);
/// ```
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
    Range::new().value(row_factor(rows, table))
}

/// Linear interpolation over consecutive table pairs. `rows >= 20` is 1.
fn row_factor<T: Float>(rows: u32, table: &[(u32, f64)]) -> T {
    if rows >= 20 {
        return T::from_f64(1.0);
    }
    let mut left: Option<(u32, f64)> = None;
    for &(right_rows, right_factor) in table {
        if let Some((left_rows, left_factor)) = left {
            if left_rows <= rows && rows < right_rows {
                // Divide first, as the module doc writes it (not left-to-right `*` then `/`).
                let step = T::from_f64(f64::from(rows - left_rows))
                    / T::from_f64(f64::from(right_rows - left_rows));
                let start = T::from_f64(left_factor);
                let end = T::from_f64(right_factor);
                return start + (end - start) * step;
            }
        }
        left = Some((right_rows, right_factor));
    }
    T::from_f64(1.0)
}

/// The largest velocity in a tube bank over the approach velocity, `V_max / V`.
///
/// Pitches are over the tube diameter `D`, which is the characteristic length. Aligned tubes:
/// `S_T / (S_T - D)`. Staggered tubes use the diagonal pitch
/// `S_D = sqrt(S_L^2 + (S_T / 2)^2)`, and `S_T / (2 (S_D - D))` when `2 (S_D - D) < S_T - D`,
/// otherwise the aligned form. `st_over_d` is finite and greater than 1. `sl_over_d` is finite
/// and greater than 0. For staggered tubes `S_D` must be greater than `D` (the tubes must not
/// overlap on the diagonal). There is no validity range.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"st_over_d"` when it is not finite and greater than 1, and
/// `"sl_over_d"` when it is not finite and greater than 0 or when staggered tubes overlap on
/// the diagonal.
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::TubeLayout;
/// let ratio = ricemath_ht_conv::tube_bank::tube_bank_max_velocity_ratio::<f64>(
///     TubeLayout::Aligned, 2.0, 2.0,
/// )
/// .unwrap();
/// assert!((ratio.value - 2.0).abs() < 1e-15);
/// ```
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
    Range::new().value(ratio)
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
