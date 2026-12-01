//! Natural convection on a horizontal plate: the `McAdams` correlations for the hot surface
//! up and the hot surface down.
//!
//! Status: planned. Row `HORIZONTAL-PLATE-NATURAL` writes this module and its test file `tests/horizontal_plate.rs`,
//! and sets `status: implemented` in `spec/horizontal_plate.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn horizontal_plate_upper_hot_nusselt<T: Float>(ra: T) -> Result<Estimate<T>, Error>
//! pub fn horizontal_plate_lower_hot_nusselt<T: Float>(ra: T) -> Result<Estimate<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. Each function returns `Result<Estimate<T>, Error>` (`crate::Estimate`,
//! `crate::Error`).
//!
//! Input, checked first with `crate::error::check_input("ra", ra, true)`: finite and at
//! least 0. `ra` is based on `L = A / P` (plate area over perimeter). `upper_hot`: the hot
//! surface faces up, or the cold surface faces down. `lower_hot`: the hot surface faces down,
//! or the cold surface faces up. `ra = 0` gives 0: `NoValue`.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`, `pow` is `Float::powf`,
//! `cbrt`, `sqrt`, `ln`, `ln_1p`, `exp_m1` are the `Float` methods):
//!
//! ```text
//! upper hot:  ra <= c(1e7):  nu = c(0.54) * sqrt(sqrt(ra));  else nu = c(0.15) * cbrt(ra)
//! lower hot:  nu = c(0.27) * sqrt(sqrt(ra))
//! ```
//!
//! Validity range: build it with `crate::estimate::Range` in the order given (`Range::new()`
//! then `.at_least(name, v, lo)`, `.at_most(name, v, hi)` or `.within(name, v, lo, hi)`, the
//! bounds as `f64` literals), and end with `.value(nu)`: it gives `Error::NoValue` when the
//! value is not finite or not greater than 0 (for example an overflow, or a NaN that the
//! method sets for a stated no-value case), else the `Estimate` with the flag.
//! Ranges: upper hot: `within("ra", ra, 1e4, 1e11)`. lower hot: `within("ra", ra, 1e5, 1e10)`.
