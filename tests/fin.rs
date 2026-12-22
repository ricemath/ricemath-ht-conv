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
