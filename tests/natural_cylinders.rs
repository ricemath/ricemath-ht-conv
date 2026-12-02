//! Generated cylinder references, input errors, range flags, and physical properties.
use ricemath_ht_conv::natural_external::{
    churchill_chu_vertical_plate_nusselt, kuehn_goldstein_horizontal_cylinder_nusselt as kg,
    popiel_churchill_vertical_cylinder_nusselt as pc,
};
use ricemath_ht_conv::{Error, Float};

fn replay<T: Float>(text: &str) {
    let mut count = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 11, "{line}");
        let a = T::from_f64(f[1].parse().unwrap());
        let b = T::from_f64(f[2].parse().unwrap());
        let c = T::from_f64(f[3].parse().unwrap());
        let result = if f[0] == "popiel_churchill_vertical_cylinder_nusselt" {
            pc(a, b, c)
        } else {
            assert_eq!(f[0], "kuehn_goldstein_horizontal_cylinder_nusselt");
            kg(a, b)
        };
        if f[4] == "-" {
            let e = result.unwrap();
            let o: f64 = f[5].parse().unwrap();
            let bound =
                f[8].parse::<f64>().unwrap() * T::EPSILON.to_f64() * f[7].parse::<f64>().unwrap();
            assert!((e.value.to_f64() - o).abs() <= bound, "route O: {line}");
            let x: f64 = f[10].parse().unwrap();
            assert!((x - o).abs() <= 1e-12 * o.abs(), "oracle vs ht: {line}");
            let relative = if T::MANTISSA_DIGITS == 53 {
                1e-12
            } else {
                1e-5
            };
            assert!(
                (e.value.to_f64() - x).abs() <= relative * x.abs(),
                "route X: {line}"
            );
            assert_eq!(e.out_of_range, if f[9] == "-" { None } else { Some(f[9]) });
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == f[4]),
                "{line}"
            );
        }
        count += 1;
    }
    assert_eq!(count, 159);
}

#[test]
fn generated_rows_both_precisions() {
    replay::<f64>(include_str!("data/natural_cylinders.tsv"));
    replay::<f32>(include_str!("data/natural_cylinders_f32.tsv"));
}

#[test]
fn cylinder_properties_and_precision() {
    for pr in [0.01, 0.7, 7.0, 100.0] {
        let mut previous = 0.0;
        for ra in [1e-4, 1e-2, 1.0, 1e2, 1e4, 1e6, 1e9, 1e12] {
            let horizontal = kg(ra, pr).unwrap().value;
            assert!(horizontal > previous);
            previous = horizontal;
            let single = kg(f32::from_f64(ra), f32::from_f64(pr)).unwrap().value;
            assert!((f64::from(single) / horizontal - 1.0).abs() <= 1e-5);
            let mut vertical = churchill_chu_vertical_plate_nusselt(ra, pr).unwrap().value;
            for ratio in [0.1, 1.0, 10.0] {
                let e = pc(ra, pr, ratio).unwrap();
                assert!(e.value > vertical);
                vertical = e.value;
                let single = pc(f32::from_f64(ra), f32::from_f64(pr), f32::from_f64(ratio))
                    .unwrap()
                    .value;
                assert!((f64::from(single) / e.value - 1.0).abs() <= 1e-5);
            }
        }
    }
}

#[test]
fn large_rayleigh_f32_is_finite_positive() {
    let e = kg(1e12_f32, 0.7).unwrap();
    assert!(e.value.is_finite() && e.value > 0.0 && e.in_range());
}
