//! Replay and property tests for cylinder cross flow and sphere convection.

mod common;

use ricemath_ht_conv::Float;
use ricemath_ht_conv::cylinder_sphere::{
    churchill_bernstein_cylinder_nusselt, whitaker_sphere_nusselt, zukauskas_cylinder_nusselt,
};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("churchill_bernstein_cylinder_nusselt", |_, a| {
        churchill_bernstein_cylinder_nusselt(a[0], a[1])
    });
    assert_eq!(
        (r.rows, r.error_rows, r.flagged_rows, r.x_rows),
        (53, 8, 9, 45)
    );
    let r = common::replay::<T, _>("zukauskas_cylinder_nusselt", |_, a| {
        zukauskas_cylinder_nusselt(a[0], a[1], a[2])
    });
    assert_eq!(
        (r.rows, r.error_rows, r.flagged_rows, r.x_rows),
        (194, 12, 72, 168)
    );
    let r = common::replay::<T, _>("whitaker_sphere_nusselt", |_, a| {
        whitaker_sphere_nusselt(a[0], a[1], a[2])
    });
    assert_eq!(
        (r.rows, r.error_rows, r.flagged_rows, r.x_rows),
        (132, 12, 102, 0)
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
fn small_reynolds_limits() {
    let cylinder = churchill_bernstein_cylinder_nusselt(1e-10_f64, 1.0).unwrap();
    let sphere = whitaker_sphere_nusselt(1e-10_f64, 1.0, 1.0).unwrap();
    assert!((cylinder.value - 0.3).abs() < 1e-4);
    assert!((sphere.value - 2.0).abs() < 1e-4);
}

#[test]
fn wall_prandtl_ratio() {
    let equal = zukauskas_cylinder_nusselt(1e4_f64, 5.0, 5.0).unwrap();
    let doubled = zukauskas_cylinder_nusselt(1e4_f64, 5.0, 10.0).unwrap();
    let want = 2.0_f64.sqrt().sqrt();
    assert!((equal.value / doubled.value / want - 1.0).abs() < 1e-12);
}

#[test]
fn f32_agrees_with_f64() {
    for (re, pr, pr_wall, viscosity_ratio) in [
        (3.5_f32, 0.71_f32, 0.8_f32, 1.0_f32),
        (1000.0, 10.0, 12.0, 2.0),
        (76000.0, 380.0, 300.0, 3.2),
    ] {
        let (re64, pr64) = (f64::from(re), f64::from(pr));
        let pairs = [
            (
                churchill_bernstein_cylinder_nusselt(re, pr).unwrap().value,
                churchill_bernstein_cylinder_nusselt(re64, pr64)
                    .unwrap()
                    .value,
            ),
            (
                zukauskas_cylinder_nusselt(re, pr, pr_wall).unwrap().value,
                zukauskas_cylinder_nusselt(re64, pr64, f64::from(pr_wall))
                    .unwrap()
                    .value,
            ),
            (
                whitaker_sphere_nusselt(re, pr, viscosity_ratio)
                    .unwrap()
                    .value,
                whitaker_sphere_nusselt(re64, pr64, f64::from(viscosity_ratio))
                    .unwrap()
                    .value,
            ),
        ];
        for (actual, reference) in pairs {
            assert!(
                (f64::from(actual) - reference).abs() <= 32.0 * f64::from(f32::EPSILON) * reference,
                "re={re} pr={pr}: {actual} versus {reference}"
            );
        }
    }
}
