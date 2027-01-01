//! Tests of the `_u` and `_propagate` forms (numbers with an uncertainty).

use ricemath_ht_conv::annulus::*;
use ricemath_ht_conv::cylinder_sphere::*;
use ricemath_ht_conv::enclosure::*;
use ricemath_ht_conv::fin::*;
use ricemath_ht_conv::{Error, Estimate, Measured, UncertainError};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

/// Central difference of the plain function, for a check of the exact gradient.
fn fd<const N: usize>(
    f: &dyn Fn([f64; N]) -> Result<Estimate<f64>, Error>,
    x: [f64; N],
) -> [f64; N] {
    let mut g = [0.0; N];
    for i in 0..N {
        let h = x[i] * 1e-6;
        let (mut a, mut b) = (x, x);
        a[i] += h;
        b[i] -= h;
        g[i] = (f(a).unwrap().value - f(b).unwrap().value) / (2.0 * h);
    }
    g
}

type PlainFn<'a, const N: usize> = &'a dyn Fn([f64; N]) -> Result<Estimate<f64>, Error>;
type PropFn<'a, const N: usize> =
    &'a dyn Fn(
        &[f64; N],
        &[f64; N],
    ) -> Result<ricemath_ht_conv::Propagated<f64, N>, UncertainError>;

fn check<const N: usize>(name: &str, f: PlainFn<'_, N>, prop: PropFn<'_, N>, x: [f64; N]) {
    let sd = x.map(|v| v * 1e-4);
    let p = prop(&x, &sd).unwrap();
    assert_eq!(
        p.output.value.to_bits(),
        f(x).unwrap().value.to_bits(),
        "{name} bits"
    );
    let g = fd(f, x);
    for i in 0..N {
        let tol = 1e-5 * g[i].abs().max(1e-12);
        assert!(
            (p.gradient[i] - g[i]).abs() <= tol,
            "{name} d/dx{i}: {} vs {}",
            p.gradient[i],
            g[i]
        );
    }
    let zero = prop(&x, &[0.0; N]).unwrap();
    assert_eq!(zero.output.std_dev, 0.0, "{name} exact");
    assert_eq!(zero.gradient, p.gradient, "{name} gradient of exact inputs");
}

#[test]
fn gradients_match_differences_and_bits_equal_plain() {
    check(
        "cyl",
        &|[a, b, c]| concentric_cylinders_conductivity_ratio(a, b, c),
        &|v, s| concentric_cylinders_conductivity_ratio_propagate(v, s, None),
        [1e5, 0.7, 2.0],
    );
    check(
        "sph",
        &|[a, b, c]| concentric_spheres_conductivity_ratio(a, b, c),
        &|v, s| concentric_spheres_conductivity_ratio_propagate(v, s, None),
        [1e5, 0.7, 2.0],
    );
    check(
        "cb",
        &|[a, b]| churchill_bernstein_cylinder_nusselt(a, b),
        &|v, s| churchill_bernstein_cylinder_nusselt_propagate(v, s, None),
        [5e3, 0.7],
    );
    check(
        "zuk",
        &|[a, b, c]| zukauskas_cylinder_nusselt(a, b, c),
        &|v, s| zukauskas_cylinder_nusselt_propagate(v, s, None),
        [5e3, 0.7, 0.9],
    );
    check(
        "whit",
        &|[a, b, c]| whitaker_sphere_nusselt(a, b, c),
        &|v, s| whitaker_sphere_nusselt_propagate(v, s, None),
        [5e3, 0.9, 1.5],
    );
    check(
        "fand",
        &|[a, b]| fand_cylinder_nusselt(a, b),
        &|v, s| fand_cylinder_nusselt_propagate(v, s, None),
        [50.0, 0.7],
    );
    check(
        "perk",
        &|[a, b, c]| perkins_leppert_cylinder_nusselt(a, b, c),
        &|v, s| perkins_leppert_cylinder_nusselt_propagate(v, s, None),
        [5e3, 2.0, 1.2],
    );
    check(
        "san",
        &|[a, b]| sanitjai_goldstein_cylinder_nusselt(a, b),
        &|v, s| sanitjai_goldstein_cylinder_nusselt_propagate(v, s, None),
        [5e3, 2.0],
    );
    check(
        "holl",
        &|[a]| hollands_horizontal_enclosure_nusselt(a),
        &|v, s| hollands_horizontal_enclosure_nusselt_propagate(v, s, None),
        [1e4],
    );
}

#[test]
fn gradients_match_differences_part_2() {
    check(
        "holl_lo",
        &|[a]| hollands_horizontal_enclosure_nusselt(a),
        &|v, s| hollands_horizontal_enclosure_nusselt_propagate(v, s, None),
        [3000.0],
    );
    check(
        "globe",
        &|[a, b]| globe_dropkin_horizontal_enclosure_nusselt(a, b),
        &|v, s| globe_dropkin_horizontal_enclosure_nusselt_propagate(v, s, None),
        [1e6, 0.7],
    );
    check(
        "catt_lo",
        &|[a, b, c]| catton_vertical_enclosure_nusselt(a, b, c),
        &|v, s| catton_vertical_enclosure_nusselt_propagate(v, s, None),
        [1e5, 0.7, 1.2],
    );
    check(
        "catt_hi",
        &|[a, b, c]| catton_vertical_enclosure_nusselt(a, b, c),
        &|v, s| catton_vertical_enclosure_nusselt_propagate(v, s, None),
        [1e5, 0.7, 4.0],
    );
    check(
        "mac",
        &|[a, b, c]| macgregor_emery_vertical_enclosure_nusselt(a, b, c),
        &|v, s| macgregor_emery_vertical_enclosure_nusselt_propagate(v, s, None),
        [1e5, 5.0, 20.0],
    );
}

#[test]
fn gradients_match_differences_part_3() {
    check(
        "sfa",
        &|[a]| straight_fin_efficiency_adiabatic_tip(a),
        &|v, s| straight_fin_efficiency_adiabatic_tip_propagate(v, s, None),
        [1.3],
    );
    check(
        "pfa",
        &|[a]| pin_fin_efficiency_adiabatic_tip(a),
        &|v, s| pin_fin_efficiency_adiabatic_tip_propagate(v, s, None),
        [0.7],
    );
    for tip in [0.2, 1.0, 3.0] {
        check(
            "sfc",
            &|[a, b]| straight_fin_efficiency_convective_tip(a, b),
            &|v, s| straight_fin_efficiency_convective_tip_propagate(v, s, None),
            [1.3, tip],
        );
        check(
            "pfc",
            &|[a, b]| pin_fin_efficiency_convective_tip(a, b),
            &|v, s| pin_fin_efficiency_convective_tip_propagate(v, s, None),
            [0.7, tip],
        );
    }
}

/// A fixed-seed generator of normal numbers (xorshift and Box-Muller).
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

#[test]
fn monte_carlo_with_correlated_inputs() {
    let (x, sd, rho) = ([5e3, 2.0], [100.0, 0.1], 0.8);
    let r = [[1.0, rho], [rho, 1.0]];
    let p = sanitjai_goldstein_cylinder_nusselt_propagate(&x, &sd, Some(&r)).unwrap();
    let mc = mc_std(
        &|a, b| sanitjai_goldstein_cylinder_nusselt(a, b).unwrap().value,
        x,
        sd,
        rho,
    );
    assert!(
        (p.output.std_dev / mc - 1.0).abs() < 0.02,
        "{} vs {mc}",
        p.output.std_dev
    );
    let p0 = sanitjai_goldstein_cylinder_nusselt_propagate(&x, &sd, None).unwrap();
    assert!((p0.output.std_dev - p.output.std_dev).abs() > 1e-3 * p0.output.std_dev);
}

type Scalar2<'a> = &'a dyn Fn(f64, f64) -> f64;

#[test]
fn monte_carlo_smooth_functions() {
    let cases: [(Scalar2<'_>, Scalar2<'_>, [f64; 2]); 3] = [
        (
            &|a, b| fand_cylinder_nusselt(a, b).unwrap().value,
            &|a, b| {
                fand_cylinder_nusselt_u(m(a, 2.0), m(b, 0.02))
                    .unwrap()
                    .std_dev
            },
            [50.0, 0.7],
        ),
        (
            &|a, b| churchill_bernstein_cylinder_nusselt(a, b).unwrap().value,
            &|a, b| {
                churchill_bernstein_cylinder_nusselt_u(m(a, 100.0), m(b, 0.02))
                    .unwrap()
                    .std_dev
            },
            [5e3, 0.7],
        ),
        (
            &|a, b| {
                globe_dropkin_horizontal_enclosure_nusselt(a, b)
                    .unwrap()
                    .value
            },
            &|a, b| {
                globe_dropkin_horizontal_enclosure_nusselt_u(m(a, 1e4), m(b, 0.02))
                    .unwrap()
                    .std_dev
            },
            [1e6, 0.7],
        ),
    ];
    let sds = [[2.0, 0.02], [100.0, 0.02], [1e4, 0.02]];
    for ((f, u, x), sd) in cases.iter().zip(sds) {
        let mc = mc_std(f, *x, sd, 0.0);
        let s = u(x[0], x[1]);
        assert!((s / mc - 1.0).abs() < 0.02, "{s} vs {mc}");
    }
}

#[test]
fn corner_gives_warning_and_not_less_than_monte_carlo() {
    // Hollands at the seam ra = 1708 (a corner).
    let u = hollands_horizontal_enclosure_nusselt_u(m(1700.0, 200.0)).unwrap();
    assert_eq!(u.warning.unwrap().input, "ra");
    let mc = {
        let mut rng = Normal(12345);
        let (mut s, mut s2) = (0.0, 0.0);
        let n = 100_000;
        for _ in 0..n {
            let v = hollands_horizontal_enclosure_nusselt(1700.0 + 200.0 * rng.next())
                .unwrap()
                .value;
            s += v;
            s2 += v * v;
        }
        let mean = s / f64::from(n);
        (s2 / f64::from(n) - mean * mean).sqrt()
    };
    assert!(u.std_dev >= 0.99 * mc, "{} vs {mc}", u.std_dev);
    // Fin branch tip_parameter = ml.
    let f = straight_fin_efficiency_convective_tip_u(m(1.2, 0.1), m(1.2, 0.1)).unwrap();
    assert_eq!(f.warning.unwrap().input, "tip_parameter");
}

#[test]
fn jump_is_unavailable() {
    let e = catton_vertical_enclosure_nusselt_u(m(1e5, 1e3), m(0.7, 0.01), m(2.0, 0.2));
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    let e = zukauskas_cylinder_nusselt_u(m(1000.0, 50.0), m(0.7, 0.01), m(0.7, 0.01));
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    // Far from the seam it works, and with exact inputs there is no jump.
    assert!(zukauskas_cylinder_nusselt_u(m(5000.0, 50.0), m(0.7, 0.01), m(0.7, 0.01)).is_ok());
    assert_eq!(
        zukauskas_cylinder_nusselt_u(m(1000.0, 0.0), m(0.7, 0.0), m(0.7, 0.0))
            .unwrap()
            .std_dev,
        0.0
    );
}

#[test]
fn near_limit_names_the_input() {
    // re range of fand is [0.1, 1e5].
    let u = fand_cylinder_nusselt_u(m(0.12, 0.05), m(0.7, 0.01)).unwrap();
    assert_eq!(u.warning.unwrap().input, "re");
    let u = fand_cylinder_nusselt_u(m(50.0, 1.0), m(0.7, 0.01)).unwrap();
    assert!(u.warning.is_none());
    assert!(u.to_string().contains("+/-"));
    // Nominal value outside the domain is an error, as in the plain call.
    assert!(matches!(
        fand_cylinder_nusselt_u(m(-1.0, 0.1), m(0.7, 0.0)),
        Err(UncertainError::Plain(_))
    ));
}

#[test]
fn bad_inputs() {
    assert_eq!(
        Measured::new(1.0, -1.0).map_err(UncertainError::from),
        Err(UncertainError::BadStdDev { input: "" })
    );
    assert!(Measured::new(1.0, f64::NAN).is_err());
    assert_eq!(Measured::<f64>::exact(2.0).std_dev(), 0.0);
    let x = [50.0, 0.7];
    let sd = [1.0, 0.1];
    for r in [
        [[1.0, 0.5], [0.4, 1.0]],
        [[1.0, 0.5], [0.5, 0.9]],
        [[1.0, 1.5], [1.5, 1.0]],
    ] {
        assert!(matches!(
            fand_cylinder_nusselt_propagate(&x, &sd, Some(&r)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
    let r = [[1.0, 1.0], [1.0, 1.0]];
    assert!(fand_cylinder_nusselt_propagate(&x, &sd, Some(&r)).is_ok());
}

#[test]
fn f32_forms_keep_the_plain_bits() {
    let u = fand_cylinder_nusselt_u(
        Measured::new(50.0_f32, 1.0).unwrap(),
        Measured::exact(0.7_f32),
    )
    .unwrap();
    assert_eq!(
        u.value.to_bits(),
        fand_cylinder_nusselt(50.0_f32, 0.7_f32)
            .unwrap()
            .value
            .to_bits()
    );
    assert!(u.std_dev > 0.0);
}

/// The rows replayed by another test file.
fn replayed_elsewhere(name: &str) -> bool {
    [
        "annular_",
        "corrected_",
        "overall_",
        "flat_plate_",
        "churchill_ozoe",
        "unheated_",
        "horizontal_plate",
        // Part 3 rows, replayed by tests/uncertain_part3.rs.
        "sieder_tate_",
        "colburn_",
        "petukhov_",
        "seban_",
        "skupinski_",
        "lyon_",
        "hausen_",
        "vdi_",
        "shah_",
        "rectangular_",
        "dittus_",
        "gnielinski_",
        // Part 4 rows, replayed by tests/uncertain_part4.rs.
        "haaland_",
        "swamee_",
        "colebrook_",
        "churchill_chu",
        "churchill_sphere",
        "mixed_",
        "richardson_",
        "popiel_",
        "kuehn_",
        "zukauskas_tube",
        "tube_bank_",
    ]
    .iter()
    .any(|p| name.starts_with(p))
}

/// The value and the gradient of the exact-input propagate call named `name`.
fn exact_propagate(name: &str, x: &[f64]) -> (f64, Vec<f64>) {
    match (name, x) {
        ("concentric_cylinders_conductivity_ratio", &[a, b, d]) => {
            concentric_cylinders_conductivity_ratio_propagate(&[a, b, d], &[0.0; 3], None)
                .map(|p| (p.output.value, p.gradient.to_vec()))
                .unwrap()
        }
        ("concentric_spheres_conductivity_ratio", &[a, b, d]) => {
            concentric_spheres_conductivity_ratio_propagate(&[a, b, d], &[0.0; 3], None)
                .map(|p| (p.output.value, p.gradient.to_vec()))
                .unwrap()
        }
        ("churchill_bernstein_cylinder_nusselt", &[a, b]) => {
            churchill_bernstein_cylinder_nusselt_propagate(&[a, b], &[0.0; 2], None)
                .map(|p| (p.output.value, p.gradient.to_vec()))
                .unwrap()
        }
        ("zukauskas_cylinder_nusselt", &[a, b, d]) => {
            zukauskas_cylinder_nusselt_propagate(&[a, b, d], &[0.0; 3], None)
                .map(|p| (p.output.value, p.gradient.to_vec()))
                .unwrap()
        }
        ("whitaker_sphere_nusselt", &[a, b, d]) => {
            whitaker_sphere_nusselt_propagate(&[a, b, d], &[0.0; 3], None)
                .map(|p| (p.output.value, p.gradient.to_vec()))
                .unwrap()
        }
        ("fand_cylinder_nusselt", &[a, b]) => {
            fand_cylinder_nusselt_propagate(&[a, b], &[0.0; 2], None)
                .map(|p| (p.output.value, p.gradient.to_vec()))
                .unwrap()
        }
        ("perkins_leppert_cylinder_nusselt", &[a, b, d]) => {
            perkins_leppert_cylinder_nusselt_propagate(&[a, b, d], &[0.0; 3], None)
                .map(|p| (p.output.value, p.gradient.to_vec()))
                .unwrap()
        }
        ("sanitjai_goldstein_cylinder_nusselt", &[a, b]) => {
            sanitjai_goldstein_cylinder_nusselt_propagate(&[a, b], &[0.0; 2], None)
                .map(|p| (p.output.value, p.gradient.to_vec()))
                .unwrap()
        }
        ("hollands_horizontal_enclosure_nusselt", &[a]) => {
            hollands_horizontal_enclosure_nusselt_propagate(&[a], &[0.0], None)
                .map(|p| (p.output.value, p.gradient.to_vec()))
                .unwrap()
        }
        ("globe_dropkin_horizontal_enclosure_nusselt", &[a, b]) => {
            globe_dropkin_horizontal_enclosure_nusselt_propagate(&[a, b], &[0.0; 2], None)
                .map(|p| (p.output.value, p.gradient.to_vec()))
                .unwrap()
        }
        ("catton_vertical_enclosure_nusselt", &[a, b, d]) => {
            catton_vertical_enclosure_nusselt_propagate(&[a, b, d], &[0.0; 3], None)
                .map(|p| (p.output.value, p.gradient.to_vec()))
                .unwrap()
        }
        ("macgregor_emery_vertical_enclosure_nusselt", &[a, b, d]) => {
            macgregor_emery_vertical_enclosure_nusselt_propagate(&[a, b, d], &[0.0; 3], None)
                .map(|p| (p.output.value, p.gradient.to_vec()))
                .unwrap()
        }
        _ => exact_propagate_fins(name, x),
    }
}

/// The fin rows of [`exact_propagate`].
fn exact_propagate_fins(name: &str, x: &[f64]) -> (f64, Vec<f64>) {
    match (name, x) {
        ("straight_fin_efficiency_adiabatic_tip", &[a]) => {
            straight_fin_efficiency_adiabatic_tip_propagate(&[a], &[0.0], None)
                .map(|p| (p.output.value, p.gradient.to_vec()))
                .unwrap()
        }
        ("pin_fin_efficiency_adiabatic_tip", &[a]) => {
            pin_fin_efficiency_adiabatic_tip_propagate(&[a], &[0.0], None)
                .map(|p| (p.output.value, p.gradient.to_vec()))
                .unwrap()
        }
        ("straight_fin_efficiency_convective_tip", &[a, b]) => {
            straight_fin_efficiency_convective_tip_propagate(&[a, b], &[0.0; 2], None)
                .map(|p| (p.output.value, p.gradient.to_vec()))
                .unwrap()
        }
        ("pin_fin_efficiency_convective_tip", &[a, b]) => {
            pin_fin_efficiency_convective_tip_propagate(&[a, b], &[0.0; 2], None)
                .map(|p| (p.output.value, p.gradient.to_vec()))
                .unwrap()
        }
        other => panic!("unknown row {other:?}"),
    }
}

/// The derivatives agree with the mpmath values of `tools/oracle/uncertain_reference.py`.
#[test]
fn reference_derivatives_replay() {
    let text = include_str!("data/uncertain_reference.tsv");
    let mut rows = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        if replayed_elsewhere(c[0]) {
            continue; // replayed by tests/uncertain_part2.rs
        }
        let x: Vec<f64> = c[1].split(',').map(|v| v.parse().unwrap()).collect();
        let want: Vec<f64> = c[3].split(',').map(|v| v.parse().unwrap()).collect();
        let value: f64 = c[2].parse().unwrap();
        let got = exact_propagate(c[0], &x);
        let (v, g) = got;
        assert!(
            (v / value - 1.0).abs() < 1e-9,
            "{} value {v} vs {value}",
            c[0]
        );
        for (a, b) in g.iter().zip(&want) {
            assert!(
                (a - b).abs() <= 1e-9 * b.abs().max(1e-300),
                "{} {line}: {a} vs {b}",
                c[0]
            );
        }
        rows += 1;
    }
    assert_eq!(rows, 32);
}
