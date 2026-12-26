//! SVERIF-2: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, made by
//! `tools/sverif/fresh_points.py`) replayed through the public functions in f64 and f32,
//! with the route tolerance of `tests/common/` (`k * eps * scale`, `k` the largest `k` of the
//! fixture rows of the function), plus error-path checks over the same inputs.

mod common;

use ricemath_ht_conv::*;
use ricemath_ht_conv::{
    cylinder_sphere::*, flat_plate::*, internal_classic::*, internal_laminar::*,
    internal_turbulent::*, natural_external::*,
};

type Out<T> = Result<Estimate<T>, Error>;

fn layout(v: &str) -> TubeLayout {
    match v {
        "aligned" => TubeLayout::Aligned,
        "staggered" => TubeLayout::Staggered,
        other => panic!("not a tube layout: {other}"),
    }
}

fn flow(v: &str) -> HeatFlow {
    match v {
        "to_fluid" => HeatFlow::ToFluid,
        "from_fluid" => HeatFlow::FromFluid,
        other => panic!("not a heat flow: {other}"),
    }
}

/// Calls the function `name`; `None` when the name is not known to this table.
fn call<T: Float>(name: &str, v: &str, a: &[T]) -> Option<Out<T>> {
    Some(match name {
        "dittus_boelter_nusselt" => dittus_boelter_nusselt(a[0], a[1], flow(v)),
        "gnielinski_nusselt" => gnielinski_nusselt(a[0], a[1], a[2]),
        "petukhov_friction_factor" => petukhov_friction_factor(a[0]),
        "hausen_nusselt" => hausen_nusselt(a[0], a[1], a[2]),
        "sieder_tate_laminar_nusselt" => sieder_tate_laminar_nusselt(a[0], a[1], a[2], a[3]),
        "sieder_tate_turbulent_nusselt" => sieder_tate_turbulent_nusselt(a[0], a[1], a[2]),
        "colburn_nusselt" => colburn_nusselt(a[0], a[1]),
        "petukhov_nusselt" => petukhov_nusselt(a[0], a[1], a[2]),
        "flat_plate_laminar_local_nusselt" => flat_plate_laminar_local_nusselt(a[0], a[1]),
        "flat_plate_laminar_average_nusselt" => flat_plate_laminar_average_nusselt(a[0], a[1]),
        "flat_plate_turbulent_local_nusselt" => flat_plate_turbulent_local_nusselt(a[0], a[1]),
        "flat_plate_mixed_average_nusselt" => flat_plate_mixed_average_nusselt(a[0], a[1], a[2]),
        "churchill_ozoe_flat_plate_local_nusselt" => {
            churchill_ozoe_flat_plate_local_nusselt(a[0], a[1])
        }
        "churchill_bernstein_cylinder_nusselt" => churchill_bernstein_cylinder_nusselt(a[0], a[1]),
        "zukauskas_cylinder_nusselt" => zukauskas_cylinder_nusselt(a[0], a[1], a[2]),
        "whitaker_sphere_nusselt" => whitaker_sphere_nusselt(a[0], a[1], a[2]),
        "zukauskas_tube_bank_nusselt" => {
            zukauskas_tube_bank_nusselt(layout(v), a[0], a[1], a[2], a[3])
        }
        "tube_bank_max_velocity_ratio" => tube_bank_max_velocity_ratio(layout(v), a[0], a[1]),
        "churchill_chu_vertical_plate_nusselt" => churchill_chu_vertical_plate_nusselt(a[0], a[1]),
        "churchill_chu_vertical_plate_laminar_nusselt" => {
            churchill_chu_vertical_plate_laminar_nusselt(a[0], a[1])
        }
        "churchill_chu_horizontal_cylinder_nusselt" => {
            churchill_chu_horizontal_cylinder_nusselt(a[0], a[1])
        }
        "churchill_sphere_natural_nusselt" => churchill_sphere_natural_nusselt(a[0], a[1]),
        "horizontal_plate_upper_hot_nusselt" => horizontal_plate_upper_hot_nusselt(a[0]),
        "horizontal_plate_lower_hot_nusselt" => horizontal_plate_lower_hot_nusselt(a[0]),
        "hollands_horizontal_enclosure_nusselt" => hollands_horizontal_enclosure_nusselt(a[0]),
        "globe_dropkin_horizontal_enclosure_nusselt" => {
            globe_dropkin_horizontal_enclosure_nusselt(a[0], a[1])
        }
        "catton_vertical_enclosure_nusselt" => catton_vertical_enclosure_nusselt(a[0], a[1], a[2]),
        "macgregor_emery_vertical_enclosure_nusselt" => {
            macgregor_emery_vertical_enclosure_nusselt(a[0], a[1], a[2])
        }
        "concentric_cylinders_conductivity_ratio" => {
            concentric_cylinders_conductivity_ratio(a[0], a[1], a[2])
        }
        "concentric_spheres_conductivity_ratio" => {
            concentric_spheres_conductivity_ratio(a[0], a[1], a[2])
        }
        _ => return call_more(name, v, a),
    })
}

/// The functions whose generators are `tools/oracle/gen_*.py` (second dispatch table).
fn call_more<T: Float>(name: &str, v: &str, a: &[T]) -> Option<Out<T>> {
    Some(match name {
        "colebrook_friction_factor" => colebrook_friction_factor(a[0], a[1]),
        "haaland_friction_factor" => haaland_friction_factor(a[0], a[1]),
        "swamee_jain_friction_factor" => swamee_jain_friction_factor(a[0], a[1]),
        "mixed_convection_nusselt" => mixed_convection_nusselt(a[0], a[1], a[2], v == "assisting"),
        "richardson_number" => richardson_number(a[0], a[1]),
        _ if is_new_family(name) => return call_new(name, v, a),
        "rectangular_hydraulic_diameter" => rectangular_hydraulic_diameter(a[0], a[1]).map(plain),
        "shah_london_rectangular_nusselt_t" => shah_london_rectangular_nusselt_t(a[0]),
        "shah_london_rectangular_nusselt_h1" => shah_london_rectangular_nusselt_h1(a[0]),
        "seban_shimazaki_nusselt" => seban_shimazaki_nusselt(a[0]),
        "skupinski_nusselt" => skupinski_nusselt(a[0]),
        "lyon_nusselt" => lyon_nusselt(a[0]),
        "vdi_laminar_mean_nusselt_t" => vdi_laminar_mean_nusselt_t(a[0], a[1], a[2]),
        "shah_entry_mean_nusselt_t" => shah_entry_mean_nusselt_t(a[0], a[1], a[2]),
        "fand_cylinder_nusselt" => fand_cylinder_nusselt(a[0], a[1]),
        "perkins_leppert_cylinder_nusselt" => perkins_leppert_cylinder_nusselt(a[0], a[1], a[2]),
        "sanitjai_goldstein_cylinder_nusselt" => sanitjai_goldstein_cylinder_nusselt(a[0], a[1]),
        "flat_plate_laminar_heat_flux_local_nusselt" => {
            flat_plate_laminar_heat_flux_local_nusselt(a[0], a[1])
        }
        "flat_plate_turbulent_heat_flux_local_nusselt" => {
            flat_plate_turbulent_heat_flux_local_nusselt(a[0], a[1])
        }
        "churchill_ozoe_heat_flux_local_nusselt" => {
            churchill_ozoe_heat_flux_local_nusselt(a[0], a[1])
        }
        "unheated_start_laminar_factor" => unheated_start_laminar_factor(a[0]).map(plain),
        "unheated_start_turbulent_factor" => unheated_start_turbulent_factor(a[0]).map(plain),
        "popiel_churchill_vertical_cylinder_nusselt" => {
            popiel_churchill_vertical_cylinder_nusselt(a[0], a[1], a[2])
        }
        "kuehn_goldstein_horizontal_cylinder_nusselt" => {
            kuehn_goldstein_horizontal_cylinder_nusselt(a[0], a[1])
        }
        "zukauskas_row_correction" => {
            let rows = (0..=20_u32).find(|r| f64::from(*r).to_bits() == a[0].to_f64().to_bits());
            zukauskas_row_correction(layout(v), rows.unwrap_or(0))
        }
        _ => return None,
    })
}

/// Wraps a plain value of a helper function as an in-range estimate.
fn plain<T>(value: T) -> Estimate<T> {
    Estimate {
        value,
        out_of_range: None,
    }
}

/// One fresh row: function, variant, inputs, oracle value, scale, upstream value.
struct Point {
    name: String,
    variant: String,
    args: Vec<f64>,
    o: f64,
    scale: f64,
    x: Option<f64>,
}

fn points() -> Vec<Point> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    let mut lines = text.lines();
    assert!(
        lines
            .next()
            .is_some_and(|l| l.starts_with("# generator: tools/sverif/fresh_points.py"))
    );
    lines.next();
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Point {
                name: f[0].to_string(),
                variant: f[1].to_string(),
                args: f[2..7].iter().filter_map(|s| common::opt(s)).collect(),
                o: common::num(f[7]),
                scale: common::num(f[8]),
                x: common::opt(f[9]),
            }
        })
        .collect()
}

/// The largest `k` of the fixture rows of `name` in the file of `T`.
fn max_k(t: &common::Table, name: &str) -> f64 {
    let (fc, kc) = (t.col("function"), t.col("k"));
    t.rows
        .iter()
        .filter(|r| r[fc] == name)
        .filter_map(|r| common::opt(&r[kc]))
        .fold(0.0, f64::max)
}

fn fresh<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let mut failures = Vec::new();
    let table = common::Table::read::<T>();
    for p in points().into_iter().filter(|p| !p.name.ends_with("_u")) {
        let a: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
        assert!(
            a.iter()
                .zip(&p.args)
                .all(|(t, v)| t.to_f64().to_bits() == v.to_bits()),
            "{}: input not exact",
            p.name
        );
        let got =
            call::<T>(&p.name, &p.variant, &a).unwrap_or_else(|| panic!("unknown {}", p.name));
        // Functions with their own generators have no row in the main fixture: k = 64.
        let k = match max_k(&table, &p.name) {
            k if k > 0.0 => k,
            _ => 64.0,
        };
        let bound = k * eps * p.scale;
        match got {
            Ok(est) => {
                let y = est.value.to_f64();
                if (y - p.o).abs() > bound || y.is_nan() {
                    failures.push(format!(
                        "{} {:?}: got {y:e}, oracle {:e}, bound {bound:e}",
                        p.name, p.args, p.o
                    ));
                }
                if let Some(x) = p.x
                    && (y - x).abs() > bound + (x - p.o).abs()
                {
                    failures.push(format!("{} {:?}: route X {x:e}, got {y:e}", p.name, p.args));
                }
            }
            Err(e) => failures.push(format!("{} {:?}: error {e:?}", p.name, p.args)),
        }
    }
    assert!(
        failures.is_empty(),
        "{} failed points:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn fresh_points_f64() {
    fresh::<f64>();
}

#[test]
fn fresh_points_f32() {
    fresh::<f32>();
}

#[test]
fn fresh_points_have_at_least_three_inputs() {
    let pts = points();
    assert!(pts.len() >= 100);
    let mut names: Vec<&str> = pts.iter().map(|p| p.name.as_str()).collect();
    names.dedup();
    for n in &names {
        let count = pts.iter().filter(|p| p.name == *n).count();
        assert!(count >= 3, "{n}: only {count} fresh points");
    }
}

fn bad_input<T: Float>(bad: f64) {
    for p in points() {
        // `rows` is an integer argument: a float probe does not apply to it.
        if p.name == "zukauskas_row_correction" {
            continue;
        }
        for i in 0..p.args.len() {
            if p.name == "tube_bank_max_velocity_ratio"
                && bad.to_bits() == (-1.0_f64).to_bits()
                && i == 1
            {
                continue;
            }
            let mut a: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
            a[i] = T::from_f64(bad);
            let got = call::<T>(&p.name, &p.variant, &a).unwrap();
            assert!(
                matches!(got, Err(Error::InvalidInput { .. })),
                "{} arg {i} = {bad}: {got:?}",
                p.name
            );
        }
    }
}

#[test]
fn nan_and_infinity_are_invalid_input() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        bad_input::<f64>(bad);
        bad_input::<f32>(bad);
    }
}

#[test]
fn negative_input_is_invalid_input() {
    bad_input::<f64>(-1.0);
    bad_input::<f32>(-1.0);
}

#[test]
fn replay_helper_still_accepts_the_fixture_rows() {
    let r = common::replay::<f64, _>("petukhov_friction_factor", |_, a| {
        petukhov_friction_factor(a[0])
    });
    assert!(r.rows > 0);
}

/// F1: independent fresh-point coverage must include every spec-backed function.
#[test]
fn fresh_points_cover_spec_inventory() {
    let mut covered: std::collections::BTreeSet<String> =
        points().into_iter().map(|p| p.name).collect();
    // Fin and private Bessel references are generated independently of the
    // original fixture grids and replayed by tests/fin.rs and tests/bessel_mod.rs.
    for data in [
        include_str!("data/fin/fin.tsv"),
        include_str!("data/fin/bessel_mod.tsv"),
        include_str!("data/phase_change/phase_change.tsv"),
    ] {
        covered.extend(
            data.lines()
                .filter(|line| !line.starts_with('#'))
                .skip(1)
                .map(|line| line.split('\t').next().unwrap().to_string()),
        );
    }
    let mut missing = std::collections::BTreeSet::new();
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/spec")).unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        for line in text.lines() {
            if let Some(names) = line.strip_prefix("functions: [") {
                for name in names.trim_end_matches(']').split(',').map(str::trim) {
                    if !covered.contains(name) {
                        missing.insert(name.to_string());
                    }
                }
            }
        }
    }
    assert!(
        missing.is_empty(),
        "F1: missing fresh oracle coverage: {missing:?}"
    );
}

/// F2: D2.23 requires coefficient-based f32 evaluation to round once from f64.
#[test]
fn dittus_boelter_f32_rounds_once() {
    for p in points()
        .iter()
        .filter(|p| p.name == "dittus_boelter_nusselt")
    {
        let args32: Vec<f32> = p
            .args
            .iter()
            .map(|&a| <f32 as Float>::from_f64(a))
            .collect();
        let actual = call::<f32>(&p.name, &p.variant, &args32).unwrap().unwrap();
        let exponent = match flow(&p.variant) {
            HeatFlow::ToFluid => 0.4,
            HeatFlow::FromFluid => 0.3,
            _ => panic!("unsupported heat flow"),
        };
        let independent = 0.023 * libm::pow(p.args[0], 0.8) * libm::pow(p.args[1], exponent);
        let rounded = <f32 as Float>::from_f64(independent);
        assert_eq!(
            actual.value.to_bits(),
            rounded.to_bits(),
            "F2: {:?}",
            p.args
        );
    }
}

// ---- SVERIF-FIX-R3-1: edge and property probes for D3 and D4 (both precisions) ----

/// The next (`up`) or previous representable positive value of `x` in the type `T`.
fn step<T: Float>(x: T, up: bool) -> T {
    let d: i64 = if up { 1 } else { -1 };
    if T::MANTISSA_DIGITS == 24 {
        let b = i64::from(<f32 as Float>::from_f64(x.to_f64()).to_bits()) + d;
        T::from_f64(f64::from(f32::from_bits(u32::try_from(b).unwrap())))
    } else {
        let b = i64::try_from(x.to_f64().to_bits()).unwrap() + d;
        T::from_f64(f64::from_bits(u64::try_from(b).unwrap()))
    }
}

/// D3.1: zero, signed zero, subnormal, `MIN_POSITIVE` and `MAX` in each argument either give an
/// error or a finite, nonnegative value; a value is never NaN or infinite.
fn edge_values<T: Float>() {
    let specials = [
        T::ZERO,
        -T::ZERO,
        T::MIN_POSITIVE * T::EPSILON,
        T::MIN_POSITIVE,
        T::MAX,
    ];
    let mut failures = Vec::new();
    for p in points() {
        if p.name == "zukauskas_row_correction" {
            continue;
        }
        for i in 0..p.args.len() {
            for &s in &specials {
                let mut a: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
                a[i] = s;
                match call::<T>(&p.name, &p.variant, &a).unwrap() {
                    Ok(e) if !e.value.is_finite() || e.value < T::ZERO => {
                        failures.push(format!(
                            "{} arg {i} = {:e}: {:e}",
                            p.name,
                            s.to_f64(),
                            e.value.to_f64()
                        ));
                    }
                    _ => {}
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn edge_zero_subnormal_extreme_give_finite_or_error() {
    edge_values::<f64>();
    edge_values::<f32>();
}

/// The argument name of an `InvalidInput` outcome.
fn invalid_name<T: Float>(p: &Point, a: &[T]) -> &'static str {
    match call::<T>(&p.name, &p.variant, a).unwrap() {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{} {:?}: not InvalidInput: {other:?}", p.name, p.args),
    }
}

/// D3.2: with two invalid arguments, the error names the first one in signature order.
fn first_error_order<T: Float>() {
    for p in points() {
        if p.name == "zukauskas_row_correction" {
            continue;
        }
        let n = p.args.len();
        for i in 0..n {
            let mut one: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
            one[i] = T::NAN;
            let first = invalid_name(&p, &one);
            for j in i + 1..n {
                let mut two = one.clone();
                two[j] = T::NAN;
                assert_eq!(invalid_name(&p, &two), first, "{} args {i},{j}", p.name);
            }
        }
    }
}

#[test]
fn first_invalid_argument_is_reported_first() {
    first_error_order::<f64>();
    first_error_order::<f32>();
}

/// `true` when the outcome is a value with no out-of-range flag.
fn flag<T: Float>(r: Out<T>) -> bool {
    r.unwrap().out_of_range.is_none()
}

/// D3.3: inclusive range endpoints: in range at the bound, flagged at the outer neighbour,
/// in range at the inner neighbour; flagged values stay finite and positive.
fn range_neighbours<T: Float>() {
    type Lm<T> = fn(T) -> Out<T>;
    let one = T::ONE;
    // Richardson Ri = gr / 1 with bounds [0.1, 10].
    for (b, outer_up) in [(0.1, false), (10.0, true)] {
        let x = T::from_f64(b);
        assert!(flag(richardson_number(x, one)), "Ri at {b}");
        assert!(
            !flag(richardson_number(step(x, outer_up), one)),
            "Ri outside {b}"
        );
        assert!(
            flag(richardson_number(step(x, !outer_up), one)),
            "Ri inside {b}"
        );
    }
    // Liquid metal Pe in [100, 1e4].
    let lm: [Lm<T>; 3] = [seban_shimazaki_nusselt, skupinski_nusselt, lyon_nusselt];
    for f in lm {
        for (b, outer_up) in [(100.0, false), (1e4, true)] {
            let x = T::from_f64(b);
            assert!(flag(f(x)));
            let out = f(step(x, outer_up)).unwrap();
            assert!(out.out_of_range.is_some() && out.value > T::ZERO && out.value.is_finite());
            assert!(flag(f(step(x, !outer_up))));
        }
    }
    // Mixed convection exponent in [3, 4].
    let (f, n) = (T::from_f64(10.0), T::from_f64(5.0));
    for (b, outer_up) in [(3.0, false), (4.0, true)] {
        let x = T::from_f64(b);
        assert!(flag(mixed_convection_nusselt(f, n, x, true)));
        assert!(!flag(mixed_convection_nusselt(
            f,
            n,
            step(x, outer_up),
            true
        )));
        assert!(flag(mixed_convection_nusselt(
            f,
            n,
            step(x, !outer_up),
            true
        )));
    }
}

#[test]
fn range_endpoints_and_neighbours() {
    range_neighbours::<f64>();
    range_neighbours::<f32>();
}

/// D3.6, D3.17: discontinuities. The Petukhov friction pole switches once from `NoValue` to a
/// finite positive value; the upper-hot plate at Ra = 1e7 takes the quarter-power branch.
fn discontinuities<T: Float>() {
    let pole = (T::from_f64(1.64) / T::from_f64(0.790)).exp();
    let mut x = pole;
    for _ in 0..8 {
        x = step(x, false);
    }
    let mut seen_value = false;
    for _ in 0..17 {
        match petukhov_friction_factor(x) {
            Ok(e) => {
                assert!(e.value.is_finite() && e.value > T::ZERO);
                seen_value = true;
            }
            Err(Error::NoValue { .. }) => assert!(!seen_value, "NoValue after a value"),
            Err(e) => panic!("pole: {e:?}"),
        }
        x = step(x, true);
    }
    assert!(seen_value);
    let ra = T::from_f64(1e7);
    let at = horizontal_plate_upper_hot_nusselt(ra).unwrap().value;
    let below = horizontal_plate_upper_hot_nusselt(step(ra, false))
        .unwrap()
        .value;
    let above = horizontal_plate_upper_hot_nusselt(step(ra, true))
        .unwrap()
        .value;
    let rel = |a: T, b: T| ((a - b) / b).abs().to_f64();
    let eps = T::EPSILON.to_f64();
    assert!(
        rel(at, below) < 8.0 * eps,
        "Ra = 1e7 is not on the quarter-power side"
    );
    assert!(rel(above, at) > 1e3 * eps, "no branch jump above Ra = 1e7");
    for f in [
        horizontal_plate_upper_hot_nusselt::<T>,
        horizontal_plate_lower_hot_nusselt::<T>,
    ] {
        assert!(matches!(f(T::ZERO), Err(Error::NoValue { .. }) | Ok(_)));
    }
    // D3.5: Gnielinski at Re = 1000 has no value.
    assert!(matches!(
        gnielinski_nusselt(T::from_f64(1000.0), one_t(), T::from_f64(0.03)),
        Err(Error::NoValue { .. })
    ));
}

fn one_t<T: Float>() -> T {
    T::ONE
}

#[test]
fn discontinuities_pole_and_branch_switch() {
    discontinuities::<f64>();
    discontinuities::<f32>();
}

/// D3.20: Colebrook gives `NoValue` (not a non-finite value) where Newton does not converge,
/// and converges to a positive value at zero roughness in the common range.
fn colebrook<T: Float>() {
    let tiny = T::MIN_POSITIVE * T::EPSILON;
    for re in [tiny, T::MIN_POSITIVE] {
        match colebrook_friction_factor(re, T::from_f64(0.01)) {
            Err(Error::NoValue { .. }) => {}
            Ok(e) => assert!(e.value.is_finite() && e.value > T::ZERO),
            Err(e) => panic!("colebrook tiny re: {e:?}"),
        }
    }
    assert!(matches!(
        colebrook_friction_factor(T::MIN_POSITIVE * T::EPSILON, T::from_f64(0.01)),
        Err(Error::NoValue { .. })
    ));
    let fd = colebrook_friction_factor(T::from_f64(1e5), T::ZERO).unwrap();
    assert!(fd.in_range() && fd.value > T::ZERO);
}

#[test]
fn colebrook_non_convergence_is_no_value() {
    colebrook::<f64>();
    colebrook::<f32>();
}

/// D3.23, D4.22: opposing mixed convection with natural >= forced is `NoValue`; assisting is
/// symmetric and tends to the forced value as the natural value tends to zero.
fn mixed<T: Float>() {
    let t = T::from_f64;
    for e in [3.0, 3.5, 4.0] {
        for nat in [10.0, 10.5, 20.0] {
            assert!(
                matches!(
                    mixed_convection_nusselt(t(10.0), t(nat), t(e), false),
                    Err(Error::NoValue { .. })
                ),
                "opposing {nat} exponent {e}"
            );
        }
        let v = mixed_convection_nusselt(t(10.0), t(5.0), t(e), false)
            .unwrap()
            .value;
        assert!(v > T::ZERO && v < t(10.0));
        let ab = mixed_convection_nusselt(t(10.0), t(5.0), t(e), true)
            .unwrap()
            .value;
        let ba = mixed_convection_nusselt(t(5.0), t(10.0), t(e), true)
            .unwrap()
            .value;
        assert!(((ab - ba) / ab).abs() < t(16.0) * T::EPSILON);
        let small = mixed_convection_nusselt(t(10.0), t(1e-6), t(e), true)
            .unwrap()
            .value;
        assert!(((small - t(10.0)) / t(10.0)).abs() < t(16.0) * T::EPSILON);
    }
}

#[test]
fn opposing_mixed_convection_no_value() {
    mixed::<f64>();
    mixed::<f32>();
}

/// D3.10, D4.7: mixed flat plate at Re = `Re_c` equals the laminar mean; D3.14, D4.13: row
/// correction rejects zero rows, does not fall, and is 1 at 20 rows and at `u32::MAX`.
/// D4.20: hydraulic diameter is symmetric and scales with its arguments.
fn identities<T: Float>() {
    let t = T::from_f64;
    for re in [1e4, 5e5, 1e6] {
        let lam = flat_plate_laminar_average_nusselt(t(re), t(0.7))
            .unwrap()
            .value;
        let mix = flat_plate_mixed_average_nusselt(t(re), t(0.7), t(re))
            .unwrap()
            .value;
        assert!(
            ((mix - lam) / lam).abs() < t(8.0) * T::EPSILON,
            "Re_c = {re}"
        );
    }
    for l in [TubeLayout::Aligned, TubeLayout::Staggered] {
        assert!(matches!(
            zukauskas_row_correction::<T>(l, 0),
            Err(Error::InvalidInput { .. })
        ));
        let mut last = T::ZERO;
        for rows in 1..=25 {
            let v = zukauskas_row_correction::<T>(l, rows).unwrap().value;
            assert!(v >= last && v <= T::ONE, "{l:?} rows {rows}");
            last = v;
        }
        assert_eq!(
            zukauskas_row_correction::<T>(l, 20)
                .unwrap()
                .value
                .to_f64()
                .to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(
            zukauskas_row_correction::<T>(l, u32::MAX)
                .unwrap()
                .value
                .to_f64()
                .to_bits(),
            1.0_f64.to_bits()
        );
    }
    for (w, h) in [(1.0, 2.0), (3.0, 0.5), (1e-30, 1e-30), (1e-200, 1e-200)] {
        let a = rectangular_hydraulic_diameter(t(w), t(h));
        let b = rectangular_hydraulic_diameter(t(h), t(w));
        assert!(a == b, "symmetry at {w}, {h}");
        match a {
            // Positive finite result rule: an underflowed diameter is NoValue, not zero.
            Err(Error::NoValue { .. }) => {}
            Ok(a) => {
                let s = rectangular_hydraulic_diameter(t(4.0 * w), t(4.0 * h)).unwrap();
                assert!(a > T::ZERO && ((s - t(4.0) * a) / s).abs() < t(4.0) * T::EPSILON);
            }
            // The value rounds to zero in the type: zero width is invalid input.
            Err(Error::InvalidInput { .. }) if t(w) == T::ZERO => {}
            Err(e) => panic!("hydraulic diameter {w}, {h}: {e:?}"),
        }
    }
}

#[test]
fn identities_rows_and_hydraulic_diameter() {
    identities::<f64>();
    identities::<f32>();
}

fn rel<T: Float>(a: T, b: T) -> f64 {
    ((a - b) / b).abs().to_f64()
}

fn no_value<T: Float>(r: Out<T>) -> bool {
    matches!(r, Err(Error::NoValue { .. }))
}

fn invalid<T: Float>(r: Out<T>) -> bool {
    matches!(r, Err(Error::InvalidInput { .. }))
}

/// D3.7: Petukhov Nu is stable across Pr = 1 (no cancellation jump between neighbours) and
/// gives `NoValue` where its denominator is not positive.
fn petukhov_pr_one<T: Float>() {
    let t = T::from_f64;
    let mut pr = T::ONE;
    for _ in 0..8 {
        pr = step(pr, false);
    }
    let mut last: Option<T> = None;
    for _ in 0..17 {
        let v = petukhov_nusselt(t(1e4), pr, t(0.03)).unwrap().value;
        assert!(v.is_finite() && v > T::ZERO);
        if let Some(l) = last {
            assert!(
                rel(v, l) < 64.0 * T::EPSILON.to_f64(),
                "Pr = {}",
                pr.to_f64()
            );
        }
        last = Some(v);
        pr = step(pr, true);
    }
    assert!(no_value(petukhov_nusselt(t(1e4), t(1e-6), t(8.0))));
}

/// D3.8: at D/L = 0 Hausen, VDI and Shah have the fully developed value (Hausen and VDI the
/// same value, Shah within 2e-3 of it but not equal) and Sieder-Tate gives `NoValue`; the
/// smallest positive D/L is close to the D/L = 0 value.
fn entry_zero<T: Float>() {
    let (re, pr) = (T::from_f64(1000.0), T::from_f64(0.7));
    let h = hausen_nusselt(re, pr, T::ZERO).unwrap().value;
    let v = vdi_laminar_mean_nusselt_t(re, pr, T::ZERO).unwrap().value;
    let s = shah_entry_mean_nusselt_t(re, pr, T::ZERO).unwrap().value;
    assert!(rel(v, h) < 4.0 * T::EPSILON.to_f64());
    assert!(rel(s, h) < 2e-3 && s != h);
    assert!(no_value(sieder_tate_laminar_nusselt(
        re,
        pr,
        T::ZERO,
        T::ONE
    )));
    for f in [
        hausen_nusselt::<T>,
        vdi_laminar_mean_nusselt_t::<T>,
        shah_entry_mean_nusselt_t::<T>,
    ] {
        let z = f(re, pr, T::ZERO).unwrap().value;
        let small = f(re, pr, T::MIN_POSITIVE).unwrap().value;
        assert!(rel(small, z) < 1e-4);
    }
}

/// D3.9: Shah at x = 1/Gz = 0.005 and 0.03 (Re = 1000, Pr = 1, D/L = 0.2 and 1/30) and eight
/// neighbours each side: finite positive, and each step changes the value by less than 1e-2.
fn shah_pieces<T: Float>() {
    for dl in [0.2, 1.0 / 30.0] {
        let mut x = T::from_f64(dl);
        for _ in 0..8 {
            x = step(x, false);
        }
        let mut last: Option<T> = None;
        let mut jumps = 0;
        for _ in 0..17 {
            let v = shah_entry_mean_nusselt_t(T::from_f64(1000.0), T::ONE, x)
                .unwrap()
                .value;
            assert!(v.is_finite() && v > T::ZERO);
            if let Some(l) = last {
                let r = rel(v, l);
                if r > 1e-3 {
                    // Rising D/L lowers x; at both boundaries the smaller-x piece has the lower constant.
                    assert!(v < l && r < 0.1, "D/L = {}: jump {r}", x.to_f64());
                    jumps += 1;
                }
            }
            last = Some(v);
            x = step(x, true);
        }
        assert_eq!(jumps, 1, "D/L near {dl}");
    }
}

/// D3.11: laminar heat-flux bound Re = 5e5 is exclusive, the isothermal one inclusive; the
/// unheated-start factor is 1 at r = 0, finite below 1, and `InvalidInput` at r >= 1.
fn heat_flux_and_unheated<T: Float>() {
    let (re, pr) = (T::from_f64(5e5), T::from_f64(0.7));
    assert!(
        !flat_plate_laminar_heat_flux_local_nusselt(re, pr)
            .unwrap()
            .in_range()
    );
    assert!(
        flat_plate_laminar_heat_flux_local_nusselt(step(re, false), pr)
            .unwrap()
            .in_range()
    );
    assert!(flat_plate_laminar_local_nusselt(re, pr).unwrap().in_range());
    for f in [
        unheated_start_laminar_factor::<T>,
        unheated_start_turbulent_factor::<T>,
    ] {
        assert_eq!(f(T::ZERO).unwrap().to_f64().to_bits(), 1.0_f64.to_bits());
        for r in [T::MIN_POSITIVE, step(T::ONE, false)] {
            let v = f(r).unwrap();
            assert!(v.is_finite() && v >= T::ONE, "r = {}", r.to_f64());
        }
        for r in [T::ONE, step(T::ONE, true), T::from_f64(2.0)] {
            assert!(matches!(f(r), Err(Error::InvalidInput { .. })));
        }
    }
}

/// D3.15: velocity ratio rejects st/D = 1 and staggered `S_D` < 1; the aligned ratio is
/// st/(st - 1); the staggered ratio is never smaller than the aligned one.
fn velocity_ratio<T: Float>() {
    let t = T::from_f64;
    for l in [TubeLayout::Aligned, TubeLayout::Staggered] {
        assert!(invalid(tube_bank_max_velocity_ratio(l, T::ONE, t(2.0))));
        assert!(tube_bank_max_velocity_ratio(l, step(T::ONE, true), t(2.0)).is_ok());
    }
    assert!(invalid(tube_bank_max_velocity_ratio(
        TubeLayout::Staggered,
        t(1.2),
        t(0.5)
    )));
    for (st, sl) in [(1.25, 0.9), (1.5, 1.0), (2.0, 2.0), (3.0, 0.9), (1.2, 0.81)] {
        let a = tube_bank_max_velocity_ratio(TubeLayout::Aligned, t(st), t(sl))
            .unwrap()
            .value;
        let s = tube_bank_max_velocity_ratio(TubeLayout::Staggered, t(st), t(sl))
            .unwrap()
            .value;
        assert!(rel(a, t(st) / (t(st) - T::ONE)) < 4.0 * T::EPSILON.to_f64());
        assert!(s >= a * (T::ONE - t(4.0) * T::EPSILON), "{st}, {sl}");
    }
}

/// D3.16: the four `natural_external` functions accept Ra = 0 with a finite positive limit, and
/// the smallest positive Ra is close to it.
fn natural_ra_zero<T: Float>() {
    let pr = T::from_f64(0.7);
    for f in [
        churchill_chu_vertical_plate_nusselt::<T>,
        churchill_chu_vertical_plate_laminar_nusselt::<T>,
        churchill_chu_horizontal_cylinder_nusselt::<T>,
        churchill_sphere_natural_nusselt::<T>,
    ] {
        let z = f(T::ZERO, pr).unwrap().value;
        assert!(z.is_finite() && z > T::ZERO);
        let s = f(T::MIN_POSITIVE, pr).unwrap().value;
        assert!(rel(s, z) < 1e-5);
    }
}

/// D3.18, D3.19: Hollands is constant up to Ra = 1708 and rises above; the other enclosure
/// forms give `NoValue` at Ra = 0. Concentric annuli: ratio <= 1 is `InvalidInput`, just above 1
/// is accepted (value or `NoValue`), Ra = 0 is `NoValue`.
fn enclosure_annulus<T: Float>() {
    let t = T::from_f64;
    let base = hollands_horizontal_enclosure_nusselt(T::ZERO)
        .unwrap()
        .value;
    let ra = t(1708.0);
    for x in [step(ra, false), ra] {
        let v = hollands_horizontal_enclosure_nusselt(x).unwrap().value;
        assert!(rel(v, base) < 4.0 * T::EPSILON.to_f64());
    }
    assert!(
        hollands_horizontal_enclosure_nusselt(t(1800.0))
            .unwrap()
            .value
            > base
    );
    let pr = t(0.7);
    assert!(no_value(globe_dropkin_horizontal_enclosure_nusselt(
        T::ZERO,
        pr
    )));
    assert!(no_value(catton_vertical_enclosure_nusselt(
        T::ZERO,
        pr,
        t(2.0)
    )));
    assert!(no_value(macgregor_emery_vertical_enclosure_nusselt(
        T::ZERO,
        pr,
        t(20.0)
    )));
    for f in [
        concentric_cylinders_conductivity_ratio::<T>,
        concentric_spheres_conductivity_ratio::<T>,
    ] {
        for d in [t(0.5), T::ONE] {
            assert!(invalid(f(t(1e3), pr, d)));
        }
        assert!(no_value(f(T::ZERO, pr, t(2.0))));
        match f(t(1e3), pr, step(T::ONE, true)) {
            Ok(e) => assert!(e.value.is_finite()),
            Err(Error::NoValue { .. }) => {}
            Err(e) => panic!("ratio just above 1: {e:?}"),
        }
    }
}

/// D3.24: Sanitjai-Goldstein extrapolation at Re = 1e5 stays finite positive.
fn cylinder_more_extrapolation<T: Float>() {
    let v = sanitjai_goldstein_cylinder_nusselt(T::from_f64(1e5), T::from_f64(0.7)).unwrap();
    assert!(v.value.is_finite() && v.value > T::ZERO);
}

#[test]
fn branch_and_limit_probes_d3() {
    petukhov_pr_one::<f64>();
    petukhov_pr_one::<f32>();
    entry_zero::<f64>();
    entry_zero::<f32>();
    shah_pieces::<f64>();
    shah_pieces::<f32>();
    heat_flux_and_unheated::<f64>();
    heat_flux_and_unheated::<f32>();
    velocity_ratio::<f64>();
    velocity_ratio::<f32>();
    natural_ra_zero::<f64>();
    natural_ra_zero::<f32>();
    enclosure_annulus::<f64>();
    enclosure_annulus::<f32>();
    cylinder_more_extrapolation::<f64>();
    cylinder_more_extrapolation::<f32>();
}

/// D7.4: given the Rust, C, Go, Python and Node test sources, when ignore and skip controls are
/// listed, then none is present, so no unavailable environment is counted as a pass.
#[test]
fn no_ignore_or_skip_controls_in_test_sources() {
    let markers = [
        concat!("#[", "ignore"),
        concat!("t.", "Skip("),
        concat!("pytest.mark.", "skip"),
        concat!("unittest.", "skip"),
        concat!("test.", "skip("),
        concat!("it.", "skip("),
    ];
    let roots = ["tests", "src", "capi", "wasm/tests", "go", "python/tests"];
    let mut stack: Vec<std::path::PathBuf> = roots.iter().map(std::path::PathBuf::from).collect();
    let mut scanned = 0;
    let mut hits = Vec::new();
    while let Some(path) = stack.pop() {
        if path.is_dir() {
            if path.ends_with("target") || path.ends_with("node_modules") {
                continue;
            }
            for entry in std::fs::read_dir(&path).unwrap() {
                stack.push(entry.unwrap().path());
            }
            continue;
        }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !matches!(ext, "rs" | "c" | "go" | "py" | "mjs" | "js") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        scanned += 1;
        for m in markers {
            if text.contains(m) {
                hits.push(format!("{}: {m}", path.display()));
            }
        }
    }
    assert!(scanned > 50, "too few files scanned: {scanned}");
    assert!(hits.is_empty(), "ignore/skip controls: {hits:?}");
}

// ---- SVERIF-FIX-R4-1: D6.3 precision text and the f64-with-one-rounding functions ----

/// F3 (D6.3): every public free function of `src/` has a `Precision:` paragraph in its doc.
#[test]
fn every_public_function_has_a_precision_paragraph() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    let mut missing = Vec::new();
    let mut seen = 0_usize;
    for entry in std::fs::read_dir(dir).expect("src") {
        let path = entry.expect("entry").path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("read");
        let lines: Vec<&str> = text.lines().collect();
        for (i, l) in lines.iter().enumerate() {
            let Some(rest) = l.strip_prefix("pub fn ") else {
                continue;
            };
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            seen += 1;
            let mut j = i;
            let mut found = false;
            while j > 0 {
                let p = lines[j - 1].trim_start();
                if !(p.starts_with("///") || p.starts_with("#[")) {
                    break;
                }
                found |= p.contains("Precision:");
                j -= 1;
            }
            if !found {
                missing.push(format!("{}::{name}", path.display()));
            }
        }
    }
    assert!(seen >= 60, "scan found only {seen} public functions");
    assert!(
        missing.is_empty(),
        "F3: no Precision: paragraph: {missing:?}"
    );
}

/// The f32 call of a function that says "f64 with one rounding" equals the rounded f64 call
/// at the same (f32-exact) inputs.
#[test]
fn annular_fin_f32_rounds_once() {
    let grid = [0.2_f32, 0.5, 1.0, 1.5, 3.0];
    let tips = [0.0_f32, 0.1, 2.0];
    let mut n = 0;
    for &xi in &grid {
        for &dx in &[0.0_f32, 0.001, 0.5, 4.0] {
            for &b in &tips {
                let xo = xi + dx;
                let a = annular_fin_efficiency_convective_tip(xi, xo, b)
                    .unwrap()
                    .value;
                let w = annular_fin_efficiency_convective_tip(
                    f64::from(xi),
                    f64::from(xo),
                    f64::from(b),
                )
                .unwrap()
                .value;
                assert_eq!(
                    a.to_bits(),
                    <f32 as Float>::from_f64(w).to_bits(),
                    "{xi} {xo} {b}"
                );
                n += 1;
            }
        }
        let a = annular_fin_efficiency_adiabatic_tip(xi, xi + 1.0)
            .unwrap()
            .value;
        let w = annular_fin_efficiency_adiabatic_tip(f64::from(xi), f64::from(xi) + 1.0)
            .unwrap()
            .value;
        assert_eq!(a.to_bits(), <f32 as Float>::from_f64(w).to_bits());
    }
    assert!(n > 0);
}

/// `pi/24` is evaluated in f64 and rounded once.
#[test]
fn zuber_constant_f32_rounds_once() {
    let a: f32 = phase_change::zuber_large_plate_constant();
    let w: f64 = phase_change::zuber_large_plate_constant();
    assert_eq!(a.to_bits(), <f32 as Float>::from_f64(w).to_bits());
}
