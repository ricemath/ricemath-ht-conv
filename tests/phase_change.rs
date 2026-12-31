//! Phase-change references, scaling laws, the inverse, flags and invalid inputs.
use ricemath_ht_conv::phase_change::{
    Saturation, condensate_flow_per_width, film_reynolds_number, inclined_plate_gravity,
    nusselt_film_condensation_plate, nusselt_film_local_coefficient, nusselt_film_thickness,
    rohsenow_excess_temperature, rohsenow_heat_flux, zuber_critical_heat_flux,
    zuber_large_plate_constant,
};
use ricemath_ht_conv::{Error, Estimate, Float};

type Out<T> = Result<Estimate<T>, Error>;

fn fluid<T: Float>(v: &[T]) -> Saturation<T> {
    Saturation {
        liquid_density: v[0],
        vapour_density: v[1],
        liquid_viscosity: v[2],
        liquid_conductivity: v[3],
        liquid_heat_capacity: v[4],
        latent_heat: v[5],
        surface_tension: v[6],
    }
}

fn call<T: Float>(name: &str, v: &[T]) -> Out<T> {
    let f = fluid(v);
    let g = v[7];
    let (a, b, c) = (v[8], v[9], v[10]);
    match name {
        "rohsenow_heat_flux" => rohsenow_heat_flux(&f, g, a, b, c),
        "rohsenow_excess_temperature" => rohsenow_excess_temperature(&f, g, a, b, c),
        "zuber_critical_heat_flux" => zuber_critical_heat_flux(&f, g, a),
        "zuber_large_plate_constant" => Ok(Estimate {
            value: zuber_large_plate_constant(),
            out_of_range: None,
        }),
        "nusselt_film_thickness" => nusselt_film_thickness(&f, g, a, b),
        "nusselt_film_local_coefficient" => nusselt_film_local_coefficient(&f, g, a, b),
        "nusselt_film_condensation_plate" => nusselt_film_condensation_plate(&f, g, a, b),
        "condensate_flow_per_width" => condensate_flow_per_width(a, b, c, f.latent_heat),
        "film_reynolds_number" => film_reynolds_number(a, f.liquid_viscosity),
        "inclined_plate_gravity" => inclined_plate_gravity(g, a),
        _ => panic!("unknown function: {name}"),
    }
}

fn replay<T: Float>() {
    let mut rows = 0;
    for line in include_str!("data/phase_change/phase_change.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let mut fields = line.split('\t');
        let name = fields.next().unwrap();
        let v: Vec<T> = fields
            .by_ref()
            .take(11)
            .map(|s| T::from_f64(s.parse::<f64>().unwrap()))
            .collect();
        let expected = T::from_f64(fields.next().unwrap().parse::<f64>().unwrap());
        let k = T::from_f64(fields.next().unwrap().parse::<f64>().unwrap());
        // `film_reynolds_number` and the plate function may carry the wave flag.
        let actual = call(name, &v).unwrap();
        let tolerance = k * T::EPSILON * expected.abs();
        assert!(
            (actual.value - expected).abs() <= tolerance,
            "{line}: {actual:?}"
        );
        rows += 1;
    }
    assert!(rows >= 90);
}

#[test]
fn generated_references_both_precisions() {
    replay::<f64>();
    replay::<f32>();
}

const WATER: [f64; 7] = [
    960.0,
    0.5,
    0.000_244_140_625,
    0.625,
    4224.0,
    2_257_000.0,
    0.0625,
];

fn water() -> Saturation<f64> {
    fluid(&WATER)
}

#[test]
fn rohsenow_scales_with_cube_of_excess_temperature() {
    let a = rohsenow_heat_flux(&water(), 9.75, 0.015_625, 1.0, 2.0)
        .unwrap()
        .value;
    let b = rohsenow_heat_flux(&water(), 9.75, 0.015_625, 1.0, 4.0)
        .unwrap()
        .value;
    assert!((b / a - 8.0).abs() < 1e-12);
    // Doubling Csf divides q by 8.
    let c = rohsenow_heat_flux(&water(), 9.75, 0.031_25, 1.0, 2.0)
        .unwrap()
        .value;
    assert!((a / c - 8.0).abs() < 1e-12);
}

#[test]
fn rohsenow_inverse_round_trip() {
    for dt in [0.25, 3.0, 17.5] {
        let q = rohsenow_heat_flux(&water(), 9.75, 0.015_625, 1.7, dt)
            .unwrap()
            .value;
        let back = rohsenow_excess_temperature(&water(), 9.75, 0.015_625, 1.7, q).unwrap();
        assert!((back.value / dt - 1.0).abs() < 1e-13);
    }
}

#[test]
fn zuber_scaling_and_constant() {
    let base = zuber_critical_heat_flux(&water(), 9.75, 0.125)
        .unwrap()
        .value;
    let double = zuber_critical_heat_flux(&water(), 9.75, 0.25)
        .unwrap()
        .value;
    assert!((double / base - 2.0).abs() < 1e-14);
    // q scales with g^(1/4): 16 times the gravity doubles q.
    let g16 = zuber_critical_heat_flux(&water(), 156.0, 0.125)
        .unwrap()
        .value;
    assert!((g16 / base - 2.0).abs() < 1e-13);
    assert!((zuber_large_plate_constant::<f64>() - 0.1309).abs() < 1e-4);
}

#[test]
fn film_scaling_and_mean_is_four_thirds_of_end_value() {
    let f = water();
    let h = nusselt_film_condensation_plate(&f, 9.75, 1.0, 4.0)
        .unwrap()
        .value;
    let end = nusselt_film_local_coefficient(&f, 9.75, 1.0, 4.0)
        .unwrap()
        .value;
    assert!((h / end - 4.0 / 3.0).abs() < 1e-13);
    // h ~ L^(-1/4) dT^(-1/4) g^(1/4): 16 times the length gives half h.
    let h16 = nusselt_film_condensation_plate(&f, 9.75, 16.0, 4.0)
        .unwrap()
        .value;
    assert!((h / h16 - 2.0).abs() < 1e-13);
    // Thickness grows as x^(1/4) and kl/thickness is the local coefficient.
    let d1 = nusselt_film_thickness(&f, 9.75, 1.0, 4.0).unwrap().value;
    let d16 = nusselt_film_thickness(&f, 9.75, 16.0, 4.0).unwrap().value;
    assert!((d16 / d1 - 2.0).abs() < 1e-13);
    assert!((end * d1 / 0.625 - 1.0).abs() < 1e-13);
}

#[test]
fn wave_flag_above_reynolds_30() {
    let f = water();
    let short = nusselt_film_condensation_plate(&f, 9.75, 0.0625, 1.0).unwrap();
    assert!(short.in_range());
    let long = nusselt_film_condensation_plate(&f, 9.75, 8.0, 64.0).unwrap();
    assert_eq!(long.out_of_range, Some("film_reynolds_number"));
    let re = film_reynolds_number(0.001, 0.000_244_140_625).unwrap();
    assert!(re.in_range() && (re.value - 16.384).abs() < 1e-12);
    let re = film_reynolds_number(0.01, 0.000_244_140_625).unwrap();
    assert_eq!(re.out_of_range, Some("film_reynolds_number"));
    // Flow per width and Reynolds number agree with the plate function.
    let flow = condensate_flow_per_width(long.value, 64.0, 8.0, 2_257_000.0).unwrap();
    let re = film_reynolds_number(flow.value, 0.000_244_140_625).unwrap();
    assert!(re.value > 30.0);
}

#[test]
fn inclined_gravity() {
    let g = inclined_plate_gravity(9.75_f64, 1.0).unwrap().value;
    assert!((g - 9.75 * 1.0_f64.cos()).abs() < 1e-14);
    let negative = inclined_plate_gravity(9.75_f64, -0.5).unwrap();
    assert_eq!(negative.value.to_bits(), (9.75 * libm::cos(-0.5)).to_bits());
    for bad in [-2.0, core::f64::consts::FRAC_PI_2, 2.0, f64::NAN] {
        assert!(matches!(
            inclined_plate_gravity(9.75_f64, bad),
            Err(Error::InvalidInput { name: "angle", .. })
        ));
    }
}

fn is_invalid<T: Float>(r: Out<T>, expected: &str) {
    assert!(
        matches!(r, Err(Error::InvalidInput { name, .. }) if name == expected),
        "expected invalid {expected}"
    );
}

#[test]
fn invalid_inputs_name_the_argument() {
    let w = water();
    let mut v = WATER.to_vec();
    v.extend([9.75, 0.015_625, 1.0, 4.0]);
    // Densities: liquid not above vapour.
    for (rl, rv) in [(0.5, 0.5), (0.4, 0.5)] {
        let bad = Saturation {
            liquid_density: rl,
            vapour_density: rv,
            ..w
        };
        is_invalid(
            rohsenow_heat_flux(&bad, 9.75, 0.015_625, 1.0, 4.0),
            "liquid_density",
        );
        is_invalid(
            zuber_critical_heat_flux(&bad, 9.75, 0.125),
            "liquid_density",
        );
        is_invalid(
            nusselt_film_condensation_plate(&bad, 9.75, 1.0, 4.0),
            "liquid_density",
        );
    }
    let nan = f64::NAN;
    is_invalid(rohsenow_heat_flux(&w, 0.0, 0.015_625, 1.0, 4.0), "g");
    is_invalid(rohsenow_heat_flux(&w, 9.75, -1.0, 1.0, 4.0), "csf");
    is_invalid(rohsenow_heat_flux(&w, 9.75, 0.015_625, 0.0, 4.0), "n");
    is_invalid(rohsenow_heat_flux(&w, 9.75, 0.015_625, 1.0, 0.0), "delta_t");
    is_invalid(rohsenow_heat_flux(&w, 9.75, 0.015_625, 1.0, nan), "delta_t");
    is_invalid(
        rohsenow_excess_temperature(&w, 9.75, 0.015_625, 1.0, -1.0),
        "heat_flux",
    );
    is_invalid(zuber_critical_heat_flux(&w, 9.75, 0.0), "constant");
    is_invalid(zuber_critical_heat_flux(&w, -9.75, 0.125), "g");
    is_invalid(nusselt_film_thickness(&w, 9.75, 0.0, 4.0), "x");
    is_invalid(
        nusselt_film_local_coefficient(&w, 9.75, 1.0, 0.0),
        "delta_t",
    );
    is_invalid(
        nusselt_film_condensation_plate(&w, 9.75, 0.0, 4.0),
        "length",
    );
    is_invalid(
        nusselt_film_condensation_plate(&w, 9.75, 1.0, f64::INFINITY),
        "delta_t",
    );
    is_invalid(
        condensate_flow_per_width(0.0, 4.0, 1.0, 1.0),
        "mean_coefficient",
    );
    is_invalid(condensate_flow_per_width(1.0, 4.0, 1.0, 0.0), "latent_heat");
    is_invalid(film_reynolds_number(0.0, 1.0), "flow");
    is_invalid(film_reynolds_number(1.0, -1.0), "liquid_viscosity");
    is_invalid(inclined_plate_gravity(0.0, 0.5), "g");
    for (i, name) in [
        (2, "liquid_viscosity"),
        (3, "liquid_conductivity"),
        (4, "liquid_heat_capacity"),
        (5, "latent_heat"),
        (6, "surface_tension"),
    ] {
        let mut bad = v.clone();
        bad[i] = 0.0;
        is_invalid(call("rohsenow_heat_flux", &bad), name);
    }
}

#[test]
fn zuber_with_the_constant_of_the_theory() {
    let c = zuber_large_plate_constant::<f64>();
    let a = zuber_critical_heat_flux(&water(), 9.75, c).unwrap().value;
    let b = zuber_critical_heat_flux(&water(), 9.75, 0.125)
        .unwrap()
        .value;
    assert!((a / b - c / 0.125).abs() < 1e-13);
}
