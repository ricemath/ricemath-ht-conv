//! Tests for the VDI mean Nusselt number of laminar tube entry flow.

use ricemath_ht_conv::Error;
use ricemath_ht_conv::internal_laminar::vdi_laminar_mean_nusselt_t;

const F64_DATA: &str = include_str!("data/laminar_entry_mean.tsv");
const F32_DATA: &str = include_str!("data/laminar_entry_mean_f32.tsv");

fn rows(data: &str) -> Vec<Vec<&str>> {
    data.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        .map(|l| l.split('\t').collect())
        .collect()
}

#[test]
fn f64_rows_match_oracle() {
    let mut n = 0;
    for r in rows(F64_DATA) {
        let (re, pr, dl): (f64, f64, f64) = (
            r[1].parse().unwrap(),
            r[2].parse().unwrap(),
            r[3].parse().unwrap(),
        );
        let got = vdi_laminar_mean_nusselt_t(re, pr, dl);
        if r[9] == "InvalidInput" {
            assert!(matches!(got, Err(Error::InvalidInput { .. })), "{r:?}");
        } else {
            let o: f64 = r[4].parse().unwrap();
            let k: f64 = r[8].parse().unwrap();
            let y = got.unwrap().value;
            assert!((y - o).abs() <= k * f64::EPSILON * o.abs(), "{r:?} got {y}");
            n += 1;
        }
    }
    assert!(n > 100);
}

#[test]
fn f32_rows_match_oracle() {
    for r in rows(F32_DATA) {
        let (re, pr, dl): (f32, f32, f32) = (
            r[1].parse().unwrap(),
            r[2].parse().unwrap(),
            r[3].parse().unwrap(),
        );
        let got = vdi_laminar_mean_nusselt_t(re, pr, dl);
        if r[9] == "InvalidInput" {
            assert!(matches!(got, Err(Error::InvalidInput { .. })), "{r:?}");
        } else {
            let o: f64 = r[4].parse().unwrap();
            let k: f64 = r[8].parse().unwrap();
            let y = f64::from(got.unwrap().value);
            assert!(
                (y - o).abs() <= k * f64::from(f32::EPSILON) * o.abs(),
                "{r:?} got {y}"
            );
        }
    }
}

#[test]
fn worked_value_and_flags() {
    let nu = vdi_laminar_mean_nusselt_t(1000.0_f64, 7.0, 1.0 / 14.0).unwrap();
    assert!((nu.value - 14.579).abs() < 1e-3);
    assert!(nu.in_range());
    assert!(
        !vdi_laminar_mean_nusselt_t(3000.0_f64, 7.0, 0.01)
            .unwrap()
            .in_range()
    );
    assert!(
        !vdi_laminar_mean_nusselt_t(1000.0_f64, 2000.0, 0.01)
            .unwrap()
            .in_range()
    );
}

#[test]
fn long_tube_limit_is_above_fully_developed_and_falls() {
    let mut prev = f64::INFINITY;
    for dl in [0.5, 0.1, 1e-2, 1e-3, 1e-4, 1e-6, 1e-9, 1e-14] {
        let v = vdi_laminar_mean_nusselt_t(1000.0_f64, 7.0, dl)
            .unwrap()
            .value;
        assert!(v > 3.66 && v < prev, "dl {dl} v {v}");
        prev = v;
    }
    assert!((prev - 3.66).abs() < 1e-3);
}
