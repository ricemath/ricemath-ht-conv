//! Laminar flow in a circular tube with a thermal entry length: the Hausen and the
//! Sieder-Tate correlations.
//!
//! Status: planned. Row `INTERNAL-LAMINAR-ENTRY` writes this module and its test file `tests/internal_laminar.rs`,
//! and sets `status: implemented` in `spec/internal_laminar.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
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
