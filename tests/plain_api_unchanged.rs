//! Pins the plain (no uncertainty) API: each public Rust signature, each function of the C header
//! and the result bits (f64 and f32) of each public scalar function at three normal points.
//!
//! The test reads the signatures from `src/*.rs` and from `capi/include/ricemath_htconv.h`
//! itself. It fails when a pinned signature or result changes or is missing; a new function is
//! allowed. The test never writes the data. To write `tests/data/plain_api.txt` again, run
//! (from the repository root):
//!
//! ```sh
//! cargo test --offline --locked --release --test plain_api_unchanged -- --nocapture print_pins | grep '^PIN ' | cut -c5- > tests/data/plain_api.txt
//! ```

use ricemath_ht_conv::annulus::*;
use ricemath_ht_conv::cylinder_sphere::*;
use ricemath_ht_conv::enclosure::*;
use ricemath_ht_conv::fin::*;
use ricemath_ht_conv::flat_plate::*;
use ricemath_ht_conv::horizontal_plate::*;
use ricemath_ht_conv::internal_classic::*;
use ricemath_ht_conv::internal_laminar::*;
use ricemath_ht_conv::internal_turbulent::*;
use ricemath_ht_conv::natural_external::*;
use ricemath_ht_conv::tube_bank::*;
use ricemath_ht_conv::{Error, Estimate, Float, HeatFlow, TubeLayout};
use std::collections::BTreeMap;
use std::io::Write;

type Lines = BTreeMap<String, String>;

// not here: error_kind: C header only; gives a small whole number from a code, no float input or result.
// not here: error_kind_name: C header only; gives a static text.
// not here: version: C header only; gives a static text.
// not here: force_scalar_kernel: a switch for the batch kernel; it takes a bool and gives no number.

fn show_est<T: Float>(r: &Result<Estimate<T>, Error>) -> String {
    match r {
        Ok(e) => format!(
            "{:016x} {}",
            e.value.to_f64().to_bits(),
            e.out_of_range.unwrap_or("-")
        ),
        Err(e) => format!("err {e:?}"),
    }
}

fn show_val<T: Float>(r: &Result<T, Error>) -> String {
    match r {
        Ok(v) => format!("{:016x} -", v.to_f64().to_bits()),
        Err(e) => format!("err {e:?}"),
    }
}

fn put(out: &mut Lines, tag: &str, name: &str, i: usize, text: String) {
    out.insert(format!("val|{name}|{tag}|{i}"), text);
}

// One entry per point: the call with its inputs converted to T.
macro_rules! pts {
    ($out:ident, $tag:expr, $f:ident, $show:ident, $( [ $($x:expr),* ] ),+) => {{
        let mut i = 0usize;
        $( {
            let r = $f::<T>($(T::from_f64($x)),*);
            put($out, $tag, stringify!($f), i, $show(&r));
            i += 1;
        } )+
        let _ = i;
    }};
}

fn values_0<T: Float>(tag: &str, out: &mut Lines) {
    macro_rules! re_pr {
        ($($f:ident),+) => { $( pts!(out, tag, $f, show_est, [1.0e4, 0.7], [5.0e4, 7.0], [2.0e5, 3.0]); )+ };
    }
    re_pr!(
        churchill_bernstein_cylinder_nusselt,
        fand_cylinder_nusselt,
        sanitjai_goldstein_cylinder_nusselt,
        flat_plate_laminar_local_nusselt,
        flat_plate_laminar_average_nusselt,
        flat_plate_turbulent_local_nusselt,
        churchill_ozoe_flat_plate_local_nusselt,
        flat_plate_laminar_heat_flux_local_nusselt,
        flat_plate_turbulent_heat_flux_local_nusselt,
        churchill_ozoe_heat_flux_local_nusselt,
        colburn_nusselt
    );
    macro_rules! re_pr_ratio {
        ($($f:ident),+) => { $( pts!(out, tag, $f, show_est, [1.0e4, 0.7, 1.1], [5.0e4, 7.0, 0.9], [2.0e5, 3.0, 1.0]); )+ };
    }
    re_pr_ratio!(
        zukauskas_cylinder_nusselt,
        whitaker_sphere_nusselt,
        perkins_leppert_cylinder_nusselt,
        sieder_tate_turbulent_nusselt
    );
    macro_rules! re_pr_fd {
        ($($f:ident),+) => { $( pts!(out, tag, $f, show_est, [1.0e4, 0.7, 0.03], [5.0e4, 7.0, 0.02], [2.0e5, 3.0, 0.018]); )+ };
    }
    re_pr_fd!(petukhov_nusselt, gnielinski_nusselt);
    macro_rules! entry {
        ($($f:ident),+) => { $( pts!(out, tag, $f, show_est, [1000.0, 0.7, 0.02], [1500.0, 7.0, 0.05], [2000.0, 5.0, 0.01]); )+ };
    }
    entry!(
        hausen_nusselt,
        vdi_laminar_mean_nusselt_t,
        shah_entry_mean_nusselt_t
    );
    macro_rules! rough {
        ($($f:ident),+) => { $( pts!(out, tag, $f, show_est, [1.0e5, 0.001], [1.0e6, 0.0001], [5.0e4, 0.01]); )+ };
    }
    rough!(
        haaland_friction_factor,
        swamee_jain_friction_factor,
        colebrook_friction_factor
    );
    macro_rules! ra_pr {
        ($($f:ident),+) => { $( pts!(out, tag, $f, show_est, [1.0e5, 0.7], [1.0e8, 7.0], [1.0e9, 0.71]); )+ };
    }
    ra_pr!(
        churchill_chu_vertical_plate_nusselt,
        churchill_chu_vertical_plate_laminar_nusselt,
        churchill_chu_horizontal_cylinder_nusselt,
        churchill_sphere_natural_nusselt,
        kuehn_goldstein_horizontal_cylinder_nusselt
    );
}

fn values_1<T: Float>(tag: &str, out: &mut Lines) {
    macro_rules! one_ml {
        ($($f:ident),+) => { $( pts!(out, tag, $f, show_est, [0.5], [1.5], [3.0]); )+ };
    }
    one_ml!(
        straight_fin_efficiency_adiabatic_tip,
        pin_fin_efficiency_adiabatic_tip
    );
    macro_rules! ml_tip {
        ($($f:ident),+) => { $( pts!(out, tag, $f, show_est, [0.5, 0.1], [1.5, 0.2], [3.0, 0.05]); )+ };
    }
    ml_tip!(
        straight_fin_efficiency_convective_tip,
        pin_fin_efficiency_convective_tip
    );
    macro_rules! pe_only {
        ($($f:ident),+) => { $( pts!(out, tag, $f, show_est, [1.0e3], [1.0e4], [1.0e5]); )+ };
    }
    pe_only!(seban_shimazaki_nusselt, skupinski_nusselt, lyon_nusselt);
    macro_rules! aspect {
        ($($f:ident),+) => { $( pts!(out, tag, $f, show_est, [0.25], [0.5], [1.0]); )+ };
    }
    aspect!(
        shah_london_rectangular_nusselt_t,
        shah_london_rectangular_nusselt_h1
    );
    macro_rules! ra_pr_hl {
        ($($f:ident),+) => { $( pts!(out, tag, $f, show_est, [1.0e4, 0.7, 5.0], [1.0e5, 7.0, 8.0], [1.0e6, 1.0, 3.0]); )+ };
    }
    ra_pr_hl!(
        catton_vertical_enclosure_nusselt,
        macgregor_emery_vertical_enclosure_nusselt
    );
    macro_rules! ra_pr_dr {
        ($($f:ident),+) => { $( pts!(out, tag, $f, show_est, [1.0e4, 0.7, 2.0], [1.0e5, 7.0, 3.0], [1.0e6, 1.0, 1.5]); )+ };
    }
    ra_pr_dr!(
        concentric_cylinders_conductivity_ratio,
        concentric_spheres_conductivity_ratio
    );
    pts!(
        out,
        tag,
        flat_plate_mixed_average_nusselt,
        show_est,
        [1.0e6, 0.7, 5.0e5],
        [2.0e6, 7.0, 3.0e5],
        [8.0e5, 3.0, 5.0e5]
    );
    pts!(
        out,
        tag,
        hollands_horizontal_enclosure_nusselt,
        show_est,
        [1.0e4],
        [1.0e6],
        [1.0e8]
    );
}

fn values_2<T: Float>(tag: &str, out: &mut Lines) {
    pts!(
        out,
        tag,
        globe_dropkin_horizontal_enclosure_nusselt,
        show_est,
        [1.0e4, 0.7],
        [1.0e6, 7.0],
        [1.0e8, 100.0]
    );
    pts!(
        out,
        tag,
        corrected_fin_length,
        show_est,
        [0.02, 0.0005],
        [0.05, 0.001],
        [0.1, 0.002]
    );
    pts!(
        out,
        tag,
        overall_surface_efficiency,
        show_est,
        [0.8, 0.5, 1.0],
        [0.6, 0.7, 1.2],
        [0.9, 0.2, 0.8]
    );
    pts!(
        out,
        tag,
        annular_fin_efficiency_adiabatic_tip,
        show_est,
        [0.5, 1.0],
        [0.3, 0.9],
        [1.0, 2.0]
    );
    pts!(
        out,
        tag,
        annular_fin_efficiency_convective_tip,
        show_est,
        [0.5, 1.0, 0.1],
        [0.3, 0.9, 0.2],
        [1.0, 2.0, 0.05]
    );
    pts!(
        out,
        tag,
        unheated_start_laminar_factor,
        show_val,
        [0.1],
        [0.5],
        [0.9]
    );
    pts!(
        out,
        tag,
        unheated_start_turbulent_factor,
        show_val,
        [0.1],
        [0.5],
        [0.9]
    );
}

fn values_3<T: Float>(tag: &str, out: &mut Lines) {
    pts!(
        out,
        tag,
        horizontal_plate_upper_hot_nusselt,
        show_est,
        [1.0e5],
        [1.0e7],
        [1.0e9]
    );
    pts!(
        out,
        tag,
        horizontal_plate_lower_hot_nusselt,
        show_est,
        [1.0e5],
        [1.0e6],
        [1.0e8]
    );
    pts!(
        out,
        tag,
        sieder_tate_laminar_nusselt,
        show_est,
        [1000.0, 0.7, 0.02, 1.1],
        [1500.0, 7.0, 0.05, 0.9],
        [2000.0, 5.0, 0.01, 1.0]
    );
    pts!(
        out,
        tag,
        rectangular_hydraulic_diameter,
        show_val,
        [0.02, 0.01],
        [0.1, 0.05],
        [0.3, 0.3]
    );
    pts!(
        out,
        tag,
        petukhov_friction_factor,
        show_est,
        [1.0e4],
        [1.0e5],
        [1.0e6]
    );
    pts!(
        out,
        tag,
        popiel_churchill_vertical_cylinder_nusselt,
        show_est,
        [1.0e6, 0.7, 10.0],
        [1.0e8, 7.0, 30.0],
        [1.0e9, 0.71, 5.0]
    );
    pts!(
        out,
        tag,
        richardson_number,
        show_est,
        [1.0e8, 1.0e4],
        [1.0e9, 2.0e4],
        [1.0e7, 5.0e3]
    );
}

fn values_4<T: Float>(tag: &str, out: &mut Lines) {
    // Functions with an enum, a bool or an integer argument.
    for (i, (re, pr)) in [(1.0e4, 0.7), (5.0e4, 7.0), (2.0e5, 3.0)]
        .into_iter()
        .enumerate()
    {
        for (k, hf) in [HeatFlow::ToFluid, HeatFlow::FromFluid]
            .into_iter()
            .enumerate()
        {
            let r = dittus_boelter_nusselt::<T>(T::from_f64(re), T::from_f64(pr), hf);
            put(out, tag, "dittus_boelter_nusselt", i * 2 + k, show_est(&r));
        }
    }
    for (i, (a, b, n)) in [(50.0, 20.0, 3.0), (80.0, 10.0, 3.5), (30.0, 30.0, 4.0)]
        .into_iter()
        .enumerate()
    {
        for (k, asst) in [true, false].into_iter().enumerate() {
            let r =
                mixed_convection_nusselt::<T>(T::from_f64(a), T::from_f64(b), T::from_f64(n), asst);
            put(
                out,
                tag,
                "mixed_convection_nusselt",
                i * 2 + k,
                show_est(&r),
            );
        }
    }
    let layouts = [TubeLayout::Aligned, TubeLayout::Staggered];
    for (i, (re, pr, pw, s)) in [
        (1.0e4, 0.7, 0.7, 1.5),
        (5.0e4, 7.0, 6.0, 1.25),
        (2.0e5, 3.0, 3.5, 2.0),
    ]
    .into_iter()
    .enumerate()
    {
        for (k, l) in layouts.into_iter().enumerate() {
            let r = zukauskas_tube_bank_nusselt::<T>(
                l,
                T::from_f64(re),
                T::from_f64(pr),
                T::from_f64(pw),
                T::from_f64(s),
            );
            put(
                out,
                tag,
                "zukauskas_tube_bank_nusselt",
                i * 2 + k,
                show_est(&r),
            );
        }
    }
    for (i, rows) in [4u32, 10, 25].into_iter().enumerate() {
        for (k, l) in layouts.into_iter().enumerate() {
            put(
                out,
                tag,
                "zukauskas_row_correction",
                i * 2 + k,
                show_est(&zukauskas_row_correction::<T>(l, rows)),
            );
        }
    }
    for (i, (a, b)) in [(1.5, 1.5), (2.0, 1.25), (2.5, 2.0)]
        .into_iter()
        .enumerate()
    {
        for (k, l) in layouts.into_iter().enumerate() {
            let r = tube_bank_max_velocity_ratio::<T>(l, T::from_f64(a), T::from_f64(b));
            put(
                out,
                tag,
                "tube_bank_max_velocity_ratio",
                i * 2 + k,
                show_est(&r),
            );
        }
    }
}

fn values<T: Float>(tag: &str, out: &mut Lines) {
    values_0::<T>(tag, out);
    values_1::<T>(tag, out);
    values_2::<T>(tag, out);
    values_3::<T>(tag, out);
    values_4::<T>(tag, out);
}

fn all_values() -> Lines {
    let mut out = Lines::new();
    values::<f64>("f64", &mut out);
    values::<f32>("f32", &mut out);
    out
}

fn normalize(text: &str) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    joined.replace("( ", "(").replace(", )", ")")
}

/// Public top-level functions of `src/*.rs`: `sig|<module>::<name>` to the normalized signature.
fn rust_signatures() -> Result<Lines, Box<dyn core::error::Error>> {
    let mut out = Lines::new();
    let mut files: Vec<_> = std::fs::read_dir("src")?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    for path in files {
        let module = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let text = std::fs::read_to_string(&path)?;
        let mut current: Option<String> = None;
        for line in text.lines() {
            if current.is_none()
                && (line.starts_with("pub fn ") || line.starts_with("pub const fn "))
            {
                current = Some(String::new());
            }
            if let Some(buf) = current.as_mut() {
                buf.push(' ');
                buf.push_str(line);
                if line.contains('{') || line.trim_end().ends_with(';') {
                    let head = buf
                        .split('{')
                        .next()
                        .unwrap_or("")
                        .trim_end_matches(';')
                        .to_string();
                    let sig = normalize(&head);
                    let name = sig
                        .split("fn ")
                        .nth(1)
                        .and_then(|s| s.split(['<', '(']).next())
                        .unwrap_or("")
                        .to_string();
                    out.insert(format!("sig|{module}::{name}"), sig);
                    current = None;
                }
            }
        }
    }
    Ok(out)
}

/// Functions of the C header: `hdr|<name>` to the declaration.
fn header_functions() -> Result<Lines, Box<dyn core::error::Error>> {
    let mut out = Lines::new();
    for line in std::fs::read_to_string("capi/include/ricemath_htconv.h")?.lines() {
        let decl = normalize(line);
        let is_decl = decl.ends_with(");")
            && decl.contains("rm_htconv_")
            && !decl.starts_with('#')
            && !decl.starts_with("/*")
            && !decl.starts_with("typedef");
        if is_decl {
            let name = decl
                .split("rm_htconv_")
                .nth(1)
                .and_then(|s| s.split('(').next())
                .unwrap_or("")
                .to_string();
            out.insert(format!("hdr|rm_htconv_{name}"), decl);
        }
    }
    Ok(out)
}

fn current() -> Result<Lines, Box<dyn core::error::Error>> {
    let mut all = rust_signatures()?;
    all.extend(header_functions()?);
    all.extend(all_values());
    Ok(all)
}

#[test]
fn print_pins() -> Result<(), Box<dyn core::error::Error>> {
    let mut so = std::io::stdout();
    for (k, v) in current()? {
        writeln!(so, "PIN {k}|{v}")?;
    }
    Ok(())
}

#[test]
fn plain_api_is_unchanged() -> Result<(), Box<dyn core::error::Error>> {
    let now = current()?;
    let pinned = std::fs::read_to_string("tests/data/plain_api.txt")?;
    let mut problems = Vec::new();
    let mut count = 0usize;
    for line in pinned.lines().filter(|l| !l.is_empty()) {
        count += 1;
        // Key: 4 fields for a value line, 2 for a signature line; the rest is the pinned text.
        let fields = if line.starts_with("val|") { 4 } else { 2 };
        let mut parts = line.splitn(fields + 1, '|');
        let key = parts.by_ref().take(fields).collect::<Vec<_>>().join("|");
        let want = parts.next().unwrap_or("");
        match now.get(&key) {
            None => problems.push(format!("missing: {key}")),
            Some(got) if got != want => {
                problems.push(format!("changed: {key}\n  pinned: {want}\n  now:    {got}"));
            }
            Some(_) => {}
        }
    }
    assert!(count > 300, "pin data is too small: {count} lines");
    assert!(
        problems.is_empty(),
        "plain API changed:\n{}",
        problems.join("\n")
    );
    Ok(())
}

#[test]
fn libm_version_is_exact() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("Cargo.toml is readable");
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("libm"))
        .expect("Cargo.toml names libm");
    assert!(
        line.contains("\"=0.2.16\""),
        "libm must be pinned to =0.2.16: {line}"
    );
}
