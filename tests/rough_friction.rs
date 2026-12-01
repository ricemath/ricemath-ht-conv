//! Independent replay of generated rough-tube reference data and physical properties.
use ricemath_ht_conv::internal_turbulent::{
    colebrook_friction_factor, gnielinski_nusselt, haaland_friction_factor,
    petukhov_friction_factor, swamee_jain_friction_factor,
};
use ricemath_ht_conv::{Error, Float};

fn replay<T: Float>(text: &str) {
    let mut count = 0;
    let mut x_counts = [0; 3];
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 15, "bad row: {line}");
        let (name, re, rr) = (fields[0], fields[2], fields[3]);
        let (error, oracle) = (fields[7], fields[8]);
        let (scale, k, range, x) = (fields[10], fields[11], fields[12], fields[13]);
        let number = |s: &str| s.parse::<f64>().unwrap();
        let re = T::from_f64(number(re));
        let rr = T::from_f64(number(rr));
        let (index, result) = match name {
            "colebrook_friction_factor" => (0, colebrook_friction_factor(re, rr)),
            "haaland_friction_factor" => (1, haaland_friction_factor(re, rr)),
            "swamee_jain_friction_factor" => (2, swamee_jain_friction_factor(re, rr)),
            _ => panic!("unknown function {name}"),
        };
        match error {
            "-" => {
                let estimate = result.unwrap();
                let oracle = T::from_f64(number(oracle));
                let scale = T::from_f64(number(scale));
                let bound = T::from_f64(number(k)) * T::EPSILON * scale;
                assert!(
                    (estimate.value - oracle).abs() <= bound,
                    "{line}: {estimate:?}"
                );
                assert_eq!(
                    estimate.out_of_range,
                    if range == "-" { None } else { Some(range) }
                );
                if x != "-" {
                    let x = T::from_f64(number(x));
                    assert!((estimate.value - x).abs() <= T::from_f64(1e-6) * scale + bound);
                    x_counts[index] += 1;
                }
            }
            "NoValue" => assert!(matches!(result, Err(Error::NoValue { .. })), "{line}"),
            name => assert!(
                matches!(result, Err(Error::InvalidInput { name: actual, .. }) if actual == name),
                "{line}"
            ),
        }
        count += 1;
    }
    assert!(count >= 147);
    assert!(x_counts.iter().all(|&count| count > 0), "missing route X");
}

#[test]
fn generated_rows_f64() {
    replay::<f64>(include_str!("data/rough_friction.tsv"));
}

#[test]
fn generated_rows_f32() {
    replay::<f32>(include_str!("data/rough_friction_f32.tsv"));
}

#[test]
fn smooth_limit_approximations_and_heat_transfer() {
    assert!(matches!(
        colebrook_friction_factor(1e5_f64, 4.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        haaland_friction_factor(6.9_f64, 0.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        swamee_jain_friction_factor(f64::MAX, 3.7),
        Err(Error::NoValue { .. })
    ));
    for re in [1e4_f64, 1e5, 1e6] {
        let smooth = colebrook_friction_factor(re, 0.0).unwrap().value;
        let petukhov = petukhov_friction_factor(re).unwrap().value;
        assert!((smooth / petukhov - 1.0).abs() < 0.05);
        let mut previous = 0.0;
        for rr in [0.0, 1e-6, 1e-4, 0.01, 0.05] {
            let fd = colebrook_friction_factor(re, rr).unwrap().value;
            let nu = gnielinski_nusselt(re, 7.0, fd).unwrap().value;
            assert!(nu > previous);
            previous = nu;
            for approx in [
                haaland_friction_factor(re, rr),
                swamee_jain_friction_factor(re, rr),
            ] {
                assert!((approx.unwrap().value / fd - 1.0).abs() < 0.03);
            }
        }
    }
}
