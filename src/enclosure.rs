//! Natural convection in enclosures: horizontal layers heated from below (Hollands,
//! Globe-Dropkin) and vertical cavities (Catton, MacGregor-Emery).
//!
//! Status: planned. Row `ENCLOSURES` writes this module and its test file `tests/enclosure.rs`,
//! and sets `status: implemented` in `spec/enclosure.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn hollands_horizontal_enclosure_nusselt<T: Float>(ra: T) -> Result<Estimate<T>, Error>
//! pub fn globe_dropkin_horizontal_enclosure_nusselt<T: Float>(ra: T, pr: T) -> Result<Estimate<T>, Error>
//! pub fn catton_vertical_enclosure_nusselt<T: Float>(ra: T, pr: T, h_over_l: T) -> Result<Estimate<T>, Error>
//! pub fn macgregor_emery_vertical_enclosure_nusselt<T: Float>(ra: T, pr: T, h_over_l: T) -> Result<Estimate<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. Each function returns `Result<Estimate<T>, Error>` (`crate::Estimate`,
//! `crate::Error`).
//!
//! Inputs, checked first in the order of the arguments with `crate::error::check_input`:
//! `ra` finite and at least 0 (`zero_allowed = true`); `pr`, `h_over_l` finite and greater
//! than 0. `ra` is based on the gap `L` between the two plates at different temperatures;
//! `h_over_l` is the cavity height over the gap. `Nu = h L / k` (`q = h (T1 - T2)`). Hollands
//! is the form for air (no Prandtl input).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`, `pow` is `Float::powf`,
//! `cbrt`, `sqrt`, `ln`, `ln_1p`, `exp_m1` are the `Float` methods):
//!
//! ```text
//! hollands:  t1 = if ra > c(1708.0) { 1 - c(1708.0) / ra } else { 0 }
//!            t2 = cbrt(ra / c(5830.0)) - 1;  t2 > 0 or t2 = 0
//!            nu = (1 + c(1.44) * t1) + t2
//! globe-dropkin:  nu = (c(0.069) * cbrt(ra)) * pow(pr, c(0.074))
//! catton:   g = (pr / (c(0.2) + pr)) * ra
//!           h_over_l < c(2.0):  nu = c(0.18) * pow(g, c(0.29))
//!           else:               nu = (c(0.22) * pow(g, c(0.28))) / sqrt(sqrt(h_over_l))
//! macgregor-emery:  nu = ((c(0.42) * sqrt(sqrt(ra))) * pow(pr, c(0.012))) / pow(h_over_l, c(0.3))
//! ```
//!
//! Validity range: build it with `crate::estimate::Range` in the order given (`Range::new()`
//! then `.at_least(name, v, lo)`, `.at_most(name, v, hi)` or `.within(name, v, lo, hi)`, the
//! bounds as `f64` literals), and end with `.value(nu)`: it gives `Error::NoValue` when the
//! value is not finite or not greater than 0 (for example an overflow, or a NaN that the
//! method sets for a stated no-value case), else the `Estimate` with the flag.
//! Ranges: hollands: `at_most("ra", ra, 1e5)`. globe-dropkin: `within("ra", ra, 3e5, 7e9)`.
//! catton: `at_least("ra", g, 1e3)`, `at_most("ra", ra, 1e10)`, `within("pr", pr, 1e-3, 1e5)`,
//! `within("h_over_l", h_over_l, 1.0, 10.0)`. macgregor-emery: `within("ra", ra, 1e4, 1e7)`,
//! `within("pr", pr, 1.0, 2e4)`, `within("h_over_l", h_over_l, 10.0, 40.0)`.
//!
//! `ra = 0` gives `NoValue` for globe-dropkin, catton and macgregor-emery (the value 0), and 1
//! for hollands (conduction only).
