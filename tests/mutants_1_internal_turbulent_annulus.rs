//! Tests that kill mutants of the float trait, the annulus, flat plate, laminar and turbulent
//! internal-flow modules. Reference values come from exact mathematics.

use ricemath_ht_conv::flat_plate::{
    unheated_start_laminar_factor, unheated_start_turbulent_factor,
};
use ricemath_ht_conv::internal_laminar::rectangular_hydraulic_diameter;
use ricemath_ht_conv::internal_turbulent::colebrook_friction_factor;
use ricemath_ht_conv::{Error, Float, concentric_spheres_conductivity_ratio};

#[test]
fn float_trait_abs_and_is_nan() {
    assert_eq!(Float::abs(-2.5_f64), 2.5);
    assert_eq!(Float::abs(3.0_f64), 3.0);
    assert!(!Float::is_nan(1.0_f64));
    assert!(!Float::is_nan(1.0_f32));
    assert!(!Float::is_nan(f64::INFINITY));
    assert!(Float::is_nan(f64::NAN));
}

#[test]
fn hydraulic_diameter_value_and_limits() {
    // 2 w h / (w + h) = 4 for a 3 by 6 duct.
    assert_eq!(rectangular_hydraulic_diameter(3.0_f64, 6.0).unwrap(), 4.0);
    assert_eq!(rectangular_hydraulic_diameter(3.0_f32, 6.0).unwrap(), 4.0);
    // Numerator overflows, so the quotient is infinite: no value.
    assert!(matches!(
        rectangular_hydraulic_diameter(f64::MAX, 1.0),
        Err(Error::NoValue { .. })
    ));
    // Numerator underflows to zero: no value.
    assert!(matches!(
        rectangular_hydraulic_diameter(1e-200_f64, 1e-200),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn unheated_factor_stays_finite_or_errors() {
    let below_one = 1.0 - f64::EPSILON / 2.0;
    for r in [0.0, 0.5, below_one] {
        for f in [
            unheated_start_laminar_factor(r),
            unheated_start_turbulent_factor(r),
        ] {
            match f {
                Ok(v) => assert!(v.is_finite() && v >= 1.0),
                Err(Error::NoValue { .. }) => {}
                Err(e) => panic!("unexpected error {e:?}"),
            }
        }
    }
    assert_eq!(unheated_start_laminar_factor(0.0_f64).unwrap(), 1.0);
}

#[test]
fn spheres_range_flag_follows_the_modified_rayleigh_number() {
    // For a diameter ratio of 2 the modified Rayleigh number is ra / K with K = 15953.6378 (low
    // edge ra for 1e2) and 1595363.78 (high edge for 1e4), from exact mathematics.
    let lo = 15_953.637_790_315_202_f64;
    let hi = 1_595_363.779_031_520_2_f64;
    let flag = |ra: f64| {
        concentric_spheres_conductivity_ratio(ra, 0.7, 2.0)
            .unwrap()
            .in_range()
    };
    assert!(flag(lo * 1.01));
    assert!(!flag(lo * 0.99));
    assert!(flag(lo * 1.03));
    assert!(!flag(lo * 0.97));
    assert!(flag(hi * 0.99));
    assert!(!flag(hi * 1.01));
    assert!(flag(hi * 0.9));
    assert!(!flag(hi * 1.1));
}

/// Residual of the Colebrook equation for the Darcy factor `f`.
fn colebrook_residual(re: f64, rr: f64, f: f64) -> f64 {
    let y = 1.0 / f.sqrt();
    (y + 2.0 * (rr / 3.7 + 2.51 * y / re).log10()).abs() / y
}

#[test]
fn colebrook_solves_its_equation() {
    for &(re, rr) in &[
        (1e4, 0.0),
        (1e5, 0.001),
        (4000.0, 0.05),
        (1e6, 1e-5),
        (1e8, 0.0),
        (2.5e5, 0.02),
    ] {
        let f = colebrook_friction_factor(re, rr).unwrap().value;
        assert!(colebrook_residual(re, rr, f) < 1e-13, "re {re} rr {rr}");
    }
    let f = colebrook_friction_factor(1e5_f32, 0.001).unwrap().value;
    assert!(colebrook_residual(1e5, 0.001, f64::from(f)) < 1e-5);
}
