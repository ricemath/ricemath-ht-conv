//! Independent analytic checks of the measured phase-change forms.
use ricemath_ht_conv::phase_change::*;
use ricemath_ht_conv::{Measured, Uncertain, UncertainError, WarningKind};

fn m(value: f64, sd: f64) -> Measured<f64> {
    Measured::new(value, sd).unwrap()
}

fn water<T: Copy>(a: &[T; 7]) -> Saturation<T> {
    let [
        liquid_density,
        vapour_density,
        liquid_viscosity,
        liquid_conductivity,
        liquid_heat_capacity,
        latent_heat,
        surface_tension,
    ] = *a;
    Saturation {
        liquid_density,
        vapour_density,
        liquid_viscosity,
        liquid_conductivity,
        liquid_heat_capacity,
        latent_heat,
        surface_tension,
    }
}

#[test]
fn scalar_forms_match_analytic_derivatives_and_plain_bits() {
    let g = 9.81;
    let angle = 0.4;
    let out = inclined_plate_gravity_u(m(g, 0.02), m(angle, 0.003)).unwrap();
    let expected = (angle.cos() * 0.02).hypot(g * angle.sin() * 0.003);
    assert_eq!(
        out.value.to_bits(),
        inclined_plate_gravity(g, angle).unwrap().value.to_bits()
    );
    assert!((out.std_dev / expected - 1.0).abs() < 1e-6);
    let out = condensate_flow_per_width_u(
        m(6000.0, 20.0),
        m(5.0, 0.1),
        m(0.2, 0.002),
        m(2.257e6, 1000.0),
    )
    .unwrap();
    let plain = condensate_flow_per_width(6000.0, 5.0, 0.2, 2.257e6)
        .unwrap()
        .value;
    let expected = plain
        * ((20.0_f64 / 6000.0).powi(2)
            + (0.1_f64 / 5.0).powi(2)
            + (0.002_f64 / 0.2).powi(2)
            + (1000.0_f64 / 2.257e6).powi(2))
        .sqrt();
    assert_eq!(out.value.to_bits(), plain.to_bits());
    assert!((out.std_dev / expected - 1.0).abs() < 1e-6);
    let out = film_reynolds_number_u(m(0.001, 1e-5), m(2.8e-4, 1e-6)).unwrap();
    let plain = film_reynolds_number(0.001, 2.8e-4).unwrap().value;
    let expected = plain * (0.01_f64).hypot(1e-6 / 2.8e-4);
    assert_eq!(out.value.to_bits(), plain.to_bits());
    assert!((out.std_dev / expected - 1.0).abs() < 1e-6);
}
