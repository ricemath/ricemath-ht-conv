//! Turbulent flow in a circular tube: the Sieder-Tate, Colburn and Petukhov correlations.
//!
//! Status: planned. Row `INTERNAL-SIEDER-TATE-COLBURN-PETUKHOV` writes this module and its test file `tests/internal_classic.rs`,
//! and sets `status: implemented` in `spec/internal_classic.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn sieder_tate_turbulent_nusselt<T: Float>(re: T, pr: T, viscosity_ratio: T) -> Result<Estimate<T>, Error>
//! pub fn colburn_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error>
//! pub fn petukhov_nusselt<T: Float>(re: T, pr: T, fd: T) -> Result<Estimate<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. Each function returns `Result<Estimate<T>, Error>` (`crate::Estimate`,
//! `crate::Error`).
//!
//! Inputs, checked first in the order of the arguments with
//! `crate::error::check_input(name, v, false)`: every argument finite and greater than 0.
//! `viscosity_ratio` is `mu_bulk / mu_wall`; `fd` is the Darcy friction factor (for a smooth
//! tube from `crate::internal_turbulent::petukhov_friction_factor`).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`, `pow` is `Float::powf`,
//! `cbrt`, `sqrt`, `ln`, `ln_1p`, `exp_m1` are the `Float` methods):
//!
//! ```text
//! sieder_tate:  nu = ((c(0.027) * pow(re, c(0.8))) * cbrt(pr)) * pow(viscosity_ratio, c(0.14))
//! colburn:      nu = (c(0.023) * pow(re, c(0.8))) * cbrt(pr)
//! petukhov:     f8 = fd / c(8.0)
//!               den = c(1.07) + (c(12.7) * sqrt(f8)) * exp_m1(c(2.0 / 3.0) * ln(pr))
//!               den <= 0: nu = NaN (NoValue);  else nu = ((f8 * re) * pr) / den
//! ```
//!
//! Validity range: build it with `crate::estimate::Range` in the order given (`Range::new()`
//! then `.at_least(name, v, lo)`, `.at_most(name, v, hi)` or `.within(name, v, lo, hi)`, the
//! bounds as `f64` literals), and end with `.value(nu)`: it gives `Error::NoValue` when the
//! value is not finite or not greater than 0 (for example an overflow, or a NaN that the
//! method sets for a stated no-value case), else the `Estimate` with the flag.
//! Ranges: `sieder_tate_turbulent_nusselt`: `at_least("re", re, 1e4)`,
//! `within("pr", pr, 0.7, 16700)`. `colburn_nusselt`: `at_least("re", re, 1e4)`,
//! `within("pr", pr, 0.7, 160)`. `petukhov_nusselt`: `within("re", re, 1e4, 5e6)`,
//! `within("pr", pr, 0.5, 2000)`.
