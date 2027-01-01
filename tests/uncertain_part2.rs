//! Tests of the `_u` and `_propagate` forms of `fin`, `flat_plate` and `horizontal_plate`
//! (part 2): replay of `tests/data/uncertain_reference.tsv`, bits, corners, jumps, limits.

use ricemath_ht_conv::fin::*;
use ricemath_ht_conv::flat_plate::*;
use ricemath_ht_conv::horizontal_plate::*;
use ricemath_ht_conv::{Error, Estimate, Measured, Propagated, UncertainError, WarningKind};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

type Plain = Result<Estimate<f64>, Error>;
type Prop<'a, const N: usize> =
    &'a dyn Fn(&[f64; N], &[f64; N]) -> Result<Propagated<f64, N>, UncertainError>;

/// One table row: the plain value, the value, gradient and `std_dev` of `_propagate` with
/// exact inputs, and its value with a 1e-4 relative `std_dev`.
struct Run {
    plain: f64,
    value: f64,
    gradient: Vec<f64>,
    std_exact: f64,
    value_sd: f64,
}

fn run_one<const N: usize>(plain: Plain, prop: Prop<'_, N>, a: [f64; N]) -> Run {
    let exact = prop(&a, &[0.0; N]).unwrap();
    let sd = a.map(|v| v * 1e-4);
    let with = prop(&a, &sd).unwrap();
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
    ($($name:literal, $n:literal, |$a:ident| $plain:expr, $prop:ident;)*) => {
        fn run(name: &str, x: &[f64]) -> Run {
            match name {
                $($name => {
                    let $a: [f64; $n] = x.try_into().unwrap();
                    run_one($plain, &|v, s| $prop(v, s, None), $a)
                })*
                other => panic!("unknown row {other}"),
            }
        }
    };
}

table! {
    "corrected_fin_length", 2, |a| corrected_fin_length(a[0], a[1]), corrected_fin_length_propagate;
    "overall_surface_efficiency", 3, |a| overall_surface_efficiency(a[0], a[1], a[2]), overall_surface_efficiency_propagate;
    "annular_fin_efficiency_adiabatic_tip", 2, |a| annular_fin_efficiency_adiabatic_tip(a[0], a[1]), annular_fin_efficiency_adiabatic_tip_propagate;
    "annular_fin_efficiency_convective_tip", 3, |a| annular_fin_efficiency_convective_tip(a[0], a[1], a[2]), annular_fin_efficiency_convective_tip_propagate;
    "flat_plate_laminar_local_nusselt", 2, |a| flat_plate_laminar_local_nusselt(a[0], a[1]), flat_plate_laminar_local_nusselt_propagate;
    "flat_plate_laminar_average_nusselt", 2, |a| flat_plate_laminar_average_nusselt(a[0], a[1]), flat_plate_laminar_average_nusselt_propagate;
    "flat_plate_turbulent_local_nusselt", 2, |a| flat_plate_turbulent_local_nusselt(a[0], a[1]), flat_plate_turbulent_local_nusselt_propagate;
    "flat_plate_mixed_average_nusselt", 3, |a| flat_plate_mixed_average_nusselt(a[0], a[1], a[2]), flat_plate_mixed_average_nusselt_propagate;
    "churchill_ozoe_flat_plate_local_nusselt", 2, |a| churchill_ozoe_flat_plate_local_nusselt(a[0], a[1]), churchill_ozoe_flat_plate_local_nusselt_propagate;
    "flat_plate_laminar_heat_flux_local_nusselt", 2, |a| flat_plate_laminar_heat_flux_local_nusselt(a[0], a[1]), flat_plate_laminar_heat_flux_local_nusselt_propagate;
    "flat_plate_turbulent_heat_flux_local_nusselt", 2, |a| flat_plate_turbulent_heat_flux_local_nusselt(a[0], a[1]), flat_plate_turbulent_heat_flux_local_nusselt_propagate;
    "churchill_ozoe_heat_flux_local_nusselt", 2, |a| churchill_ozoe_heat_flux_local_nusselt(a[0], a[1]), churchill_ozoe_heat_flux_local_nusselt_propagate;
    "unheated_start_laminar_factor", 1, |a| unheated_start_laminar_factor(a[0]).map(est), unheated_start_laminar_factor_propagate;
    "unheated_start_turbulent_factor", 1, |a| unheated_start_turbulent_factor(a[0]).map(est), unheated_start_turbulent_factor_propagate;
    "horizontal_plate_upper_hot_nusselt", 1, |a| horizontal_plate_upper_hot_nusselt(a[0]), horizontal_plate_upper_hot_nusselt_propagate;
    "horizontal_plate_lower_hot_nusselt", 1, |a| horizontal_plate_lower_hot_nusselt(a[0]), horizontal_plate_lower_hot_nusselt_propagate;
}

const PART2: [&str; 16] = [
    "corrected_fin_length",
    "overall_surface_efficiency",
    "annular_fin_efficiency_adiabatic_tip",
    "annular_fin_efficiency_convective_tip",
    "flat_plate_laminar_local_nusselt",
    "flat_plate_laminar_average_nusselt",
    "flat_plate_turbulent_local_nusselt",
    "flat_plate_mixed_average_nusselt",
    "churchill_ozoe_flat_plate_local_nusselt",
    "flat_plate_laminar_heat_flux_local_nusselt",
    "flat_plate_turbulent_heat_flux_local_nusselt",
    "churchill_ozoe_heat_flux_local_nusselt",
    "unheated_start_laminar_factor",
    "unheated_start_turbulent_factor",
    "horizontal_plate_upper_hot_nusselt",
    "horizontal_plate_lower_hot_nusselt",
];

/// Each derivative agrees with the mpmath value (relative 1e-9); the value has the bits of
/// the plain result; all inputs exact give `std_dev` 0.
#[test]
fn reference_replay_bits_and_exact() {
    let text = include_str!("data/uncertain_reference.tsv");
    let mut rows = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        if !PART2.contains(&c[0]) {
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
    assert_eq!(rows, 32);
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

fn mc_std(f: &dyn Fn(f64, f64) -> f64, x: [f64; 2], sd: [f64; 2], rho: f64) -> f64 {
    let mut rng = Normal(0x9e37_79b9_7f4a_7c15);
    let n = 100_000;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let (z1, z2) = (rng.next(), rng.next());
        let a = x[0] + sd[0] * z1;
        let b = x[1] + sd[1] * (rho * z1 + (1.0 - rho * rho).sqrt() * z2);
        let v = f(a, b);
        s += v;
        s2 += v * v;
    }
    let mean = s / f64::from(n);
    (s2 / f64::from(n) - mean * mean).sqrt()
}

fn ratio(a: f64, b: f64) -> f64 {
    (a / b - 1.0).abs()
}

/// A fixed-seed Monte Carlo run through the plain function for 5 functions, one with
/// correlated inputs.
#[test]
fn monte_carlo_five_functions() {
    let r = [[1.0, 0.8], [0.8, 1.0]];
    let sd = [1e3, 0.02];
    let x = [1e5, 0.7];
    let p = flat_plate_laminar_local_nusselt_propagate(&x, &sd, Some(&r)).unwrap();
    let f = |a, b| flat_plate_laminar_local_nusselt(a, b).unwrap().value;
    let mc = mc_std(&f, x, sd, 0.8);
    assert!(
        ratio(p.output.std_dev, mc) < 0.02,
        "{} vs {mc}",
        p.output.std_dev
    );
    let p0 = flat_plate_laminar_local_nusselt_propagate(&x, &sd, None).unwrap();
    assert!((p0.output.std_dev - p.output.std_dev).abs() > 1e-3 * p0.output.std_dev);

    let (x, sd) = ([1e6, 0.7], [1e4, 0.01]);
    let p = flat_plate_turbulent_local_nusselt_propagate(&x, &sd, None).unwrap();
    let f = |a, b| flat_plate_turbulent_local_nusselt(a, b).unwrap().value;
    assert!(ratio(p.output.std_dev, mc_std(&f, x, sd, 0.0)) < 0.02);

    let (x, sd) = ([1e5, 0.7], [1e3, 0.01]);
    let p = churchill_ozoe_flat_plate_local_nusselt_propagate(&x, &sd, None).unwrap();
    let f = |a, b| churchill_ozoe_flat_plate_local_nusselt(a, b).unwrap().value;
    assert!(ratio(p.output.std_dev, mc_std(&f, x, sd, 0.0)) < 0.02);

    let (x, sd) = ([1.0, 2.0], [0.01, 0.02]);
    let p = annular_fin_efficiency_adiabatic_tip_propagate(&x, &sd, None).unwrap();
    let f = |a, b| annular_fin_efficiency_adiabatic_tip(a, b).unwrap().value;
    assert!(ratio(p.output.std_dev, mc_std(&f, x, sd, 0.0)) < 0.02);

    let (x, sd) = ([0.05, 0.002], [0.001, 0.0001]);
    let p = corrected_fin_length_propagate(&x, &sd, None).unwrap();
    let f = |a, b| corrected_fin_length(a, b).unwrap().value;
    assert!(ratio(p.output.std_dev, mc_std(&f, x, sd, 0.0)) < 0.02);
}

/// The seam between the series and the Bessel form of the annular fin is a corner: the
/// result has the `near_limit` warning and a `std_dev` not less than 0.99 times Monte Carlo.
#[test]
fn annular_corner_warns_and_covers_monte_carlo() {
    for (x, rho) in [([1.0, 1.01], 0.0), ([1.0, 1.01], 0.9)] {
        let sd = [1e-3, 1e-3];
        let r = [[1.0, rho], [rho, 1.0]];
        let p = annular_fin_efficiency_adiabatic_tip_propagate(&x, &sd, Some(&r)).unwrap();
        let w = p.output.warning.expect("corner warning");
        assert_eq!(w.kind, WarningKind::NearLimit);
        let f = |a, b| annular_fin_efficiency_adiabatic_tip(a, b).unwrap().value;
        let mc = mc_std(&f, x, sd, rho);
        assert!(
            p.output.std_dev >= 0.99 * mc,
            "{} vs {mc}",
            p.output.std_dev
        );
    }
    let u =
        annular_fin_efficiency_convective_tip_u(m(1.0, 1e-3), m(1.01, 1e-3), m(0.1, 0.01)).unwrap();
    assert!(u.warning.is_some());
    // Equal radii: the plain value is 1; the slope is not calculated, so it is unavailable.
    let e = annular_fin_efficiency_adiabatic_tip_u(m(1.0, 0.01), m(1.0, 0.01));
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    let exact = annular_fin_efficiency_adiabatic_tip_u(m(1.0, 0.0), m(1.0, 0.0)).unwrap();
    assert_eq!((exact.value, exact.std_dev), (1.0, 0.0));
}

/// The `McAdams` seam at `ra = 1e7` is a jump: the only output is unavailable.
#[test]
fn horizontal_plate_jump_is_unavailable() {
    let e = horizontal_plate_upper_hot_nusselt_u(m(1e7, 1e5));
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    let e = horizontal_plate_upper_hot_nusselt_u(m(1.0001e7, 1e4));
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    assert!(horizontal_plate_upper_hot_nusselt_u(m(2e7, 1e4)).is_ok());
    let exact = horizontal_plate_upper_hot_nusselt_u(m(1e7, 0.0)).unwrap();
    assert_eq!(exact.std_dev, 0.0);
    let low = horizontal_plate_upper_hot_nusselt_u(m(5e6, 1e4)).unwrap();
    assert!(low.std_dev > 0.0 && low.warning.is_none());
}

/// Nominal +/- 2 standard deviations outside the range gives the warning that names the
/// input; a nominal value outside the plain range of validity is still the plain error.
#[test]
fn near_limit_names_the_input() {
    let w = |u: ricemath_ht_conv::Uncertain<f64>| u.warning.map(|w| (w.kind, w.input));
    let u = flat_plate_laminar_local_nusselt_u(m(4.9e5, 1e4), m(0.7, 0.01)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "re")));
    let u = flat_plate_laminar_local_nusselt_u(m(1e5, 1e3), m(0.61, 0.01)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "pr")));
    let u = flat_plate_turbulent_local_nusselt_u(m(5.1e5, 1e4), m(0.7, 0.01)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "re")));
    let u = flat_plate_mixed_average_nusselt_u(m(1e6, 1e3), m(0.7, 0.01), m(1.01e5, 1e3)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "re_c")));
    let u = horizontal_plate_lower_hot_nusselt_u(m(1.01e5, 1e3)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "ra")));
    let u = overall_surface_efficiency_u(m(0.99, 0.01), m(0.5, 0.01), m(1.0, 0.01)).unwrap();
    assert_eq!(w(u), Some((WarningKind::NearLimit, "fin_efficiency")));
    assert!(flat_plate_laminar_local_nusselt_u(m(1e6, 1.0), m(0.7, 0.01)).is_ok());
    assert!(matches!(
        overall_surface_efficiency_u(m(1.5, 0.01), m(0.5, 0.01), m(1.0, 0.01)),
        Err(UncertainError::Plain(_))
    ));
}

/// A bad `std_dev`, a bad correlation matrix and a point with no slope.
#[test]
fn bad_inputs_and_no_slope() {
    for s in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(Measured::new(1e5, s).is_err());
        let e = flat_plate_laminar_local_nusselt_propagate(&[1e5, 0.7], &[s, 0.0], None);
        assert!(matches!(e, Err(UncertainError::BadStdDev { .. })));
    }
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    let e = flat_plate_laminar_local_nusselt_propagate(&[1e5, 0.7], &[1.0, 0.1], Some(&bad));
    assert!(matches!(e, Err(UncertainError::BadCorrelation { .. })));
    let e = unheated_start_laminar_factor_u(m(0.0, 0.1));
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    let u = unheated_start_laminar_factor_u(m(0.0, 0.0)).unwrap();
    assert_eq!(u.std_dev, 0.0);
    let e = unheated_start_turbulent_factor_propagate(&[0.0], &[0.0], None);
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    let u = unheated_start_turbulent_factor_u(m(0.3, 0.01)).unwrap();
    assert!(u.std_dev > 0.0 && u.std_dev.is_finite());
}

/// The f32 forms keep the bits of the plain f32 result.
#[test]
fn f32_forms_keep_the_plain_bits() {
    let u = flat_plate_laminar_local_nusselt_u(
        Measured::<f32>::new(1e5, 100.0).unwrap(),
        Measured::<f32>::new(0.7, 0.01).unwrap(),
    )
    .unwrap();
    let plain = flat_plate_laminar_local_nusselt(1e5_f32, 0.7_f32)
        .unwrap()
        .value;
    assert_eq!(u.value.to_bits(), plain.to_bits());
    assert!(u.std_dev > 0.0);
}
