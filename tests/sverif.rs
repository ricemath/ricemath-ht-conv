//! SVERIF-2: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, made by
//! `tools/sverif/fresh_points.py`) replayed through the public functions in f64 and f32,
//! with the route tolerance of `tests/common/` (`k * eps * scale`, per-row extension bounds and conservative
//! intersections for fresh inputs without their own declared bound), plus error-path checks over the same inputs.

#[path = "sverif/assertion_audit.rs"]
mod assertion_audit;
#[path = "sverif/bounds.rs"]
mod bounds;
#[path = "sverif/rows.rs"]
mod rows;

mod common;
#[path = "sverif/tuples.rs"]
mod tuples;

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
            let rows = (0..=1000_u32).find(|r| f64::from(*r).to_bits() == a[0].to_f64().to_bits());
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

/// The rows of the plain functions (the `_u` rows are read by `fresh_uncertainty`).
fn points() -> Vec<Point> {
    all_points()
        .into_iter()
        .filter(|p| !p.name.ends_with("_u"))
        .collect()
}

fn all_points() -> Vec<Point> {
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

/// A conservative intersection for fresh inputs; actual source rows retain their own k.
fn min_k(t: &common::Table, name: &str) -> f64 {
    let (fc, kc) = (t.col("function"), t.col("k"));
    t.rows
        .iter()
        .filter(|r| r[fc] == name)
        .filter_map(|r| common::opt(&r[kc]))
        .fold(f64::INFINITY, f64::min)
}

/// Keep each extension row identified; never collapse rows to a function maximum.
fn extension_budgets<T: Float>() -> Vec<(String, String, f64)> {
    bounds::budgets::<T>()
}

fn fresh<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let mut failures = Vec::new();
    let table = common::Table::read::<T>();
    let budgets = extension_budgets::<T>();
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
        // Fresh inputs have no matching generated row. Intersect all supplied budgets
        // as an additional conservative probe; bounds::replay certifies actual rows.
        let k = match min_k(&table, &p.name) {
            k if k.is_finite() => k,
            _ => budgets
                .iter()
                .filter(|(_, name, _)| name == &p.name)
                .map(|(_, _, k)| *k)
                .fold(64.0, f64::min),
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
        // A function with no argument has one point.
        let need = if *n == "zuber_large_plate_constant" {
            1
        } else {
            3
        };
        assert!(count >= need, "{n}: only {count} fresh points");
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
            if p.name == "inclined_plate_gravity" && i == 1 && bad < 0.0 && bad.is_finite() {
                let est = got.unwrap();
                let expected = a[0] * T::from_f64(libm::cos(bad));
                assert_eq!(est.value.to_f64().to_bits(), expected.to_f64().to_bits());
                assert_eq!(est.out_of_range, None);
                continue;
            }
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
fn edge_values<T: Float + uncertain::MeasuredFloat>() {
    // Preserve the original non-NaN invariant and independently replay exact
    // errors, flags and numerical outcomes for the complete D3 argument matrix.
    endpoints::replay::<T>(if T::MANTISSA_DIGITS == 24 { "32" } else { "64" });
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
fn edge_zero_subnormal_extreme_have_exact_outcomes() {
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
        assert!(matches!(f(T::ZERO), Err(Error::NoValue { .. })));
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
        let e = f(t(1e3), pr, step(T::ONE, true)).unwrap();
        assert!(e.value.is_finite() && e.value > T::ZERO);
        assert_eq!(e.out_of_range, Some("ra"));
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
        // SVERIF-4 (D7.10): an ignore that names an open finding (`F` and its number) is the
        // allowed form; the report lists each one and `-- --ignored` shows that it fails.
        let text = text.replace(concat!("#[", "ignore = \"F"), "");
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

// ---------------------------------------------------------------------------------------------
// SVERIF-4: the families added since 2026-12-07 (statements D1.26 to D7.10 of docs/sverif/dod.md).

use ricemath_ht_conv::phase_change::Saturation;

fn is_new_family(name: &str) -> bool {
    name.contains("fin_")
        || name == "overall_surface_efficiency"
        || [
            "rohsenow_",
            "zuber_",
            "inclined_plate",
            "nusselt_film",
            "condensate_flow",
            "film_reynolds",
        ]
        .iter()
        .any(|p| name.starts_with(p))
}

/// The seven fluid properties of a row variant (`rl;rv;ml;kl;cpl;hfg;st`).
fn sat<T: Float>(v: &str) -> Saturation<T> {
    let f: Vec<T> = v
        .split(';')
        .map(|s| T::from_f64(s.parse::<f64>().unwrap()))
        .collect();
    Saturation {
        liquid_density: f[0],
        vapour_density: f[1],
        liquid_viscosity: f[2],
        liquid_conductivity: f[3],
        liquid_heat_capacity: f[4],
        latent_heat: f[5],
        surface_tension: f[6],
    }
}

fn call_new<T: Float>(name: &str, v: &str, a: &[T]) -> Option<Out<T>> {
    use ricemath_ht_conv::phase_change as pc;
    Some(match name {
        "straight_fin_efficiency_adiabatic_tip" => straight_fin_efficiency_adiabatic_tip(a[0]),
        "pin_fin_efficiency_adiabatic_tip" => pin_fin_efficiency_adiabatic_tip(a[0]),
        "straight_fin_efficiency_convective_tip" => {
            straight_fin_efficiency_convective_tip(a[0], a[1])
        }
        "pin_fin_efficiency_convective_tip" => pin_fin_efficiency_convective_tip(a[0], a[1]),
        "corrected_fin_length" => corrected_fin_length(a[0], a[1]),
        "overall_surface_efficiency" => overall_surface_efficiency(a[0], a[1], a[2]),
        "annular_fin_efficiency_adiabatic_tip" => annular_fin_efficiency_adiabatic_tip(a[0], a[1]),
        "annular_fin_efficiency_convective_tip" => {
            annular_fin_efficiency_convective_tip(a[0], a[1], a[2])
        }
        "rohsenow_heat_flux" => pc::rohsenow_heat_flux(&sat(v), a[0], a[1], a[2], a[3]),
        "rohsenow_excess_temperature" => {
            pc::rohsenow_excess_temperature(&sat(v), a[0], a[1], a[2], a[3])
        }
        "zuber_large_plate_constant" => Ok(plain(pc::zuber_large_plate_constant())),
        "zuber_critical_heat_flux" => pc::zuber_critical_heat_flux(&sat(v), a[0], a[1]),
        "inclined_plate_gravity" => pc::inclined_plate_gravity(a[0], a[1]),
        "nusselt_film_thickness" => pc::nusselt_film_thickness(&sat(v), a[0], a[1], a[2]),
        "nusselt_film_local_coefficient" => {
            pc::nusselt_film_local_coefficient(&sat(v), a[0], a[1], a[2])
        }
        "nusselt_film_condensation_plate" => {
            pc::nusselt_film_condensation_plate(&sat(v), a[0], a[1], a[2])
        }
        "condensate_flow_per_width" => pc::condensate_flow_per_width(a[0], a[1], a[2], a[3]),
        "film_reynolds_number" => pc::film_reynolds_number(a[0], a[1]),
        _ => return None,
    })
}

/// The `_u` form of a fin function at values `a` with standard deviations `s`.
fn call_u<T: Float + uncertain::MeasuredFloat>(
    name: &str,
    layout_name: &str,
    a: &[T],
    s: &[T],
) -> Result<Uncertain<T>, UncertainError> {
    let m = |i: usize| Measured::new(a[i], s[i]).unwrap();
    match name {
        "straight_fin_efficiency_adiabatic_tip" => {
            fin::straight_fin_efficiency_adiabatic_tip_u(m(0))
        }
        "pin_fin_efficiency_adiabatic_tip" => fin::pin_fin_efficiency_adiabatic_tip_u(m(0)),
        "straight_fin_efficiency_convective_tip" => {
            fin::straight_fin_efficiency_convective_tip_u(m(0), m(1))
        }
        "pin_fin_efficiency_convective_tip" => fin::pin_fin_efficiency_convective_tip_u(m(0), m(1)),
        "corrected_fin_length" => fin::corrected_fin_length_u(m(0), m(1)),
        "overall_surface_efficiency" => fin::overall_surface_efficiency_u(m(0), m(1), m(2)),
        "annular_fin_efficiency_adiabatic_tip" => {
            fin::annular_fin_efficiency_adiabatic_tip_u(m(0), m(1))
        }
        "annular_fin_efficiency_convective_tip" => {
            fin::annular_fin_efficiency_convective_tip_u(m(0), m(1), m(2))
        }
        "concentric_cylinders_conductivity_ratio" => {
            annulus::concentric_cylinders_conductivity_ratio_u(m(0), m(1), m(2))
        }
        "churchill_bernstein_cylinder_nusselt" => {
            churchill_bernstein_cylinder_nusselt_u(m(0), m(1))
        }
        "globe_dropkin_horizontal_enclosure_nusselt" => {
            enclosure::globe_dropkin_horizontal_enclosure_nusselt_u(m(0), m(1))
        }
        "flat_plate_laminar_local_nusselt" => flat_plate_laminar_local_nusselt_u(m(0), m(1)),
        "horizontal_plate_upper_hot_nusselt" => {
            horizontal_plate::horizontal_plate_upper_hot_nusselt_u(m(0))
        }
        "colburn_nusselt" => colburn_nusselt_u(m(0), m(1)),
        "hausen_nusselt" => hausen_nusselt_u(m(0), m(1), m(2)),
        "gnielinski_nusselt" => gnielinski_nusselt_u(m(0), m(1), m(2)),
        "churchill_chu_vertical_plate_nusselt" => {
            churchill_chu_vertical_plate_nusselt_u(m(0), m(1))
        }
        "zukauskas_tube_bank_nusselt" => {
            tube_bank::zukauskas_tube_bank_nusselt_u(layout(layout_name), m(0), m(1), m(2), m(3))
        }
        other => panic!("not a function with a _u form here: {other}"),
    }
}

/// D2.34: the `_u` value has the bits of the plain call; the standard deviation is the
/// first-order propagation that mpmath calculates from its own derivatives.
fn fresh_uncertainty<T: Float + uncertain::MeasuredFloat>() {
    let eps = T::EPSILON.to_f64();
    let mut n = 0;
    for p in all_points().into_iter().filter(|p| p.name.ends_with("_u")) {
        let base = p.name.trim_end_matches("_u");
        let a: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
        let (layout_name, sd_text) = p.variant.split_once('|').unwrap_or(("-", &p.variant));
        let s: Vec<T> = sd_text
            .trim_start_matches("sd=")
            .split(';')
            .map(|x| T::from_f64(x.parse::<f64>().unwrap()))
            .collect();
        let got = call_u(base, layout_name, &a, &s).unwrap();
        let want = call_new::<T>(base, "-", &a)
            .or_else(|| call::<T>(base, layout_name, &a))
            .unwrap()
            .unwrap()
            .value;
        assert_eq!(
            got.value.to_f64().to_bits(),
            want.to_f64().to_bits(),
            "{} {:?}",
            p.name,
            p.args
        );
        let sd = got.std_dev.to_f64();
        assert!(
            (sd - p.o).abs() <= 1024.0 * eps * p.scale,
            "{} {:?}: std_dev {sd:e}, mpmath {:e}",
            p.name,
            p.args,
            p.o
        );
        n += 1;
    }
    assert!(n >= 8, "only {n} uncertainty points");
}

#[test]
fn fresh_uncertainty_f64() {
    fresh_uncertainty::<f64>();
}

#[test]
fn fresh_uncertainty_f32() {
    fresh_uncertainty::<f32>();
}

#[test]
fn fresh_points_cover_new_families() {
    let names: std::collections::BTreeSet<String> = points().into_iter().map(|p| p.name).collect();
    for want in [
        "straight_fin_efficiency_adiabatic_tip",
        "straight_fin_efficiency_convective_tip",
        "pin_fin_efficiency_adiabatic_tip",
        "pin_fin_efficiency_convective_tip",
        "corrected_fin_length",
        "overall_surface_efficiency",
        "annular_fin_efficiency_adiabatic_tip",
        "annular_fin_efficiency_convective_tip",
        "rohsenow_heat_flux",
        "rohsenow_excess_temperature",
        "zuber_large_plate_constant",
        "zuber_critical_heat_flux",
        "inclined_plate_gravity",
        "nusselt_film_thickness",
        "nusselt_film_local_coefficient",
        "nusselt_film_condensation_plate",
        "condensate_flow_per_width",
        "film_reynolds_number",
    ] {
        assert!(names.contains(want), "no fresh point for {want}");
    }
}

type Fn1<T> = fn(T) -> Out<T>;
type Fn2<T> = fn(T, T) -> Out<T>;

fn name_of<T>(r: Out<T>) -> &'static str {
    match r.map(|_| "ok") {
        Err(Error::InvalidInput { name, .. }) => name,
        Err(Error::NoValue { .. }) => "no_value",
        Err(_) => "other",
        Ok(s) => s,
    }
}

fn val<T: Float>(r: Out<T>) -> f64 {
    r.unwrap().value.to_f64()
}

/// D3.27 to D3.29: edges of the fin functions.
fn fin_edges<T: Float>() {
    let c = T::from_f64;
    let bad = [T::NAN, c(f64::INFINITY), c(-1.0)];
    let one_arg: [(&str, Fn1<T>); 2] = [
        ("straight", straight_fin_efficiency_adiabatic_tip::<T>),
        ("pin", pin_fin_efficiency_adiabatic_tip::<T>),
    ];
    for (n, f) in one_arg {
        assert_eq!(val(f(T::ZERO)), 1.0, "{n} ml=0");
        for b in bad {
            assert_eq!(name_of(f(b)), "ml", "{n}");
        }
        let big = val(f(c(1.0e10)));
        assert!((big * 1.0e10 - 1.0).abs() < 1e-5, "{n} large ml: {big:e}");
        assert!(matches!(name_of(f(T::MAX)), "ok" | "no_value"), "{n} MAX");
        if let Ok(e) = f(T::MAX) {
            assert!(e.value.to_f64() > 0.0 && e.value.to_f64().is_finite());
        }
    }
    let two: [(&str, Fn2<T>); 2] = [
        ("straight", straight_fin_efficiency_convective_tip::<T>),
        ("pin", pin_fin_efficiency_convective_tip::<T>),
    ];
    for (n, f) in two {
        assert_eq!(val(f(T::ZERO, c(0.5))), 1.0, "{n} ml=0");
        assert_eq!(val(f(T::ZERO, T::ZERO)), 1.0, "{n} both 0");
        for b in bad {
            assert_eq!(name_of(f(b, c(0.5))), "ml", "{n}");
            assert_eq!(name_of(f(c(1.0), b)), "tip_parameter", "{n}");
        }
        assert_eq!(name_of(f(T::NAN, T::NAN)), "ml", "{n} order");
        let big = val(f(c(1.0e10), c(0.5)));
        assert!(big > 0.0 && big < 1e-9, "{n}: {big:e}");
        assert!(matches!(name_of(f(T::MAX, T::MAX)), "ok" | "no_value"));
    }
}

/// D3.27 to D3.29: edges of the annular fin functions.
fn fin_edges_annular<T: Float>() {
    let c = T::from_f64;
    assert_eq!(
        val(annular_fin_efficiency_adiabatic_tip(c(2.0), c(2.0))),
        1.0
    );
    assert_eq!(
        val(annular_fin_efficiency_convective_tip(
            c(2.0),
            c(2.0),
            c(0.5)
        )),
        1.0
    );
    for (xi, xo) in [
        (0.0, 1.0),
        (-1.0, 1.0),
        (f64::NAN, 1.0),
        (f64::INFINITY, 2.0),
    ] {
        assert_eq!(
            name_of(annular_fin_efficiency_adiabatic_tip(c(xi), c(xo))),
            "inner_mr",
            "{xi}"
        );
    }
    for xo in [0.5, f64::NAN, f64::INFINITY] {
        assert_eq!(
            name_of(annular_fin_efficiency_adiabatic_tip(c(1.0), c(xo))),
            "outer_mr",
            "{xo}"
        );
    }
    assert_eq!(
        name_of(annular_fin_efficiency_convective_tip(
            c(1.0),
            c(2.0),
            c(-0.1)
        )),
        "tip_parameter"
    );
    for (xi, xo) in [(700.0, 1100.0), (1000.0, 1001.0), (90.0, 5000.0)] {
        for b in [0.0, 0.5] {
            let v = val(annular_fin_efficiency_convective_tip(c(xi), c(xo), c(b)));
            assert!(v.is_finite() && v > 0.0 && v < 1.0, "{xi} {xo} {b}: {v:e}");
        }
    }
}

/// D3.27 to D3.29: edges of the corrected length and the surface efficiency.
fn fin_edges_surface<T: Float>() {
    let c = T::from_f64;
    assert_eq!(val(corrected_fin_length(T::ZERO, c(0.25))), 0.25);
    assert_eq!(val(corrected_fin_length(c(2.0), T::ZERO)), 2.0);
    assert_eq!(name_of(corrected_fin_length(c(-1.0), c(0.25))), "length");
    assert_eq!(
        name_of(corrected_fin_length(c(1.0), T::NAN)),
        "area_over_perimeter"
    );
    assert_eq!(
        val(overall_surface_efficiency(c(0.5), T::ZERO, T::ONE)),
        1.0
    );
    assert_eq!(val(overall_surface_efficiency(c(0.5), T::ONE, T::ONE)), 0.5);
    assert_eq!(
        name_of(overall_surface_efficiency(c(1.25), c(0.5), T::ONE)),
        "fin_efficiency"
    );
    assert_eq!(
        name_of(overall_surface_efficiency(c(-0.25), c(0.5), T::ONE)),
        "fin_efficiency"
    );
    assert_eq!(
        name_of(overall_surface_efficiency(c(0.5), c(2.0), T::ONE)),
        "fin_area"
    );
    assert_eq!(
        name_of(overall_surface_efficiency(c(0.5), c(-1.0), T::ONE)),
        "fin_area"
    );
    assert_eq!(
        name_of(overall_surface_efficiency(c(0.5), T::ZERO, T::ZERO)),
        "total_area"
    );
    assert_eq!(
        name_of(overall_surface_efficiency(T::NAN, T::NAN, T::NAN)),
        "fin_efficiency"
    );
}

#[test]
fn new_fin_edges() {
    fin_edges::<f64>();
    fin_edges::<f32>();
    fin_edges_annular::<f64>();
    fin_edges_annular::<f32>();
    fin_edges_surface::<f64>();
    fin_edges_surface::<f32>();
}

fn water<T: Float>() -> Saturation<T> {
    let c = T::from_f64;
    Saturation {
        liquid_density: c(958.0),
        vapour_density: c(0.5),
        liquid_viscosity: c(2.75e-4),
        liquid_conductivity: c(0.625),
        liquid_heat_capacity: c(4224.0),
        latent_heat: c(2.25e6),
        surface_tension: c(0.0625),
    }
}

/// Every phase-change function that takes a `Saturation`, as a closure of the fluid.
fn fluid_calls<T: Float>(s: &Saturation<T>) -> Vec<(&'static str, Out<T>)> {
    use ricemath_ht_conv::phase_change as pc;
    let (g, a, b, d) = (
        T::from_f64(9.75),
        T::from_f64(0.0125),
        T::ONE,
        T::from_f64(8.0),
    );
    vec![
        ("rohsenow_heat_flux", pc::rohsenow_heat_flux(s, g, a, b, d)),
        (
            "rohsenow_excess_temperature",
            pc::rohsenow_excess_temperature(s, g, a, b, T::from_f64(1.0e5)),
        ),
        (
            "zuber_critical_heat_flux",
            pc::zuber_critical_heat_flux(s, g, a),
        ),
        (
            "nusselt_film_thickness",
            pc::nusselt_film_thickness(s, g, b, d),
        ),
        (
            "nusselt_film_local_coefficient",
            pc::nusselt_film_local_coefficient(s, g, b, d),
        ),
        (
            "nusselt_film_condensation_plate",
            pc::nusselt_film_condensation_plate(s, g, b, d),
        ),
    ]
}

type Setter<T> = fn(&mut Saturation<T>, T);

/// D3.30 to D3.32: edges of the phase-change functions.
fn phase_edges<T: Float>() {
    let c = T::from_f64;
    for (n, r) in fluid_calls(&water::<T>()) {
        assert!(r.is_ok(), "{n}: the reference fluid is valid");
    }
    let mut s = water::<T>();
    s.vapour_density = s.liquid_density;
    for (n, r) in fluid_calls(&s) {
        assert_eq!(name_of(r), "liquid_density", "{n}: rl = rv");
    }
    s.vapour_density = s.liquid_density * c(2.0);
    for (n, r) in fluid_calls(&s) {
        assert_eq!(name_of(r), "liquid_density", "{n}: rl < rv");
    }
    // Each field that is 0, negative, NaN or infinite is an InvalidInput.
    let fields: [Setter<T>; 7] = [
        |s, v| s.liquid_density = v,
        |s, v| s.vapour_density = v,
        |s, v| s.liquid_viscosity = v,
        |s, v| s.liquid_conductivity = v,
        |s, v| s.liquid_heat_capacity = v,
        |s, v| s.latent_heat = v,
        |s, v| s.surface_tension = v,
    ];
    for (i, set) in fields.iter().enumerate() {
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let mut s = water::<T>();
            set(&mut s, c(bad));
            let mut seen = 0;
            for (n, r) in fluid_calls(&s) {
                // A field that a function does not use is not checked by it.
                if let Err(Error::InvalidInput { .. }) = r {
                    seen += 1;
                } else {
                    assert!(r.is_ok(), "{n} field {i} = {bad}");
                }
            }
            assert!(seen >= 1, "field {i} = {bad}: no function rejects it");
        }
    }
}

/// D3.30 to D3.32: scalar arguments of the phase-change functions, in signature order.
fn phase_edges_scalars<T: Float>() {
    use ricemath_ht_conv::phase_change as pc;
    let c = T::from_f64;
    let w = water::<T>();
    let (g, a, one) = (c(9.75), c(0.0125), T::ONE);
    assert_eq!(
        name_of(pc::rohsenow_heat_flux(&w, T::NAN, T::NAN, T::NAN, T::NAN)),
        "g"
    );
    assert_eq!(
        name_of(pc::rohsenow_heat_flux(&w, g, T::ZERO, T::NAN, T::NAN)),
        "csf"
    );
    assert_eq!(
        name_of(pc::rohsenow_heat_flux(&w, g, a, T::ZERO, T::NAN)),
        "n"
    );
    assert_eq!(
        name_of(pc::rohsenow_heat_flux(&w, g, a, one, T::ZERO)),
        "delta_t"
    );
    assert_eq!(
        name_of(pc::nusselt_film_thickness(&w, g, T::ZERO, one)),
        "x"
    );
    assert_eq!(
        name_of(pc::nusselt_film_thickness(&w, g, one, c(-1.0))),
        "delta_t"
    );
    assert_eq!(
        name_of(pc::nusselt_film_thickness(&w, T::ZERO, T::ZERO, T::ZERO)),
        "g"
    );
    let mut bad_fluid = water::<T>();
    bad_fluid.vapour_density = c(2000.0);
    assert_eq!(
        name_of(pc::nusselt_film_thickness(
            &bad_fluid,
            T::ZERO,
            T::ZERO,
            T::ZERO
        )),
        "liquid_density",
        "the fluid is checked before g"
    );
}

/// D3.30 to D3.32: film Reynolds number and inclined gravity.
fn phase_edges_film<T: Float>() {
    use ricemath_ht_conv::phase_change as pc;
    let c = T::from_f64;
    // Film Reynolds number: 30 is in range, above 30 is flagged.
    let at = pc::film_reynolds_number(c(7.5), T::ONE).unwrap();
    assert_eq!(at.value.to_f64(), 30.0);
    assert!(at.in_range(), "Re = 30 is inside");
    let above = pc::film_reynolds_number(c(7.5) * (T::ONE + c(8.0) * T::EPSILON), T::ONE).unwrap();
    assert!(above.value.to_f64() > 30.0);
    assert!(!above.in_range(), "Re just above 30 is flagged");
    let below = pc::film_reynolds_number(c(7.4), T::ONE).unwrap();
    assert!(below.in_range());
    assert_eq!(name_of(pc::film_reynolds_number(T::ZERO, T::ONE)), "flow");
    assert_eq!(
        name_of(pc::film_reynolds_number(T::ONE, T::ZERO)),
        "liquid_viscosity"
    );
    // Inclined gravity.
    assert_eq!(val(pc::inclined_plate_gravity(c(9.75), T::ZERO)), 9.75);
    assert!(val(pc::inclined_plate_gravity(c(9.75), c(1.57))) > 0.0);
    assert_eq!(
        name_of(pc::inclined_plate_gravity(
            c(9.75),
            c(core::f64::consts::FRAC_PI_2)
        )),
        "angle"
    );
    assert_eq!(
        name_of(pc::inclined_plate_gravity(c(9.75), c(1.6))),
        "angle"
    );
    assert_eq!(
        name_of(pc::inclined_plate_gravity(c(9.75), T::NAN)),
        "angle"
    );
    assert_eq!(
        name_of(pc::inclined_plate_gravity(c(9.75), c(f64::INFINITY))),
        "angle"
    );
    assert_eq!(name_of(pc::inclined_plate_gravity(T::ZERO, T::ZERO)), "g");
    assert_eq!(name_of(pc::inclined_plate_gravity(T::NAN, T::NAN)), "g");
}

#[test]
fn new_phase_change_edges() {
    phase_edges::<f64>();
    phase_edges::<f32>();
    phase_edges_scalars::<f64>();
    phase_edges_scalars::<f32>();
    phase_edges_film::<f64>();
    phase_edges_film::<f32>();
}

/// D4.25 to D4.30: properties of the fin and phase-change functions.
fn new_properties<T: Float>() {
    let c = T::from_f64;
    let eps = T::EPSILON.to_f64();
    // Fins: in (0, 1], falling with ml; convective at most adiabatic; straight = pin.
    let mut last = 1.0;
    for i in 1..200 {
        let ml = c(f64::from(i) * 0.05);
        let a = val(straight_fin_efficiency_adiabatic_tip(ml));
        assert!(a > 0.0 && a <= 1.0 && a < last, "ml {i}: {a}");
        last = a;
        for b in [0.01, 0.3, 2.0] {
            let v = val(straight_fin_efficiency_convective_tip(ml, c(b)));
            assert!(
                v > 0.0 && v <= 1.0 && v <= a * (1.0 + 8.0 * eps),
                "{i} {b}: {v} {a}"
            );
            let p = val(pin_fin_efficiency_convective_tip(ml, c(b)));
            assert_eq!(v, p, "straight = pin at ml {i}, b {b}");
        }
        assert_eq!(a, val(pin_fin_efficiency_adiabatic_tip(ml)));
    }
    // Annular: tip 0 equals the adiabatic form; efficiency falls as the outer radius grows.
    let mut last = 1.0;
    for i in 1..40 {
        let xo = c(1.0 + f64::from(i) * 0.25);
        let a = val(annular_fin_efficiency_adiabatic_tip(c(1.0), xo));
        let z = val(annular_fin_efficiency_convective_tip(c(1.0), xo, T::ZERO));
        assert!((a - z).abs() <= 64.0 * eps * a, "tip 0 at {i}: {a} {z}");
        assert!(
            a > 0.0 && a <= 1.0 && a < last,
            "outer {i}: {a} after {last}"
        );
        last = a;
    }
    // Overall surface efficiency lies between the fin efficiency and 1.
    for e in [0.0, 0.25, 0.75, 1.0] {
        for f in [0.0, 0.25, 0.5, 1.0] {
            let v = val(overall_surface_efficiency(c(e), c(f), T::ONE));
            assert!(v >= e - 4.0 * eps && v <= 1.0 + 4.0 * eps, "{e} {f}: {v}");
        }
    }
}

/// D4.28 to D4.30: boiling properties of the phase-change functions.
fn boiling_properties<T: Float>() {
    use ricemath_ht_conv::phase_change as pc;
    let c = T::from_f64;
    let eps = T::EPSILON.to_f64();
    let rel = |a: T, b: T| (a.to_f64() - b.to_f64()).abs() / b.to_f64().abs();
    // Rohsenow: q scales as dT^3 and the excess temperature is the inverse.
    let s = water::<T>();
    let (g, csf, n) = (c(9.75), c(0.0125), c(1.0));
    for dt in [0.25, 3.0, 17.0, 60.0] {
        let q = pc::rohsenow_heat_flux(&s, g, csf, n, c(dt)).unwrap().value;
        let q2 = pc::rohsenow_heat_flux(&s, g, csf, n, c(2.0 * dt))
            .unwrap()
            .value;
        assert!(rel(q2, q * c(8.0)) < 256.0 * eps, "cubic at {dt}");
        let back = pc::rohsenow_excess_temperature(&s, g, csf, n, q)
            .unwrap()
            .value;
        assert!(
            rel(back, c(dt)) < 256.0 * eps,
            "round trip at {dt}: {}",
            back.to_f64()
        );
    }
    // Zuber: linear in the constant, g^(1/4).
    let z1 = pc::zuber_critical_heat_flux(&s, g, c(0.125)).unwrap().value;
    let z2 = pc::zuber_critical_heat_flux(&s, g, c(0.25)).unwrap().value;
    assert!(rel(z2, z1 * c(2.0)) < 16.0 * eps);
    let z16 = pc::zuber_critical_heat_flux(&s, g * c(16.0), c(0.125))
        .unwrap()
        .value;
    assert!(rel(z16, z1 * c(2.0)) < 256.0 * eps);
}

/// D4.28 to D4.30: film properties of the phase-change functions.
fn film_properties<T: Float>() {
    use ricemath_ht_conv::phase_change as pc;
    let c = T::from_f64;
    let eps = T::EPSILON.to_f64();
    let rel = |a: T, b: T| (a.to_f64() - b.to_f64()).abs() / b.to_f64().abs();
    let s = water::<T>();
    let g = c(9.75);
    // Film identities.
    for (x, dt) in [(0.0625, 2.0), (0.5, 8.0), (3.0, 30.0)] {
        let d = pc::nusselt_film_thickness(&s, g, c(x), c(dt))
            .unwrap()
            .value;
        let h = pc::nusselt_film_local_coefficient(&s, g, c(x), c(dt))
            .unwrap()
            .value;
        let hm = pc::nusselt_film_condensation_plate(&s, g, c(x), c(dt))
            .unwrap()
            .value;
        assert!(rel(d * h, s.liquid_conductivity) < 64.0 * eps, "d*h = kl");
        assert!(
            rel(hm, h * c(4.0) / c(3.0)) < 64.0 * eps,
            "h_mean = 4/3 h(L)"
        );
        let flow = pc::condensate_flow_per_width(hm, c(dt), c(x), s.latent_heat)
            .unwrap()
            .value;
        let re = pc::film_reynolds_number(flow, s.liquid_viscosity)
            .unwrap()
            .value;
        assert!(
            rel(re, c(4.0) * flow / s.liquid_viscosity) < 64.0 * eps,
            "Re = 4 flow/ml"
        );
    }
    // Inclined gravity falls with the angle.
    let mut last = val(pc::inclined_plate_gravity(c(9.75), T::ZERO));
    for i in 1..30 {
        let v = val(pc::inclined_plate_gravity(c(9.75), c(f64::from(i) * 0.05)));
        assert!(v < last, "angle step {i}");
        last = v;
    }
}

#[test]
fn new_family_properties() {
    new_properties::<f64>();
    new_properties::<f32>();
    boiling_properties::<f64>();
    boiling_properties::<f32>();
    film_properties::<f64>();
    film_properties::<f32>();
}

/// A small loop index as a float.
fn idx(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

/// D2.33, D3.33, D3.34, D4.31: batch calls.
fn batch_checks<T: Float>() {
    let c = T::from_f64;
    for len in [0_usize, 1, 3, 4, 7, 8, 9, 17] {
        let re: Vec<T> = (0..len).map(|i| c(1.0e3 * (1.0 + 3.0 * idx(i)))).collect();
        let pr: Vec<T> = (0..len).map(|i| c(0.5 + 0.25 * idx(i))).collect();
        let fd: Vec<T> = (0..len).map(|i| c(0.01 + 0.0025 * idx(i))).collect();
        let mut out = vec![Err(Error::NoValue { reason: "unset" }); len];
        flat_plate_laminar_local_nusselt_batch(&re, &pr, &mut out).unwrap();
        for i in 0..len {
            assert_eq!(
                out[i],
                flat_plate_laminar_local_nusselt(re[i], pr[i]),
                "plate {len} {i}"
            );
        }
        richardson_number_batch(&re, &pr, &mut out).unwrap();
        for i in 0..len {
            assert_eq!(
                out[i],
                richardson_number(re[i], pr[i]),
                "richardson {len} {i}"
            );
        }
        petukhov_nusselt_batch(&re, &pr, &fd, &mut out).unwrap();
        for i in 0..len {
            assert_eq!(
                out[i],
                petukhov_nusselt(re[i], pr[i], fd[i]),
                "petukhov {len} {i}"
            );
        }
    }
    // A bad lane stays in its lane.
    let re = [c(1.0e4), T::NAN, c(2.0e4), T::ZERO, c(-1.0), c(3.0e4)];
    let pr = [c(0.7); 6];
    let mut out = vec![Err(Error::NoValue { reason: "unset" }); 6];
    flat_plate_laminar_local_nusselt_batch(&re, &pr, &mut out).unwrap();
    for i in 0..6 {
        assert_eq!(
            out[i],
            flat_plate_laminar_local_nusselt(re[i], pr[i]),
            "lane {i}"
        );
    }
    assert!(out[0].is_ok() && out[1].is_err() && out[2].is_ok() && out[5].is_ok());
    // A wrong length gives BatchError and writes nothing.
    let sentinel = Err(Error::NoValue { reason: "unset" });
    for (n_pr, n_out) in [(5, 6), (7, 6), (6, 5), (6, 7), (0, 6)] {
        let mut out = vec![sentinel; n_out];
        let prs = vec![c(0.7); n_pr];
        let e = flat_plate_laminar_local_nusselt_batch(&re, &prs, &mut out).unwrap_err();
        assert_eq!(e.expected, 6);
        assert_eq!(e.found, if n_pr == 6 { n_out } else { n_pr });
        assert!(out.iter().all(|o| *o == sentinel), "nothing is written");
    }
    let e = petukhov_nusselt_batch(&re, &pr, &pr[..2], &mut [sentinel; 6]).unwrap_err();
    assert_eq!((e.expected, e.found), (6, 2));
    assert_ne!(batch_kernel(), "");
}

#[test]
fn new_batch_checks() {
    batch_checks::<f64>();
    batch_checks::<f32>();
}

/// D3.35 and D4.32: `Measured`, and the `_u` and `_propagate` forms of one fin function.
#[test]
fn measured_and_propagate() {
    for bad in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            Measured::new(1.0_f64, bad).map_err(UncertainError::from),
            Err(UncertainError::BadStdDev { .. })
        ));
    }
    assert_eq!(Measured::new(2.0_f64, 0.0).unwrap().std_dev(), 0.0);
    assert_eq!(Measured::exact(2.5_f32).std_dev(), 0.0);
    assert_eq!(Measured::exact(2.5_f32).value(), 2.5);
    let (x, sd) = ([1.5_f64, 0.25], [0.03125, 0.015_625]);
    let u = fin::straight_fin_efficiency_convective_tip_u(
        Measured::new(x[0], sd[0]).unwrap(),
        Measured::new(x[1], sd[1]).unwrap(),
    )
    .unwrap();
    let p = fin::straight_fin_efficiency_convective_tip_propagate(&x, &sd, None).unwrap();
    assert_eq!(u.value.to_bits(), p.output.value.to_bits());
    assert_eq!(u.std_dev.to_bits(), p.output.std_dev.to_bits());
    let id = [[1.0, 0.0], [0.0, 1.0]];
    let q = fin::straight_fin_efficiency_convective_tip_propagate(&x, &sd, Some(&id)).unwrap();
    assert!((q.output.std_dev - u.std_dev).abs() <= 1e-15 * u.std_dev);
    for bad in [
        [[1.0, 0.5], [0.25, 1.0]],
        [[2.0, 0.0], [0.0, 1.0]],
        [[1.0, 2.0], [2.0, 1.0]],
    ] {
        let r = fin::straight_fin_efficiency_convective_tip_propagate(&x, &sd, Some(&bad));
        assert!(
            matches!(r, Err(UncertainError::BadCorrelation { .. })),
            "{bad:?}"
        );
    }
    // Zero standard deviations: the value is still given, with std_dev 0.
    let z = fin::straight_fin_efficiency_adiabatic_tip_u(Measured::exact(1.5_f64)).unwrap();
    assert_eq!(z.std_dev, 0.0);
}

/// F5 (D3.30): with both `x` and `delta_t` invalid, the signature order names `x` first.
fn film_argument_order<T: Float>() {
    use ricemath_ht_conv::phase_change as pc;
    let (w, g) = (water::<T>(), T::from_f64(9.75));
    let (x, dt) = (T::ZERO, T::ZERO);
    assert_eq!(name_of(pc::nusselt_film_thickness(&w, g, x, dt)), "x");
    assert_eq!(
        name_of(pc::nusselt_film_local_coefficient(&w, g, x, dt)),
        "x"
    );
    assert_eq!(
        name_of(pc::nusselt_film_condensation_plate(&w, g, x, dt)),
        "length"
    );
}

#[test]
fn film_functions_name_x_before_delta_t() {
    film_argument_order::<f64>();
    film_argument_order::<f32>();
}

/// F5: valid-input arithmetic is the pre-repair expression, in its original order.
fn film_valid_bits<T: Float>() {
    use ricemath_ht_conv::phase_change as pc;
    for p in points()
        .into_iter()
        .filter(|p| p.name.starts_with("nusselt_film_"))
    {
        let s = sat::<T>(&p.variant);
        let a: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
        let (g, x, dt) = (a[0], a[1], a[2]);
        let scale = T::TWO * T::TWO * s.liquid_viscosity * s.liquid_conductivity * dt
            / (g * s.liquid_density * (s.liquid_density - s.vapour_density) * s.latent_heat);
        let d = (scale * x).sqrt().sqrt();
        let expected = match p.name.as_str() {
            "nusselt_film_thickness" => d,
            "nusselt_film_local_coefficient" => s.liquid_conductivity / d,
            "nusselt_film_condensation_plate" => {
                T::from_f64(4.0 / 3.0) * (s.liquid_conductivity / d)
            }
            _ => panic!("unexpected film function: {}", p.name),
        };
        let got = call_new::<T>(&p.name, &p.variant, &a).unwrap().unwrap();
        assert_eq!(
            got.value.to_f64().to_bits(),
            expected.to_f64().to_bits(),
            "{}",
            p.name
        );
        // Earlier arguments must retain precedence over the newly moved distance check.
        assert_eq!(
            name_of(pc::nusselt_film_thickness(&s, T::ZERO, T::ZERO, dt)),
            "g"
        );
    }
}

#[test]
fn film_valid_results_keep_their_bits() {
    film_valid_bits::<f64>();
    film_valid_bits::<f32>();
}

fn uncertain_jump_both_types<T: Float + uncertain::MeasuredFloat>() {
    use uncertain::{Measured, UncertainError};
    let ra = T::from_f64(1e7);
    let uncertain = horizontal_plate::horizontal_plate_upper_hot_nusselt_u(
        Measured::new(ra, T::from_f64(1e4)).unwrap(),
    );
    assert!(matches!(uncertain, Err(UncertainError::Unavailable(_))));
    let exact =
        horizontal_plate::horizontal_plate_upper_hot_nusselt_u(Measured::exact(ra)).unwrap();
    assert_eq!(
        exact.value.to_f64().to_bits(),
        horizontal_plate_upper_hot_nusselt(ra)
            .unwrap()
            .value
            .to_f64()
            .to_bits()
    );
    assert_eq!(exact.std_dev, T::ZERO);
}

#[test]
fn uncertain_jump_and_exact_value_both_precisions() {
    uncertain_jump_both_types::<f64>();
    uncertain_jump_both_types::<f32>();
}

fn shared_float_interface<T: Float>() {
    let zero = T::ZERO;
    let one = T::ONE;
    assert_eq!(one + one, T::TWO);
    assert_eq!(one / T::TWO, T::HALF);
    assert!(T::NAN.is_nan());
    assert!(T::MAX.is_finite() && T::MIN_POSITIVE > zero);
    assert!(T::EPSILON > zero);
    assert!(matches!(T::MANTISSA_DIGITS, 24 | 53));
    for value in [
        one.abs(),
        one.sqrt(),
        one.cbrt(),
        one.powf(one),
        zero.exp(),
        T::from_f64(1.0),
    ] {
        assert_eq!(value, one);
    }
    for value in [zero.exp_m1(), one.ln(), zero.ln_1p()] {
        assert_eq!(value, zero);
    }
    let estimate = Estimate {
        value: one,
        out_of_range: Some("re"),
    };
    assert!(!estimate.in_range());
    assert!(matches!(
        estimate.checked(),
        Err(Error::OutOfRange { name: "re" })
    ));
    let error: &dyn core::error::Error = &Error::OutOfRange { name: "re" };
    assert_ne!(error.to_string(), "");
}

#[test]
fn shared_api_both_precisions() {
    shared_float_interface::<f64>();
    shared_float_interface::<f32>();
    assert_ne!(VERSION, "");
    let source = include_str!("../src/float.rs");
    assert!(source.contains("mod private {") && source.contains("+ private::Sealed"));
    for source in [
        include_str!("../src/error.rs"),
        include_str!("../src/kinds.rs"),
    ] {
        assert!(source.contains("#[non_exhaustive]"));
    }
}

#[path = "sverif/endpoints.rs"]
mod endpoints;

/// Given every spec branch and type, the matrix must cover and replay every identity.
#[test]
fn branch_and_tuple_replay_needs_no_external_tools() {
    for name in [
        "spec_branch_matrix_replays_both_types",
        "fresh_tuple_exclusion_regressions",
    ] {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", name])
            .env("PATH", "")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{name} requires an external tool: {} {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

/// Given every spec branch and type, the matrix must cover and replay every identity.
#[test]
fn spec_branch_matrix_replays_both_types() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    // The repository gate checks this spec-derived inventory against current specs.
    // The package includes the metadata and always performs numerical replay in Rust.
    let inventory = include_str!("sverif/generated/branch_inventory.tsv");
    let expected: std::collections::BTreeSet<_> = inventory.lines().collect();
    let fixtures = tuples::Fixtures::read();
    let text = std::fs::read_to_string(root.join("tests/sverif/generated/branches.tsv"))
        .expect("generate the spec branch matrix");
    let mut found = std::collections::BTreeMap::<String, Vec<Vec<&str>>>::new();
    for line in text.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 11, "{line}");
        found
            .entry(fields[..5].join("\t"))
            .or_default()
            .push(fields);
    }
    let actual: std::collections::BTreeSet<_> = found.keys().map(String::as_str).collect();
    assert_eq!(actual, expected, "missing or stale spec branch/type");
    for rows in found.values() {
        if rows[0][5] == "complete set" {
            assert_eq!(rows[0][1], "zukauskas_row_correction");
            assert_eq!(rows[0][6], "19");
            let inputs: std::collections::BTreeSet<_> = rows.iter().map(|r| r[8]).collect();
            let complete: std::collections::BTreeSet<_> =
                (1..20).map(|n| format!("{n}.0")).collect();
            assert_eq!(inputs, complete.iter().map(String::as_str).collect());
        } else {
            assert!(rows.iter().all(|r| r[5] == "fresh" && r[6] == "0"));
        }
        for row in rows {
            if row[5] == "fresh" {
                let args: Vec<_> = row[8].split(',').map(common::num).collect();
                fixtures.require_unused(row[1], row[7], &args).unwrap();
            }
            match row[2] {
                "f64" => replay_branch::<f64>(row),
                "f32" => replay_branch::<f32>(row),
                other => panic!("unexpected number type {other}"),
            }
        }
    }
}

/// Compare with the independently generated reference and the existing route budget.
fn replay_branch<T: Float>(row: &[&str]) {
    let name = row[1];
    let args: Vec<T> = row[8]
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|s| T::from_f64(common::num(s)))
        .collect();
    let oracle = common::num(row[9]);
    let scale = common::num(row[10]);
    let got = call::<T>(name, row[7], &args).unwrap().unwrap();
    let table = common::Table::read::<T>();
    let main_k = min_k(&table, name);
    let budgets = extension_budgets::<T>();
    let k = if main_k.is_finite() {
        main_k
    } else {
        let declared: Vec<f64> = budgets
            .iter()
            .filter(|(_, n, _)| n == name)
            .map(|(_, _, k)| *k)
            .collect();
        if declared.is_empty() {
            match name {
                "seban_shimazaki_nusselt" | "skupinski_nusselt" | "lyon_nusselt" => 16.0,
                // Retain the existing SVERIF exploratory cap where the spec has no numeric bound.
                "richardson_number"
                | "mixed_convection_nusselt"
                | "fand_cylinder_nusselt"
                | "perkins_leppert_cylinder_nusselt"
                | "sanitjai_goldstein_cylinder_nusselt" => 64.0,
                other => panic!("missing declared budget: {other}"),
            }
        } else {
            declared.into_iter().fold(64.0, f64::min)
        }
    };
    assert!(
        (got.value.to_f64() - oracle).abs() <= k * T::EPSILON.to_f64() * scale,
        "{} {} {}: actual {:?}, oracle {oracle}, k {k}",
        row[1],
        row[2],
        row[3],
        got.value
    );
}

/// Given duplicate rounded inputs in any data layout, tuple exclusion must name the tuple.
#[test]
fn fresh_tuple_exclusion_regressions() {
    let fixtures = tuples::Fixtures::read();
    let cases = include_str!("sverif/generated/tuple_cases.tsv");
    let mut count = 0;
    for line in cases.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 4);
        let args: Vec<_> = fields[3]
            .split(',')
            .filter(|v| !v.is_empty())
            .map(common::num)
            .collect();
        let message = fixtures
            .require_unused(fields[1], fields[2], &args)
            .unwrap_err();
        assert!(message.starts_with("fresh tuple repeats fixture/data:"));
        assert!(message.contains(fields[1]) && message.contains(&format!("{args:?}")));
        let mut unused = args;
        unused[0] = 1.234_567_890_123_456_7;
        assert!(
            fixtures
                .require_unused(fields[1], fields[2], &unused)
                .is_ok(),
            "unused control tuple rejected: {line}"
        );
        count += 1;
    }
    assert!(count > 0);
}

/// Given each assertion and data row, its used bound must fit its own source.
#[test]
fn assertion_bounds_do_not_exceed_their_sources() {
    assertion_audit::check();
}

/// Given deliberate widened tolerances, the independent bound comparison rejects them.
#[test]
fn assertion_bound_negative_controls() {
    assertion_audit::negative_controls();
}
