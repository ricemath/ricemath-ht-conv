//! Replay of generated heat-flux flat-plate data and physical properties.
use ricemath_ht_conv::flat_plate::{
    churchill_ozoe_heat_flux_local_nusselt, flat_plate_laminar_heat_flux_local_nusselt,
    flat_plate_laminar_local_nusselt, flat_plate_turbulent_heat_flux_local_nusselt,
    unheated_start_laminar_factor, unheated_start_turbulent_factor,
};
use ricemath_ht_conv::{Error, Float};

fn replay<T: Float>(text: &str) {
    let mut count = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10, "bad row: {line}");
        let a = T::from_f64(f[1].parse().unwrap());
        let b = if f[2] == "-" {
            T::ONE
        } else {
            T::from_f64(f[2].parse().unwrap())
        };
        let is_factor = f[2] == "-";
        let (value, range, result): (Option<T>, Option<&str>, Result<(), Error>) = match f[0] {
            "unheated_start_laminar_factor" | "unheated_start_turbulent_factor" => {
                let r = if f[0] == "unheated_start_laminar_factor" {
                    unheated_start_laminar_factor(a)
                } else {
                    unheated_start_turbulent_factor(a)
                };
                (r.ok(), None, r.map(|_| ()))
            }
            name => {
                let r = match name {
                    "flat_plate_laminar_heat_flux_local_nusselt" => {
                        flat_plate_laminar_heat_flux_local_nusselt(a, b)
                    }
                    "flat_plate_turbulent_heat_flux_local_nusselt" => {
                        flat_plate_turbulent_heat_flux_local_nusselt(a, b)
                    }
                    "churchill_ozoe_heat_flux_local_nusselt" => {
                        churchill_ozoe_heat_flux_local_nusselt(a, b)
                    }
                    _ => panic!("unknown function {name}"),
                };
                match r {
                    Ok(e) => (Some(e.value), e.out_of_range, Ok(())),
                    Err(e) => (None, None, Err(e)),
                }
            }
        };
        if f[3] == "-" {
            result.unwrap();
            let bound = T::from_f64(f[7].parse().unwrap())
                * T::EPSILON
                * T::from_f64(f[6].parse().unwrap());
            assert!(
                (value.unwrap() - T::from_f64(f[4].parse().unwrap())).abs() <= bound,
                "{line}"
            );
            assert!(
                (value.unwrap() - T::from_f64(f[9].parse().unwrap())).abs() <= bound,
                "route X: {line}"
            );
            if !is_factor {
                assert_eq!(range, if f[8] == "-" { None } else { Some(f[8]) }, "{line}");
            }
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == f[3]),
                "{line}"
            );
        }
        count += 1;
    }
    assert!(count >= 150);
}

#[test]
fn generated_rows_both_precisions() {
    assert_eq!(
        flat_plate_laminar_heat_flux_local_nusselt(5e5_f64, 0.7)
            .unwrap()
            .out_of_range,
        Some("re")
    );
    assert_eq!(
        flat_plate_laminar_heat_flux_local_nusselt(5e5_f32, 0.7)
            .unwrap()
            .out_of_range,
        Some("re")
    );
    replay::<f64>(include_str!("data/heat_flux_plate.tsv"));
    replay::<f32>(include_str!("data/heat_flux_plate_f32.tsv"));

    let eps = f64::EPSILON;
    for re in [1e3_f64, 1e5] {
        for pr in [0.7_f64, 7.0, 100.0] {
            let q = flat_plate_laminar_heat_flux_local_nusselt(re, pr)
                .unwrap()
                .value;
            let t = flat_plate_laminar_local_nusselt(re, pr).unwrap().value;
            assert!((q / t - 0.453 / 0.332).abs() <= 8.0 * eps * (0.453 / 0.332));
        }
        for pr in [1.0_f64, 3.0, 10.0, 30.0, 100.0] {
            let co = churchill_ozoe_heat_flux_local_nusselt(re, pr)
                .unwrap()
                .value;
            let q = flat_plate_laminar_heat_flux_local_nusselt(re, pr)
                .unwrap()
                .value;
            assert!((co / q - 1.0).abs() < 0.025, "re {re} pr {pr}");
        }
    }
    assert_eq!(unheated_start_laminar_factor(0.0_f64), Ok(1.0));
    assert_eq!(unheated_start_turbulent_factor(0.0_f64), Ok(1.0));
    let (mut a, mut b) = (1.0, 1.0);
    for r in [1e-6_f64, 0.1, 0.5, 0.9, 0.999] {
        let (x, y) = (
            unheated_start_laminar_factor(r).unwrap(),
            unheated_start_turbulent_factor(r).unwrap(),
        );
        assert!(x > a && y > b);
        (a, b) = (x, y);
    }
}
