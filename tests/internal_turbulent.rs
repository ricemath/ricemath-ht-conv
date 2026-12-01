//! Tests of the turbulent tube-flow correlations (seed): the replay of every fixture row with
//! the routes O, X and P and the range column, and properties of the correlations.

mod common;

use ricemath_ht_conv::internal_turbulent::{
    dittus_boelter_nusselt, gnielinski_nusselt, petukhov_friction_factor,
};
use ricemath_ht_conv::{Error, Float, HeatFlow};

fn heat_flow(variant: &str) -> HeatFlow {
    match variant {
        "to_fluid" => HeatFlow::ToFluid,
        "from_fluid" => HeatFlow::FromFluid,
        other => panic!("not a heat flow: {other}"),
    }
}

fn counts(r: &common::Report) -> (usize, usize, usize, usize) {
    (r.rows, r.error_rows, r.flagged_rows, r.x_rows)
}

fn replay_all<T: Float>() -> [(usize, usize, usize, usize); 3] {
    [
        counts(&common::replay::<T, _>("dittus_boelter_nusselt", |v, a| {
            dittus_boelter_nusselt(a[0], a[1], heat_flow(v))
        })),
        counts(&common::replay::<T, _>("gnielinski_nusselt", |_, a| {
            gnielinski_nusselt(a[0], a[1], a[2])
        })),
        counts(&common::replay::<T, _>(
            "petukhov_friction_factor",
            |_, a| petukhov_friction_factor(a[0]),
        )),
    ]
}

/// Rows, error rows, flagged rows and route X rows of the three functions.
const COUNTS: [(usize, usize, usize, usize); 3] =
    [(208, 8, 116, 200), (588, 158, 280, 430), (22, 8, 9, 0)];

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS);
}

/// Route P: the two Dittus-Boelter forms differ by the factor `Pr^0.1`.
#[test]
fn heat_flow_ratio_is_pr_to_the_tenth() {
    for pr in [0.7_f64, 2.0, 7.0, 50.0] {
        let up = dittus_boelter_nusselt(3e4, pr, HeatFlow::ToFluid)
            .unwrap()
            .value;
        let down = dittus_boelter_nusselt(3e4, pr, HeatFlow::FromFluid)
            .unwrap()
            .value;
        let want = pr.powf(0.1);
        assert!(
            (up / down - want).abs() <= 8.0 * f64::EPSILON * want,
            "pr={pr}"
        );
    }
}

/// Route P: at `Pr = 1` the Gnielinski denominator is 1, so `Nu = (f/8) (Re - 1000)`.
#[test]
fn gnielinski_at_unit_prandtl() {
    for (re, fd) in [(4000.0_f64, 0.04), (1e5, 0.018), (2e6, 0.01)] {
        let nu = gnielinski_nusselt(re, 1.0, fd).unwrap().value;
        let want = fd / 8.0 * (re - 1000.0);
        assert!((nu - want).abs() <= 4.0 * f64::EPSILON * want, "re={re}");
    }
}

/// Route P: with the Petukhov friction factor, Gnielinski is close to Dittus-Boelter for gases
/// and water-like fluids at a moderate Reynolds number (within 15 per cent).
#[test]
fn gnielinski_and_dittus_boelter_agree_roughly() {
    for re in [2e4_f64, 1e5] {
        for pr in [0.7, 3.0] {
            let fd = petukhov_friction_factor(re).unwrap().value;
            let g = gnielinski_nusselt(re, pr, fd).unwrap().value;
            let d = dittus_boelter_nusselt(re, pr, HeatFlow::ToFluid)
                .unwrap()
                .value;
            assert!((g / d - 1.0).abs() < 0.15, "re={re} pr={pr}: {g} {d}");
        }
    }
}

/// Route P: the f32 functions agree with the f64 functions at f32 inputs.
#[test]
fn f32_agrees_with_f64() {
    for re in [5e3_f32, 3e4, 1e6] {
        for pr in [0.7_f32, 5.0, 100.0] {
            let (re64, pr64) = (f64::from(re), f64::from(pr));
            let fd = petukhov_friction_factor(re).unwrap().value;
            let fd64 = petukhov_friction_factor(re64).unwrap().value;
            let pairs = [
                (
                    dittus_boelter_nusselt(re, pr, HeatFlow::FromFluid)
                        .unwrap()
                        .value,
                    dittus_boelter_nusselt(re64, pr64, HeatFlow::FromFluid)
                        .unwrap()
                        .value,
                ),
                (fd, fd64),
                (
                    gnielinski_nusselt(re, pr, fd).unwrap().value,
                    gnielinski_nusselt(re64, pr64, f64::from(fd)).unwrap().value,
                ),
            ];
            for (a, b) in pairs {
                let err = (f64::from(a) - b).abs();
                assert!(err <= 32.0 * f64::from(f32::EPSILON) * b, "re={re} pr={pr}");
            }
        }
    }
}

/// The range flags at the bounds: a bound itself is inside the range.
#[test]
fn range_bounds_are_inside() {
    let at = |re: f64, pr: f64| {
        dittus_boelter_nusselt(re, pr, HeatFlow::ToFluid)
            .unwrap()
            .out_of_range
    };
    assert_eq!(at(1e4, 0.6), None);
    assert_eq!(at(1e4, 160.0), None);
    assert_eq!(at(9999.0, 0.6), Some("re"));
    assert_eq!(at(9999.0, 0.5), Some("re"));
    assert_eq!(at(1e4, 161.0), Some("pr"));
    let g = gnielinski_nusselt(5e6_f32, 2000.0, 0.008).unwrap();
    assert!(g.in_range());
    assert_eq!(g.checked().map(|v| v > 0.0), Ok(true));
    let p = petukhov_friction_factor(2999.0_f64).unwrap();
    assert_eq!(p.checked(), Err(Error::OutOfRange { name: "re" }));
}

/// The input checks come first, in the order of the arguments.
#[test]
fn inputs_are_checked_in_order() {
    assert!(matches!(
        gnielinski_nusselt(-1.0_f64, f64::NAN, 0.0),
        Err(Error::InvalidInput { name: "re", .. })
    ));
    assert!(matches!(
        gnielinski_nusselt(1e4_f32, f32::INFINITY, 0.0),
        Err(Error::InvalidInput { name: "pr", .. })
    ));
    assert!(matches!(
        dittus_boelter_nusselt(1e4_f64, 0.0, HeatFlow::ToFluid),
        Err(Error::InvalidInput { name: "pr", .. })
    ));
}
