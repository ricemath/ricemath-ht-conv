//! Tests of the Raithby-Hollands conductivity ratio of concentric cylinders and spheres.

mod common;

use ricemath_ht_conv::annulus::{
    concentric_cylinders_conductivity_ratio, concentric_spheres_conductivity_ratio,
};
use ricemath_ht_conv::{Error, Float};

fn replay<T: Float>() {
    let r = common::replay::<T, _>("concentric_cylinders_conductivity_ratio", |_, a| {
        concentric_cylinders_conductivity_ratio(a[0], a[1], a[2])
    });
    assert_eq!(
        (r.rows, r.error_rows, r.flagged_rows, r.x_rows),
        (151, 39, 60, 0)
    );
    let r = common::replay::<T, _>("concentric_spheres_conductivity_ratio", |_, a| {
        concentric_spheres_conductivity_ratio(a[0], a[1], a[2])
    });
    assert_eq!(
        (r.rows, r.error_rows, r.flagged_rows, r.x_rows),
        (151, 39, 88, 0)
    );
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

/// Route P: at `Ra = 1e4`, `Pr = 5`, `Do/Di = 2`, the value at `16 Ra` is twice the value.
#[test]
fn scales_as_ra_to_the_quarter() {
    let twice = |low: f64, high: f64| {
        let rel = (high / low - 2.0).abs() / 2.0;
        assert!(rel <= 1e-12, "relative error {rel}");
    };
    let cylinders = |ra: f64| {
        concentric_cylinders_conductivity_ratio(ra, 5.0, 2.0)
            .unwrap()
            .value
    };
    let spheres = |ra: f64| {
        concentric_spheres_conductivity_ratio(ra, 5.0, 2.0)
            .unwrap()
            .value
    };
    let ra = 1e4_f64;
    twice(cylinders(ra), cylinders(16.0 * ra));
    twice(spheres(ra), spheres(16.0 * ra));
}

/// Route P: `ra = 0` has no positive value; `diameter_ratio = 1` is outside the domain.
#[test]
fn zero_rayleigh_and_unit_diameter_ratio() {
    assert!(matches!(
        concentric_cylinders_conductivity_ratio(0.0_f64, 5.0, 2.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        concentric_spheres_conductivity_ratio(0.0_f64, 5.0, 2.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        concentric_cylinders_conductivity_ratio(1e4_f64, 5.0, 1.0),
        Err(Error::InvalidInput {
            name: "diameter_ratio",
            ..
        })
    ));
    assert!(matches!(
        concentric_spheres_conductivity_ratio(1e4_f64, 5.0, 1.0),
        Err(Error::InvalidInput {
            name: "diameter_ratio",
            ..
        })
    ));
}

/// Route P: the flag is `"ra"` when the effective Rayleigh number is outside its range.
#[test]
fn effective_rayleigh_outside_names_ra() {
    // Do/Di = 2, Pr = 0.7. Ra_L = 100 is below both ranges; Ra_L = 1e8 is above both.
    assert_eq!(
        concentric_cylinders_conductivity_ratio(100.0_f64, 0.7, 2.0)
            .unwrap()
            .out_of_range,
        Some("ra")
    );
    assert_eq!(
        concentric_cylinders_conductivity_ratio(1e8_f64, 0.7, 2.0)
            .unwrap()
            .out_of_range,
        Some("ra")
    );
    assert_eq!(
        concentric_spheres_conductivity_ratio(100.0_f64, 0.7, 2.0)
            .unwrap()
            .out_of_range,
        Some("ra")
    );
    assert_eq!(
        concentric_spheres_conductivity_ratio(1e8_f64, 0.7, 2.0)
            .unwrap()
            .out_of_range,
        Some("ra")
    );
}

/// Route P: f32 agrees with f64 at the same f32 inputs, within `32 * f32::EPSILON`.
#[test]
fn f32_agrees_with_f64() {
    let points = [
        (1e4_f32, 0.7_f32, 2.0_f32),
        (1e6_f32, 7.0_f32, 1.5_f32),
        (1e8_f32, 0.7_f32, 4.0_f32),
    ];
    for (ra, pr, diameter_ratio) in points {
        let (ra64, pr64, ratio64) = (f64::from(ra), f64::from(pr), f64::from(diameter_ratio));
        let pairs = [
            (
                concentric_cylinders_conductivity_ratio(ra, pr, diameter_ratio)
                    .unwrap()
                    .value,
                concentric_cylinders_conductivity_ratio(ra64, pr64, ratio64)
                    .unwrap()
                    .value,
            ),
            (
                concentric_spheres_conductivity_ratio(ra, pr, diameter_ratio)
                    .unwrap()
                    .value,
                concentric_spheres_conductivity_ratio(ra64, pr64, ratio64)
                    .unwrap()
                    .value,
            ),
        ];
        for (got, reference) in pairs {
            let err = (f64::from(got) - reference).abs();
            let bound = 32.0 * f64::from(f32::EPSILON) * reference;
            assert!(
                err <= bound,
                "ra={ra} pr={pr} diameter_ratio={diameter_ratio}: {got} vs {reference}"
            );
        }
    }
}
