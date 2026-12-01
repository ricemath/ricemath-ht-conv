//! Tests of natural convection on a vertical plate, a horizontal cylinder and a sphere
//! (Churchill-Chu, Churchill): fixture replay (routes O and X, the range column, the error
//! rows and the `mono` column) and the route P checks.

mod common;

use ricemath_ht_conv::natural_external::{
    churchill_chu_horizontal_cylinder_nusselt, churchill_chu_vertical_plate_laminar_nusselt,
    churchill_chu_vertical_plate_nusselt, churchill_sphere_natural_nusselt,
};
use ricemath_ht_conv::{Error, Float};

fn counts(r: &common::Report) -> (usize, usize, usize, usize) {
    (r.rows, r.error_rows, r.flagged_rows, r.x_rows)
}

fn replay_all<T: Float>() -> [(usize, usize, usize, usize); 4] {
    [
        counts(&common::replay::<T, _>(
            "churchill_chu_vertical_plate_nusselt",
            |_, a| churchill_chu_vertical_plate_nusselt(a[0], a[1]),
        )),
        counts(&common::replay::<T, _>(
            "churchill_chu_vertical_plate_laminar_nusselt",
            |_, a| churchill_chu_vertical_plate_laminar_nusselt(a[0], a[1]),
        )),
        counts(&common::replay::<T, _>(
            "churchill_chu_horizontal_cylinder_nusselt",
            |_, a| churchill_chu_horizontal_cylinder_nusselt(a[0], a[1]),
        )),
        counts(&common::replay::<T, _>(
            "churchill_sphere_natural_nusselt",
            |_, a| churchill_sphere_natural_nusselt(a[0], a[1]),
        )),
    ]
}

/// Rows, error rows, flagged rows and route X rows. The same counts in `f64` and `f32`.
const COUNTS: [(usize, usize, usize, usize); 4] = [
    (55, 7, 12, 48),
    (49, 7, 12, 0),
    (49, 7, 6, 42),
    (37, 7, 15, 11),
];

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS);
}

/// Route P: at `Ra = 0` and `Pr = 0.7` the Rayleigh term is 0.
#[test]
fn zero_rayleigh_limits() {
    let pr = 0.7_f64;
    let plate = churchill_chu_vertical_plate_nusselt(0.0, pr).unwrap();
    let laminar = churchill_chu_vertical_plate_laminar_nusselt(0.0, pr).unwrap();
    let cylinder = churchill_chu_horizontal_cylinder_nusselt(0.0, pr).unwrap();
    let sphere = churchill_sphere_natural_nusselt(0.0, pr).unwrap();
    assert!((plate.value - 0.680_625).abs() < 1e-15);
    assert!((laminar.value - 0.68).abs() < 1e-15);
    assert!((cylinder.value - 0.36).abs() < 1e-15);
    assert!((sphere.value - 2.0).abs() < 1e-15);
    assert!(plate.in_range() && laminar.in_range() && cylinder.in_range() && sphere.in_range());
}

/// Route P: each function returns a positive value on this grid (a bound may be flagged).
#[test]
fn holds_on_the_rayleigh_grid() {
    for ra in [0.0_f64, 1e2, 1e4, 1e6, 1e8, 1e10] {
        for pr in [0.7_f64, 7.0] {
            for nu in [
                churchill_chu_vertical_plate_nusselt(ra, pr).unwrap().value,
                churchill_chu_vertical_plate_laminar_nusselt(ra, pr)
                    .unwrap()
                    .value,
                churchill_chu_horizontal_cylinder_nusselt(ra, pr)
                    .unwrap()
                    .value,
                churchill_sphere_natural_nusselt(ra, pr).unwrap().value,
            ] {
                assert!(nu.is_finite() && nu > 0.0, "ra={ra} pr={pr} nu={nu}");
            }
        }
    }
}

/// Route P: a negative Rayleigh number is `InvalidInput` named `"ra"`.
#[test]
fn negative_rayleigh_is_invalid_input() {
    assert!(matches!(
        churchill_chu_vertical_plate_nusselt(-1.0_f64, 0.7),
        Err(Error::InvalidInput { name: "ra", .. })
    ));
    assert!(matches!(
        churchill_chu_vertical_plate_laminar_nusselt(-1.0_f64, 0.7),
        Err(Error::InvalidInput { name: "ra", .. })
    ));
    assert!(matches!(
        churchill_chu_horizontal_cylinder_nusselt(-1.0_f64, 0.7),
        Err(Error::InvalidInput { name: "ra", .. })
    ));
    assert!(matches!(
        churchill_sphere_natural_nusselt(-1.0_f64, 0.7),
        Err(Error::InvalidInput { name: "ra", .. })
    ));
    assert!(matches!(
        churchill_chu_vertical_plate_nusselt(-1.0_f32, 0.7),
        Err(Error::InvalidInput { name: "ra", .. })
    ));
    assert!(matches!(
        churchill_sphere_natural_nusselt(-1.0_f32, 0.7),
        Err(Error::InvalidInput { name: "ra", .. })
    ));
}

/// Route P: `f32` agrees with `f64` at the same `f32` inputs, within 32 `f32` eps.
#[test]
fn f32_agrees_with_f64() {
    for (ra, pr) in [(0.0_f32, 0.7_f32), (1e4, 0.7), (1e6, 7.0)] {
        let (ra64, pr64) = (f64::from(ra), f64::from(pr));
        let pairs = [
            (
                churchill_chu_vertical_plate_nusselt(ra, pr).unwrap().value,
                churchill_chu_vertical_plate_nusselt(ra64, pr64)
                    .unwrap()
                    .value,
            ),
            (
                churchill_chu_vertical_plate_laminar_nusselt(ra, pr)
                    .unwrap()
                    .value,
                churchill_chu_vertical_plate_laminar_nusselt(ra64, pr64)
                    .unwrap()
                    .value,
            ),
            (
                churchill_chu_horizontal_cylinder_nusselt(ra, pr)
                    .unwrap()
                    .value,
                churchill_chu_horizontal_cylinder_nusselt(ra64, pr64)
                    .unwrap()
                    .value,
            ),
            (
                churchill_sphere_natural_nusselt(ra, pr).unwrap().value,
                churchill_sphere_natural_nusselt(ra64, pr64).unwrap().value,
            ),
        ];
        for (a, b) in pairs {
            let err = (f64::from(a) - b).abs();
            assert!(
                err <= 32.0 * f64::from(f32::EPSILON) * b,
                "ra={ra} pr={pr}: f32={a} f64={b} err={err}"
            );
        }
    }
}
