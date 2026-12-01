//! Cross flow over a bank of tubes: the Zukauskas correlation, its row correction, and the
//! ratio of the largest velocity in the bank to the approach velocity.
//!
//! Status: planned. Row `TUBE-BANK` writes this module and its test file `tests/tube_bank.rs`,
//! and sets `status: implemented` in `spec/tube_bank.yaml`. Nothing else is in this file yet.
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
