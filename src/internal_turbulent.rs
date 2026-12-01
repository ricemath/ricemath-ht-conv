//! Fully developed turbulent flow in a smooth circular tube: the Dittus-Boelter and the
//! Gnielinski correlations, and the Petukhov friction factor of a smooth tube.
//!
//! Row: seed. Spec: `spec/internal_turbulent.yaml`. Fixture rows: `tests/fixtures/values.tsv`
//! (and the `_f32` twin), functions `dittus_boelter_nusselt`, `gnielinski_nusselt` and
//! `petukhov_friction_factor`.
//!
//! The Nusselt number `Nu = h D / k` is based on the inner diameter `D`; the Reynolds number
//! `Re = rho u D / mu` on the mean velocity; the fluid properties are taken at the mean bulk
//! temperature. `fd` is the Darcy friction factor (`64 / Re` in laminar flow), not the
//! Fanning factor. Method (design point C7 of `PLAN.md`; the tolerance factors of the fixture
//! rows were measured for this operation order, `tools/oracle/mirror.py`):
//!
//! ```text
//! Dittus-Boelter:  Nu = (0.023 * pow(Re, 0.8)) * pow(Pr, n),  n = 0.4 (ToFluid), 0.3 (FromFluid)
//! Gnielinski:      f8 = fd / 8;  num = (f8 * (Re - 1000)) * Pr
//!                  den = 1 + (12.7 * sqrt(f8)) * exp_m1((2/3) * ln(Pr))
//!                  num <= 0 or den <= 0: NoValue;  Nu = num / den
//! Petukhov:        b = 0.790 * ln(Re) - 1.64;  b <= 0: NoValue;  fd = 1 / (b * b)
//! ```
//!
//! `exp_m1((2/3) ln Pr)` is `Pr^(2/3) - 1` without the cancellation of the textbook form at
//! `Pr` near 1. Validity ranges (`Estimate::out_of_range`): Dittus-Boelter `re >= 1e4`,
//! `0.6 <= pr <= 160`; Gnielinski `3000 <= re <= 5e6`, `0.5 <= pr <= 2000`; Petukhov
//! `3000 <= re <= 5e6`.

use crate::error::{Error, check_input};
use crate::estimate::{Estimate, Range};
use crate::float::Float;
use crate::kinds::HeatFlow;

/// The Nusselt number of the Dittus-Boelter correlation, `0.023 Re^0.8 Pr^n`.
///
/// `re` is the Reynolds number and `pr` the Prandtl number (each finite and greater than 0).
/// `heat_flow` selects the exponent: `n = 0.4` when the wall heats the fluid, `0.3` when it
/// cools it. Validity range: `re >= 1e4`, `0.6 <= pr <= 160` (and a tube length of at least 10
/// diameters, which is not an input).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"` or `"pr"` for an input outside its domain.
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::internal_turbulent::dittus_boelter_nusselt;
/// use ricemath_ht_conv::HeatFlow;
/// // Re = 1e5, Pr = 1: 0.023 * 1e4 = 230.
/// let nu = dittus_boelter_nusselt(1e5_f64, 1.0, HeatFlow::ToFluid).unwrap();
/// assert!((nu.value - 230.0).abs() < 1e-12);
/// assert!(nu.in_range());
/// ```
pub fn dittus_boelter_nusselt<T: Float>(
    re: T,
    pr: T,
    heat_flow: HeatFlow,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    let n = match heat_flow {
        HeatFlow::ToFluid => T::from_f64(0.4),
        HeatFlow::FromFluid => T::from_f64(0.3),
    };
    let nu = T::from_f64(0.023) * re.powf(T::from_f64(0.8)) * pr.powf(n);
    Range::new()
        .at_least("re", re, 1e4)
        .within("pr", pr, 0.6, 160.0)
        .value(nu)
}

/// The Nusselt number of the Gnielinski correlation,
/// `(f/8) (Re - 1000) Pr / (1 + 12.7 (f/8)^(1/2) (Pr^(2/3) - 1))`.
///
/// `re`, `pr` and the Darcy friction factor `fd` are finite and greater than 0 (for a smooth
/// tube, `fd` from [`petukhov_friction_factor`]). Validity range: `3000 <= re <= 5e6`,
/// `0.5 <= pr <= 2000`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"`, `"pr"` or `"fd"` for an input outside its domain;
/// [`Error::NoValue`] when `re <= 1000` or the denominator is not greater than 0 (a very small
/// `pr` with a large `fd`).
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::internal_turbulent::gnielinski_nusselt;
/// // Pr = 1: the denominator is 1, so Nu = (f/8) (Re - 1000).
/// let nu = gnielinski_nusselt(9000.0_f64, 1.0, 0.04).unwrap();
/// assert!((nu.value - 40.0).abs() < 1e-12);
/// ```
pub fn gnielinski_nusselt<T: Float>(re: T, pr: T, fd: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("pr", pr, false)?;
    check_input("fd", fd, false)?;
    let f8 = fd / T::from_f64(8.0);
    let num = f8 * (re - T::from_f64(1000.0)) * pr;
    let pr23m1 = (T::from_f64(2.0 / 3.0) * pr.ln()).exp_m1();
    let den = T::ONE + T::from_f64(12.7) * f8.sqrt() * pr23m1;
    let nu = if num > T::ZERO && den > T::ZERO {
        num / den
    } else {
        T::NAN
    };
    Range::new()
        .within("re", re, 3000.0, 5e6)
        .within("pr", pr, 0.5, 2000.0)
        .value(nu)
}

/// The Darcy friction factor of a smooth tube by Petukhov, `(0.790 ln Re - 1.64)^-2`.
///
/// `re` is finite and greater than 0. Validity range: `3000 <= re <= 5e6`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"` for an input outside its domain; [`Error::NoValue`] when
/// `0.790 ln Re - 1.64` is not greater than 0 (`Re` below about 7.97).
///
/// # Example
///
/// ```
/// use ricemath_ht_conv::internal_turbulent::petukhov_friction_factor;
/// let f = petukhov_friction_factor(1e5_f64).unwrap();
/// assert!((f.value - 0.017_98).abs() < 1e-4);
/// ```
pub fn petukhov_friction_factor<T: Float>(re: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    let b = T::from_f64(0.790) * re.ln() - T::from_f64(1.64);
    let fd = if b > T::ZERO {
        T::ONE / (b * b)
    } else {
        T::NAN
    };
    Range::new().within("re", re, 3000.0, 5e6).value(fd)
}

/// Haaland Darcy friction factor, using relative roughness `epsilon / D`.
///
/// Range: `4000 <= re <= 1e8`, `0 <= rel_roughness <= 0.05`.
/// Evaluates `y = -1.8 ln((rr/3.7)^1.11 + 6.9/re)/ln(10)`, then `1/(y*y)`.
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or negative roughness;
/// [`Error::NoValue`] if no positive finite factor exists.
pub fn haaland_friction_factor<T: Float>(re: T, rel_roughness: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("rel_roughness", rel_roughness, true)?;
    let y = haaland_y(re, rel_roughness);
    rough_range(re, rel_roughness, false).value(T::ONE / (y * y))
}

fn haaland_y<T: Float>(re: T, rr: T) -> T {
    -T::from_f64(1.8)
        * (((rr / T::from_f64(3.7)).powf(T::from_f64(1.11)) + T::from_f64(6.9) / re).ln()
            / T::from_f64(10.0).ln())
}

fn rough_range<T: Float>(re: T, rr: T, swamee: bool) -> Range {
    Range::new()
        .within("re", re, if swamee { 5000.0 } else { 4000.0 }, 1e8)
        .within("rel_roughness", rr, if swamee { 1e-6 } else { 0.0 }, 0.05)
}

/// Swamee-Jain Darcy friction factor, using relative roughness `epsilon / D`.
///
/// Range: `5000 <= re <= 1e8`, `1e-6 <= rel_roughness <= 0.05`.
/// Evaluates `b = ln(rr/3.7 + 5.74/re^0.9)/ln(10)`, then `0.25/(b*b)`.
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or negative roughness;
/// [`Error::NoValue`] if no positive finite factor exists.
pub fn swamee_jain_friction_factor<T: Float>(
    re: T,
    rel_roughness: T,
) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("rel_roughness", rel_roughness, true)?;
    let b = (rel_roughness / T::from_f64(3.7) + T::from_f64(5.74) / re.powf(T::from_f64(0.9))).ln()
        / T::from_f64(10.0).ln();
    rough_range(re, rel_roughness, true).value(T::from_f64(0.25) / (b * b))
}

/// Colebrook Darcy friction factor, using relative roughness `epsilon / D`.
///
/// Range: `4000 <= re <= 1e8`, `0 <= rel_roughness <= 0.05`.
/// Newton iteration solves `y + 2 ln(rr/3.7 + 2.51*y/re)/ln(10) = 0` from
/// Haaland's `y`, stopping at `abs(dy) <= 4*EPSILON*y` within 50 steps.
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or negative roughness;
/// [`Error::NoValue`] for failed convergence or no positive finite factor.
pub fn colebrook_friction_factor<T: Float>(re: T, rel_roughness: T) -> Result<Estimate<T>, Error> {
    check_input("re", re, false)?;
    check_input("rel_roughness", rel_roughness, true)?;
    let mut y = haaland_y(re, rel_roughness);
    let l10 = T::from_f64(10.0).ln();
    for _ in 0..50 {
        let a = rel_roughness / T::from_f64(3.7) + T::from_f64(2.51) * y / re;
        let dy = (y + T::TWO * (a.ln() / l10))
            / (T::ONE + (T::TWO * (T::from_f64(2.51) / re)) / (l10 * a));
        y = y - dy;
        if dy.abs() <= T::from_f64(4.0) * T::EPSILON * y && y > T::ZERO && y.is_finite() {
            return rough_range(re, rel_roughness, false).value(T::ONE / (y * y));
        }
    }
    Err(Error::NoValue {
        reason: "Colebrook iteration did not converge",
    })
}

#[cfg(test)]
mod tests {
    use super::{dittus_boelter_nusselt, gnielinski_nusselt, petukhov_friction_factor};
    use crate::error::Error;
    use crate::kinds::HeatFlow;

    #[test]
    fn heat_flow_selects_the_exponent() {
        let up = dittus_boelter_nusselt(1e5_f64, 4.0, HeatFlow::ToFluid).unwrap();
        let down = dittus_boelter_nusselt(1e5_f64, 4.0, HeatFlow::FromFluid).unwrap();
        // Pr^0.4 / Pr^0.3 = Pr^0.1, and 4^0.1 = 2^0.2.
        let ratio = up.value / down.value;
        assert!((ratio - 1.148_698_354_997_035).abs() < 1e-14);
    }

    #[test]
    fn no_value_and_errors() {
        assert!(matches!(
            gnielinski_nusselt(1000.0_f64, 1.0, 0.03),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            gnielinski_nusselt(1e4_f32, 0.001, 4.0),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            petukhov_friction_factor(7.0_f64),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            gnielinski_nusselt(1e4_f64, 0.7, -0.03),
            Err(Error::InvalidInput { name: "fd", .. })
        ));
        assert!(matches!(
            dittus_boelter_nusselt(f32::NAN, 0.7, HeatFlow::FromFluid),
            Err(Error::InvalidInput { name: "re", .. })
        ));
    }

    #[test]
    fn range_flags() {
        let nu = gnielinski_nusselt(2000.0_f64, 0.7, 0.05).unwrap();
        assert_eq!(nu.out_of_range, Some("re"));
        let nu = gnielinski_nusselt(1e4_f64, 0.1, 0.03).unwrap();
        assert_eq!(nu.out_of_range, Some("pr"));
        let f = petukhov_friction_factor(5e6_f32).unwrap();
        assert_eq!(f.out_of_range, None);
    }
}
