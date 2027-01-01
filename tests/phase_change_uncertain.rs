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

/// Each field is varied alone before the independent contributions are combined.
fn check<const N: usize>(
    x: [f64; N],
    log_gradient: [f64; N],
    plain: impl Fn([f64; N]) -> f64,
    uncertain: impl Fn([Measured<f64>; N]) -> Uncertain<f64>,
) {
    let value = plain(x);
    let exact = uncertain(x.map(|v| m(v, 0.0)));
    assert_eq!(exact.value.to_bits(), value.to_bits());
    assert_eq!(exact.std_dev, 0.0);
    let mut combined = 0.0_f64;
    for (i, (xi, derivative)) in x.iter().zip(log_gradient).enumerate() {
        let sd = xi.abs() * 1e-3;
        let mut inputs = x.map(|v| m(v, 0.0));
        inputs[i] = m(*xi, sd);
        let out = uncertain(inputs);
        let expected = (value * derivative * sd).abs();
        assert_eq!(out.value.to_bits(), value.to_bits());
        assert!(
            (out.std_dev - expected).abs()
                <= if expected > 0.0 {
                    1e-6 * expected
                } else {
                    1e-12 * value.abs()
                },
            "input {i}: {} vs {expected}",
            out.std_dev
        );
        combined = combined.hypot(expected);
    }
    let out = uncertain(x.map(|v| m(v, v.abs() * 1e-3)));
    assert_eq!(out.value.to_bits(), value.to_bits());
    assert!((out.std_dev / combined - 1.0).abs() < 1e-6);
}

#[test]
fn rohsenow_forms_match_each_analytic_partial() {
    let x = [
        958.0_f64, 0.6, 2.8e-4, 0.68, 4216.0, 2.257e6, 0.059, 9.81, 0.013, 1.3, 10.0,
    ];
    let [rl, rv, mu, k, cp, h, st, g, csf, n, dt] = x;
    let grad = [
        0.5 / (rl - rv),
        -0.5 / (rl - rv),
        (1.0 - 3.0 * n) / mu,
        3.0 * n / k,
        (3.0 - 3.0 * n) / cp,
        -2.0 / h,
        -0.5 / st,
        0.5 / g,
        -3.0 / csf,
        -3.0 * (cp * mu / k).ln(),
        3.0 / dt,
    ];
    check(
        x,
        grad,
        |[rl, rv, mu, k, cp, h, st, g, csf, n, dt]| {
            rohsenow_heat_flux(&water(&[rl, rv, mu, k, cp, h, st]), g, csf, n, dt)
                .unwrap()
                .value
        },
        |[rl, rv, mu, k, cp, h, st, g, csf, n, dt]| {
            rohsenow_heat_flux_u(&water(&[rl, rv, mu, k, cp, h, st]), g, csf, n, dt).unwrap()
        },
    );
    let mut inverse = x;
    inverse[10] = 5e5;
    let mut inverse_grad = grad.map(|v| -v / 3.0);
    inverse_grad[10] = 1.0 / (3.0 * inverse[10]);
    check(
        inverse,
        inverse_grad,
        |[rl, rv, mu, k, cp, h, st, g, csf, n, q]| {
            rohsenow_excess_temperature(&water(&[rl, rv, mu, k, cp, h, st]), g, csf, n, q)
                .unwrap()
                .value
        },
        |[rl, rv, mu, k, cp, h, st, g, csf, n, q]| {
            rohsenow_excess_temperature_u(&water(&[rl, rv, mu, k, cp, h, st]), g, csf, n, q)
                .unwrap()
        },
    );
}

#[test]
fn zuber_form_matches_each_analytic_partial() {
    let x = [
        958.0_f64, 0.6, 2.8e-4, 0.68, 4216.0, 2.257e6, 0.059, 9.81, 0.1309,
    ];
    let [rl, rv, _, _, _, h, st, g, c] = x;
    check(
        x,
        [
            0.25 / (rl - rv),
            0.5 / rv - 0.25 / (rl - rv),
            0.0,
            0.0,
            0.0,
            1.0 / h,
            0.25 / st,
            0.25 / g,
            1.0 / c,
        ],
        |[rl, rv, mu, k, cp, h, st, g, c]| {
            zuber_critical_heat_flux(&water(&[rl, rv, mu, k, cp, h, st]), g, c)
                .unwrap()
                .value
        },
        |[rl, rv, mu, k, cp, h, st, g, c]| {
            zuber_critical_heat_flux_u(&water(&[rl, rv, mu, k, cp, h, st]), g, c).unwrap()
        },
    );
}

#[test]
fn film_forms_match_each_analytic_partial() {
    let x = [
        958.0_f64, 0.6, 2.8e-4, 0.68, 4216.0, 2.257e6, 0.059, 9.81, 0.2, 5.0,
    ];
    let [rl, rv, mu, k, _, h, _, g, length, dt] = x;
    let grad = [
        -0.25 * (1.0 / rl + 1.0 / (rl - rv)),
        0.25 / (rl - rv),
        0.25 / mu,
        0.25 / k,
        0.0,
        -0.25 / h,
        0.0,
        -0.25 / g,
        0.25 / length,
        0.25 / dt,
    ];
    check(
        x,
        grad,
        |[rl, rv, mu, k, cp, h, st, g, l, dt]| {
            nusselt_film_thickness(&water(&[rl, rv, mu, k, cp, h, st]), g, l, dt)
                .unwrap()
                .value
        },
        |[rl, rv, mu, k, cp, h, st, g, l, dt]| {
            nusselt_film_thickness_u(&water(&[rl, rv, mu, k, cp, h, st]), g, l, dt).unwrap()
        },
    );
    let mut grad = grad.map(|v| -v);
    grad[3] += 1.0 / k;
    check(
        x,
        grad,
        |[rl, rv, mu, k, cp, h, st, g, l, dt]| {
            nusselt_film_local_coefficient(&water(&[rl, rv, mu, k, cp, h, st]), g, l, dt)
                .unwrap()
                .value
        },
        |[rl, rv, mu, k, cp, h, st, g, l, dt]| {
            nusselt_film_local_coefficient_u(&water(&[rl, rv, mu, k, cp, h, st]), g, l, dt).unwrap()
        },
    );
    check(
        x,
        grad,
        |[rl, rv, mu, k, cp, h, st, g, l, dt]| {
            nusselt_film_condensation_plate(&water(&[rl, rv, mu, k, cp, h, st]), g, l, dt)
                .unwrap()
                .value
        },
        |[rl, rv, mu, k, cp, h, st, g, l, dt]| {
            nusselt_film_condensation_plate_u(&water(&[rl, rv, mu, k, cp, h, st]), g, l, dt)
                .unwrap()
        },
    );
}

#[test]
fn domain_errors_edges_and_range_warnings() {
    assert!(matches!(
        inclined_plate_gravity_u(m(-1.0, 0.1), m(0.0, 0.1)),
        Err(UncertainError::Plain(_))
    ));
    let edge = inclined_plate_gravity_u(m(9.81, 0.0), m(0.0, 0.01)).unwrap();
    assert_eq!(edge.std_dev, 0.0);
    assert_eq!(edge.value.to_bits(), 9.81_f64.to_bits());
    assert_eq!(edge.warning, None);
    // Zero is interior to the signed angle domain; both actual limits warn.
    for angle in [-1.56, 1.56] {
        let near = inclined_plate_gravity_u(m(9.81, 0.0), m(angle, 0.01)).unwrap();
        assert_eq!(
            near.value.to_bits(),
            inclined_plate_gravity(9.81, angle).unwrap().value.to_bits()
        );
        let warning = near.warning.unwrap();
        assert_eq!(warning.input, "angle");
        assert_eq!(warning.kind, WarningKind::NearLimit);
    }
    let outside = film_reynolds_number_u(m(0.005, 0.0), m(2.8e-4, 0.0)).unwrap();
    assert_eq!(outside.warning.unwrap().input, "film_reynolds_number");
    let near = film_reynolds_number_u(m(0.002, 0.0001), m(2.8e-4, 0.0)).unwrap();
    assert_eq!(near.warning.unwrap().kind, WarningKind::NearLimit);
    let mut fluid = water(&[958.0, 0.6, 2.8e-4, 0.68, 4216.0, 2.257e6, 0.059].map(|v| m(v, 0.0)));
    fluid.liquid_density = m(958.0, 500.0);
    let out = zuber_critical_heat_flux_u(&fluid, m(9.81, 0.0), m(0.1309, 0.0)).unwrap();
    assert_eq!(out.warning.unwrap().input, "liquid_density");
    fluid.vapour_density = m(959.0, 0.0);
    assert!(matches!(
        nusselt_film_thickness_u(&fluid, m(9.81, 0.0), m(0.2, 0.0), m(5.0, 0.0)),
        Err(UncertainError::Plain(_))
    ));
}

#[test]
fn f32_saturation_forms_preserve_native_plain_bits() {
    let a = [958.0_f32, 0.6, 2.8e-4, 0.68, 4216.0, 2.257e6, 0.059];
    let fluid = water(&a);
    let measured = water(&a.map(|v| Measured::new(v, v * 1e-3).unwrap()));
    let m = |v: f32| Measured::new(v, v * 1e-3).unwrap();
    macro_rules! bits {
        ($plain:ident, $u:ident, $($v:expr),+) => {
            assert_eq!($plain(&fluid,$($v),+).unwrap().value.to_bits(), $u(&measured,$(m($v)),+).unwrap().value.to_bits());
        };
    }
    bits!(
        rohsenow_heat_flux,
        rohsenow_heat_flux_u,
        9.81,
        0.013,
        1.0,
        10.0
    );
    bits!(
        rohsenow_excess_temperature,
        rohsenow_excess_temperature_u,
        9.81,
        0.013,
        1.0,
        5e5
    );
    bits!(
        zuber_critical_heat_flux,
        zuber_critical_heat_flux_u,
        9.81,
        0.1309
    );
    bits!(
        nusselt_film_thickness,
        nusselt_film_thickness_u,
        9.81,
        0.2,
        5.0
    );
    bits!(
        nusselt_film_local_coefficient,
        nusselt_film_local_coefficient_u,
        9.81,
        0.2,
        5.0
    );
    bits!(
        nusselt_film_condensation_plate,
        nusselt_film_condensation_plate_u,
        9.81,
        0.2,
        5.0
    );
}

#[test]
fn f32_scalar_forms_preserve_native_plain_bits() {
    let m = |v: f32| Measured::new(v, v * 1e-3).unwrap();
    assert_eq!(
        inclined_plate_gravity(9.81_f32, 0.4)
            .unwrap()
            .value
            .to_bits(),
        inclined_plate_gravity_u(m(9.81), m(0.4))
            .unwrap()
            .value
            .to_bits()
    );
    assert_eq!(
        condensate_flow_per_width(6000.0_f32, 5.0, 0.2, 2.257e6)
            .unwrap()
            .value
            .to_bits(),
        condensate_flow_per_width_u(m(6000.0), m(5.0), m(0.2), m(2.257e6))
            .unwrap()
            .value
            .to_bits()
    );
    assert_eq!(
        film_reynolds_number(0.001_f32, 2.8e-4)
            .unwrap()
            .value
            .to_bits(),
        film_reynolds_number_u(m(0.001), m(2.8e-4))
            .unwrap()
            .value
            .to_bits()
    );
}

#[test]
fn an_unrepresentable_f32_standard_deviation_is_unavailable() {
    let flow = Measured::new(1.0_f32, 1e30).unwrap();
    let viscosity = Measured::new(1e-20_f32, 0.0).unwrap();
    assert!(film_reynolds_number(1.0_f32, 1e-20).is_ok());
    assert!(matches!(
        film_reynolds_number_u(flow, viscosity),
        Err(UncertainError::Unavailable(_))
    ));
}

/// Exercises the public arrays, including exact-input gradients and invalid matrices.
fn check_propagation<
    T: ricemath_ht_conv::Float + ricemath_ht_conv::uncertain::MeasuredFloat,
    const N: usize,
>(
    x: [f64; N],
    measured: impl Fn([Measured<T>; N]) -> Uncertain<T>,
    propagate: impl Fn(
        &[T; N],
        &[T; N],
        Option<&[[T; N]; N]>,
    ) -> Result<ricemath_ht_conv::uncertain::Propagated<T, N>, UncertainError>,
) {
    let values = x.map(T::from_f64);
    let sd = x.map(|v| T::from_f64(v.abs() * 1e-3));
    let inputs = core::array::from_fn(|i| Measured::new(values[i], sd[i]).unwrap());
    let u = measured(inputs);
    let p = propagate(&values, &sd, None).unwrap();
    assert_eq!(
        p.output.value.to_f64().to_bits(),
        u.value.to_f64().to_bits()
    );
    assert!((p.output.std_dev.to_f64() / u.std_dev.to_f64() - 1.0).abs() < 2e-6);
    let id: [[T; N]; N] =
        core::array::from_fn(|i| core::array::from_fn(|j| if i == j { T::ONE } else { T::ZERO }));
    let identity = propagate(&values, &sd, Some(&id)).unwrap();
    assert_eq!(identity.output, p.output);
    let exact = propagate(&values, &[T::ZERO; N], None).unwrap();
    assert_eq!(exact.output.std_dev, T::ZERO);
    assert_eq!(exact.gradient, p.gradient);
    assert!(exact.gradient.iter().any(|g| *g != T::ZERO));
    for spread in [-1.0, f64::NAN, f64::INFINITY] {
        let mut bad = sd;
        bad[0] = T::from_f64(spread);
        assert!(matches!(
            propagate(&values, &bad, None),
            Err(UncertainError::BadStdDev { .. })
        ));
    }
    let mut diag = id;
    diag[0][0] = T::TWO;
    let mut asym = id;
    asym[0][1] = T::HALF;
    let mut non_psd = id;
    non_psd[0][1] = T::TWO;
    non_psd[1][0] = T::TWO;
    for bad in [diag, asym, non_psd] {
        assert!(matches!(
            propagate(&values, &sd, Some(&bad)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
    // A nonzero correlation must use signed cross terms in the covariance sum.
    let mut corr = id;
    corr[0][1] = T::HALF;
    corr[1][0] = T::HALF;
    let correlated = propagate(&values, &sd, Some(&corr)).unwrap();
    let base = p.output.std_dev.to_f64().powi(2);
    let cross = p.gradient[0].to_f64() * sd[0].to_f64() * p.gradient[1].to_f64() * sd[1].to_f64();
    let expected = (base + cross).sqrt();
    assert!((correlated.output.std_dev.to_f64() / expected - 1.0).abs() < 2e-6);
}

fn phase_propagation_cases<
    T: ricemath_ht_conv::Float + ricemath_ht_conv::uncertain::MeasuredFloat,
>() {
    macro_rules! fluid_case {
        ($u:ident, $p:ident, [$($arg:ident = $value:expr),+]) => {
            check_propagation::<T, _>(
                [958.0, 0.6, 2.8e-4, 0.68, 4216.0, 2.257e6, 0.059, $($value),+],
                |[rl, rv, mu, k, cp, h, st, $($arg),+]| {
                    $u(&water(&[rl, rv, mu, k, cp, h, st]), $($arg),+).unwrap()
                },
                $p,
            );
        };
    }
    fluid_case!(
        rohsenow_heat_flux_u,
        rohsenow_heat_flux_propagate,
        [g = 9.81, csf = 0.013, n = 1.3, dt = 10.0]
    );
    fluid_case!(
        rohsenow_excess_temperature_u,
        rohsenow_excess_temperature_propagate,
        [g = 9.81, csf = 0.013, n = 1.3, q = 5e5]
    );
    fluid_case!(
        zuber_critical_heat_flux_u,
        zuber_critical_heat_flux_propagate,
        [g = 9.81, c = 0.1309]
    );
    fluid_case!(
        nusselt_film_thickness_u,
        nusselt_film_thickness_propagate,
        [g = 9.81, x = 0.2, dt = 5.0]
    );
    fluid_case!(
        nusselt_film_local_coefficient_u,
        nusselt_film_local_coefficient_propagate,
        [g = 9.81, x = 0.2, dt = 5.0]
    );
    fluid_case!(
        nusselt_film_condensation_plate_u,
        nusselt_film_condensation_plate_propagate,
        [g = 9.81, length = 0.2, dt = 5.0]
    );
    check_propagation::<T, 2>(
        [9.81, 0.4],
        |[g, angle]| inclined_plate_gravity_u(g, angle).unwrap(),
        inclined_plate_gravity_propagate,
    );
    check_propagation::<T, 4>(
        [6000.0, 5.0, 0.2, 2.257e6],
        |[h, dt, l, latent]| condensate_flow_per_width_u(h, dt, l, latent).unwrap(),
        condensate_flow_per_width_propagate,
    );
    check_propagation::<T, 2>(
        [0.001, 2.8e-4],
        |[flow, mu]| film_reynolds_number_u(flow, mu).unwrap(),
        film_reynolds_number_propagate,
    );
}

#[test]
fn all_phase_change_propagation_pairs_f64() {
    phase_propagation_cases::<f64>();
}

#[test]
fn all_phase_change_propagation_pairs_f32() {
    phase_propagation_cases::<f32>();
}

#[test]
fn phase_change_propagation_preserves_signed_gradients_and_plain_errors() {
    let p = film_reynolds_number_propagate(&[0.001, 2.8e-4], &[0.0; 2], None).unwrap();
    assert_eq!(p.gradient, [4.0 / 2.8e-4, -4.0 * 0.001 / (2.8e-4 * 2.8e-4)]);
    assert!(matches!(
        film_reynolds_number_propagate(&[-1.0, 0.0], &[-1.0; 2], None),
        Err(UncertainError::Plain(
            ricemath_ht_conv::Error::InvalidInput { name: "flow", .. }
        ))
    ));
    let p = film_reynolds_number_propagate(&[0.005, 2.8e-4], &[0.0; 2], None).unwrap();
    assert_eq!(p.output.warning.unwrap().input, "film_reynolds_number");
}
