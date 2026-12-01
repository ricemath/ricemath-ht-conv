//! Replay and property tests for natural convection on horizontal plates.

mod common;

use ricemath_ht_conv::horizontal_plate::{
    horizontal_plate_lower_hot_nusselt, horizontal_plate_upper_hot_nusselt,
};
use ricemath_ht_conv::{Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("horizontal_plate_upper_hot_nusselt", |_, a| {
        horizontal_plate_upper_hot_nusselt(a[0])
    });
    assert_eq!(
        (r.rows, r.error_rows, r.flagged_rows, r.x_rows),
        (13, 4, 3, 9)
    );
    let r = common::replay::<T, _>("horizontal_plate_lower_hot_nusselt", |_, a| {
        horizontal_plate_lower_hot_nusselt(a[0])
    });
    assert_eq!(
        (r.rows, r.error_rows, r.flagged_rows, r.x_rows),
        (10, 4, 3, 5)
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

/// Route P: the fourth root of 1e8 is 100, giving a lower-hot value of 27.
#[test]
fn lower_hot_at_one_hundred_million() {
    let nu = horizontal_plate_lower_hot_nusselt(1e8_f64).unwrap().value;
    assert!((nu - 27.0).abs() <= 1e-12 * 27.0);
}

/// Route P: the upper hot surface transfers more heat at the same Rayleigh number.
#[test]
fn upper_hot_exceeds_lower_hot() {
    for ra in [1e5_f64, 1e6, 1e7, 1e8, 1e10] {
        let upper = horizontal_plate_upper_hot_nusselt(ra).unwrap().value;
        let lower = horizontal_plate_lower_hot_nusselt(ra).unwrap().value;
        assert!(upper > lower, "ra={ra}");
    }
}

/// Route P: zero has no positive value; negative and nonfinite inputs are invalid.
#[test]
fn zero_and_invalid_inputs() {
    for ra in [0.0_f64, -0.0] {
        for result in [
            horizontal_plate_upper_hot_nusselt(ra),
            horizontal_plate_lower_hot_nusselt(ra),
        ] {
            assert!(matches!(result, Err(Error::NoValue { .. })));
        }
    }
    for ra in [-1.0_f64, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for result in [
            horizontal_plate_upper_hot_nusselt(ra),
            horizontal_plate_lower_hot_nusselt(ra),
        ] {
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "ra", .. })
            ));
        }
    }
}

/// Route P: both precisions agree at the same f32 inputs across the upper-hot transition.
#[test]
fn f32_agrees_with_f64() {
    for ra in [1e5_f32, 1e7, 1e10] {
        let ra64 = f64::from(ra);
        for (single, double) in [
            (
                horizontal_plate_upper_hot_nusselt(ra).unwrap().value,
                horizontal_plate_upper_hot_nusselt(ra64).unwrap().value,
            ),
            (
                horizontal_plate_lower_hot_nusselt(ra).unwrap().value,
                horizontal_plate_lower_hot_nusselt(ra64).unwrap().value,
            ),
        ] {
            assert!(
                (f64::from(single) - double).abs() <= 32.0 * f64::from(f32::EPSILON) * double,
                "ra={ra}"
            );
        }
    }
}
