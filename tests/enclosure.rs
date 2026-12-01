//! Fixture replay and independent properties of the enclosure correlations.

mod common;

use ricemath_ht_conv::enclosure::{
    catton_vertical_enclosure_nusselt, globe_dropkin_horizontal_enclosure_nusselt,
    hollands_horizontal_enclosure_nusselt, macgregor_emery_vertical_enclosure_nusselt,
};
use ricemath_ht_conv::{Error, Float};

fn counts(r: &common::Report) -> (usize, usize, usize, usize) {
    (r.rows, r.error_rows, r.flagged_rows, r.x_rows)
}

fn replay_all<T: Float>() -> [(usize, usize, usize, usize); 4] {
    [
        counts(&common::replay::<T, _>(
            "hollands_horizontal_enclosure_nusselt",
            |_, a| hollands_horizontal_enclosure_nusselt(a[0]),
        )),
        counts(&common::replay::<T, _>(
            "globe_dropkin_horizontal_enclosure_nusselt",
            |_, a| globe_dropkin_horizontal_enclosure_nusselt(a[0], a[1]),
        )),
        counts(&common::replay::<T, _>(
            "catton_vertical_enclosure_nusselt",
            |_, a| catton_vertical_enclosure_nusselt(a[0], a[1], a[2]),
        )),
        counts(&common::replay::<T, _>(
            "macgregor_emery_vertical_enclosure_nusselt",
            |_, a| macgregor_emery_vertical_enclosure_nusselt(a[0], a[1], a[2]),
        )),
    ]
}

const COUNTS: [(usize, usize, usize, usize); 4] = [
    (14, 3, 2, 0),
    (35, 11, 12, 0),
    (299, 59, 174, 0),
    (131, 31, 82, 0),
];

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS);
}

#[test]
fn hollands_conduction_limit() {
    for ra in [0.0_f64, 1000.0, 1708.0] {
        assert_eq!(
            hollands_horizontal_enclosure_nusselt(ra).unwrap().value,
            1.0
        );
    }
}

#[test]
fn rayleigh_scaling_ratios() {
    for ra in [3e5_f64, 1e6, 1e7] {
        let g = globe_dropkin_horizontal_enclosure_nusselt(ra, 7.0)
            .unwrap()
            .value;
        let g8 = globe_dropkin_horizontal_enclosure_nusselt(8.0 * ra, 7.0)
            .unwrap()
            .value;
        assert!((g8 / g / 2.0 - 1.0).abs() <= 1e-12);
        let m = macgregor_emery_vertical_enclosure_nusselt(ra, 7.0, 20.0)
            .unwrap()
            .value;
        let m16 = macgregor_emery_vertical_enclosure_nusselt(16.0 * ra, 7.0, 20.0)
            .unwrap()
            .value;
        assert!((m16 / m / 2.0 - 1.0).abs() <= 1e-12);
    }
}

#[test]
fn zero_rayleigh_has_no_value() {
    for result in [
        globe_dropkin_horizontal_enclosure_nusselt(0.0_f64, 7.0),
        catton_vertical_enclosure_nusselt(0.0_f64, 7.0, 2.0),
        macgregor_emery_vertical_enclosure_nusselt(0.0_f64, 7.0, 20.0),
    ] {
        assert!(matches!(result, Err(Error::NoValue { .. })));
    }
}

#[test]
fn f32_agrees_with_f64() {
    for (ra, pr, h) in [
        (1000.0_f32, 0.7_f32, 1.5_f32),
        (1e6, 7.0, 2.0),
        (1e7, 100.0, 20.0),
    ] {
        let (ra64, pr64, h64) = (f64::from(ra), f64::from(pr), f64::from(h));
        let pairs = [
            (
                hollands_horizontal_enclosure_nusselt(ra).unwrap().value,
                hollands_horizontal_enclosure_nusselt(ra64).unwrap().value,
            ),
            (
                globe_dropkin_horizontal_enclosure_nusselt(ra, pr)
                    .unwrap()
                    .value,
                globe_dropkin_horizontal_enclosure_nusselt(ra64, pr64)
                    .unwrap()
                    .value,
            ),
            (
                catton_vertical_enclosure_nusselt(ra, pr, h).unwrap().value,
                catton_vertical_enclosure_nusselt(ra64, pr64, h64)
                    .unwrap()
                    .value,
            ),
            (
                macgregor_emery_vertical_enclosure_nusselt(ra, pr, h)
                    .unwrap()
                    .value,
                macgregor_emery_vertical_enclosure_nusselt(ra64, pr64, h64)
                    .unwrap()
                    .value,
            ),
        ];
        for (single, double) in pairs {
            assert!((f64::from(single) - double).abs() <= 32.0 * f64::from(f32::EPSILON) * double);
        }
    }
}
