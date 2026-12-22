//! Fin references, domain boundaries, and physical limits.
use ricemath_ht_conv::fin::{
    corrected_fin_length, overall_surface_efficiency, pin_fin_efficiency_adiabatic_tip,
    pin_fin_efficiency_convective_tip, straight_fin_efficiency_adiabatic_tip,
    straight_fin_efficiency_convective_tip,
};
use ricemath_ht_conv::{Error, Float};

fn call<T: Float>(name: &str, a: T, b: T, c: T) -> Result<ricemath_ht_conv::Estimate<T>, Error> {
    match name {
        "straight_fin_efficiency_adiabatic_tip" => straight_fin_efficiency_adiabatic_tip(a),
        "straight_fin_efficiency_convective_tip" => straight_fin_efficiency_convective_tip(a, b),
        "pin_fin_efficiency_adiabatic_tip" => pin_fin_efficiency_adiabatic_tip(a),
        "pin_fin_efficiency_convective_tip" => pin_fin_efficiency_convective_tip(a, b),
        "annular_fin_efficiency_adiabatic_tip" => {
            ricemath_ht_conv::fin::annular_fin_efficiency_adiabatic_tip(a, b)
        }
        "annular_fin_efficiency_convective_tip" => {
            ricemath_ht_conv::fin::annular_fin_efficiency_convective_tip(a, b, c)
        }
        "corrected_fin_length" => corrected_fin_length(a, b),
        "overall_surface_efficiency" => overall_surface_efficiency(a, b, c),
        _ => panic!("unknown fin function: {name}"),
    }
}

fn replay<T: Float>() {
    let mut rows = 0;
    for line in include_str!("data/fin.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let mut fields = line.split('\t');
        let name = fields.next().unwrap();
        let mut number = || T::from_f64(fields.next().unwrap().parse::<f64>().unwrap());
        let (a, b, c) = (number(), number(), number());
        let expected = number();
        let tolerance = number();
        let actual = call(name, a, b, c).unwrap();
        assert!(actual.in_range());
        assert!(
            (actual.value - expected).abs() <= tolerance * T::EPSILON * expected.abs(),
            "{line}: {actual:?}"
        );
        rows += 1;
    }
    assert!(rows >= 80);
}

#[test]
fn generated_references_both_precisions() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn zero_length_limits_and_tip_area() {
    for ml in [0.0, 1e-200, 1e-10, 0.1, 1.0, 100.0, 1e200, f64::MAX] {
        let straight = straight_fin_efficiency_adiabatic_tip(ml).unwrap().value;
        assert_eq!(
            straight,
            pin_fin_efficiency_adiabatic_tip(ml).unwrap().value
        );
        assert!(straight > 0.0 && straight <= 1.0);
        assert_eq!(
            straight,
            straight_fin_efficiency_convective_tip(ml, 0.0)
                .unwrap()
                .value
        );
        for beta in [1e-200, 0.1, 1.0, 100.0, f64::MAX] {
            let tip = straight_fin_efficiency_convective_tip(ml, beta)
                .unwrap()
                .value;
            assert_eq!(
                tip,
                pin_fin_efficiency_convective_tip(ml, beta).unwrap().value
            );
            assert!(tip > 0.0 && tip <= 1.0);
        }
    }
    assert_eq!(
        straight_fin_efficiency_convective_tip(0.0_f64, 5.0)
            .unwrap()
            .value,
        1.0
    );
    assert_eq!(
        straight_fin_efficiency_adiabatic_tip(0.0_f32)
            .unwrap()
            .value,
        1.0
    );
    assert_eq!(
        overall_surface_efficiency(0.0_f64, 1.0, 1.0).unwrap().value,
        0.0
    );
    assert_eq!(
        overall_surface_efficiency(0.2_f64, 0.0, 1.0).unwrap().value,
        1.0
    );
    assert_eq!(
        overall_surface_efficiency(1.0_f64, 1.0, 1.0).unwrap().value,
        1.0
    );
}

#[test]
fn invalid_inputs_in_argument_order() {
    for bad in [-1.0_f64, f64::NAN, f64::INFINITY] {
        for name in [
            "straight_fin_efficiency_adiabatic_tip",
            "pin_fin_efficiency_adiabatic_tip",
            "straight_fin_efficiency_convective_tip",
            "pin_fin_efficiency_convective_tip",
        ] {
            assert!(matches!(
                call(name, bad, 0.5, 0.0),
                Err(Error::InvalidInput { name: "ml", .. })
            ));
        }
        for f in [
            straight_fin_efficiency_convective_tip,
            pin_fin_efficiency_convective_tip,
        ] {
            assert!(matches!(
                f(1.0, bad),
                Err(Error::InvalidInput {
                    name: "tip_parameter",
                    ..
                })
            ));
        }
    }
}

#[test]
fn invalid_helper_arguments() {
    for bad in [-1.0_f64, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            corrected_fin_length(bad, 0.5),
            Err(Error::InvalidInput { name: "length", .. })
        ));
        assert!(matches!(
            corrected_fin_length(1.0, bad),
            Err(Error::InvalidInput {
                name: "area_over_perimeter",
                ..
            })
        ));
        assert!(matches!(
            overall_surface_efficiency(bad, 1.0, 2.0),
            Err(Error::InvalidInput {
                name: "fin_efficiency",
                ..
            })
        ));
        assert!(matches!(
            overall_surface_efficiency(0.5, bad, 2.0),
            Err(Error::InvalidInput {
                name: "fin_area",
                ..
            })
        ));
        assert!(matches!(
            overall_surface_efficiency(0.5, 1.0, bad),
            Err(Error::InvalidInput {
                name: "total_area",
                ..
            })
        ));
    }
    assert!(matches!(
        overall_surface_efficiency(1.1_f64, 1.0, 2.0),
        Err(Error::InvalidInput {
            name: "fin_efficiency",
            ..
        })
    ));
    assert!(matches!(
        overall_surface_efficiency(0.5_f64, 3.0, 2.0),
        Err(Error::InvalidInput {
            name: "fin_area",
            ..
        })
    ));
    assert!(matches!(
        overall_surface_efficiency(0.5_f64, 0.0, 0.0),
        Err(Error::InvalidInput {
            name: "total_area",
            ..
        })
    ));
    assert!(matches!(
        corrected_fin_length(f64::MAX, f64::MAX),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn efficiency_decreases_with_length_and_surface_loss() {
    assert_eq!(
        overall_surface_efficiency(1e-200_f64, 1.0, 1.0)
            .unwrap()
            .value,
        1e-200
    );
    assert_eq!(corrected_fin_length(0.0_f64, 0.0).unwrap().value, 0.0);
    let mut previous = 1.0;
    for ml in [0.01_f64, 0.1, 1.0, 10.0, 100.0] {
        let value = straight_fin_efficiency_adiabatic_tip(ml).unwrap().value;
        assert!(value < previous);
        previous = value;
    }
    let mut previous = 1.0;
    for area in [0.0_f64, 0.1, 0.5, 1.0] {
        let value = overall_surface_efficiency(0.4, area, 1.0).unwrap().value;
        assert!(value <= previous);
        previous = value;
    }
}

#[test]
fn annular_references_and_limits() {
    use ricemath_ht_conv::fin::{
        annular_fin_efficiency_adiabatic_tip, annular_fin_efficiency_convective_tip,
    };
    let mut rows = 0;
    for line in include_str!("data/annular_fin.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let mut f = line.split('\t');
        let xi: f64 = f.next().unwrap().parse().unwrap();
        let xo: f64 = f.next().unwrap().parse().unwrap();
        let b: f64 = f.next().unwrap().parse().unwrap();
        let expected: f64 = f.next().unwrap().parse().unwrap();
        let actual = annular_fin_efficiency_convective_tip(xi, xo, b)
            .unwrap()
            .value;
        assert!((actual / expected - 1.0).abs() < 2e-11, "{line}: {actual}");
        let actual = annular_fin_efficiency_convective_tip(
            f32::from_f64(xi),
            f32::from_f64(xo),
            f32::from_f64(b),
        )
        .unwrap()
        .value;
        assert!(
            (f64::from(actual) / expected - 1.0).abs() < 4e-6,
            "{line}: {actual}"
        );
        if b == 0.0 {
            assert_eq!(
                annular_fin_efficiency_adiabatic_tip(xi, xo).unwrap().value,
                annular_fin_efficiency_convective_tip(xi, xo, b)
                    .unwrap()
                    .value
            );
        }
        rows += 1;
    }
    assert!(rows >= 30);
    for x in [0.001_f64, 1.0, 32.0, 1e6] {
        for b in [0.0, 0.5, 16.0] {
            assert_eq!(
                annular_fin_efficiency_convective_tip(x, x, b)
                    .unwrap()
                    .value,
                1.0
            );
        }
        let next = f64::from_bits(x.to_bits() + 1);
        let eta = annular_fin_efficiency_adiabatic_tip(x, next).unwrap().value;
        assert!((eta - 1.0).abs() < 2e-12);
    }
}

#[test]
fn annular_invalid_inputs() {
    use ricemath_ht_conv::fin::{
        annular_fin_efficiency_adiabatic_tip as ad, annular_fin_efficiency_convective_tip as cv,
    };
    for bad in [0.0_f64, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            ad(bad, 2.0),
            Err(Error::InvalidInput {
                name: "inner_mr",
                ..
            })
        ));
        assert!(matches!(
            cv(bad, 2.0, 0.5),
            Err(Error::InvalidInput {
                name: "inner_mr",
                ..
            })
        ));
    }
    for bad in [0.0_f64, 0.5, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            ad(1.0, bad),
            Err(Error::InvalidInput {
                name: "outer_mr",
                ..
            })
        ));
        assert!(matches!(
            cv(1.0, bad, 0.5),
            Err(Error::InvalidInput {
                name: "outer_mr",
                ..
            })
        ));
    }
    for bad in [-1.0_f64, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            cv(1.0, 2.0, bad),
            Err(Error::InvalidInput {
                name: "tip_parameter",
                ..
            })
        ));
    }
}
