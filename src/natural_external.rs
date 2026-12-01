//! Natural convection on a vertical plate, a horizontal cylinder and a sphere: the
//! Churchill-Chu and Churchill correlations.
//!
//! Status: planned. Row `NATURAL-PLATE-CYLINDER-SPHERE` writes this module and its test file `tests/natural_external.rs`,
//! and sets `status: implemented` in `spec/natural_external.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn churchill_chu_vertical_plate_nusselt<T: Float>(ra: T, pr: T) -> Result<Estimate<T>, Error>
//! pub fn churchill_chu_vertical_plate_laminar_nusselt<T: Float>(ra: T, pr: T) -> Result<Estimate<T>, Error>
//! pub fn churchill_chu_horizontal_cylinder_nusselt<T: Float>(ra: T, pr: T) -> Result<Estimate<T>, Error>
//! pub fn churchill_sphere_natural_nusselt<T: Float>(ra: T, pr: T) -> Result<Estimate<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. Each function returns `Result<Estimate<T>, Error>` (`crate::Estimate`,
//! `crate::Error`).
//!
//! Inputs, checked first in the order of the arguments with `crate::error::check_input`:
//! `ra` finite and at least 0 (`zero_allowed = true`), `pr` finite and greater than 0. `ra`
//! is the Rayleigh number `g beta dT L^3 / (nu alpha)` with `L` the plate height, the
//! cylinder diameter or the sphere diameter. The mean Nusselt number of an isothermal body.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`, `pow` is `Float::powf`,
//! `cbrt`, `sqrt`, `ln`, `ln_1p`, `exp_m1` are the `Float` methods):
//!
//! ```text
//! psi(a, e) = pow(1 + pow(c(a) / pr, c(0.5625)), c(e))      (0.5625 = 9/16)
//! plate:          t = c(0.825) + (c(0.387) * sqrt(cbrt(ra))) / psi(0.492, 8.0 / 27.0);  nu = t * t
//! plate laminar:  nu = c(0.68) + (c(0.670) * sqrt(sqrt(ra))) / psi(0.492, 4.0 / 9.0)
//! cylinder:       t = c(0.60) + (c(0.387) * sqrt(cbrt(ra))) / psi(0.559, 8.0 / 27.0);  nu = t * t
//! sphere:         nu = c(2.0) + (c(0.589) * sqrt(sqrt(ra))) / psi(0.469, 4.0 / 9.0)
//! ```
//!
//! Validity range: build it with `crate::estimate::Range` in the order given (`Range::new()`
//! then `.at_least(name, v, lo)`, `.at_most(name, v, hi)` or `.within(name, v, lo, hi)`, the
//! bounds as `f64` literals), and end with `.value(nu)`: it gives `Error::NoValue` when the
//! value is not finite or not greater than 0 (for example an overflow, or a NaN that the
//! method sets for a stated no-value case), else the `Estimate` with the flag.
//! Ranges: plate: `at_most("ra", ra, 1e12)`. plate laminar: `at_most("ra", ra, 1e9)`.
//! cylinder: `at_most("ra", ra, 1e12)`. sphere: `at_most("ra", ra, 1e11)`,
//! `at_least("pr", pr, 0.7)`.
