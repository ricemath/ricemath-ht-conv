//! Forced cross flow over a single cylinder (Churchill-Bernstein, Zukauskas) and flow over
//! a sphere (Whitaker).
//!
//! Status: planned. Row `CYLINDER-AND-SPHERE` writes this module and its test file `tests/cylinder_sphere.rs`,
//! and sets `status: implemented` in `spec/cylinder_sphere.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn churchill_bernstein_cylinder_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error>
//! pub fn zukauskas_cylinder_nusselt<T: Float>(re: T, pr: T, pr_wall: T) -> Result<Estimate<T>, Error>
//! pub fn whitaker_sphere_nusselt<T: Float>(re: T, pr: T, viscosity_ratio: T) -> Result<Estimate<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. Each function returns `Result<Estimate<T>, Error>` (`crate::Estimate`,
//! `crate::Error`).
//!
//! Inputs, checked first in the order of the arguments with
//! `crate::error::check_input(name, v, false)`: every argument finite and greater than 0.
//! `re` and `Nu` are based on the diameter. `pr_wall` is the Prandtl number at the wall
//! temperature; `viscosity_ratio` is `mu_free_stream / mu_wall`. The mean Nusselt number.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`, `pow` is `Float::powf`,
//! `cbrt`, `sqrt`, `ln`, `ln_1p`, `exp_m1` are the `Float` methods):
//!
//! ```text
//! churchill-bernstein:  a = (c(0.62) * sqrt(re)) * cbrt(pr);  w = cbrt(c(0.4) / pr)
//!                       den = sqrt(sqrt(1 + w * w))
//!                       f = pow(1 + pow(re / c(282000.0), c(0.625)), c(0.8))
//!                       nu = c(0.3) + (a / den) * f
//! zukauskas:  (C, m) = (0.75, 0.4) if re < 40;  (0.51, 0.5) if re < 1000;
//!             (0.26, 0.6) if re < 2e5;  else (0.076, 0.7)   (each compared as re < c(bound))
//!             n = c(0.37) if pr <= c(10.0) else c(0.36)
//!             nu = ((c(C) * pow(re, c(m))) * pow(pr, n)) * sqrt(sqrt(pr / pr_wall))
//! whitaker:   r13 = cbrt(re);  inner = c(0.4) * sqrt(re) + c(0.06) * (r13 * r13)
//!             nu = c(2.0) + (inner * pow(pr, c(0.4))) * sqrt(sqrt(viscosity_ratio))
//! ```
//!
//! Validity range: build it with `crate::estimate::Range` in the order given (`Range::new()`
//! then `.at_least(name, v, lo)`, `.at_most(name, v, hi)` or `.within(name, v, lo, hi)`, the
//! bounds as `f64` literals), and end with `.value(nu)`: it gives `Error::NoValue` when the
//! value is not finite or not greater than 0 (for example an overflow, or a NaN that the
//! method sets for a stated no-value case), else the `Estimate` with the flag.
//! Ranges: churchill-bernstein: `at_least("pe", re * pr, 0.2)`. zukauskas:
//! `within("re", re, 1.0, 1e6)`, `within("pr", pr, 0.7, 500)`. whitaker:
//! `within("re", re, 3.5, 7.6e4)`, `within("pr", pr, 0.71, 380)`,
//! `within("viscosity_ratio", viscosity_ratio, 1.0, 3.2)`.
//!
//! A Reynolds number at a table bound (40, 1000, 2e5) takes the row above the bound.
