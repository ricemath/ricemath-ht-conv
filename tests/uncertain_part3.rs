//! Tests of the `_u` and `_propagate` forms of `internal_classic`, `internal_laminar` and
//! `internal_turbulent` (part 3): replay of `tests/data/uncertain_reference.tsv`, bits,
//! Monte Carlo, the Shah entry jumps, limits and bad inputs.

use ricemath_ht_conv::internal_classic::*;
use ricemath_ht_conv::internal_laminar::*;
use ricemath_ht_conv::internal_turbulent::*;
use ricemath_ht_conv::{
    Error, Estimate, HeatFlow, Measured, Propagated, UncertainError, WarningKind,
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

fn est(value: f64) -> Estimate<f64> {
    Estimate {
        value,
        out_of_range: None,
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

table! {
    "sieder_tate_turbulent_nusselt", 3, |a| sieder_tate_turbulent_nusselt(a[0], a[1], a[2]), |v, s| sieder_tate_turbulent_nusselt_propagate(v, s, None);
    "colburn_nusselt", 2, |a| colburn_nusselt(a[0], a[1]), |v, s| colburn_nusselt_propagate(v, s, None);
    "petukhov_nusselt", 3, |a| petukhov_nusselt(a[0], a[1], a[2]), |v, s| petukhov_nusselt_propagate(v, s, None);
    "seban_shimazaki_nusselt", 1, |a| seban_shimazaki_nusselt(a[0]), |v, s| seban_shimazaki_nusselt_propagate(v, s, None);
    "skupinski_nusselt", 1, |a| skupinski_nusselt(a[0]), |v, s| skupinski_nusselt_propagate(v, s, None);
    "lyon_nusselt", 1, |a| lyon_nusselt(a[0]), |v, s| lyon_nusselt_propagate(v, s, None);
    "hausen_nusselt", 3, |a| hausen_nusselt(a[0], a[1], a[2]), |v, s| hausen_nusselt_propagate(v, s, None);
    "sieder_tate_laminar_nusselt", 4, |a| sieder_tate_laminar_nusselt(a[0], a[1], a[2], a[3]), |v, s| sieder_tate_laminar_nusselt_propagate(v, s, None);
    "vdi_laminar_mean_nusselt_t", 3, |a| vdi_laminar_mean_nusselt_t(a[0], a[1], a[2]), |v, s| vdi_laminar_mean_nusselt_t_propagate(v, s, None);
    "shah_entry_mean_nusselt_t", 3, |a| shah_entry_mean_nusselt_t(a[0], a[1], a[2]), |v, s| shah_entry_mean_nusselt_t_propagate(v, s, None);
    "shah_london_rectangular_nusselt_t", 1, |a| shah_london_rectangular_nusselt_t(a[0]), |v, s| shah_london_rectangular_nusselt_t_propagate(v, s, None);
    "shah_london_rectangular_nusselt_h1", 1, |a| shah_london_rectangular_nusselt_h1(a[0]), |v, s| shah_london_rectangular_nusselt_h1_propagate(v, s, None);
    "rectangular_hydraulic_diameter", 2, |a| rectangular_hydraulic_diameter(a[0], a[1]).map(est), |v, s| rectangular_hydraulic_diameter_propagate(v, s, None);
    "dittus_boelter_nusselt:to_fluid", 2, |a| dittus_boelter_nusselt(a[0], a[1], HeatFlow::ToFluid), |v, s| dittus_boelter_nusselt_propagate(v, s, None, HeatFlow::ToFluid);
    "dittus_boelter_nusselt:from_fluid", 2, |a| dittus_boelter_nusselt(a[0], a[1], HeatFlow::FromFluid), |v, s| dittus_boelter_nusselt_propagate(v, s, None, HeatFlow::FromFluid);
    "gnielinski_nusselt", 3, |a| gnielinski_nusselt(a[0], a[1], a[2]), |v, s| gnielinski_nusselt_propagate(v, s, None);
    "petukhov_friction_factor", 1, |a| petukhov_friction_factor(a[0]), |v, s| petukhov_friction_factor_propagate(v, s, None);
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
    assert_eq!(rows, 35);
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
fn mc_std(f: &dyn Fn(&[f64; 3]) -> f64, x: [f64; 3], sd: [f64; 3], rho: f64) -> f64 {
    let mut rng = Normal(0x9e37_79b9_7f4a_7c15);
    let n = 100_000;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let (z1, z2, z3) = (rng.next(), rng.next(), rng.next());
        let a = [
            x[0] + sd[0] * z1,
            x[1] + sd[1] * (rho * z1 + (1.0 - rho * rho).sqrt() * z2),
            x[2] + sd[2] * z3,
        ];
        let v = f(&a);
        s += v;
        s2 += v * v;
    }
    let mean = s / f64::from(n);
    (s2 / f64::from(n) - mean * mean).sqrt()
}

fn close(a: f64, b: f64) -> bool {
    (a / b - 1.0).abs() < 0.02
}

/// A fixed-seed Monte Carlo run through the plain function for 5 functions, one with
/// correlated inputs.
#[test]
fn monte_carlo_five_functions() {
    let sd = [1e3, 0.02, 0.0];
    let r = [[1.0, 0.8], [0.8, 1.0]];
    let p = colburn_nusselt_propagate(&[1e5, 0.7], &[sd[0], sd[1]], Some(&r)).unwrap();
    let f = |a: &[f64; 3]| colburn_nusselt(a[0], a[1]).unwrap().value;
    let mc = mc_std(&f, [1e5, 0.7, 0.0], sd, 0.8);
    assert!(close(p.output.std_dev, mc), "{} vs {mc}", p.output.std_dev);
    let p0 = colburn_nusselt_propagate(&[1e5, 0.7], &[sd[0], sd[1]], None).unwrap();
    assert!((p0.output.std_dev - p.output.std_dev).abs() > 1e-3 * p0.output.std_dev);

    let (x, sd) = ([1e5, 0.7, 0.018], [1e3, 0.01, 1e-4]);
    let p = petukhov_nusselt_propagate(&x, &sd, None).unwrap();
    let f = |a: &[f64; 3]| petukhov_nusselt(a[0], a[1], a[2]).unwrap().value;
    assert!(close(p.output.std_dev, mc_std(&f, x, sd, 0.0)));

    let (x, sd) = ([1500.0, 7.0, 0.01], [20.0, 0.1, 1e-4]);
    let p = vdi_laminar_mean_nusselt_t_propagate(&x, &sd, None).unwrap();
    let f = |a: &[f64; 3]| vdi_laminar_mean_nusselt_t(a[0], a[1], a[2]).unwrap().value;
    assert!(close(p.output.std_dev, mc_std(&f, x, sd, 0.0)));

    let (x, sd) = ([1e5, 4.0, 0.03], [1e3, 0.1, 1e-3]);
    let p = gnielinski_nusselt_propagate(&x, &sd, None).unwrap();
    let f = |a: &[f64; 3]| gnielinski_nusselt(a[0], a[1], a[2]).unwrap().value;
    assert!(close(p.output.std_dev, mc_std(&f, x, sd, 0.0)));

    let (x, sd) = ([1e5, 0.7, 1.1], [1e3, 0.01, 0.02]);
    let p = sieder_tate_turbulent_nusselt_propagate(&x, &sd, None).unwrap();
    let f = |a: &[f64; 3]| {
        sieder_tate_turbulent_nusselt(a[0], a[1], a[2])
            .unwrap()
            .value
    };
    assert!(close(p.output.std_dev, mc_std(&f, x, sd, 0.0)));
}

/// The two seams of the Shah entry correlation (`gz = 200` and `gz = 1/0.03`) are jumps: the
/// only output is unavailable near them and normal away from them.
#[test]
fn shah_entry_jumps_are_unavailable() {
    for gz in [200.0, 203.0, 33.3333, 34.0] {
        let e = shah_entry_mean_nusselt_t_u(m(1000.0, 10.0), m(1.0, 0.0), m(gz / 1000.0, 0.0));
        assert!(matches!(e, Err(UncertainError::Unavailable(_))), "gz {gz}");
    }
    let far = shah_entry_mean_nusselt_t_u(m(1000.0, 10.0), m(1.0, 0.0), m(0.5, 0.0)).unwrap();
    assert!(far.std_dev > 0.0 && far.warning.is_none());
    let exact = shah_entry_mean_nusselt_t_u(m(1000.0, 0.0), m(1.0, 0.0), m(0.2, 0.0)).unwrap();
    assert_eq!(exact.std_dev, 0.0);
    // Linked inputs: re and pr move together, so gz has a large standard deviation.
    let r = [[1.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let e =
        shah_entry_mean_nusselt_t_propagate(&[1000.0, 1.0, 0.205], &[10.0, 0.01, 0.0], Some(&r));
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
}

/// Nominal +/- 2 standard deviations outside the range gives the warning that names the
/// input; a nominal value outside the plain range is still the plain error.
#[test]
fn near_limit_names_the_input() {
    let w = |u: ricemath_ht_conv::Uncertain<f64>| u.warning.map(|w| (w.kind, w.input));
    let u = colburn_nusselt_u(m(1.01e4, 100.0), m(1.0, 0.01)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "re")));
    let u = colburn_nusselt_u(m(1e5, 100.0), m(0.71, 0.01)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "pr")));
    let u = lyon_nusselt_u(m(101.0, 1.0)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "pe")));
    let u = shah_london_rectangular_nusselt_t_u(m(0.99, 0.01)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "aspect")));
    let u = gnielinski_nusselt_u(m(1e5, 1e3), m(4.0, 0.1), m(0.02, 0.0)).unwrap();
    assert!(u.warning.is_none());
    let u = petukhov_friction_factor_u(m(3030.0, 20.0)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "re")));
    let u = dittus_boelter_nusselt_u(m(1.01e4, 100.0), m(4.0, 0.1), HeatFlow::FromFluid).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "re")));
    assert!(matches!(
        shah_london_rectangular_nusselt_h1_u(m(1.5, 0.01)),
        Err(UncertainError::Plain(_))
    ));
    let u =
        sieder_tate_laminar_nusselt_u(m(2290.0, 10.0), m(7.0, 0.1), m(0.05, 0.001), m(1.1, 0.01))
            .unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "re")));
}

/// A bad `std_dev`, a bad correlation matrix, and plain errors that stay plain errors.
#[test]
fn bad_inputs_and_plain_errors() {
    for s in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(Measured::new(1e5, s).is_err());
        let e = colburn_nusselt_propagate(&[1e5, 0.7], &[s, 0.0], None);
        assert!(matches!(e, Err(UncertainError::BadStdDev { .. })));
        let e = dittus_boelter_nusselt_propagate(&[1e5, 0.7], &[0.0, s], None, HeatFlow::ToFluid);
        assert!(matches!(e, Err(UncertainError::BadStdDev { .. })));
    }
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    let e = colburn_nusselt_propagate(&[1e5, 0.7], &[1.0, 0.1], Some(&bad));
    assert!(matches!(e, Err(UncertainError::BadCorrelation { .. })));
    let e = rectangular_hydraulic_diameter_u(m(0.0, 0.1), m(1.0, 0.1));
    assert!(matches!(e, Err(UncertainError::Plain(_))));
    let u = rectangular_hydraulic_diameter_u(m(0.02, 0.001), m(0.05, 0.001)).unwrap();
    assert!(u.std_dev > 0.0 && u.std_dev.is_finite());
    assert!(matches!(
        gnielinski_nusselt_u(m(900.0, 1.0), m(4.0, 0.1), m(0.03, 0.001)),
        Err(UncertainError::Plain(_))
    ));
}

/// At `d_over_l = 0` the exact point gives the plain value with `std_dev` 0.
#[test]
fn zero_gz_exact_point() {
    let u = hausen_nusselt_u(m(1500.0, 0.0), m(7.0, 0.0), m(0.0, 0.0)).unwrap();
    assert_eq!((u.value, u.std_dev), (3.66, 0.0));
    let u = shah_entry_mean_nusselt_t_u(m(1000.0, 0.0), m(7.0, 0.0), m(0.0, 0.0)).unwrap();
    assert_eq!((u.value, u.std_dev), (3.657, 0.0));
}

/// The f32 forms keep the bits of the plain f32 result.
#[test]
fn f32_forms_keep_the_plain_bits() {
    let u = colburn_nusselt_u(
        Measured::<f32>::new(1e5, 100.0).unwrap(),
        Measured::<f32>::new(0.7, 0.01).unwrap(),
    )
    .unwrap();
    let plain = colburn_nusselt(1e5_f32, 0.7_f32).unwrap().value;
    assert_eq!(u.value.to_bits(), plain.to_bits());
    assert!(u.std_dev > 0.0);
}
