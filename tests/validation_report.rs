//! The validation report: the replay counts and the largest error of every function and type,
//! compared with `docs/validation-report.json`.
//!
//! Run with `HTCONV_WRITE_REPORT=1` to write the file instead of comparing.

mod common;

use ricemath_ht_conv::{
    Float, HeatFlow, TubeLayout, catton_vertical_enclosure_nusselt,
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

fn replay_all<T: Float>() -> Named {
    let mut out = replay_internal::<T>();
    out.extend(replay_external::<T>());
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
        assert_eq!(reports.len(), 31);
        let mut sum = 0;
        for (name, r) in &reports {
            assert!(r.worst.is_finite(), "{ty} {name}");
            sum += r.rows;
        }
        assert_eq!(sum, 4026, "{ty}");
    }
}
