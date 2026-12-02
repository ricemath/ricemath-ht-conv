//! Independent oracle, range and property checks for three cylinder correlations.
use ricemath_ht_conv::cylinder_sphere::{
    fand_cylinder_nusselt, perkins_leppert_cylinder_nusselt, sanitjai_goldstein_cylinder_nusselt,
};
use ricemath_ht_conv::{Error, Estimate, Float};

fn evaluate<T: Float>(name: &str, a: [T; 3]) -> Result<Estimate<T>, Error> {
    match name {
        "fand_cylinder_nusselt" => fand_cylinder_nusselt(a[0], a[1]),
        "perkins_leppert_cylinder_nusselt" => perkins_leppert_cylinder_nusselt(a[0], a[1], a[2]),
        "sanitjai_goldstein_cylinder_nusselt" => sanitjai_goldstein_cylinder_nusselt(a[0], a[1]),
        _ => Err(Error::InvalidInput {
            name: "function",
            reason: "unknown fixture function",
        }),
    }
}

fn replay<T: Float>(data: &str) {
    let mut count = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let r: Vec<_> = line.split('\t').collect();
        let number = |i: usize| r[i].parse::<f64>().unwrap();
        let a = [
            T::from_f64(number(1)),
            T::from_f64(number(2)),
            T::from_f64(number(3)),
        ];
        let got = evaluate(r[0], a);
        if r[7] != "-" {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == r[7]),
                "{line}"
            );
            continue;
        }
        let estimate = got.unwrap();
        let y = estimate.value.to_f64();
        let o = number(4);
        assert!(
            (y - o).abs() <= number(6) * T::EPSILON.to_f64() * o.abs(),
            "{line}: {y}"
        );
        assert_eq!(
            estimate.out_of_range,
            (r[8] != "-").then_some(r[8]),
            "{line}"
        );
        if T::MANTISSA_DIGITS == 53 {
            let x = number(5);
            assert!((y - x).abs() <= 1e-12 * x.abs(), "{line}: {y}");
        }
        count += 1;
    }
    assert!(count >= 100);
}

#[test]
fn generated_f64_matches_mpmath_ht_and_ranges() {
    replay::<f64>(include_str!("data/cylinder_more.tsv"));
}

#[test]
fn generated_f32_matches_mpmath_and_ranges() {
    replay::<f32>(include_str!("data/cylinder_more_f32.tsv"));
}

#[test]
fn rising_reynolds_and_float_agreement() {
    for name in [
        "fand_cylinder_nusselt",
        "perkins_leppert_cylinder_nusselt",
        "sanitjai_goldstein_cylinder_nusselt",
    ] {
        for pr in [0.7_f32, 7.0, 100.0] {
            let mut previous = 0.0;
            for re in [0.1_f32, 1.0, 10.0, 100.0, 1000.0, 1e4, 1e5, 1e6] {
                let a = [re, pr, 1.5];
                let y = evaluate(name, a.map(f64::from)).unwrap().value;
                assert!(y > previous);
                previous = y;
                let small = f64::from(evaluate(name, a).unwrap().value);
                assert!((small - y).abs() <= 1e-5 * y, "{name} {a:?}");
            }
        }
    }
}

#[test]
fn sanitjai_extrapolation_is_finite_without_overflow() {
    for estimate in [
        sanitjai_goldstein_cylinder_nusselt(1e5_f64, 0.7).unwrap(),
        sanitjai_goldstein_cylinder_nusselt(1e5_f32, 0.7)
            .map(|v| Estimate {
                value: f64::from(v.value),
                out_of_range: v.out_of_range,
            })
            .unwrap(),
    ] {
        assert!(estimate.value.is_finite() && estimate.value > 0.0);
        assert_eq!(estimate.out_of_range, Some("re"));
    }
}
