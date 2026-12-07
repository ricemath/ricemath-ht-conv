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
    for p in points() {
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
    let covered: std::collections::BTreeSet<String> =
        points().into_iter().map(|p| p.name).collect();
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
