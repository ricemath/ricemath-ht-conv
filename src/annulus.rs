//! Natural convection between concentric cylinders and between concentric spheres: the
//! Raithby-Hollands effective conductivity ratio.
//!
//! Status: planned. Row `CONCENTRIC-ANNULI` writes this module and its test file `tests/annulus.rs`,
//! and sets `status: implemented` in `spec/annulus.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn concentric_cylinders_conductivity_ratio<T: Float>(ra: T, pr: T, diameter_ratio: T) -> Result<Estimate<T>, Error>
//! pub fn concentric_spheres_conductivity_ratio<T: Float>(ra: T, pr: T, diameter_ratio: T) -> Result<Estimate<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. Each function returns `Result<Estimate<T>, Error>` (`crate::Estimate`,
//! `crate::Error`).
//!
//! Inputs, checked first in the order of the arguments: `ra` with
//! `crate::error::check_input("ra", ra, true)` (finite, at least 0), `pr` with
//! `check_input("pr", pr, false)`; `diameter_ratio` finite and greater than 1, else
//! `Error::InvalidInput { name: "diameter_ratio", reason: "must be finite and greater than 1" }`.
//! `ra` is based on the gap `L = (Do - Di) / 2`; `diameter_ratio` is `Do / Di`. The result is
//! `k_eff / k`: the heat rate is that of conduction through the gap with `k_eff` in place of
//! `k`. `ra = 0` gives 0: `NoValue`.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`, `pow` is `Float::powf`,
//! `cbrt`, `sqrt`, `ln`, `ln_1p`, `exp_m1` are the `Float` methods):
//!
//! ```text
//! both:       x = (r - 1) * c(0.5);  q = sqrt(sqrt(pr / (c(0.861) + pr)))      (r = diameter_ratio)
//! cylinders:  s = 1 + pow(r, c(-0.6))
//!             nu = (((c(0.386) * q) * ln(r)) * sqrt(sqrt(ra))) / (pow(x, c(0.75)) * pow(s, c(1.25)))
//!             ra_c = ((l2 * l2) / ((x * x * x) * ((s2 * s2) * s))) * ra,  l2 = ln(r) * ln(r), s2 = s * s
//! spheres:    s = 1 + pow(r, c(-1.4))
//!             nu = ((c(0.74) * q) * sqrt(sqrt(x * ra))) / (r * pow(s, c(1.25)))
//!             ra_s = (x / ((r2 * r2) * ((s2 * s2) * s))) * ra,  r2 = r * r, s2 = s * s
//! ```
//!
//! Validity range: build it with `crate::estimate::Range` in the order given (`Range::new()`
//! then `.at_least(name, v, lo)`, `.at_most(name, v, hi)` or `.within(name, v, lo, hi)`, the
//! bounds as `f64` literals), and end with `.value(nu)`: it gives `Error::NoValue` when the
//! value is not finite or not greater than 0 (for example an overflow, or a NaN that the
//! method sets for a stated no-value case), else the `Estimate` with the flag.
//! Ranges (on the effective Rayleigh numbers): cylinders `within("ra", ra_c, 1e2, 1e7)`;
//! spheres `within("ra", ra_s, 1e2, 1e4)`.
//!
//! `ra_c = ln(Do/Di)^4 Ra_L / (L^3 (Di^-3/5 + Do^-3/5)^5)` and
//! `ra_s = L Ra_L / ((Di Do)^4 (Di^-7/5 + Do^-7/5)^5)` with `Di = 1`, `Do = r`; the result is
//! `0.386 (Pr / (0.861 + Pr))^(1/4) ra_c^(1/4)` and `0.74 (Pr / (0.861 + Pr))^(1/4) ra_s^(1/4)`.
