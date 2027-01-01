//! Tests of the `_u` and `_propagate` forms of `internal_turbulent` (friction factors),
//! `natural_external` and `tube_bank` (part 4): replay of `tests/data/uncertain_reference.tsv`,
//! bits, Monte Carlo, corners, jumps, limits and bad inputs.

use ricemath_ht_conv::internal_turbulent::*;
use ricemath_ht_conv::natural_external::*;
use ricemath_ht_conv::tube_bank::*;
use ricemath_ht_conv::{
    Error, Estimate, Measured, Propagated, TubeLayout, Uncertain, UncertainError, WarningKind,
};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

type Plain = Result<Estimate<f64>, Error>;
type Prop<'a, const N: usize> =
    &'a dyn Fn(&[f64; N], &[f64; N]) -> Result<Propagated<f64, N>, UncertainError>;

struct Run {
    plain: f64,
    value: f64,
    gradient: Vec<f64>,
    std_exact: f64,
    value_sd: f64,
}

fn run_one<const N: usize>(plain: Plain, prop: Prop<'_, N>, a: [f64; N]) -> Run {
    let exact = prop(&a, &[0.0; N]).unwrap();
    let with = prop(&a, &a.map(|v| v * 1e-4)).unwrap();
    Run {
        plain: plain.unwrap().value,
        value: exact.output.value,
        gradient: exact.gradient.to_vec(),
        std_exact: exact.output.std_dev,
        value_sd: with.output.value,
    }
}

macro_rules! table {
    ($($name:literal, $n:literal, |$a:ident| $plain:expr, |$v:ident, $s:ident| $prop:expr;)*) => {
        fn run(name: &str, x: &[f64]) -> Run {
            match name {
                $($name => {
                    let $a: [f64; $n] = x.try_into().unwrap();
                    run_one($plain, &|$v, $s| $prop, $a)
                })*
                other => panic!("unknown row {other}"),
            }
        }
        const NAMES: &[&str] = &[$($name),*];
    };
}

const AL: TubeLayout = TubeLayout::Aligned;
const ST: TubeLayout = TubeLayout::Staggered;

table! {
    "haaland_friction_factor", 2, |a| haaland_friction_factor(a[0], a[1]), |v, s| haaland_friction_factor_propagate(v, s, None);
    "swamee_jain_friction_factor", 2, |a| swamee_jain_friction_factor(a[0], a[1]), |v, s| swamee_jain_friction_factor_propagate(v, s, None);
    "colebrook_friction_factor", 2, |a| colebrook_friction_factor(a[0], a[1]), |v, s| colebrook_friction_factor_propagate(v, s, None);
    "churchill_chu_vertical_plate_nusselt", 2, |a| churchill_chu_vertical_plate_nusselt(a[0], a[1]), |v, s| churchill_chu_vertical_plate_nusselt_propagate(v, s, None);
    "churchill_chu_vertical_plate_laminar_nusselt", 2, |a| churchill_chu_vertical_plate_laminar_nusselt(a[0], a[1]), |v, s| churchill_chu_vertical_plate_laminar_nusselt_propagate(v, s, None);
    "churchill_chu_horizontal_cylinder_nusselt", 2, |a| churchill_chu_horizontal_cylinder_nusselt(a[0], a[1]), |v, s| churchill_chu_horizontal_cylinder_nusselt_propagate(v, s, None);
    "churchill_sphere_natural_nusselt", 2, |a| churchill_sphere_natural_nusselt(a[0], a[1]), |v, s| churchill_sphere_natural_nusselt_propagate(v, s, None);
    "mixed_convection_nusselt:assisting", 3, |a| mixed_convection_nusselt(a[0], a[1], a[2], true), |v, s| mixed_convection_nusselt_propagate(v, s, None, true);
    "mixed_convection_nusselt:opposing", 3, |a| mixed_convection_nusselt(a[0], a[1], a[2], false), |v, s| mixed_convection_nusselt_propagate(v, s, None, false);
    "richardson_number", 2, |a| richardson_number(a[0], a[1]), |v, s| richardson_number_propagate(v, s, None);
    "popiel_churchill_vertical_cylinder_nusselt", 3, |a| popiel_churchill_vertical_cylinder_nusselt(a[0], a[1], a[2]), |v, s| popiel_churchill_vertical_cylinder_nusselt_propagate(v, s, None);
    "kuehn_goldstein_horizontal_cylinder_nusselt", 2, |a| kuehn_goldstein_horizontal_cylinder_nusselt(a[0], a[1]), |v, s| kuehn_goldstein_horizontal_cylinder_nusselt_propagate(v, s, None);
    "zukauskas_tube_bank_nusselt:aligned", 4, |a| zukauskas_tube_bank_nusselt(AL, a[0], a[1], a[2], a[3]), |v, s| zukauskas_tube_bank_nusselt_propagate(AL, v, s, None);
    "zukauskas_tube_bank_nusselt:staggered", 4, |a| zukauskas_tube_bank_nusselt(ST, a[0], a[1], a[2], a[3]), |v, s| zukauskas_tube_bank_nusselt_propagate(ST, v, s, None);
    "tube_bank_max_velocity_ratio:aligned", 2, |a| tube_bank_max_velocity_ratio(AL, a[0], a[1]), |v, s| tube_bank_max_velocity_ratio_propagate(AL, v, s, None);
    "tube_bank_max_velocity_ratio:staggered", 2, |a| tube_bank_max_velocity_ratio(ST, a[0], a[1]), |v, s| tube_bank_max_velocity_ratio_propagate(ST, v, s, None);
}

/// Each derivative agrees with the mpmath value (relative 1e-9); the value has the bits of
/// the plain result; all inputs exact give `std_dev` 0.
#[test]
fn reference_replay_bits_and_exact() {
    let text = include_str!("data/uncertain_reference.tsv");
    let mut rows = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        if !NAMES.contains(&c[0]) {
            continue;
        }
        let x: Vec<f64> = c[1].split(',').map(|v| v.parse().unwrap()).collect();
        let want: Vec<f64> = c[3].split(',').map(|v| v.parse().unwrap()).collect();
        let value: f64 = c[2].parse().unwrap();
        let r = run(c[0], &x);
        assert_eq!(r.value.to_bits(), r.plain.to_bits(), "{} bits", c[0]);
        assert_eq!(r.value_sd.to_bits(), r.plain.to_bits(), "{} bits", c[0]);
        assert_eq!(r.std_exact, 0.0, "{} exact", c[0]);
        assert!((r.value / value - 1.0).abs() < 1e-9, "{line}");
        for (a, b) in r.gradient.iter().zip(&want) {
            assert!(
                (a - b).abs() <= 1e-9 * b.abs().max(1e-300),
                "{line}: {a} vs {b}"
            );
        }
        rows += 1;
    }
    assert_eq!(rows, 34);
}

struct Normal(u64);
impl Normal {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let hi = u32::try_from(self.0 >> 32).unwrap_or(u32::MAX);
        (f64::from(hi) + 0.5) / 4_294_967_296.0
    }
    fn next(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos()
    }
}

/// Monte Carlo standard deviation of `f` with inputs `x`, `sd` and a correlation `rho`
/// between the first two inputs (fixed seed).
fn mc_std(f: &dyn Fn(&[f64]) -> f64, x: &[f64], sd: &[f64], rho: f64) -> f64 {
    let mut rng = Normal(0x9e37_79b9_7f4a_7c15);
    let n = 60_000;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let mut a = x.to_vec();
        let z1 = rng.next();
        a[0] += sd[0] * z1;
        for i in 1..x.len() {
            let z = rng.next();
            let zz = if i == 1 {
                rho * z1 + (1.0 - rho * rho).sqrt() * z
            } else {
                z
            };
            a[i] += sd[i] * zz;
        }
        let v = f(&a);
        s += v;
        s2 += v * v;
    }
    let mean = s / f64::from(n);
    (s2 / f64::from(n) - mean * mean).sqrt()
}

fn close(a: f64, b: f64) -> bool {
    (a / b - 1.0).abs() < 0.03
}

/// A fixed-seed Monte Carlo run through the plain function for 5 functions, one with
/// correlated inputs.
#[test]
fn monte_carlo_five_functions() {
    let (x, sd) = ([1e5, 1e-3], [1e3, 1e-4]);
    let r = [[1.0, 0.8], [0.8, 1.0]];
    let p = haaland_friction_factor_propagate(&x, &sd, Some(&r)).unwrap();
    let f = |a: &[f64]| haaland_friction_factor(a[0], a[1]).unwrap().value;
    let mc = mc_std(&f, &x, &sd, 0.8);
    assert!(close(p.output.std_dev, mc), "{} vs {mc}", p.output.std_dev);
    let p0 = haaland_friction_factor_propagate(&x, &sd, None).unwrap();
    assert!((p0.output.std_dev - p.output.std_dev).abs() > 1e-3 * p0.output.std_dev);

    let p = colebrook_friction_factor_propagate(&x, &sd, None).unwrap();
    let f = |a: &[f64]| colebrook_friction_factor(a[0], a[1]).unwrap().value;
    assert!(close(p.output.std_dev, mc_std(&f, &x, &sd, 0.0)));

    let (x, sd) = ([1e8, 0.7], [1e6, 0.01]);
    let p = churchill_chu_vertical_plate_nusselt_propagate(&x, &sd, None).unwrap();
    let f = |a: &[f64]| {
        churchill_chu_vertical_plate_nusselt(a[0], a[1])
            .unwrap()
            .value
    };
    assert!(close(p.output.std_dev, mc_std(&f, &x, &sd, 0.0)));

    let (x, sd) = ([50.0, 30.0, 3.0], [1.0, 1.0, 0.05]);
    let p = mixed_convection_nusselt_propagate(&x, &sd, None, true).unwrap();
    let f = |a: &[f64]| {
        mixed_convection_nusselt(a[0], a[1], a[2], true)
            .unwrap()
            .value
    };
    assert!(close(p.output.std_dev, mc_std(&f, &x, &sd, 0.0)));

    let (x, sd) = ([1e4, 5.0, 4.0, 1.2], [100.0, 0.1, 0.1, 0.01]);
    let p = zukauskas_tube_bank_nusselt_propagate(AL, &x, &sd, None).unwrap();
    let f = |a: &[f64]| {
        zukauskas_tube_bank_nusselt(AL, a[0], a[1], a[2], a[3])
            .unwrap()
            .value
    };
    assert!(close(p.output.std_dev, mc_std(&f, &x, &sd, 0.0)));
}

fn w(u: Uncertain<f64>) -> Option<(WarningKind, &'static str)> {
    u.warning.map(|w| (w.kind, w.input))
}

/// A corner: the formulas of both sides join with no step (`V_max/V` of a staggered bank takes
/// the smaller of two gaps). The result has the warning and is not less than 0.99 of Monte Carlo.
#[test]
fn velocity_ratio_corner() {
    let (st, sl) = (2.5, 1.224_744_871_391_589);
    let u = tube_bank_max_velocity_ratio_u(ST, m(st, 0.02), m(sl, 0.02)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "longitudinal_pitch")));
    let f = |a: &[f64]| tube_bank_max_velocity_ratio(ST, a[0], a[1]).unwrap().value;
    let mc = mc_std(&f, &[st, sl], &[0.02, 0.02], 0.0);
    assert!(u.std_dev >= 0.99 * mc, "{} vs {mc}", u.std_dev);
    // Linked inputs.
    let r = [[1.0, -0.9], [-0.9, 1.0]];
    let p = tube_bank_max_velocity_ratio_propagate(ST, &[st, sl], &[0.02, 0.02], Some(&r)).unwrap();
    let mc = mc_std(&f, &[st, sl], &[0.02, 0.02], -0.9);
    assert!(
        p.output.std_dev >= 0.99 * mc,
        "{} vs {mc}",
        p.output.std_dev
    );
    // Away from the seam: no warning.
    let far = tube_bank_max_velocity_ratio_u(ST, m(2.5, 0.01), m(2.0, 0.01)).unwrap();
    assert!(far.warning.is_none() && far.std_dev > 0.0);
}

/// The corner of `mixed_convection_nusselt` at `nu_forced = 0` (the step is below rounding of
/// the `std_dev`) gives the warning; opposing flow has no value on the other side.
#[test]
fn mixed_convection_seam() {
    let u = mixed_convection_nusselt_u(m(1e-3, 1.0), m(50.0, 0.0), m(3.0, 0.0), true).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "nu_forced")));
    assert!(u.std_dev.is_finite());
    let e = mixed_convection_nusselt_u(m(0.01, 0.01), m(0.001, 0.0), m(3.0, 0.0), false);
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    let u = mixed_convection_nusselt_u(m(50.0, 1.0), m(30.0, 1.0), m(3.0, 0.0), false).unwrap();
    assert!(u.warning.is_none() && u.std_dev > 0.0);
}

/// The Reynolds seams of the tube bank are jumps; the output is unavailable near them and
/// normal away from them. A function with one output gives an error.
#[test]
fn tube_bank_jumps() {
    for (layout, re) in [
        (AL, 1000.0),
        (ST, 1000.0),
        (ST, 100.0),
        (AL, 100.0),
        (ST, 2e5),
    ] {
        let e = zukauskas_tube_bank_nusselt_u(
            layout,
            m(re + 1.0, 5.0),
            m(0.7, 0.0),
            m(0.7, 0.0),
            m(1.5, 0.0),
        );
        assert!(matches!(e, Err(UncertainError::Unavailable(_))), "{re}");
    }
    let e = zukauskas_tube_bank_nusselt_u(ST, m(1e4, 0.0), m(0.7, 0.0), m(0.7, 0.0), m(1.99, 0.02));
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    let u =
        zukauskas_tube_bank_nusselt_u(ST, m(1e4, 10.0), m(5.0, 0.01), m(5.0, 0.0), m(1.5, 0.01))
            .unwrap();
    assert!(u.warning.is_none() && u.std_dev > 0.0);
    // Exact inputs: the plain value with std_dev 0.
    let u =
        zukauskas_tube_bank_nusselt_u(ST, m(1000.0, 0.0), m(0.7, 0.0), m(0.7, 0.0), m(1.5, 0.0))
            .unwrap();
    assert_eq!(u.std_dev, 0.0);
    // Linked inputs that make re and pr move together still see the seam in re.
    let r = [
        [1.0, 0.9, 0.0, 0.0],
        [0.9, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let e = zukauskas_tube_bank_nusselt_propagate(
        ST,
        &[1005.0, 0.7, 0.7, 1.5],
        &[10.0, 0.05, 0.0, 0.0],
        Some(&r),
    );
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
}

/// Nominal +/- 2 standard deviations outside the range gives the warning that names the
/// input; a nominal value outside the plain range is still the plain error.
#[test]
fn near_limit_names_the_input() {
    let u = haaland_friction_factor_u(m(4100.0, 100.0), m(0.001, 1e-5)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "re")));
    let u = haaland_friction_factor_u(m(1e5, 100.0), m(0.049, 0.001)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "rel_roughness")));
    let u = swamee_jain_friction_factor_u(m(5100.0, 100.0), m(0.001, 1e-5)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "re")));
    let u = colebrook_friction_factor_u(m(1e5, 100.0), m(0.049, 0.001)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "rel_roughness")));
    let u = churchill_chu_vertical_plate_nusselt_u(m(9.9e11, 1e10), m(0.7, 0.01)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "ra")));
    let u = churchill_chu_vertical_plate_laminar_nusselt_u(m(9.9e8, 1e7), m(0.7, 0.01)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "ra")));
    let u = churchill_chu_horizontal_cylinder_nusselt_u(m(9.9e11, 1e10), m(0.7, 0.01)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "ra")));
    let u = churchill_sphere_natural_nusselt_u(m(1e6, 1e3), m(0.71, 0.01)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "pr")));
    let u = mixed_convection_nusselt_u(m(50.0, 1.0), m(30.0, 1.0), m(3.02, 0.02), true).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "exponent")));
    let u = richardson_number_u(m(1.005e5, 100.0), m(1e3, 3.0)).unwrap();
    assert!(u.warning.is_some());
    let u = popiel_churchill_vertical_cylinder_nusselt_u(m(1e8, 1e5), m(0.011, 0.001), m(5.0, 0.1))
        .unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "pr")));
    let u = zukauskas_tube_bank_nusselt_u(AL, m(12.0, 1.5), m(0.9, 0.0), m(0.9, 0.0), m(1.0, 0.0))
        .unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "re")));
    assert!(matches!(
        haaland_friction_factor_u(m(100.0, 1.0), m(0.001, 0.0)),
        Ok(u) if u.warning.is_some()
    ));
    assert!(matches!(
        churchill_chu_vertical_plate_nusselt_u(m(-1.0, 0.1), m(0.7, 0.0)),
        Err(UncertainError::Plain(_))
    ));
    let u = kuehn_goldstein_horizontal_cylinder_nusselt_u(m(1e6, 1e4), m(0.7, 0.01)).unwrap();
    assert!(u.warning.is_none() && u.std_dev > 0.0);
}

/// No slope: `ra = 0` has an infinite slope. Exact inputs give the plain value, an input
/// with a `std_dev` makes the output unavailable and names the input.
#[test]
fn no_slope_at_zero_ra() {
    let u = churchill_chu_vertical_plate_nusselt_u(m(0.0, 0.0), m(0.7, 0.01)).unwrap();
    assert_eq!(u.value, 0.825 * 0.825);
    let e = churchill_chu_vertical_plate_nusselt_u(m(0.0, 0.0), m(0.7, 0.0)).unwrap();
    assert_eq!(e.std_dev, 0.0);
    let e = churchill_chu_vertical_plate_nusselt_u(m(0.0, 1.0), m(0.7, 0.0));
    match e {
        Err(UncertainError::Unavailable(a)) => assert!(a.reason.contains("ra")),
        other => panic!("{other:?}"),
    }
    let e = churchill_chu_vertical_plate_nusselt_propagate(&[0.0, 0.7], &[0.0, 0.0], None);
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
}

/// A bad `std_dev`, a bad correlation matrix, and plain errors that stay plain errors.
#[test]
fn bad_inputs_and_plain_errors() {
    for s in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(Measured::new(1e5, s).is_err());
        let e = colebrook_friction_factor_propagate(&[1e5, 0.001], &[s, 0.0], None);
        assert!(matches!(e, Err(UncertainError::BadStdDev { .. })));
        let e = mixed_convection_nusselt_propagate(&[5.0, 3.0, 3.0], &[0.0, s, 0.0], None, true);
        assert!(matches!(e, Err(UncertainError::BadStdDev { .. })));
    }
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    let e = haaland_friction_factor_propagate(&[1e5, 0.001], &[1.0, 1e-5], Some(&bad));
    assert!(matches!(e, Err(UncertainError::BadCorrelation { .. })));
    let bad = [[2.0, 0.0], [0.0, 1.0]];
    let e = tube_bank_max_velocity_ratio_propagate(AL, &[2.0, 2.0], &[0.0; 2], Some(&bad));
    assert!(matches!(e, Err(UncertainError::BadCorrelation { .. })));
    let bad = [[1.0, 2.0], [2.0, 1.0]];
    let e = richardson_number_propagate(&[1e6, 1e3], &[0.0; 2], Some(&bad));
    assert!(matches!(e, Err(UncertainError::BadCorrelation { .. })));
    let e = tube_bank_max_velocity_ratio_u(AL, m(0.5, 0.01), m(2.0, 0.01));
    assert!(matches!(e, Err(UncertainError::Plain(_))));
    let e = tube_bank_max_velocity_ratio_u(ST, m(1.2, 0.0), m(0.5, 0.0));
    assert!(matches!(e, Err(UncertainError::Plain(_))));
}

/// The colebrook gradient is the implicit one: it agrees with a central difference of the
/// plain function (which is a check only, the code uses no finite difference).
#[test]
fn colebrook_implicit_gradient_matches_the_plain_slope() {
    let x = [3e4, 0.004];
    let p = colebrook_friction_factor_propagate(&x, &[0.0; 2], None).unwrap();
    for i in 0..2 {
        let h = x[i] * 1e-6;
        let (mut a, mut b) = (x, x);
        a[i] += h;
        b[i] -= h;
        let fd: f64 = (colebrook_friction_factor(a[0], a[1]).unwrap().value
            - colebrook_friction_factor(b[0], b[1]).unwrap().value)
            / (2.0 * h);
        assert!((p.gradient[i] / fd - 1.0).abs() < 1e-6, "{i}");
    }
}

/// The f32 forms keep the bits of the plain f32 result.
#[test]
fn f32_forms_keep_the_plain_bits() {
    let u = haaland_friction_factor_u(
        Measured::<f32>::new(1e5, 100.0).unwrap(),
        Measured::<f32>::new(0.001, 1e-5).unwrap(),
    )
    .unwrap();
    let plain = haaland_friction_factor(1e5_f32, 0.001_f32).unwrap().value;
    assert_eq!(u.value.to_bits(), plain.to_bits());
    assert!(u.std_dev > 0.0);
    let u = zukauskas_tube_bank_nusselt_u(
        AL,
        Measured::<f32>::new(1e4, 10.0).unwrap(),
        Measured::<f32>::exact(0.7),
        Measured::<f32>::exact(0.7),
        Measured::<f32>::exact(1.5),
    )
    .unwrap();
    let plain = zukauskas_tube_bank_nusselt(AL, 1e4_f32, 0.7, 0.7, 1.5)
        .unwrap()
        .value;
    assert_eq!(u.value.to_bits(), plain.to_bits());
}
