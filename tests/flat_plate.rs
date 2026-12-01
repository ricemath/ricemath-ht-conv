//! Fixture replay and independent properties of the flat-plate correlations.
mod common;

use ricemath_ht_conv::flat_plate::{
    churchill_ozoe_flat_plate_local_nusselt, flat_plate_laminar_average_nusselt,
    flat_plate_laminar_local_nusselt, flat_plate_mixed_average_nusselt,
    flat_plate_turbulent_local_nusselt,
};
use ricemath_ht_conv::{Error, Float};

fn counts(r: &common::Report) -> (usize, usize, usize, usize) {
    (r.rows, r.error_rows, r.flagged_rows, r.x_rows)
}

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("flat_plate_laminar_local_nusselt", |_, a| {
        flat_plate_laminar_local_nusselt(a[0], a[1])
    });
    assert_eq!(counts(&r), (44, 8, 20, 24));
    let r = common::replay::<T, _>("flat_plate_laminar_average_nusselt", |_, a| {
        flat_plate_laminar_average_nusselt(a[0], a[1])
    });
    assert_eq!(counts(&r), (44, 8, 20, 24));
    let r = common::replay::<T, _>("flat_plate_turbulent_local_nusselt", |_, a| {
        flat_plate_turbulent_local_nusselt(a[0], a[1])
    });
    assert_eq!(counts(&r), (50, 8, 30, 0));
    let r = common::replay::<T, _>("flat_plate_mixed_average_nusselt", |_, a| {
        flat_plate_mixed_average_nusselt(a[0], a[1], a[2])
    });
    assert_eq!(counts(&r), (162, 57, 71, 0));
    let r = common::replay::<T, _>("churchill_ozoe_flat_plate_local_nusselt", |_, a| {
        churchill_ozoe_flat_plate_local_nusselt(a[0], a[1])
    });
    assert_eq!(counts(&r), (33, 8, 14, 25));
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
fn laminar_mean_is_twice_local() {
    for (re, pr) in [(1e3_f64, 0.7), (1e4, 2.0), (5e5, 60.0)] {
        let local = flat_plate_laminar_local_nusselt(re, pr).unwrap().value;
        let mean = flat_plate_laminar_average_nusselt(re, pr).unwrap().value;
        assert!((mean / local - 2.0).abs() <= 2.0e-12);
    }
}

#[test]
fn mixed_at_transition_is_laminar_mean() {
    let mixed = flat_plate_mixed_average_nusselt(5e5_f64, 2.0, 5e5)
        .unwrap()
        .value;
    let laminar = flat_plate_laminar_average_nusselt(5e5_f64, 2.0)
        .unwrap()
        .value;
    assert!((mixed / laminar - 1.0).abs() <= 1e-9);
}

#[test]
fn turbulent_local_scales_with_re_to_four_fifths() {
    let low = flat_plate_turbulent_local_nusselt(1e6_f64, 2.0)
        .unwrap()
        .value;
    let high = flat_plate_turbulent_local_nusselt(1e7_f64, 2.0)
        .unwrap()
        .value;
    let want = 10.0_f64.powf(0.8);
    assert!((high / low - want).abs() <= 1e-12 * want);
}

#[test]
fn churchill_ozoe_large_prandtl_limit() {
    let co = churchill_ozoe_flat_plate_local_nusselt(1e4_f64, 1e4)
        .unwrap()
        .value;
    let laminar = flat_plate_laminar_local_nusselt(1e4_f64, 1e4)
        .unwrap()
        .value;
    let want = 0.3387 / 0.332;
    assert!((co / laminar - want).abs() <= 1e-3 * want);
}

#[test]
fn mixed_far_below_transition_has_no_value() {
    assert!(matches!(
        flat_plate_mixed_average_nusselt(1e4_f64, 1.0, 5e5),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn f32_agrees_with_f64() {
    for (re, pr, re_c) in [(5e5_f32, 0.7_f32, 5e5_f32), (2e6, 7.0, 3e5)] {
        let (r, p, c) = (f64::from(re), f64::from(pr), f64::from(re_c));
        let pairs = [
            (
                flat_plate_laminar_local_nusselt(re, pr).unwrap().value,
                flat_plate_laminar_local_nusselt(r, p).unwrap().value,
            ),
            (
                flat_plate_laminar_average_nusselt(re, pr).unwrap().value,
                flat_plate_laminar_average_nusselt(r, p).unwrap().value,
            ),
            (
                flat_plate_turbulent_local_nusselt(re, pr).unwrap().value,
                flat_plate_turbulent_local_nusselt(r, p).unwrap().value,
            ),
            (
                flat_plate_mixed_average_nusselt(re, pr, re_c)
                    .unwrap()
                    .value,
                flat_plate_mixed_average_nusselt(r, p, c).unwrap().value,
            ),
            (
                churchill_ozoe_flat_plate_local_nusselt(re, pr)
                    .unwrap()
                    .value,
                churchill_ozoe_flat_plate_local_nusselt(r, p).unwrap().value,
            ),
        ];
        for (a, b) in pairs {
            assert!((f64::from(a) - b).abs() <= 32.0 * f64::from(f32::EPSILON) * b);
        }
    }
}

#[test]
fn inputs_are_checked_in_argument_order() {
    assert!(matches!(
        flat_plate_mixed_average_nusselt(-1.0_f64, f64::NAN, 0.0),
        Err(Error::InvalidInput { name: "re", .. })
    ));
    assert!(matches!(
        flat_plate_mixed_average_nusselt(5e5_f64, f64::NAN, 0.0),
        Err(Error::InvalidInput { name: "pr", .. })
    ));
    assert!(matches!(
        flat_plate_mixed_average_nusselt(5e5_f64, 1.0, 0.0),
        Err(Error::InvalidInput { name: "re_c", .. })
    ));
}
