//! The validation report: the replay counts and the largest error of every function and type,
//! compared with `docs/validation-report.json`.
//!
//! Run with `HTCONV_WRITE_REPORT=1` to write the file instead of comparing.

mod common;

use ricemath_ht_conv::cylinder_sphere::{
    fand_cylinder_nusselt, perkins_leppert_cylinder_nusselt, sanitjai_goldstein_cylinder_nusselt,
};
use ricemath_ht_conv::fin::{
    annular_fin_efficiency_adiabatic_tip, annular_fin_efficiency_convective_tip,
    corrected_fin_length, overall_surface_efficiency, pin_fin_efficiency_adiabatic_tip,
    pin_fin_efficiency_convective_tip, straight_fin_efficiency_adiabatic_tip,
    straight_fin_efficiency_convective_tip,
};
use ricemath_ht_conv::flat_plate::{
    churchill_ozoe_heat_flux_local_nusselt, flat_plate_laminar_heat_flux_local_nusselt,
    flat_plate_turbulent_heat_flux_local_nusselt, unheated_start_laminar_factor,
    unheated_start_turbulent_factor,
};
use ricemath_ht_conv::internal_classic::{
    lyon_nusselt, seban_shimazaki_nusselt, skupinski_nusselt,
};
use ricemath_ht_conv::internal_laminar::{
    rectangular_hydraulic_diameter, shah_entry_mean_nusselt_t, shah_london_rectangular_nusselt_h1,
    shah_london_rectangular_nusselt_t, vdi_laminar_mean_nusselt_t,
};
use ricemath_ht_conv::internal_turbulent::{
    colebrook_friction_factor, haaland_friction_factor, swamee_jain_friction_factor,
};
use ricemath_ht_conv::natural_external::{
    kuehn_goldstein_horizontal_cylinder_nusselt, mixed_convection_nusselt,
    popiel_churchill_vertical_cylinder_nusselt,
};
use ricemath_ht_conv::phase_change::{
    Saturation, condensate_flow_per_width, film_reynolds_number, inclined_plate_gravity,
    nusselt_film_condensation_plate, nusselt_film_local_coefficient, nusselt_film_thickness,
    rohsenow_excess_temperature, rohsenow_heat_flux, zuber_critical_heat_flux,
    zuber_large_plate_constant,
};
use ricemath_ht_conv::{
    Error, Estimate, Float, HeatFlow, TubeLayout, catton_vertical_enclosure_nusselt,
    churchill_bernstein_cylinder_nusselt, churchill_chu_horizontal_cylinder_nusselt,
    churchill_chu_vertical_plate_laminar_nusselt, churchill_chu_vertical_plate_nusselt,
    churchill_ozoe_flat_plate_local_nusselt, churchill_sphere_natural_nusselt, colburn_nusselt,
    concentric_cylinders_conductivity_ratio, concentric_spheres_conductivity_ratio,
    dittus_boelter_nusselt, flat_plate_laminar_average_nusselt, flat_plate_laminar_local_nusselt,
    flat_plate_mixed_average_nusselt, flat_plate_turbulent_local_nusselt,
    globe_dropkin_horizontal_enclosure_nusselt, gnielinski_nusselt, hausen_nusselt,
    hollands_horizontal_enclosure_nusselt, horizontal_plate_lower_hot_nusselt,
    horizontal_plate_upper_hot_nusselt, macgregor_emery_vertical_enclosure_nusselt,
    petukhov_friction_factor, petukhov_nusselt, sieder_tate_laminar_nusselt,
    sieder_tate_turbulent_nusselt, tube_bank_max_velocity_ratio, whitaker_sphere_nusselt,
    zukauskas_cylinder_nusselt, zukauskas_row_correction, zukauskas_tube_bank_nusselt,
};

fn heat_flow(variant: &str) -> HeatFlow {
    match variant {
        "to_fluid" => HeatFlow::ToFluid,
        "from_fluid" => HeatFlow::FromFluid,
        other => panic!("not a heat flow: {other}"),
    }
}

fn layout(variant: &str) -> TubeLayout {
    match variant {
        "aligned" => TubeLayout::Aligned,
        "staggered" => TubeLayout::Staggered,
        other => panic!("not a tube layout: {other}"),
    }
}

type Named = Vec<(&'static str, common::Report)>;

/// Replays every function of the fixture, in the order of the fixture file.
fn replay_internal<T: Float>() -> Named {
    let mut out: Named = Vec::new();
    macro_rules! run {
        ($name:literal, $f:expr) => {
            out.push(($name, common::replay::<T, _>($name, $f)));
        };
    }
    run!("dittus_boelter_nusselt", |v, a| dittus_boelter_nusselt(
        a[0],
        a[1],
        heat_flow(v)
    ));
    run!("gnielinski_nusselt", |_, a| gnielinski_nusselt(
        a[0], a[1], a[2]
    ));
    run!("petukhov_friction_factor", |_, a| petukhov_friction_factor(
        a[0]
    ));
    run!("hausen_nusselt", |_, a| hausen_nusselt(a[0], a[1], a[2]));
    run!("sieder_tate_laminar_nusselt", |_, a| {
        sieder_tate_laminar_nusselt(a[0], a[1], a[2], a[3])
    });
    run!("sieder_tate_turbulent_nusselt", |_, a| {
        sieder_tate_turbulent_nusselt(a[0], a[1], a[2])
    });
    run!("colburn_nusselt", |_, a| colburn_nusselt(a[0], a[1]));
    run!("petukhov_nusselt", |_, a| petukhov_nusselt(
        a[0], a[1], a[2]
    ));
    run!("flat_plate_laminar_local_nusselt", |_, a| {
        flat_plate_laminar_local_nusselt(a[0], a[1])
    });
    run!("flat_plate_laminar_average_nusselt", |_, a| {
        flat_plate_laminar_average_nusselt(a[0], a[1])
    });
    run!("flat_plate_turbulent_local_nusselt", |_, a| {
        flat_plate_turbulent_local_nusselt(a[0], a[1])
    });
    run!("flat_plate_mixed_average_nusselt", |_, a| {
        flat_plate_mixed_average_nusselt(a[0], a[1], a[2])
    });
    run!("churchill_ozoe_flat_plate_local_nusselt", |_, a| {
        churchill_ozoe_flat_plate_local_nusselt(a[0], a[1])
    });
    run!("churchill_bernstein_cylinder_nusselt", |_, a| {
        churchill_bernstein_cylinder_nusselt(a[0], a[1])
    });
    run!("zukauskas_cylinder_nusselt", |_, a| {
        zukauskas_cylinder_nusselt(a[0], a[1], a[2])
    });
    run!("whitaker_sphere_nusselt", |_, a| whitaker_sphere_nusselt(
        a[0], a[1], a[2]
    ));
    out
}

/// Replays the external-flow, natural-convection and enclosure functions.
fn replay_external<T: Float>() -> Named {
    let mut out: Named = Vec::new();
    macro_rules! run {
        ($name:literal, $f:expr) => {
            out.push(($name, common::replay::<T, _>($name, $f)));
        };
    }
    run!("zukauskas_tube_bank_nusselt", |v, a| {
        zukauskas_tube_bank_nusselt(layout(v), a[0], a[1], a[2], a[3])
    });
    run!("zukauskas_row_correction", |v, _| {
        let (name, n) = v.split_once('/').unwrap();
        zukauskas_row_correction(layout(name), n.parse().unwrap())
    });
    run!("tube_bank_max_velocity_ratio", |v, a| {
        tube_bank_max_velocity_ratio(layout(v), a[0], a[1])
    });
    run!("churchill_chu_vertical_plate_nusselt", |_, a| {
        churchill_chu_vertical_plate_nusselt(a[0], a[1])
    });
    run!("churchill_chu_vertical_plate_laminar_nusselt", |_, a| {
        churchill_chu_vertical_plate_laminar_nusselt(a[0], a[1])
    });
    run!("churchill_chu_horizontal_cylinder_nusselt", |_, a| {
        churchill_chu_horizontal_cylinder_nusselt(a[0], a[1])
    });
    run!("churchill_sphere_natural_nusselt", |_, a| {
        churchill_sphere_natural_nusselt(a[0], a[1])
    });
    run!("horizontal_plate_upper_hot_nusselt", |_, a| {
        horizontal_plate_upper_hot_nusselt(a[0])
    });
    run!("horizontal_plate_lower_hot_nusselt", |_, a| {
        horizontal_plate_lower_hot_nusselt(a[0])
    });
    run!("hollands_horizontal_enclosure_nusselt", |_, a| {
        hollands_horizontal_enclosure_nusselt(a[0])
    });
    run!("globe_dropkin_horizontal_enclosure_nusselt", |_, a| {
        globe_dropkin_horizontal_enclosure_nusselt(a[0], a[1])
    });
    run!("catton_vertical_enclosure_nusselt", |_, a| {
        catton_vertical_enclosure_nusselt(a[0], a[1], a[2])
    });
    run!("macgregor_emery_vertical_enclosure_nusselt", |_, a| {
        macgregor_emery_vertical_enclosure_nusselt(a[0], a[1], a[2])
    });
    run!("concentric_cylinders_conductivity_ratio", |_, a| {
        concentric_cylinders_conductivity_ratio(a[0], a[1], a[2])
    });
    run!("concentric_spheres_conductivity_ratio", |_, a| {
        concentric_spheres_conductivity_ratio(a[0], a[1], a[2])
    });
    out
}

// ---- Functions whose reference rows are in `tests/data/`, one file per group of functions. ----

/// What a row says about the `out_of_range` flag.
enum Flag {
    /// The row has no statement about the flag.
    Skip,
    /// The flag must be this name, or `None`.
    Name(Option<String>),
    /// The flag must be set (`true`) or not set (`false`); the name is not in the row.
    Any(bool),
}

/// One reference row of a `tests/data/` file.
struct Row {
    name: String,
    variant: String,
    args: Vec<f64>,
    /// `-` for a value row, else the error name (`NoValue`, `InvalidInput` or `InvalidInput:<name>`).
    error: String,
    o: f64,
    k: f64,
    scale: f64,
    /// The bound `k` is an absolute bound, not `k * eps * scale`.
    absolute: bool,
    flag: Flag,
    has_x: bool,
}

fn n(s: &str) -> f64 {
    if s == "-" { f64::NAN } else { common::num(s) }
}

fn names(s: &str) -> Flag {
    Flag::Name((s != "-" && s != "in").then(|| s.to_string()))
}

fn error_text(s: &str) -> String {
    if s == "no_value" {
        "NoValue".into()
    } else {
        s.into()
    }
}

/// A row with the common fields; the parsers set the rest.
fn row(f: &[&str], args: Vec<f64>) -> Row {
    Row {
        name: f[0].to_string(),
        variant: "-".into(),
        args,
        error: "-".into(),
        o: f64::NAN,
        k: 0.0,
        scale: f64::NAN,
        absolute: false,
        flag: Flag::Skip,
        has_x: false,
    }
}

fn nums(f: &[&str]) -> Vec<f64> {
    f.iter()
        .filter(|s| **s != "-")
        .map(|s| common::num(s))
        .collect()
}

fn p_cylinder(f: &[&str]) -> Row {
    let mut r = row(f, nums(&f[1..4]));
    (r.error, r.o, r.k, r.flag, r.has_x) =
        (f[7].into(), n(f[4]), n(f[6]), names(f[8]), f[5] != "-");
    r.scale = r.o.abs();
    r
}

fn p_heat_flux(f: &[&str]) -> Row {
    let mut r = row(f, nums(&f[1..3]));
    (r.error, r.o, r.scale, r.k, r.has_x) = (f[3].into(), n(f[4]), n(f[6]), n(f[7]), f[9] != "-");
    r.flag = if f[2] == "-" { Flag::Skip } else { names(f[8]) };
    r
}

fn p_entry(f: &[&str]) -> Row {
    let mut r = row(f, nums(&f[1..4]));
    (r.error, r.o, r.k, r.has_x) = (f[9].into(), n(f[4]), n(f[8]), f[6] != "-");
    r.scale = r.o.abs();
    r
}

fn p_liquid_metal(f: &[&str]) -> Row {
    let mut r = row(f, nums(&f[2..3]));
    (r.error, r.o, r.k, r.flag) = (f[5].into(), n(f[3]), 16.0, names(f[4]));
    r.scale = r.o.abs();
    r
}

fn p_mixed(f: &[&str]) -> Row {
    let mut r = row(f, nums(&f[2..5]));
    r.variant = f[1].into();
    (r.error, r.o, r.k, r.absolute, r.flag) = (
        error_text(f[5]),
        n(f[6]),
        n(f[7]),
        true,
        Flag::Any(f[8] != "-"),
    );
    r
}

fn p_natural(f: &[&str]) -> Row {
    let mut r = row(f, nums(&f[1..4]));
    (r.error, r.o, r.scale, r.k, r.flag, r.has_x) = (
        f[4].into(),
        n(f[5]),
        n(f[7]),
        n(f[8]),
        names(f[9]),
        f[10] != "-",
    );
    r
}

fn p_rectangular(f: &[&str]) -> Row {
    let mut r = row(f, nums(&f[1..3]));
    (r.error, r.o, r.k, r.flag, r.has_x) =
        (f[7].into(), n(f[3]), n(f[6]), names(f[8]), f[5] != "-");
    r.scale = r.o.abs();
    r
}

fn p_rough(f: &[&str]) -> Row {
    let mut r = row(f, nums(&f[2..7]));
    (r.error, r.o, r.scale, r.k, r.flag, r.has_x) = (
        f[7].into(),
        n(f[8]),
        n(f[10]),
        n(f[11]),
        names(f[12]),
        f[13] != "-",
    );
    r
}

fn p_shah(f: &[&str]) -> Row {
    let mut r = row(f, nums(&f[1..4]));
    (r.error, r.o, r.k, r.flag, r.has_x) =
        (f[8].into(), n(f[4]), n(f[7]), names(f[9]), f[6] != "-");
    r.scale = r.o.abs();
    r
}

fn p_fin(f: &[&str]) -> Row {
    let mut r = row(f, nums(&f[1..4]));
    (r.o, r.k, r.flag) = (n(f[4]), n(f[5]), Flag::Name(None));
    r.scale = r.o.abs();
    r
}

fn p_phase(f: &[&str]) -> Row {
    let mut r = row(f, nums(&f[1..12]));
    (r.o, r.k) = (n(f[12]), n(f[13]));
    r.scale = r.o.abs();
    r
}

/// Reads the rows of a data file: the lines with `#` and the column line are skipped.
/// `file` is the path under `tests/data/`; the f32 file has the suffix `_f32` when `split`.
fn load<T: Float>(file: &str, split: bool, parse: fn(&[&str]) -> Row) -> Vec<Row> {
    let file = match (split, T::MANTISSA_DIGITS == 53) {
        (true, false) => file.replace(".tsv", "_f32.tsv"),
        _ => file.to_string(),
    };
    let path = format!("{}/tests/data/{file}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .map(|l| parse(&l.split('\t').collect::<Vec<_>>()))
        .collect()
}

fn error_ok<T>(want: &str, got: &Result<Estimate<T>, Error>) -> bool {
    match want {
        "NoValue" => matches!(got, Err(Error::NoValue { .. })),
        "InvalidInput" => matches!(got, Err(Error::InvalidInput { .. })),
        _ => {
            let name = want.strip_prefix("InvalidInput:").unwrap_or(want);
            matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name)
        }
    }
}

/// Replays the rows of one function. The bound is `k * eps * scale` (an absolute `k` for the
/// mixed-convection rows, where the unit of `worst` is that bound); `worst` is the largest
/// `|y - o|` in units of `eps * scale`. Route X is counted (`x_rows`), not replayed: the test of
/// the function replays it.
fn engine<T: Float, F: Fn(&str, &[T]) -> Result<Estimate<T>, Error>>(
    function: &str,
    rows: &[Row],
    f: F,
) -> common::Report {
    let mut report = common::Report::default();
    let mut failures = Vec::new();
    for r in rows.iter().filter(|r| r.name == function) {
        report.rows += 1;
        let a: Vec<T> = r.args.iter().map(|&v| T::from_f64(v)).collect();
        let got = f(&r.variant, &a);
        let at = format!("{function} {} {:?}", r.variant, r.args);
        if r.error != "-" {
            report.error_rows += 1;
            if !error_ok(&r.error, &got) {
                failures.push(format!("{at}: expected {}, got {got:?}", r.error));
            }
            continue;
        }
        let est = match got {
            Ok(e) => e,
            Err(e) => {
                failures.push(format!("{at}: expected a value, got {e:?}"));
                continue;
            }
        };
        let y = est.value.to_f64();
        let (bound, unit) = if r.absolute {
            (r.k, r.k)
        } else {
            let u = T::EPSILON.to_f64() * r.scale;
            (r.k * u, u)
        };
        if unit > 0.0 {
            report.worst = report.worst.max((y - r.o).abs() / unit);
        }
        if (y - r.o).abs() > bound || y.is_nan() {
            failures.push(format!(
                "{at}: got {y:e}, oracle {:e}, bound {bound:e}",
                r.o
            ));
        }
        let flag_ok = match &r.flag {
            Flag::Skip => true,
            Flag::Name(w) => est.out_of_range == w.as_deref(),
            Flag::Any(b) => est.out_of_range.is_some() == *b,
        };
        if !flag_ok {
            failures.push(format!("{at}: range flag {:?}", est.out_of_range));
        }
        if !matches!(r.flag, Flag::Skip) && est.out_of_range.is_some() {
            report.flagged_rows += 1;
        }
        report.x_rows += usize::from(r.has_x);
    }
    assert!(report.rows > 0, "no rows of {function}");
    assert!(
        failures.is_empty(),
        "{function}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    report
}

fn value<T: Float>(r: Result<T, Error>) -> Result<Estimate<T>, Error> {
    r.map(|value| Estimate {
        value,
        out_of_range: None,
    })
}

fn fluid<T: Float>(v: &[T]) -> Saturation<T> {
    Saturation {
        liquid_density: v[0],
        vapour_density: v[1],
        liquid_viscosity: v[2],
        liquid_conductivity: v[3],
        liquid_heat_capacity: v[4],
        latent_heat: v[5],
        surface_tension: v[6],
    }
}

fn phase_call<T: Float>(name: &str, v: &[T]) -> Result<Estimate<T>, Error> {
    let f = fluid(v);
    let g = v[7];
    let (a, b, c) = (v[8], v[9], v[10]);
    match name {
        "rohsenow_heat_flux" => rohsenow_heat_flux(&f, g, a, b, c),
        "rohsenow_excess_temperature" => rohsenow_excess_temperature(&f, g, a, b, c),
        "zuber_critical_heat_flux" => zuber_critical_heat_flux(&f, g, a),
        "zuber_large_plate_constant" => value(Ok(zuber_large_plate_constant())),
        "nusselt_film_thickness" => nusselt_film_thickness(&f, g, a, b),
        "nusselt_film_local_coefficient" => nusselt_film_local_coefficient(&f, g, a, b),
        "nusselt_film_condensation_plate" => nusselt_film_condensation_plate(&f, g, a, b),
        "condensate_flow_per_width" => condensate_flow_per_width(a, b, c, f.latent_heat),
        "film_reynolds_number" => film_reynolds_number(a, f.liquid_viscosity),
        "inclined_plate_gravity" => inclined_plate_gravity(g, a),
        _ => panic!("unknown function: {name}"),
    }
}

fn fin_call<T: Float>(name: &str, a: &[T]) -> Result<Estimate<T>, Error> {
    match name {
        "straight_fin_efficiency_adiabatic_tip" => straight_fin_efficiency_adiabatic_tip(a[0]),
        "straight_fin_efficiency_convective_tip" => {
            straight_fin_efficiency_convective_tip(a[0], a[1])
        }
        "pin_fin_efficiency_adiabatic_tip" => pin_fin_efficiency_adiabatic_tip(a[0]),
        "pin_fin_efficiency_convective_tip" => pin_fin_efficiency_convective_tip(a[0], a[1]),
        "annular_fin_efficiency_adiabatic_tip" => annular_fin_efficiency_adiabatic_tip(a[0], a[1]),
        "annular_fin_efficiency_convective_tip" => {
            annular_fin_efficiency_convective_tip(a[0], a[1], a[2])
        }
        "corrected_fin_length" => corrected_fin_length(a[0], a[1]),
        "overall_surface_efficiency" => overall_surface_efficiency(a[0], a[1], a[2]),
        _ => panic!("unknown fin function: {name}"),
    }
}

/// The functions with reference rows that the first part of the report does not cover.
fn replay_more<T: Float>() -> Named {
    let mut out: Named = Vec::new();
    macro_rules! run {
        ($name:literal, $rows:expr, $f:expr) => {
            out.push(($name, engine::<T, _>($name, &$rows, $f)));
        };
    }
    let rows = load::<T>("cylinder_more.tsv", true, p_cylinder);
    run!("fand_cylinder_nusselt", rows, |_, a| fand_cylinder_nusselt(
        a[0], a[1]
    ));
    run!("perkins_leppert_cylinder_nusselt", rows, |_, a| {
        perkins_leppert_cylinder_nusselt(a[0], a[1], a[2])
    });
    run!("sanitjai_goldstein_cylinder_nusselt", rows, |_, a| {
        sanitjai_goldstein_cylinder_nusselt(a[0], a[1])
    });
    let rows = load::<T>("fin/fin.tsv", false, p_fin);
    for name in [
        "annular_fin_efficiency_adiabatic_tip",
        "annular_fin_efficiency_convective_tip",
        "corrected_fin_length",
        "overall_surface_efficiency",
        "pin_fin_efficiency_adiabatic_tip",
        "pin_fin_efficiency_convective_tip",
        "straight_fin_efficiency_adiabatic_tip",
        "straight_fin_efficiency_convective_tip",
    ] {
        out.push((name, engine::<T, _>(name, &rows, |_, a| fin_call(name, a))));
    }
    let rows = load::<T>("heat_flux_plate.tsv", true, p_heat_flux);
    run!("churchill_ozoe_heat_flux_local_nusselt", rows, |_, a| {
        churchill_ozoe_heat_flux_local_nusselt(a[0], a[1])
    });
    run!(
        "flat_plate_laminar_heat_flux_local_nusselt",
        rows,
        |_, a| { flat_plate_laminar_heat_flux_local_nusselt(a[0], a[1]) }
    );
    run!(
        "flat_plate_turbulent_heat_flux_local_nusselt",
        rows,
        |_, a| { flat_plate_turbulent_heat_flux_local_nusselt(a[0], a[1]) }
    );
    run!("unheated_start_laminar_factor", rows, |_, a| {
        value(unheated_start_laminar_factor(a[0]))
    });
    run!("unheated_start_turbulent_factor", rows, |_, a| {
        value(unheated_start_turbulent_factor(a[0]))
    });
    let rows = load::<T>("liquid_metal.tsv", true, p_liquid_metal);
    run!("lyon_nusselt", rows, |_, a| lyon_nusselt(a[0]));
    run!("seban_shimazaki_nusselt", rows, |_, a| {
        seban_shimazaki_nusselt(a[0])
    });
    run!("skupinski_nusselt", rows, |_, a| skupinski_nusselt(a[0]));
    out
}

/// The duct, entry, friction, cylinder and mixed-convection functions.
fn replay_more_flow<T: Float>() -> Named {
    let mut out: Named = Vec::new();
    macro_rules! run {
        ($name:literal, $rows:expr, $f:expr) => {
            out.push(($name, engine::<T, _>($name, &$rows, $f)));
        };
    }
    let rows = load::<T>("rectangular_duct.tsv", true, p_rectangular);
    run!("rectangular_hydraulic_diameter", rows, |_, a| {
        value(rectangular_hydraulic_diameter(a[0], a[1]))
    });
    run!("shah_london_rectangular_nusselt_h1", rows, |_, a| {
        shah_london_rectangular_nusselt_h1(a[0])
    });
    run!("shah_london_rectangular_nusselt_t", rows, |_, a| {
        shah_london_rectangular_nusselt_t(a[0])
    });
    let rows = load::<T>("shah_entry_mean.tsv", true, p_shah);
    run!("shah_entry_mean_nusselt_t", rows, |_, a| {
        shah_entry_mean_nusselt_t(a[0], a[1], a[2])
    });
    let rows = load::<T>("laminar_entry_mean.tsv", true, p_entry);
    run!("vdi_laminar_mean_nusselt_t", rows, |_, a| {
        vdi_laminar_mean_nusselt_t(a[0], a[1], a[2])
    });
    let rows = load::<T>("rough_friction.tsv", true, p_rough);
    run!("colebrook_friction_factor", rows, |_, a| {
        colebrook_friction_factor(a[0], a[1])
    });
    run!("haaland_friction_factor", rows, |_, a| {
        haaland_friction_factor(a[0], a[1])
    });
    run!("swamee_jain_friction_factor", rows, |_, a| {
        swamee_jain_friction_factor(a[0], a[1])
    });
    let rows = load::<T>("natural_cylinders.tsv", true, p_natural);
    run!(
        "kuehn_goldstein_horizontal_cylinder_nusselt",
        rows,
        |_, a| { kuehn_goldstein_horizontal_cylinder_nusselt(a[0], a[1]) }
    );
    run!(
        "popiel_churchill_vertical_cylinder_nusselt",
        rows,
        |_, a| { popiel_churchill_vertical_cylinder_nusselt(a[0], a[1], a[2]) }
    );
    let rows = load::<T>("mixed_convection.tsv", true, p_mixed);
    run!("mixed_convection_nusselt", rows, |v, a| {
        mixed_convection_nusselt(a[0], a[1], a[2], v == "assisting")
    });
    // `richardson_number` is not here: its row gr = 0 is an open fault (see `NOT_IN_REPORT` in
    // `tests/validation_report_coverage.rs`).
    out
}

/// The boiling and film condensation functions.
fn replay_more_phase<T: Float>() -> Named {
    let mut out: Named = Vec::new();
    let rows = load::<T>("phase_change/phase_change.tsv", false, p_phase);
    for name in [
        "condensate_flow_per_width",
        "film_reynolds_number",
        "inclined_plate_gravity",
        "nusselt_film_condensation_plate",
        "nusselt_film_local_coefficient",
        "nusselt_film_thickness",
        "rohsenow_excess_temperature",
        "rohsenow_heat_flux",
        "zuber_critical_heat_flux",
        "zuber_large_plate_constant",
    ] {
        out.push((
            name,
            engine::<T, _>(name, &rows, |_, a| phase_call(name, a)),
        ));
    }
    out
}

fn replay_all<T: Float>() -> Named {
    let mut out = replay_internal::<T>();
    out.extend(replay_external::<T>());
    out.extend(replay_more::<T>());
    out.extend(replay_more_flow::<T>());
    out.extend(replay_more_phase::<T>());
    out
}

fn all() -> Vec<(&'static str, Named)> {
    vec![("f64", replay_all::<f64>()), ("f32", replay_all::<f32>())]
}

fn report_text() -> String {
    let mut lines = Vec::new();
    for (ty, reports) in all() {
        for (name, r) in reports {
            lines.push(format!(
                "{{\"function\":\"{name}\",\"type\":\"{ty}\",\"rows\":{},\"error_rows\":{},\"flagged_rows\":{},\"x_rows\":{},\"mono_steps\":{},\"worst\":{:.3}}}",
                r.rows, r.error_rows, r.flagged_rows, r.x_rows, r.mono_steps, r.worst
            ));
        }
    }
    format!("{{\"functions\":[\n{}\n]}}\n", lines.join(",\n"))
}

#[test]
fn report_matches_file() {
    let text = report_text();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/validation-report.json");
    if std::env::var("HTCONV_WRITE_REPORT").as_deref() == Ok("1") {
        std::fs::write(path, &text).unwrap();
        return;
    }
    let want = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert_eq!(text, want, "docs/validation-report.json differs");
}

#[test]
fn worst_is_finite_and_rows_sum() {
    for (ty, reports) in all() {
        assert_eq!(reports.len(), 31 + 40, "{ty}");
        let mut sum = 0;
        for (i, (name, r)) in reports.iter().enumerate() {
            assert!(r.worst.is_finite(), "{ty} {name}");
            if i < 31 {
                sum += r.rows;
            }
        }
        assert_eq!(sum, 4026, "{ty}");
    }
}
