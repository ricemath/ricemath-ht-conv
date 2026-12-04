//! Boundary and exact-root regressions for the third mutation group.

use ricemath_ht_conv::annulus::concentric_spheres_conductivity_ratio;
use ricemath_ht_conv::flat_plate::{
    unheated_start_laminar_factor, unheated_start_turbulent_factor,
};
use ricemath_ht_conv::internal_turbulent::{colebrook_friction_factor, gnielinski_nusselt};
use ricemath_ht_conv::natural_external::kuehn_goldstein_horizontal_cylinder_nusselt as kg;
use ricemath_ht_conv::{Error, Float, hollands_horizontal_enclosure_nusselt};

/// Given two negative intermediate terms, division must not produce a valid estimate.
#[test]
fn gnielinski_rejects_two_negative_terms() {
    assert!(matches!(
        gnielinski_nusselt(500.0_f64, 0.01, 8.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        gnielinski_nusselt(500.0_f32, 0.01, 8.0),
        Err(Error::NoValue { .. })
    ));
}

/// Given the closest valid unheated start, the factor remains finite and positive.
#[test]
fn unheated_start_at_last_representable_ratio() {
    for factor in [
        unheated_start_laminar_factor::<f64>,
        unheated_start_turbulent_factor,
    ] {
        let value = factor(f64::from_bits(1.0_f64.to_bits() - 1)).unwrap();
        assert!(value.is_finite() && value > 1.0);
    }
}

/// Given extreme Rayleigh numbers, scaling must preserve a positive finite estimate.
#[test]
fn cylinder_power_sum_handles_extreme_ratios() {
    for ra in [f64::MIN_POSITIVE, 1e-200, 1e200, f64::MAX] {
        let value = kg(ra, 0.7).unwrap();
        assert!(value.in_range() && value.value.is_finite() && value.value > 0.0);
    }
    for ra in [f32::MIN_POSITIVE, 1e-30, 1e30, f32::MAX] {
        let value = kg(ra, 0.7).unwrap();
        assert!(value.in_range() && value.value.is_finite() && value.value > 0.0);
    }
}

/// Given smooth-tube roots y = 2, 4, 8, the Darcy factors are exactly 1/y².
#[test]
fn colebrook_exact_smooth_roots() {
    for (re, expected) in [(50.2, 0.25), (1004.0, 0.0625), (200_800.0, 0.015_625)] {
        let value = colebrook_friction_factor(re, 0.0).unwrap();
        assert!((value.value - expected).abs() <= 4.0 * f64::EPSILON * expected);
        let value = colebrook_friction_factor(f32::from_f64(re), 0.0).unwrap();
        assert!(
            (f64::from(value.value) - expected).abs() <= 4.0 * f64::from(f32::EPSILON) * expected
        );
    }
}

/// Given a sphere near the effective-Rayleigh lower bound, report its range status.
#[test]
fn sphere_effective_rayleigh_lower_boundary() {
    let below = concentric_spheres_conductivity_ratio(15_000.0_f64, 0.7, 2.0).unwrap();
    let above = concentric_spheres_conductivity_ratio(16_000.0_f64, 0.7, 2.0).unwrap();
    assert_eq!(below.out_of_range, Some("ra"));
    assert_eq!(above.out_of_range, None);
    // At Do/Di = 32, r^(-1.4) = 1/128 exactly in real arithmetic.
    // With Ra = 10^7 the effective Rayleigh number lies between 100 and 200.
    // Replacing the final product of the geometric denominator by a sum
    // puts it below 100, changing the public range flag.
    let wide = concentric_spheres_conductivity_ratio(1e7_f64, 0.7, 32.0).unwrap();
    assert_eq!(wide.out_of_range, None);
    let wide = concentric_spheres_conductivity_ratio(1e7_f32, 0.7, 32.0).unwrap();
    assert_eq!(wide.out_of_range, None);
}

/// Given a zero Colebrook root, iteration must reject it as nonconvergent.
#[test]
fn colebrook_zero_root_error() {
    for re in [100.0_f64, 1e4, 1e8, 1e20, f64::MAX] {
        assert_eq!(
            colebrook_friction_factor(re, 3.7),
            Err(Error::NoValue {
                reason: "Colebrook iteration did not converge",
            })
        );
    }
}

/// Given an exactly zero initial root, f32 must report failed convergence.
#[test]
fn colebrook_zero_initial_root_error_f32() {
    assert_eq!(
        colebrook_friction_factor(f32::MAX, 3.7),
        Err(Error::NoValue {
            reason: "Colebrook iteration did not converge",
        })
    );
}

/// Given extrapolated but solvable inputs, all Newton steps must converge to a value.
#[test]
fn colebrook_extrapolated_roots_remain_available() {
    for (re, roughness) in [
        (10.0_f64, 0.0),
        (10.0, 1.0),
        (50.2, 3.6),
        (6.36, 1.83),
        (6.79, 3.60),
    ] {
        let value = colebrook_friction_factor(re, roughness).unwrap();
        assert_eq!(value.out_of_range, Some("re"));
        assert!(value.value.is_finite() && value.value > 0.0);
    }
}

/// Given the conduction threshold, equality must retain a unit Nusselt number.
#[test]
fn hollands_conduction_threshold_is_exact() {
    for ra in [0.0_f64, 1708.0, f64::from_bits(1708.0_f64.to_bits() - 1)] {
        let estimate = hollands_horizontal_enclosure_nusselt(ra).unwrap();
        assert_eq!(estimate.value.to_bits(), 1.0_f64.to_bits());
        assert!(estimate.in_range());
    }
    for ra in [0.0_f32, 1708.0, f32::from_bits(1708.0_f32.to_bits() - 1)] {
        let estimate = hollands_horizontal_enclosure_nusselt(ra).unwrap();
        assert_eq!(estimate.value.to_bits(), 1.0_f32.to_bits());
        assert!(estimate.in_range());
    }
}
