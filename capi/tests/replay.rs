//! Replay fixture inputs through the Rust core and every exported C correlation.

#[cfg(test)]
mod tests {

    use core::ptr;
    use std::collections::{BTreeMap, BTreeSet};
    use std::time::Instant;

    use ricemath_ht_conv::{Error, Estimate, Float, HeatFlow, TubeLayout};
    use ricemath_ht_conv_capi::*;

    trait Bits: Float {
        fn bits(self) -> u64;
    }
    impl Bits for f64 {
        fn bits(self) -> u64 {
            self.to_bits()
        }
    }
    impl Bits for f32 {
        fn bits(self) -> u64 {
            u64::from(self.to_bits())
        }
    }

    struct Row<'a> {
        function: &'a str,
        variant: &'a str,
        args: Vec<f64>,
        error: &'a str,
        range: &'a str,
    }

    fn detail(dirty: bool) -> RmHtconvErrorDetail {
        if dirty {
            RmHtconvErrorDetail {
                code: -1,
                set: 31,
                expected: u64::MAX,
                found: u64::MAX,
                index: u64::MAX,
                expected_value: f64::MAX,
                found_value: f64::MAX,
                field: [core::ffi::c_char::from_ne_bytes(*b"x"); 32],
                reason: [core::ffi::c_char::from_ne_bytes(*b"x"); 128],
            }
        } else {
            RmHtconvErrorDetail {
                code: 0,
                set: 0,
                expected: 0,
                found: 0,
                index: 0,
                expected_value: 0.0,
                found_value: 0.0,
                field: [0; 32],
                reason: [0; 128],
            }
        }
    }

    fn compare<T: Bits>(
        row: &Row<'_>,
        names: &[&str],
        result: Result<Estimate<T>, Error>,
        mut call: impl FnMut(*mut RmHtconvEstimate<T>, *mut RmHtconvErrorDetail) -> i32,
    ) -> Vec<String> {
        let marker = RmHtconvEstimate {
            value: T::from_f64(-7.0),
            out_of_range: -7,
        };
        let mut out = marker;
        let mut got_detail = detail(true);
        let code = call(&raw mut out, &raw mut got_detail);
        let mut differences = Vec::new();
        macro_rules! check {
            ($condition:expr, $message:expr) => {
                if !$condition {
                    differences.push($message.to_string());
                }
            };
        }
        let expected_detail = match result {
            Ok(e) => {
                check!(code == 0, format!("success code: {code}"));
                check!(
                    out.value.bits() == e.value.bits(),
                    format!("value bits: {out:?} vs {e:?}")
                );
                check!(
                    out.out_of_range == range_code(e.out_of_range),
                    "core range code"
                );
                let expected_range = (row.range != "in").then_some(row.range);
                check!(e.out_of_range == expected_range, "fixture range name");
                check!(row.error == "-", "fixture expected an error");
                detail(false)
            }
            Err(err) => {
                let expected = error_code(&err, names);
                check!(
                    code == expected,
                    format!("error code: {code} vs {expected}")
                );
                check!(
                    out.value.bits() == marker.value.bits()
                        && out.out_of_range == marker.out_of_range,
                    "error changed output"
                );
                let fixture_code = if row.error == "NoValue" {
                    RM_HTCONV_NO_VALUE
                } else if let Some(name) = row.error.strip_prefix("InvalidInput:") {
                    let position = names.iter().position(|n| *n == name).unwrap();
                    RM_HTCONV_INVALID_INPUT + 256 * i32::try_from(position + 1).unwrap()
                } else {
                    -1
                };
                check!(
                    code == fixture_code,
                    format!("fixture error: {code} vs {fixture_code}")
                );
                out = marker;
                let null_code = call(&raw mut out, ptr::null_mut());
                check!(null_code == expected, "null detail error code");
                check!(
                    out.value.bits() == marker.value.bits()
                        && out.out_of_range == marker.out_of_range,
                    "null detail error changed output"
                );
                fault_of(&err, names).detail()
            }
        };
        check!(
            got_detail == expected_detail
                && got_detail.expected_value.to_bits() == expected_detail.expected_value.to_bits()
                && got_detail.found_value.to_bits() == expected_detail.found_value.to_bits(),
            format!("detail: {got_detail:?} vs {expected_detail:?}")
        );
        differences
    }

    #[derive(Clone, Copy)]
    enum Probe {
        Float(f64),
        Code(i32),
        Rows(u32),
    }

    fn check_input_call<T: Bits>(
        names: &[&str],
        result: Result<Estimate<T>, Error>,
        code: Option<i32>,
        null: bool,
        mut call: impl FnMut(*mut RmHtconvEstimate<T>, *mut RmHtconvErrorDetail) -> i32,
    ) {
        let marker = RmHtconvEstimate {
            value: T::from_f64(-7.0),
            out_of_range: -7,
        };
        let mut out = marker;
        let mut got = detail(true);
        let actual = call(
            if null { ptr::null_mut() } else { &raw mut out },
            &raw mut got,
        );
        if let Some(code) = code {
            assert_eq!(actual, code, "{names:?}");
        }
        let expected = if null {
            let mut d = detail(false);
            d.code = code.unwrap();
            for (dest, byte) in d.field.iter_mut().zip(b"out") {
                *dest = core::ffi::c_char::from_ne_bytes([*byte]);
            }
            for (dest, byte) in d.reason.iter_mut().zip(b"the pointer is null") {
                *dest = core::ffi::c_char::from_ne_bytes([*byte]);
            }
            d
        } else {
            match result {
                Ok(e) => {
                    assert_eq!(actual, 0);
                    assert_eq!(out.value.bits(), e.value.bits());
                    assert_eq!(out.out_of_range, range_code(e.out_of_range));
                    detail(false)
                }
                Err(e) => fault_of(&e, names).detail(),
            }
        };
        assert_eq!(actual, expected.code, "{names:?}");
        assert_eq!(got, expected, "{names:?}");
        assert_eq!(
            got.expected_value.to_bits(),
            expected.expected_value.to_bits()
        );
        assert_eq!(got.found_value.to_bits(), expected.found_value.to_bits());
        if actual != 0 {
            assert_eq!(out, marker);
            let mut fresh = marker;
            let output = if null {
                ptr::null_mut()
            } else {
                &raw mut fresh
            };
            assert_eq!(call(output, ptr::null_mut()), actual);
            assert_eq!(fresh, marker);
        }
    }

    fn flow(variant: &str) -> (HeatFlow, i32) {
        match variant {
            "to_fluid" => (HeatFlow::ToFluid, RM_HTCONV_HEAT_FLOW_TO_FLUID),
            "from_fluid" => (HeatFlow::FromFluid, RM_HTCONV_HEAT_FLOW_FROM_FLUID),
            _ => panic!("invalid heat flow {variant}"),
        }
    }
    fn layout(variant: &str) -> (TubeLayout, i32) {
        match variant.split('/').next().unwrap() {
            "aligned" => (TubeLayout::Aligned, RM_HTCONV_TUBE_LAYOUT_ALIGNED),
            "staggered" => (TubeLayout::Staggered, RM_HTCONV_TUBE_LAYOUT_STAGGERED),
            _ => panic!("invalid layout {variant}"),
        }
    }

    // One table supplies argument order, names, and types to both precisions and both APIs.
    macro_rules! functions {
    ($( $module:ident::$core:ident, $c64:ident, $c32:ident, [$($arg:ident: $kind:ident),+]; )+) => {
        functions!(@dispatch replay64, f64, [$($module::$core, $c64, [$($arg: $kind),+];)+]);
        functions!(@dispatch replay32, f32, [$($module::$core, $c32, [$($arg: $kind),+];)+]);
        functions!(@inputs inputs64, f64, [$($module::$core, $c64, [$($arg: $kind),+];)+]);
        functions!(@inputs inputs32, f32, [$($module::$core, $c32, [$($arg: $kind),+];)+]);
        const FUNCTIONS: &[&str] = &[$(stringify!($core)),+];
    };
    (@dispatch $name:ident, $t:ty,
        [$($module:ident::$core:ident, $c:ident, [$($arg:ident: $kind:ident),+];)+]) => {
        fn $name(row: &Row<'_>) -> Vec<String> {
            let mut inputs = row.args.iter();
            match row.function {
                $(stringify!($core) => {
                    $(let $arg = functions!(@arg $kind, $t, row, inputs);)+
                    assert!(inputs.next().is_none(), "unused arguments");
                    compare(row, &[$(stringify!($arg),)+ "out"],
                        ricemath_ht_conv::$module::$core::<$t>($($arg.0),+),
                        |out, detail| {
                            // SAFETY: both pointers refer to distinct writable local structs or null.
                            unsafe { $c($($arg.1,)+ out, detail) }
                        })
                },)+
                _ => vec![format!("unknown function {}", row.function)],
            }
        }
    };
    (@inputs $name:ident, $t:ty,
        [$($module:ident::$core:ident, $c:ident, [$($arg:ident: $kind:ident),+];)+]) => {
        fn $name(row: &Row<'_>) -> usize {
            match row.function {
                $(stringify!($core) => {
                    let names = &[$(stringify!($arg),)+ "out"];
                    let cases = [$(functions!(@cases $kind)),+];
                    let mut count = 0;
                    for (k, probes) in cases.iter().enumerate() {
                        for probe in probes {
                            let mut inputs = row.args.iter();
                            $(let base = functions!(@arg $kind, $t, row, inputs);
                              let $arg = functions!(@change $kind, $t, base,
                                  (names[k] == stringify!($arg)).then_some(*probe));)+
                            assert!(inputs.next().is_none());
                            let result = (|| {
                                $(let $arg = $arg.0?;)+
                                ricemath_ht_conv::$module::$core::<$t>($($arg),+)
                            })();
                            let position = 256 * i32::try_from(k + 1).unwrap();
                            let code = match probe {
                                Probe::Float(v) if !v.is_finite() => Some(1 + position),
                                Probe::Code(_) | Probe::Rows(0) => Some(1 + position),
                                _ => None,
                            };
                            check_input_call(names, result, code, false, |out, detail| {
                                // SAFETY: pointers refer to distinct writable local structs or null.
                                unsafe { $c($($arg.1,)+ out, detail) }
                            });
                            count += 1;
                        }
                    }
                    let mut inputs = row.args.iter();
                    $(let $arg = functions!(@arg $kind, $t, row, inputs);)+
                    assert!(inputs.next().is_none());
                    check_input_call(names,
                        ricemath_ht_conv::$module::$core::<$t>($($arg.0),+),
                        Some(4 + 256 * i32::try_from(names.len()).unwrap()), true,
                        |out, detail| {
                            // SAFETY: pointers refer to distinct writable local structs or null.
                            unsafe { $c($($arg.1,)+ out, detail) }
                        });
                    count + 1
                },)+
                _ => panic!("unknown function {}", row.function),
            }
        }
    };
    (@cases float) => { vec![Probe::Float(f64::NAN), Probe::Float(f64::INFINITY),
        Probe::Float(f64::NEG_INFINITY), Probe::Float(-1.0), Probe::Float(0.0)] };
    (@cases flow) => { vec![Probe::Code(-1), Probe::Code(2), Probe::Code(i32::MAX)] };
    (@cases layout) => { functions!(@cases flow) };
    (@cases rows) => { vec![Probe::Rows(0), Probe::Rows(u32::MAX)] };
    (@change float, $t:ty, $base:ident, $probe:expr) => {{
        let value = match $probe { Some(Probe::Float(v)) => <$t>::from_f64(v),
            None => $base.0, _ => unreachable!() };
        (Ok::<_, Error>(value), value)
    }};
    (@change flow, $t:ty, $base:ident, $probe:expr) => {{
        let code = match $probe { Some(Probe::Code(v)) => v,
            None => $base.1, _ => unreachable!() };
        (heat_flow(code), code)
    }};
    (@change layout, $t:ty, $base:ident, $probe:expr) => {{
        let code = match $probe { Some(Probe::Code(v)) => v,
            None => $base.1, _ => unreachable!() };
        (tube_layout(code), code)
    }};
    (@change rows, $t:ty, $base:ident, $probe:expr) => {{
        let value = match $probe { Some(Probe::Rows(v)) => v,
            None => $base.0, _ => unreachable!() };
        (Ok::<_, Error>(value), value)
    }};
    (@arg float, $t:ty, $row:ident, $inputs:ident) => {{
        let value = <$t>::from_f64(*$inputs.next().unwrap());
        (value, value)
    }};
    (@arg flow, $t:ty, $row:ident, $inputs:ident) => { flow($row.variant) };
    (@arg layout, $t:ty, $row:ident, $inputs:ident) => { layout($row.variant) };
    (@arg rows, $t:ty, $row:ident, $inputs:ident) => {{
        let value = $row.variant.split_once('/').unwrap().1.parse::<u32>().unwrap();
        (value, value)
    }};
}

    #[rustfmt::skip]
functions! {
    internal_turbulent::dittus_boelter_nusselt, rm_htconv_dittus_boelter_nusselt, rm_htconv_dittus_boelter_nusselt_f32, [re: float, pr: float, heat_flow: flow];
    internal_turbulent::gnielinski_nusselt, rm_htconv_gnielinski_nusselt, rm_htconv_gnielinski_nusselt_f32, [re: float, pr: float, fd: float];
    internal_turbulent::petukhov_friction_factor, rm_htconv_petukhov_friction_factor, rm_htconv_petukhov_friction_factor_f32, [re: float];
    internal_classic::sieder_tate_turbulent_nusselt, rm_htconv_sieder_tate_turbulent_nusselt, rm_htconv_sieder_tate_turbulent_nusselt_f32, [re: float, pr: float, viscosity_ratio: float];
    internal_classic::colburn_nusselt, rm_htconv_colburn_nusselt, rm_htconv_colburn_nusselt_f32, [re: float, pr: float];
    internal_classic::petukhov_nusselt, rm_htconv_petukhov_nusselt, rm_htconv_petukhov_nusselt_f32, [re: float, pr: float, fd: float];
    internal_laminar::hausen_nusselt, rm_htconv_hausen_nusselt, rm_htconv_hausen_nusselt_f32, [re: float, pr: float, d_over_l: float];
    internal_laminar::sieder_tate_laminar_nusselt, rm_htconv_sieder_tate_laminar_nusselt, rm_htconv_sieder_tate_laminar_nusselt_f32, [re: float, pr: float, d_over_l: float, viscosity_ratio: float];
    flat_plate::flat_plate_laminar_local_nusselt, rm_htconv_flat_plate_laminar_local_nusselt, rm_htconv_flat_plate_laminar_local_nusselt_f32, [re: float, pr: float];
    flat_plate::flat_plate_laminar_average_nusselt, rm_htconv_flat_plate_laminar_average_nusselt, rm_htconv_flat_plate_laminar_average_nusselt_f32, [re: float, pr: float];
    flat_plate::flat_plate_turbulent_local_nusselt, rm_htconv_flat_plate_turbulent_local_nusselt, rm_htconv_flat_plate_turbulent_local_nusselt_f32, [re: float, pr: float];
    flat_plate::flat_plate_mixed_average_nusselt, rm_htconv_flat_plate_mixed_average_nusselt, rm_htconv_flat_plate_mixed_average_nusselt_f32, [re: float, pr: float, re_c: float];
    flat_plate::churchill_ozoe_flat_plate_local_nusselt, rm_htconv_churchill_ozoe_flat_plate_local_nusselt, rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32, [re: float, pr: float];
    cylinder_sphere::churchill_bernstein_cylinder_nusselt, rm_htconv_churchill_bernstein_cylinder_nusselt, rm_htconv_churchill_bernstein_cylinder_nusselt_f32, [re: float, pr: float];
    cylinder_sphere::zukauskas_cylinder_nusselt, rm_htconv_zukauskas_cylinder_nusselt, rm_htconv_zukauskas_cylinder_nusselt_f32, [re: float, pr: float, pr_wall: float];
    cylinder_sphere::whitaker_sphere_nusselt, rm_htconv_whitaker_sphere_nusselt, rm_htconv_whitaker_sphere_nusselt_f32, [re: float, pr: float, viscosity_ratio: float];
    natural_external::churchill_chu_vertical_plate_nusselt, rm_htconv_churchill_chu_vertical_plate_nusselt, rm_htconv_churchill_chu_vertical_plate_nusselt_f32, [ra: float, pr: float];
    natural_external::churchill_chu_vertical_plate_laminar_nusselt, rm_htconv_churchill_chu_vertical_plate_laminar_nusselt, rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32, [ra: float, pr: float];
    natural_external::churchill_chu_horizontal_cylinder_nusselt, rm_htconv_churchill_chu_horizontal_cylinder_nusselt, rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32, [ra: float, pr: float];
    natural_external::churchill_sphere_natural_nusselt, rm_htconv_churchill_sphere_natural_nusselt, rm_htconv_churchill_sphere_natural_nusselt_f32, [ra: float, pr: float];
    horizontal_plate::horizontal_plate_upper_hot_nusselt, rm_htconv_horizontal_plate_upper_hot_nusselt, rm_htconv_horizontal_plate_upper_hot_nusselt_f32, [ra: float];
    horizontal_plate::horizontal_plate_lower_hot_nusselt, rm_htconv_horizontal_plate_lower_hot_nusselt, rm_htconv_horizontal_plate_lower_hot_nusselt_f32, [ra: float];
    enclosure::hollands_horizontal_enclosure_nusselt, rm_htconv_hollands_horizontal_enclosure_nusselt, rm_htconv_hollands_horizontal_enclosure_nusselt_f32, [ra: float];
    enclosure::globe_dropkin_horizontal_enclosure_nusselt, rm_htconv_globe_dropkin_horizontal_enclosure_nusselt, rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32, [ra: float, pr: float];
    enclosure::catton_vertical_enclosure_nusselt, rm_htconv_catton_vertical_enclosure_nusselt, rm_htconv_catton_vertical_enclosure_nusselt_f32, [ra: float, pr: float, h_over_l: float];
    enclosure::macgregor_emery_vertical_enclosure_nusselt, rm_htconv_macgregor_emery_vertical_enclosure_nusselt, rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32, [ra: float, pr: float, h_over_l: float];
    annulus::concentric_cylinders_conductivity_ratio, rm_htconv_concentric_cylinders_conductivity_ratio, rm_htconv_concentric_cylinders_conductivity_ratio_f32, [ra: float, pr: float, diameter_ratio: float];
    annulus::concentric_spheres_conductivity_ratio, rm_htconv_concentric_spheres_conductivity_ratio, rm_htconv_concentric_spheres_conductivity_ratio_f32, [ra: float, pr: float, diameter_ratio: float];
    tube_bank::zukauskas_tube_bank_nusselt, rm_htconv_zukauskas_tube_bank_nusselt, rm_htconv_zukauskas_tube_bank_nusselt_f32, [layout: layout, re: float, pr: float, pr_wall: float, st_over_sl: float];
    tube_bank::zukauskas_row_correction, rm_htconv_zukauskas_row_correction, rm_htconv_zukauskas_row_correction_f32, [layout: layout, rows: rows];
    tube_bank::tube_bank_max_velocity_ratio, rm_htconv_tube_bank_max_velocity_ratio, rm_htconv_tube_bank_max_velocity_ratio_f32, [layout: layout, st_over_d: float, sl_over_d: float];
}

    fn replay_file(name: &str, text: &str, replay: fn(&Row<'_>) -> Vec<String>) {
        let started = Instant::now();
        let mut lines = text.lines().filter(|line| !line.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let column = |name| columns.iter().position(|c| *c == name).unwrap();
        let mut functions = BTreeMap::new();
        let mut ranges = BTreeMap::new();
        let (mut rows, mut errors, mut no_value) = (0, 0, 0);
        let mut differences = Vec::new();
        for line in lines {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), columns.len());
            let get = |name| cells[column(name)];
            let row = Row {
                function: get("function"),
                variant: get("variant"),
                args: ["a1", "a2", "a3", "a4", "a5"]
                    .into_iter()
                    .map(get)
                    .filter(|s| *s != "-")
                    .map(|s| s.parse::<f64>().unwrap())
                    .collect(),
                error: get("error"),
                range: get("range"),
            };
            rows += 1;
            *functions.entry(row.function).or_insert(0) += 1;
            if row.error == "-" {
                *ranges.entry(row.range).or_insert(0) += 1;
            } else {
                errors += 1;
                no_value += usize::from(row.error == "NoValue");
            }
            for difference in replay(&row) {
                differences.push(format!(
                    "{name}: {} {} {:?}: {difference}",
                    row.function, row.variant, row.args
                ));
            }
        }
        println!(
            "{name}: {rows} rows, {errors} errors ({no_value} NoValue), ranges {ranges:?}, functions {}, {:.3}s",
            functions.len(),
            started.elapsed().as_secs_f64()
        );
        assert!(
            differences.is_empty(),
            "{} differences:\n{}",
            differences.len(),
            differences
                .iter()
                .take(20)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
        assert_eq!((rows, errors, no_value), (4026, 710, 433));
        assert_eq!(
            ranges,
            BTreeMap::from([
                ("in", 1372),
                ("re", 744),
                ("pr", 645),
                ("ra", 363),
                ("viscosity_ratio", 54),
                ("st_over_sl", 44),
                ("h_over_l", 34),
                ("re_c", 22),
                ("gz", 20),
                ("pe", 18),
            ])
        );
        assert_eq!(functions.len(), 31);
        for function in FUNCTIONS {
            assert!(functions.get(function).is_some_and(|n| *n > 0));
        }
    }

    #[test]
    fn input_checks() {
        let started = Instant::now();
        let mut checks = 0;
        let run64: fn(&Row<'_>) -> usize = inputs64;
        for (text, run) in [
            (include_str!("../../tests/fixtures/values.tsv"), run64),
            (
                include_str!("../../tests/fixtures/values_f32.tsv"),
                inputs32,
            ),
        ] {
            let mut lines = text.lines().filter(|line| !line.starts_with('#'));
            let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
            let column = |name| columns.iter().position(|c| *c == name).unwrap();
            let mut seen = BTreeSet::new();
            for line in lines {
                let cells: Vec<_> = line.split('\t').collect();
                let get = |name| cells[column(name)];
                if get("error") != "-" || seen.contains(get("function")) {
                    continue;
                }
                let row = Row {
                    function: get("function"),
                    variant: get("variant"),
                    args: ["a1", "a2", "a3", "a4", "a5"]
                        .into_iter()
                        .map(get)
                        .filter(|s| *s != "-")
                        .map(|s| s.parse().unwrap())
                        .collect(),
                    error: "-",
                    range: get("range"),
                };
                checks += run(&row);
                seen.insert(row.function);
            }
            assert_eq!(seen.len(), 31);
        }
        assert_eq!(checks, 800);
        println!(
            "input checks: {checks} probes, {:.6}s",
            started.elapsed().as_secs_f64()
        );
    }

    fn phase_change_names() -> [&'static str; 9] {
        [
            "rohsenow_heat_flux",
            "rohsenow_excess_temperature",
            "zuber_critical_heat_flux",
            "nusselt_film_thickness",
            "nusselt_film_local_coefficient",
            "nusselt_film_condensation_plate",
            "condensate_flow_per_width",
            "film_reynolds_number",
            "inclined_plate_gravity",
        ]
    }

    fn fin_names() -> [&'static str; 8] {
        [
            "straight_fin_efficiency_adiabatic_tip",
            "straight_fin_efficiency_convective_tip",
            "pin_fin_efficiency_adiabatic_tip",
            "pin_fin_efficiency_convective_tip",
            "corrected_fin_length",
            "overall_surface_efficiency",
            "annular_fin_efficiency_adiabatic_tip",
            "annular_fin_efficiency_convective_tip",
        ]
    }

    /// D5.1, D5.6, D5.7 (inventory, constants, kind decoding, version).
    #[test]
    fn present_c_surface_inventory_and_abi() {
        let header = include_str!("../include/ricemath_htconv.h");
        let dod = include_str!("../../docs/sverif/dod.md");
        let row = dod.lines().find(|l| l.starts_with("| D5.1 |")).unwrap();
        let row = row.split("exist with header").next().unwrap();
        let names: Vec<&str> = row
            .split('`')
            .skip(1)
            .step_by(2)
            .filter(|n| !n.starts_with("rm_htconv_") && !n.starts_with('_'))
            .collect();
        assert_eq!(names.len(), 54);
        let names: Vec<_> = names
            .into_iter()
            .chain(fin_names())
            .chain(phase_change_names())
            .collect();
        for n in &names {
            for suffix in ["", "_f32"] {
                let decl = format!(" rm_htconv_{n}{suffix}(");
                assert_eq!(header.matches(&decl).count(), 1, "{decl}");
            }
        }
        // Generated forms have their own example and edge tests in number_forms.rs.
        let forms: Vec<_> = include_str!("../src/forms.rs")
            .lines()
            .filter_map(|line| line.strip_prefix("emit!(\""))
            .filter_map(|line| line.split_once("\", "))
            .filter_map(|(_, tail)| tail.split(',').next())
            .collect();
        for name in &forms {
            let decl = format!("int32_t {name}(");
            assert_eq!(header.matches(&decl).count(), 1, "{decl}");
        }
        // Every declared correlation function is in either list: no undeclared extras.
        let declared = header
            .lines()
            .filter(|l| l.starts_with("int32_t rm_htconv_") && !l.contains("rm_htconv_error_kind("))
            .count();
        assert_eq!(declared, 2 * names.len() + forms.len());
        for (name, value) in [
            ("OK", RM_HTCONV_OK),
            ("INVALID_INPUT", RM_HTCONV_INVALID_INPUT),
            ("NO_VALUE", RM_HTCONV_NO_VALUE),
            ("OUT_OF_RANGE", RM_HTCONV_OUT_OF_RANGE),
            ("NULL_POINTER", RM_HTCONV_NULL_POINTER),
            ("PANIC", RM_HTCONV_PANIC),
            ("UNKNOWN_ERROR", RM_HTCONV_UNKNOWN_ERROR),
        ] {
            let line = format!("#define RM_HTCONV_{name} {value} ");
            assert!(header.contains(&line), "{line}");
            let code = value + 256 * 3;
            assert_eq!(rm_htconv_error_kind(code), value);
            // SAFETY: the function returns a static NUL-terminated string.
            let text = unsafe { core::ffi::CStr::from_ptr(rm_htconv_error_kind_name(code)) };
            assert_eq!(text.to_str().unwrap(), name.to_lowercase());
        }
        // SAFETY: the function returns a static NUL-terminated string.
        let unknown = unsafe { core::ffi::CStr::from_ptr(rm_htconv_error_kind_name(77)) };
        assert_eq!(unknown.to_str().unwrap(), "unknown");
        // SAFETY: the function returns a static NUL-terminated string.
        let v = unsafe { core::ffi::CStr::from_ptr(rm_htconv_version()) };
        assert_eq!(v.to_str().unwrap(), ricemath_ht_conv::VERSION);
    }

    /// D5.7: null pointers and bad enum codes give the declared kinds and write nothing.
    #[test]
    fn c_error_identity_null_and_bad_enum() {
        let mut out = RmHtconvEstimate::<f64> {
            value: 7.0,
            out_of_range: 9,
        };
        let mut d = detail(true);
        // SAFETY: pointers refer to distinct writable local structs.
        let code =
            unsafe { rm_htconv_dittus_boelter_nusselt(1.0e4, 5.0, 9, &raw mut out, &raw mut d) };
        assert_eq!(rm_htconv_error_kind(code), RM_HTCONV_INVALID_INPUT);
        assert!(code >> 8 >= 1);
        assert_eq!((out.value, out.out_of_range), (7.0, 9));
        // SAFETY: null pointers are the case under test and the function checks them.
        let code = unsafe {
            rm_htconv_dittus_boelter_nusselt(1.0e4, 5.0, 0, ptr::null_mut(), ptr::null_mut())
        };
        assert_eq!(rm_htconv_error_kind(code), RM_HTCONV_NULL_POINTER);
        // SAFETY: out is a writable local struct; the null detail pointer is allowed.
        let code =
            unsafe { rm_htconv_colburn_nusselt(f64::NAN, 5.0, &raw mut out, ptr::null_mut()) };
        assert_eq!(rm_htconv_error_kind(code), RM_HTCONV_INVALID_INPUT);
        assert_eq!(code >> 8, 1);
    }

    #[test]
    fn replay_f64() {
        replay_file(
            "values.tsv",
            include_str!("../../tests/fixtures/values.tsv"),
            replay64,
        );
    }

    #[test]
    fn replay_f32() {
        replay_file(
            "values_f32.tsv",
            include_str!("../../tests/fixtures/values_f32.tsv"),
            replay32,
        );
    }
}
