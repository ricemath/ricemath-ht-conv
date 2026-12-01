//! Tests of the Sieder-Tate, Colburn and Petukhov correlations: fixture replay and route P.

mod common;

use ricemath_ht_conv::internal_classic::{
    colburn_nusselt, petukhov_nusselt, sieder_tate_turbulent_nusselt,
};
use ricemath_ht_conv::{Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("sieder_tate_turbulent_nusselt", |_, a| {
        sieder_tate_turbulent_nusselt(a[0], a[1], a[2])
    });
    assert_eq!(
        (r.rows, r.error_rows, r.flagged_rows, r.x_rows),
        (120, 12, 72, 108)
    );
    let r = common::replay::<T, _>("colburn_nusselt", |_, a| colburn_nusselt(a[0], a[1]));
    assert_eq!(
        (r.rows, r.error_rows, r.flagged_rows, r.x_rows),
        (56, 8, 32, 48)
    );
    let r = common::replay::<T, _>("petukhov_nusselt", |_, a| {
        petukhov_nusselt(a[0], a[1], a[2])
    });
    assert_eq!(
        (r.rows, r.error_rows, r.flagged_rows, r.x_rows),
        (208, 40, 108, 0)
    );
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

/// Route P: at `viscosity_ratio = 1`, Colburn over Sieder-Tate is `0.023 / 0.027`.
#[test]
fn colburn_over_sieder_tate_is_the_constant_ratio() {
    let colburn = colburn_nusselt(1e5_f64, 5.0).unwrap().value;
    let sieder = sieder_tate_turbulent_nusselt(1e5_f64, 5.0, 1.0)
        .unwrap()
        .value;
    let want = 0.023 / 0.027;
    assert!((colburn / sieder - want).abs() <= 1e-12);
}

/// Route P: at `Pr = 1` the Petukhov denominator is 1.07.
#[test]
fn petukhov_at_unit_prandtl() {
    let nu = petukhov_nusselt(1e5_f64, 1.0, 0.02).unwrap().value;
    let want = 0.02 / 8.0 * 1e5 / 1.07;
    assert!((nu - want).abs() <= 1e-12 * want);
}

/// Route P: the viscosity-ratio factor of Sieder-Tate is `(mu / mu_s)^0.14`.
#[test]
fn sieder_tate_viscosity_ratio_power() {
    let two = sieder_tate_turbulent_nusselt(1e5_f64, 5.0, 2.0)
        .unwrap()
        .value;
    let one = sieder_tate_turbulent_nusselt(1e5_f64, 5.0, 1.0)
        .unwrap()
        .value;
    let want = 2.0_f64.powf(0.14);
    assert!((two / one - want).abs() <= 1e-12 * want);
}

/// Route P: the f32 values agree with the f64 values at the same f32 inputs.
#[test]
fn f32_agrees_with_f64() {
    let bound = 32.0 * f64::from(f32::EPSILON);
    let check = |a: f32, b: f64| {
        let err = (f64::from(a) - b).abs();
        assert!(err <= bound * b, "f32={a} f64={b} err={err}");
    };
    for (re, pr) in [(1e4_f32, 0.7_f32), (1e5, 5.0), (2e5, 50.0)] {
        let (re64, pr64) = (f64::from(re), f64::from(pr));
        let vr = 1.5_f32;
        let fd = 0.02_f32;
        check(
            sieder_tate_turbulent_nusselt(re, pr, vr).unwrap().value,
            sieder_tate_turbulent_nusselt(re64, pr64, f64::from(vr))
                .unwrap()
                .value,
        );
        check(
            colburn_nusselt(re, pr).unwrap().value,
            colburn_nusselt(re64, pr64).unwrap().value,
        );
        check(
            petukhov_nusselt(re, pr, fd).unwrap().value,
            petukhov_nusselt(re64, pr64, f64::from(fd)).unwrap().value,
        );
    }
}

/// Route P: a friction factor that is not greater than 0 is rejected before the formula.
#[test]
fn petukhov_rejects_a_zero_friction_factor() {
    assert!(matches!(
        petukhov_nusselt(1e5_f64, 7.0, 0.0),
        Err(Error::InvalidInput { name: "fd", .. })
    ));
}
