//! Replay and property tests of the laminar tube thermal entry correlations.

mod common;

use ricemath_ht_conv::internal_laminar::{hausen_nusselt, sieder_tate_laminar_nusselt};
use ricemath_ht_conv::{Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("hausen_nusselt", |_, a| hausen_nusselt(a[0], a[1], a[2]));
    assert_eq!(
        (r.rows, r.error_rows, r.flagged_rows, r.x_rows),
        (155, 11, 48, 120)
    );
    let r = common::replay::<T, _>("sieder_tate_laminar_nusselt", |_, a| {
        sieder_tate_laminar_nusselt(a[0], a[1], a[2], a[3])
    });
    assert_eq!(
        (r.rows, r.error_rows, r.flagged_rows, r.x_rows),
        (335, 95, 224, 240)
    );
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

#[test]
fn hausen_approaches_fully_developed_limit() {
    let nu = hausen_nusselt(1000.0_f64, 1.0, 1e-9).unwrap().value;
    assert!((nu - 3.66).abs() < 1e-6);
}

#[test]
fn sieder_tate_scales_with_cube_root_of_re() {
    let low = sieder_tate_laminar_nusselt(1000.0_f64, 5.0, 0.01, 1.0)
        .unwrap()
        .value;
    let high = sieder_tate_laminar_nusselt(8000.0_f64, 5.0, 0.01, 1.0)
        .unwrap()
        .value;
    assert!((high / low - 2.0).abs() < 1e-12);
}

#[test]
fn zero_length_ratio_has_defined_limits() {
    let nu = hausen_nusselt(1000.0_f64, 1.0, 0.0).unwrap();
    assert_eq!(nu.value, 3.66);
    assert!(nu.in_range());
    assert!(matches!(
        sieder_tate_laminar_nusselt(1000.0_f64, 5.0, 0.0, 1.0),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn negative_length_ratio_is_invalid() {
    assert!(matches!(
        hausen_nusselt(1000.0_f64, 1.0, -0.01),
        Err(Error::InvalidInput {
            name: "d_over_l",
            ..
        })
    ));
    assert!(matches!(
        sieder_tate_laminar_nusselt(1000.0_f32, 5.0, -0.01, 1.0),
        Err(Error::InvalidInput {
            name: "d_over_l",
            ..
        })
    ));
}

#[test]
fn f32_agrees_with_f64() {
    for (re, pr, d_over_l, viscosity_ratio) in [
        (100.0_f32, 0.7_f32, 0.001_f32, 0.01_f32),
        (1000.0, 5.0, 0.01, 1.0),
        (2300.0, 100.0, 0.1, 9.0),
    ] {
        let (re64, pr64, dl64, mu64) = (
            f64::from(re),
            f64::from(pr),
            f64::from(d_over_l),
            f64::from(viscosity_ratio),
        );
        let pairs = [
            (
                hausen_nusselt(re, pr, d_over_l).unwrap().value,
                hausen_nusselt(re64, pr64, dl64).unwrap().value,
            ),
            (
                sieder_tate_laminar_nusselt(re, pr, d_over_l, viscosity_ratio)
                    .unwrap()
                    .value,
                sieder_tate_laminar_nusselt(re64, pr64, dl64, mu64)
                    .unwrap()
                    .value,
            ),
        ];
        for (a, b) in pairs {
            assert!((f64::from(a) - b).abs() <= 32.0 * f64::from(f32::EPSILON) * b);
        }
    }
}

#[test]
fn arguments_are_checked_before_computing() {
    assert!(matches!(
        hausen_nusselt(-1.0_f64, f64::NAN, -1.0),
        Err(Error::InvalidInput { name: "re", .. })
    ));
    assert!(matches!(
        sieder_tate_laminar_nusselt(1000.0_f64, f64::NAN, -1.0, 0.0),
        Err(Error::InvalidInput { name: "pr", .. })
    ));
    assert!(matches!(
        sieder_tate_laminar_nusselt(1000.0_f64, 5.0, -1.0, 0.0),
        Err(Error::InvalidInput {
            name: "d_over_l",
            ..
        })
    ));
}
