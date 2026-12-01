//! Tests of the Seban-Shimazaki, Skupinski and Lyon liquid-metal correlations: the rows of
//! `tests/data/liquid_metal.tsv` (f64) and `liquid_metal_f32.tsv` (f32), and route P.

use ricemath_ht_conv::internal_classic::{
    lyon_nusselt, seban_shimazaki_nusselt, skupinski_nusselt,
};
use ricemath_ht_conv::{Error, Estimate, Float};

const F64_ROWS: &str = include_str!("data/liquid_metal.tsv");
const F32_ROWS: &str = include_str!("data/liquid_metal_f32.tsv");
const FACTOR: f64 = 16.0;

fn call<T: Float>(name: &str, pe: T) -> Result<Estimate<T>, Error> {
    match name {
        "seban_shimazaki_nusselt" => seban_shimazaki_nusselt(pe),
        "skupinski_nusselt" => skupinski_nusselt(pe),
        "lyon_nusselt" => lyon_nusselt(pe),
        _ => panic!("unknown function {name}"),
    }
}

/// Replays every row of a file: the bound, the range flag or the error name.
fn replay<T: Float + Into<f64>>(text: &str, eps: f64) -> usize {
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 6, "row: {line}");
        let a: f64 = f[2].parse().expect("a1");
        let pe = T::from_f64(a);
        if f[5] == "-" {
            let e = call(f[0], pe).expect("a value row");
            let v: f64 = e.value.into();
            let o: f64 = f[3].parse().expect("o");
            assert!(
                (v - o).abs() <= FACTOR * eps * o.abs(),
                "{} pe={a} value={v} oracle={o}",
                f[0]
            );
            let want = if f[4] == "in" { None } else { Some(f[4]) };
            assert_eq!(e.out_of_range, want, "{} pe={a}", f[0]);
        } else {
            match call(f[0], pe) {
                Err(Error::InvalidInput { name, .. }) => assert_eq!(name, "pe", "{line}"),
                other => panic!("{line}: got {other:?}"),
            }
        }
        rows += 1;
    }
    rows
}

#[test]
fn rows_f64() {
    assert_eq!(replay::<f64>(F64_ROWS, f64::EPSILON), 48);
}

#[test]
fn rows_f32() {
    assert_eq!(replay::<f32>(F32_ROWS, f64::from(f32::EPSILON)), 48);
}

/// Route P: at `pe = 0` the three correlations give their constants exactly.
#[test]
fn zero_gives_the_constants() {
    assert_eq!(seban_shimazaki_nusselt(0.0_f64).unwrap().value, 5.0);
    assert_eq!(skupinski_nusselt(0.0_f64).unwrap().value, 4.82);
    assert_eq!(lyon_nusselt(0.0_f64).unwrap().value, 7.0);
    assert_eq!(seban_shimazaki_nusselt(0.0_f32).unwrap().value, 5.0);
    assert_eq!(skupinski_nusselt(0.0_f32).unwrap().value, 4.82);
    assert_eq!(lyon_nusselt(0.0_f32).unwrap().value, 7.0);
}

/// Route P: Lyon (constant heat flux) is above Skupinski across the validity range.
#[test]
fn lyon_is_above_skupinski_in_range() {
    for pe in [100.0_f64, 1e3, 5e3, 1e4] {
        let lyon = lyon_nusselt(pe).unwrap().value;
        let skup = skupinski_nusselt(pe).unwrap().value;
        assert!(lyon > skup, "pe={pe} lyon={lyon} skupinski={skup}");
    }
}

/// Route P: the f32 values agree with the f64 values to 1e-5 relative.
#[test]
fn f32_agrees_with_f64() {
    for pe in [100.0_f64, 1e3, 9999.5] {
        let p = <f32 as Float>::from_f64(pe);
        let pair = [
            (
                seban_shimazaki_nusselt(p).unwrap().value,
                seban_shimazaki_nusselt(pe).unwrap().value,
            ),
            (
                skupinski_nusselt(p).unwrap().value,
                skupinski_nusselt(pe).unwrap().value,
            ),
            (
                lyon_nusselt(p).unwrap().value,
                lyon_nusselt(pe).unwrap().value,
            ),
        ];
        for (a, b) in pair {
            let rel = (f64::from(a) - b).abs() / b;
            assert!(rel <= 1e-5, "pe={pe} f32={a} f64={b}");
        }
    }
}
