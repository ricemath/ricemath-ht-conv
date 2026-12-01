//! Tests for mixed convection and Richardson number.
use ricemath_ht_conv::Error;
use ricemath_ht_conv::natural_external::{mixed_convection_nusselt, richardson_number};

#[test]
fn mixed_convection_limits_and_ranges() {
    assert_eq!(
        mixed_convection_nusselt(4.0_f64, 0.0, 3.0, true)
            .unwrap()
            .value,
        4.0
    );
    assert_eq!(
        mixed_convection_nusselt(0.0_f64, 5.0, 3.5, true)
            .unwrap()
            .value,
        5.0
    );
    let a = mixed_convection_nusselt(4.0_f64, 2.0, 3.0, true).unwrap();
    assert!(a.value >= 4.0 && a.value >= 2.0);
    assert_eq!(
        mixed_convection_nusselt(4.0_f64, 4.0, 3.0, false),
        Err(Error::NoValue {
            reason: "opposing mixed convection has no positive Nusselt number"
        })
    );
    assert_eq!(
        richardson_number(0.01_f64, 1.0).unwrap().out_of_range,
        Some("ri")
    );
    assert!(richardson_number(1.0_f64, 1.0).unwrap().in_range());
}

#[test]
fn mixed_convection_fixture_values() {
    for row in include_str!("data/mixed_convection.tsv")
        .lines()
        .filter(|l| {
            !l.starts_with('#')
                && !l.starts_with("function")
                && l.starts_with("mixed_convection_nusselt")
        })
    {
        let fields: Vec<_> = row.split('\t').collect();
        let forced: f64 = fields[2].parse().unwrap();
        let natural: f64 = fields[3].parse().unwrap();
        let exponent: f64 = fields[4].parse().unwrap();
        let assisting = fields[1] == "assisting";
        match mixed_convection_nusselt(forced, natural, exponent, assisting) {
            Ok(got) if fields[5] == "-" => {
                let expected: f64 = fields[6].parse().unwrap();
                let bound: f64 = fields[7].parse().unwrap();
                assert!(
                    (got.value - expected).abs() <= bound,
                    "{row} got={} diff={}",
                    got.value,
                    (got.value - expected).abs()
                );
                assert_eq!(
                    got.out_of_range.map_or("-", |_| "exponent"),
                    fields[8],
                    "{row}"
                );
            }
            Err(Error::NoValue { .. }) if fields[5] == "no_value" => {}
            other => panic!("unexpected result for {row}: {other:?}"),
        }
    }
}

#[test]
fn f32_fixture_values() {
    for row in include_str!("data/mixed_convection_f32.tsv")
        .lines()
        .filter(|l| {
            !l.starts_with('#')
                && !l.starts_with("function")
                && l.starts_with("mixed_convection_nusselt")
        })
    {
        let fields: Vec<_> = row.split('\t').collect();
        let forced: f32 = fields[2].parse().unwrap();
        let natural: f32 = fields[3].parse().unwrap();
        let exponent: f32 = fields[4].parse().unwrap();
        let result = mixed_convection_nusselt(forced, natural, exponent, fields[1] == "assisting");
        if fields[5] == "no_value" {
            assert!(matches!(result, Err(Error::NoValue { .. })), "{row}");
        } else {
            let got = result.unwrap();
            let expected: f32 = fields[6].parse().unwrap();
            let bound: f32 = fields[7].parse().unwrap();
            assert!(
                (got.value - expected).abs() <= bound,
                "{row} got={} diff={}",
                got.value,
                (got.value - expected).abs()
            );
        }
    }
}
