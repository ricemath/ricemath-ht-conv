//! Replay and route P tests of the Zukauskas tube bank: mean Nusselt number, row correction
//! and the ratio of the largest velocity in the bank to the approach velocity.

mod common;

use ricemath_ht_conv::tube_bank::{
    tube_bank_max_velocity_ratio, zukauskas_row_correction, zukauskas_tube_bank_nusselt,
};
use ricemath_ht_conv::{Error, Float, TubeLayout};

fn layout(variant: &str) -> TubeLayout {
    match variant {
        "aligned" => TubeLayout::Aligned,
        "staggered" => TubeLayout::Staggered,
        other => panic!("not a tube layout: {other}"),
    }
}

fn replay_counts<T: Float>() {
    let r = common::replay::<T, _>("zukauskas_tube_bank_nusselt", |v, a| {
        zukauskas_tube_bank_nusselt(layout(v), a[0], a[1], a[2], a[3])
    });
    assert_eq!(
        (r.rows, r.error_rows, r.flagged_rows, r.x_rows),
        (484, 16, 248, 0)
    );
    let r = common::replay::<T, _>("zukauskas_row_correction", |v, _| {
        let (name, n) = v.split_once('/').unwrap();
        zukauskas_row_correction(layout(name), n.parse().unwrap())
    });
    assert_eq!(
        (r.rows, r.error_rows, r.flagged_rows, r.x_rows),
        (52, 2, 0, 0)
    );
    let r = common::replay::<T, _>("tube_bank_max_velocity_ratio", |v, a| {
        tube_bank_max_velocity_ratio(layout(v), a[0], a[1])
    });
    assert_eq!(
        (r.rows, r.error_rows, r.flagged_rows, r.x_rows),
        (92, 13, 0, 0)
    );
}

#[test]
fn replay_f64() {
    replay_counts::<f64>();
}

#[test]
fn replay_f32() {
    replay_counts::<f32>();
}

/// One aligned row is 0.70, one staggered row is 0.64, and every value from 20 rows is 1.
#[test]
fn row_correction_ends_and_table_ends() {
    let aligned = zukauskas_row_correction::<f64>(TubeLayout::Aligned, 1).unwrap();
    assert!((aligned.value - 0.70).abs() < 1e-15);
    let staggered = zukauskas_row_correction::<f64>(TubeLayout::Staggered, 1).unwrap();
    assert!((staggered.value - 0.64).abs() < 1e-15);
    for rows in [20_u32, 21, 25, 30, 100] {
        for bank in [TubeLayout::Aligned, TubeLayout::Staggered] {
            let value = zukauskas_row_correction::<f64>(bank, rows).unwrap().value;
            assert!((value - 1.0).abs() < 1e-15, "{bank:?} rows={rows}");
        }
    }
}

/// The correction does not fall from 1 row through 30, for both layouts.
#[test]
fn row_correction_does_not_fall() {
    for bank in [TubeLayout::Aligned, TubeLayout::Staggered] {
        let mut previous = 0.0_f64;
        for rows in 1..=30 {
            let value = zukauskas_row_correction::<f64>(bank, rows).unwrap().value;
            assert!(
                value >= previous,
                "{bank:?} rows={rows}: {previous} then {value}"
            );
            previous = value;
        }
    }
}

/// Aligned pitches of 2 diameters: `S_T / (S_T - D) = 2`.
#[test]
fn aligned_velocity_ratio_at_pitch_two() {
    let ratio = tube_bank_max_velocity_ratio::<f64>(TubeLayout::Aligned, 2.0, 2.0).unwrap();
    assert!((ratio.value - 2.0).abs() < 1e-15);
}

/// At equal bulk and wall Prandtl numbers the bank Nusselt number scales as `Pr^0.36`.
#[test]
fn nusselt_scales_as_prandtl_to_the_036() {
    let nu = |pr: f64| {
        zukauskas_tube_bank_nusselt(TubeLayout::Aligned, 1.0e4, pr, pr, 1.0)
            .unwrap()
            .value
    };
    let ratio = nu(8.0) / nu(1.0);
    let want = 8.0_f64.powf(0.36);
    assert!((ratio - want).abs() <= 1e-12 * want);
}

/// Zero rows is not a bank.
#[test]
fn zero_rows_is_invalid() {
    assert!(matches!(
        zukauskas_row_correction::<f64>(TubeLayout::Aligned, 0),
        Err(Error::InvalidInput { name: "rows", .. })
    ));
}

fn agrees(got: f32, full: f64) {
    let err = (f64::from(got) - full).abs();
    let bound = 32.0 * f64::from(f32::EPSILON) * full.abs();
    assert!(err <= bound, "{got} vs {full}: err={err}, bound={bound}");
}

fn same_f32_nusselt(layout: TubeLayout, re: f32, pr: f32, pr_wall: f32, pitch: f32) {
    let narrow = zukauskas_tube_bank_nusselt(layout, re, pr, pr_wall, pitch).unwrap();
    let wide = zukauskas_tube_bank_nusselt(
        layout,
        f64::from(re),
        f64::from(pr),
        f64::from(pr_wall),
        f64::from(pitch),
    )
    .unwrap();
    agrees(narrow.value, wide.value);
}

/// Two points of each function: `f32` stays within 32 `f32::EPSILON` relative of `f64`
/// at the same `f32` inputs.
#[test]
fn f32_agrees_with_f64() {
    same_f32_nusselt(TubeLayout::Aligned, 1.0e4, 0.7, 0.7, 1.0);
    same_f32_nusselt(TubeLayout::Staggered, 1.0e4, 7.0, 5.0, 1.2);
    agrees(
        zukauskas_row_correction::<f32>(TubeLayout::Aligned, 4)
            .unwrap()
            .value,
        zukauskas_row_correction::<f64>(TubeLayout::Aligned, 4)
            .unwrap()
            .value,
    );
    agrees(
        zukauskas_row_correction::<f32>(TubeLayout::Staggered, 6)
            .unwrap()
            .value,
        zukauskas_row_correction::<f64>(TubeLayout::Staggered, 6)
            .unwrap()
            .value,
    );
    let (st, sl) = (2.0_f32, 2.0_f32);
    agrees(
        tube_bank_max_velocity_ratio(TubeLayout::Aligned, st, sl)
            .unwrap()
            .value,
        tube_bank_max_velocity_ratio(TubeLayout::Aligned, f64::from(st), f64::from(sl))
            .unwrap()
            .value,
    );
    let (st, sl) = (1.5_f32, 0.9_f32);
    agrees(
        tube_bank_max_velocity_ratio(TubeLayout::Staggered, st, sl)
            .unwrap()
            .value,
        tube_bank_max_velocity_ratio(TubeLayout::Staggered, f64::from(st), f64::from(sl))
            .unwrap()
            .value,
    );
}
