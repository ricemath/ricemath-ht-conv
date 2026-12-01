//! Forced flow along a flat plate: laminar, turbulent and mixed boundary layers, and the
//! Churchill-Ozoe laminar form for every Prandtl number.
//!
//! Status: planned. Row `FLAT-PLATE` writes this module and its test file `tests/flat_plate.rs`,
//! and sets `status: implemented` in `spec/flat_plate.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn flat_plate_laminar_local_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error>
//! pub fn flat_plate_laminar_average_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error>
//! pub fn flat_plate_turbulent_local_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error>
//! pub fn flat_plate_mixed_average_nusselt<T: Float>(re: T, pr: T, re_c: T) -> Result<Estimate<T>, Error>
//! pub fn churchill_ozoe_flat_plate_local_nusselt<T: Float>(re: T, pr: T) -> Result<Estimate<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. Each function returns `Result<Estimate<T>, Error>` (`crate::Estimate`,
//! `crate::Error`).
//!
//! Inputs, checked first in the order of the arguments with
//! `crate::error::check_input(name, v, false)`: every argument finite and greater than 0. A
//! local function takes `re` = `Re_x` (the distance `x` from the leading edge) and gives
//! `Nu_x = h x / k`; an average function takes `re` = `Re_L` (the plate length `L`) and gives
//! the mean `Nu_L`. `re_c` is the Reynolds number of the transition (often 5e5). Isothermal
//! plate; properties at the film temperature.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`, `pow` is `Float::powf`,
//! `cbrt`, `sqrt`, `ln`, `ln_1p`, `exp_m1` are the `Float` methods):
//!
//! ```text
//! laminar local:    nu = (c(0.332) * sqrt(re)) * cbrt(pr)
//! laminar average:  nu = (c(0.664) * sqrt(re)) * cbrt(pr)
//! turbulent local:  nu = (c(0.0296) * pow(re, c(0.8))) * cbrt(pr)
//! mixed average:    d = (re - re_c) / re_c
//!                   diff = pow(re_c, c(0.8)) * exp_m1(c(0.8) * ln_1p(d))   (= Re^0.8 - Rc^0.8)
//!                   nu = (c(0.037) * diff + c(0.664) * sqrt(re_c)) * cbrt(pr)
//! churchill-ozoe:   w = cbrt(c(0.0468) / pr)
//!                   nu = ((c(0.3387) * sqrt(re)) * cbrt(pr)) / sqrt(sqrt(1 + w * w))
//! ```
//!
//! Validity range: build it with `crate::estimate::Range` in the order given (`Range::new()`
//! then `.at_least(name, v, lo)`, `.at_most(name, v, hi)` or `.within(name, v, lo, hi)`, the
//! bounds as `f64` literals), and end with `.value(nu)`: it gives `Error::NoValue` when the
//! value is not finite or not greater than 0 (for example an overflow, or a NaN that the
//! method sets for a stated no-value case), else the `Estimate` with the flag.
//! Ranges: both laminar functions: `at_most("re", re, 5e5)`, `at_least("pr", pr, 0.6)`.
//! turbulent local: `within("re", re, 5e5, 1e8)`, `within("pr", pr, 0.6, 60)`. mixed:
//! `at_least("re", re - re_c, 0.0)`, `at_most("re", re, 1e8)`, `within("pr", pr, 0.6, 60)`,
//! `within("re_c", re_c, 1e5, 3e6)`. churchill-ozoe: `at_most("re", re, 5e5)`,
//! `at_least("pe", re * pr, 100)`.
//!
//! The mixed form is the textbook `(0.037 Re^0.8 - A) Pr^(1/3)` with
//! `A = 0.037 Rc^0.8 - 0.664 Rc^(1/2)`, written so that `Re` near `Rc` does not cancel; it
//! gives `NoValue` when the value is not greater than 0 (a `re` far below `re_c`).
