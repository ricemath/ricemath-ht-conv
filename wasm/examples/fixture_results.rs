//! Native dispatcher and direct-core proof for the Node fixture replay.
use ricemath_ht_conv::{Error, Estimate, Float, HeatFlow, TubeLayout};
use ricemath_ht_conv_capi::{self as capi, RmHtconvErrorDetail};
use ricemath_ht_conv_wasm::{FUNCTION_NAMES, call_f32, call_f64};
use std::io::{self, Write};

#[rustfmt::skip]
mod flat {
    use super::{Error, Estimate, Float};
    use ricemath_ht_conv::phase_change::{self as pc, Saturation};
    #[expect(clippy::too_many_arguments, reason = "flat form: seven fluid properties, gravity and the case inputs")]
    pub(crate) fn rohsenow_heat_flux<T: Float>(rl: T, rv: T, ml: T, kl: T, cpl: T, hfg: T, st: T, g: T, csf: T, n: T, delta_t: T) -> Result<Estimate<T>, Error> {
        pc::rohsenow_heat_flux(&Saturation { liquid_density: rl, vapour_density: rv, liquid_viscosity: ml, liquid_conductivity: kl, liquid_heat_capacity: cpl, latent_heat: hfg, surface_tension: st }, g, csf, n, delta_t)
    }
    #[expect(clippy::too_many_arguments, reason = "flat form: seven fluid properties, gravity and the case inputs")]
    pub(crate) fn rohsenow_excess_temperature<T: Float>(rl: T, rv: T, ml: T, kl: T, cpl: T, hfg: T, st: T, g: T, csf: T, n: T, heat_flux: T) -> Result<Estimate<T>, Error> {
        pc::rohsenow_excess_temperature(&Saturation { liquid_density: rl, vapour_density: rv, liquid_viscosity: ml, liquid_conductivity: kl, liquid_heat_capacity: cpl, latent_heat: hfg, surface_tension: st }, g, csf, n, heat_flux)
    }
    #[expect(clippy::too_many_arguments, reason = "flat form: seven fluid properties, gravity and the case inputs")]
    pub(crate) fn zuber_critical_heat_flux<T: Float>(rl: T, rv: T, ml: T, kl: T, cpl: T, hfg: T, st: T, g: T, constant: T) -> Result<Estimate<T>, Error> {
        pc::zuber_critical_heat_flux(&Saturation { liquid_density: rl, vapour_density: rv, liquid_viscosity: ml, liquid_conductivity: kl, liquid_heat_capacity: cpl, latent_heat: hfg, surface_tension: st }, g, constant)
    }
    #[expect(clippy::too_many_arguments, reason = "flat form: seven fluid properties, gravity and the case inputs")]
    pub(crate) fn nusselt_film_thickness<T: Float>(rl: T, rv: T, ml: T, kl: T, cpl: T, hfg: T, st: T, g: T, x: T, delta_t: T) -> Result<Estimate<T>, Error> {
        pc::nusselt_film_thickness(&Saturation { liquid_density: rl, vapour_density: rv, liquid_viscosity: ml, liquid_conductivity: kl, liquid_heat_capacity: cpl, latent_heat: hfg, surface_tension: st }, g, x, delta_t)
    }
    #[expect(clippy::too_many_arguments, reason = "flat form: seven fluid properties, gravity and the case inputs")]
    pub(crate) fn nusselt_film_local_coefficient<T: Float>(rl: T, rv: T, ml: T, kl: T, cpl: T, hfg: T, st: T, g: T, x: T, delta_t: T) -> Result<Estimate<T>, Error> {
        pc::nusselt_film_local_coefficient(&Saturation { liquid_density: rl, vapour_density: rv, liquid_viscosity: ml, liquid_conductivity: kl, liquid_heat_capacity: cpl, latent_heat: hfg, surface_tension: st }, g, x, delta_t)
    }
    #[expect(clippy::too_many_arguments, reason = "flat form: seven fluid properties, gravity and the case inputs")]
    pub(crate) fn nusselt_film_condensation_plate<T: Float>(rl: T, rv: T, ml: T, kl: T, cpl: T, hfg: T, st: T, g: T, length: T, delta_t: T) -> Result<Estimate<T>, Error> {
        pc::nusselt_film_condensation_plate(&Saturation { liquid_density: rl, vapour_density: rv, liquid_viscosity: ml, liquid_conductivity: kl, liquid_heat_capacity: cpl, latent_heat: hfg, surface_tension: st }, g, length, delta_t)
    }
}
type CoreResult<T> = (Result<Estimate<T>, Error>, &'static [&'static str]);
macro_rules! table {
    ($(($module:ident, $function:ident, [$($arg:ident: $kind:ident),+])),+ $(,)?) => {
        fn core_call<T: Float>(name: &str, args: &[f64]) -> CoreResult<T> {
            match name {
                $(stringify!($function) => {
                    let [$($arg),+] = args else { return (Err(Error::NoValue { reason: "argument count" }), &[]); };
                    $(let $arg = table!(@arg T, $kind, *$arg);)+
                    (table!(@call $module, $function, $($arg),+), &[$(stringify!($arg),)+ "out"])
                },)+
                _ => (Err(Error::NoValue { reason: "unknown function" }), &[]),
            }
        }
    };
    (@call scalar, $function:ident, $($arg:ident),+) => { ricemath_ht_conv::flat_plate::$function($($arg),+).map(|value| Estimate { value, out_of_range: None }) };
    (@call laminar_scalar, $function:ident, $($arg:ident),+) => { ricemath_ht_conv::internal_laminar::$function($($arg),+).map(|value| Estimate { value, out_of_range: None }) };
    (@call flat, $function:ident, $($arg:ident),+) => { flat::$function($($arg),+) };
    (@call $module:ident, $function:ident, $($arg:ident),+) => { ricemath_ht_conv::$module::$function($($arg),+) };
    (@arg $t:ident, float, $v:expr) => { $t::from_f64($v) };
    (@arg $t:ident, flow, $v:expr) => { if $v.to_bits() == 0 { HeatFlow::ToFluid } else { HeatFlow::FromFluid } };
    (@arg $t:ident, layout, $v:expr) => { if $v.to_bits() == 0 { TubeLayout::Aligned } else { TubeLayout::Staggered } };
    (@arg $t:ident, assist, $v:expr) => { $v != 0.0 };
    (@arg $t:ident, rows, $v:expr) => { $v.to_string().parse::<u32>().unwrap_or(0) };
}
#[rustfmt::skip]
table! {
    (internal_turbulent, dittus_boelter_nusselt, [re: float, pr: float, heat_flow: flow]),
    (internal_turbulent, gnielinski_nusselt, [re: float, pr: float, fd: float]),
    (internal_turbulent, petukhov_friction_factor, [re: float]),
    (internal_classic, sieder_tate_turbulent_nusselt, [re: float, pr: float, viscosity_ratio: float]),
    (internal_classic, colburn_nusselt, [re: float, pr: float]),
    (internal_classic, petukhov_nusselt, [re: float, pr: float, fd: float]),
    (internal_laminar, hausen_nusselt, [re: float, pr: float, d_over_l: float]),
    (internal_laminar, sieder_tate_laminar_nusselt, [re: float, pr: float, d_over_l: float, viscosity_ratio: float]),
    (flat_plate, flat_plate_laminar_local_nusselt, [re: float, pr: float]),
    (flat_plate, flat_plate_laminar_average_nusselt, [re: float, pr: float]),
    (flat_plate, flat_plate_turbulent_local_nusselt, [re: float, pr: float]),
    (flat_plate, flat_plate_mixed_average_nusselt, [re: float, pr: float, re_c: float]),
    (flat_plate, churchill_ozoe_flat_plate_local_nusselt, [re: float, pr: float]),
    (cylinder_sphere, churchill_bernstein_cylinder_nusselt, [re: float, pr: float]),
    (cylinder_sphere, zukauskas_cylinder_nusselt, [re: float, pr: float, pr_wall: float]),
    (cylinder_sphere, whitaker_sphere_nusselt, [re: float, pr: float, viscosity_ratio: float]),
    (natural_external, churchill_chu_vertical_plate_nusselt, [ra: float, pr: float]),
    (natural_external, churchill_chu_vertical_plate_laminar_nusselt, [ra: float, pr: float]),
    (natural_external, churchill_chu_horizontal_cylinder_nusselt, [ra: float, pr: float]),
    (natural_external, churchill_sphere_natural_nusselt, [ra: float, pr: float]),
    (horizontal_plate, horizontal_plate_upper_hot_nusselt, [ra: float]),
    (horizontal_plate, horizontal_plate_lower_hot_nusselt, [ra: float]),
    (enclosure, hollands_horizontal_enclosure_nusselt, [ra: float]),
    (enclosure, globe_dropkin_horizontal_enclosure_nusselt, [ra: float, pr: float]),
    (enclosure, catton_vertical_enclosure_nusselt, [ra: float, pr: float, h_over_l: float]),
    (enclosure, macgregor_emery_vertical_enclosure_nusselt, [ra: float, pr: float, h_over_l: float]),
    (annulus, concentric_cylinders_conductivity_ratio, [ra: float, pr: float, diameter_ratio: float]),
    (annulus, concentric_spheres_conductivity_ratio, [ra: float, pr: float, diameter_ratio: float]),
    (tube_bank, zukauskas_tube_bank_nusselt, [layout: layout, re: float, pr: float, pr_wall: float, st_over_sl: float]),
    (tube_bank, zukauskas_row_correction, [layout: layout, rows: rows]),
    (tube_bank, tube_bank_max_velocity_ratio, [layout: layout, st_over_d: float, sl_over_d: float]),
    (cylinder_sphere, fand_cylinder_nusselt, [re: float, pr: float]),
    (cylinder_sphere, perkins_leppert_cylinder_nusselt, [re: float, pr: float, viscosity_ratio: float]),
    (cylinder_sphere, sanitjai_goldstein_cylinder_nusselt, [re: float, pr: float]),
    (flat_plate, flat_plate_laminar_heat_flux_local_nusselt, [re: float, pr: float]),
    (flat_plate, flat_plate_turbulent_heat_flux_local_nusselt, [re: float, pr: float]),
    (flat_plate, churchill_ozoe_heat_flux_local_nusselt, [re: float, pr: float]),
    (scalar, unheated_start_laminar_factor, [xi_over_x: float]),
    (scalar, unheated_start_turbulent_factor, [xi_over_x: float]),
    (internal_classic, seban_shimazaki_nusselt, [pe: float]),
    (internal_classic, skupinski_nusselt, [pe: float]),
    (internal_classic, lyon_nusselt, [pe: float]),
    (internal_laminar, vdi_laminar_mean_nusselt_t, [re: float, pr: float, d_over_l: float]),
    (internal_laminar, shah_entry_mean_nusselt_t, [re: float, pr: float, d_over_l: float]),
    (internal_laminar, shah_london_rectangular_nusselt_t, [aspect: float]),
    (internal_laminar, shah_london_rectangular_nusselt_h1, [aspect: float]),
    (laminar_scalar, rectangular_hydraulic_diameter, [width: float, height: float]),
    (internal_turbulent, haaland_friction_factor, [re: float, rel_roughness: float]),
    (internal_turbulent, swamee_jain_friction_factor, [re: float, rel_roughness: float]),
    (internal_turbulent, colebrook_friction_factor, [re: float, rel_roughness: float]),
    (natural_external, mixed_convection_nusselt, [nu_forced: float, nu_natural: float, exponent: float, assisting: assist]),
    (natural_external, richardson_number, [gr: float, re: float]),
    (natural_external, popiel_churchill_vertical_cylinder_nusselt, [ra: float, pr: float, l_over_d: float]),
    (natural_external, kuehn_goldstein_horizontal_cylinder_nusselt, [ra: float, pr: float]),
    (fin, straight_fin_efficiency_adiabatic_tip, [ml: float]),
    (fin, straight_fin_efficiency_convective_tip, [ml: float, tip_parameter: float]),
    (fin, pin_fin_efficiency_adiabatic_tip, [ml: float]),
    (fin, pin_fin_efficiency_convective_tip, [ml: float, tip_parameter: float]),
    (fin, corrected_fin_length, [length: float, area_over_perimeter: float]),
    (fin, overall_surface_efficiency, [fin_efficiency: float, fin_area: float, total_area: float]),
    (fin, annular_fin_efficiency_adiabatic_tip, [inner_mr: float, outer_mr: float]),
    (fin, annular_fin_efficiency_convective_tip, [inner_mr: float, outer_mr: float, tip_parameter: float]),
    (flat, rohsenow_heat_flux, [rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, csf: float, n: float, delta_t: float]),
    (flat, rohsenow_excess_temperature, [rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, csf: float, n: float, heat_flux: float]),
    (flat, zuber_critical_heat_flux, [rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, constant: float]),
    (flat, nusselt_film_thickness, [rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, x: float, delta_t: float]),
    (flat, nusselt_film_local_coefficient, [rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, x: float, delta_t: float]),
    (flat, nusselt_film_condensation_plate, [rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, length: float, delta_t: float]),
    (phase_change, condensate_flow_per_width, [mean_coefficient: float, delta_t: float, length: float, latent_heat: float]),
    (phase_change, film_reynolds_number, [flow: float, liquid_viscosity: float]),
    (phase_change, inclined_plate_gravity, [g: float, angle: float]),
}
#[rustfmt::skip]
fn detail() -> RmHtconvErrorDetail {
    RmHtconvErrorDetail {
        code: 0, set: 0, expected: 0, found: 0, index: 0,
        expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128],
    }
}
#[rustfmt::skip]
fn hex(values: &[f64]) -> String {
    values.iter().map(|v| format!("{:016x}", v.to_bits())).collect::<Vec<_>>().join(",")
}
#[rustfmt::skip]
fn row<T: Float + Into<f64>>(columns: &[&str], line: &str, id: &str, single: bool) -> Result<String, String> {
    let fields: Vec<_> = line.split('\t').collect();
    let get = |name| columns.iter().position(|c| *c == name).and_then(|i| fields.get(i)).copied().ok_or_else(|| format!("missing {name}"));
    let name = get("function")?;
    let number = FUNCTION_NAMES.iter().position(|n| n.to_str() == Ok(name)).and_then(|n| u32::try_from(n).ok()).ok_or("unknown function")?;
    let mut args = Vec::new();
    for col in ["a1", "a2", "a3", "a4", "a5"] {
        let value = get(col)?;
        if value != "-" { args.push(value.parse::<f64>().map_err(|e| e.to_string())?); }
    }
    let variant = get("variant")?;
    match number {
        0 => args.push(match variant { "to_fluid" => 0.0, "from_fluid" => 1.0, _ => return Err("heat flow".into()) }),
        28..=30 => {
            let (layout, rows) = variant.split_once('/').map_or((variant, None), |(l, r)| (l, Some(r)));
            args.insert(0, match layout { "aligned" => 0.0, "staggered" => 1.0, _ => return Err("layout".into()) });
            if number == 29 { args.push(rows.ok_or("rows")?.parse::<f64>().map_err(|e| e.to_string())?); }
        }
        _ => {}
    }
    let (direct, names) = core_call::<T>(name, &args);
    let mut detail = detail();
    let dispatched = if single { call_f32(number, &args, &mut detail) } else { call_f64(number, &args, &mut detail) };
    let field: String = detail.field.iter().take_while(|b| **b != 0).map(|b| char::from(u8::from_ne_bytes(b.to_ne_bytes()))).collect();
    let (expected, error, range, expected_field) = match direct {
        Ok(value) => (Ok([value.value.into().to_bits(), f64::from(capi::range_code(value.out_of_range)).to_bits()]), "-".to_string(), value.out_of_range.unwrap_or("in"), ""),
        Err(e) => {
            let (error, field) = match e {
                Error::InvalidInput { name, .. } => (format!("InvalidInput:{name}"), name),
                Error::NoValue { .. } => ("NoValue".into(), ""),
                _ => return Err(format!("unexpected core error {e}")),
            };
            (Err(capi::error_code(&e, names)), error, "-", field)
        }
    };
    if dispatched.map(|v| v.map(f64::to_bits)) != expected || dispatched == Err(100) {
        return Err(format!("dispatcher {dispatched:?} differs from core {expected:?}"));
    }
    if get("error")? != error || get("range")? != range || field != expected_field {
        return Err(format!("fixture error/range or detail mismatch: {error}, {range}, {field:?}"));
    }
    let (code, results) = match dispatched { Ok(values) => (0, hex(&values)), Err(code) => (code, "-".into()) };
    let precision = if single { "f32" } else { "f64" };
    Ok(format!("R\t{precision}\t{name}\t{id}\t{}\t{code}\t{results}\t{}", hex(&args), if field.is_empty() { "-" } else { &field }))
}
#[rustfmt::skip]
fn replay<T: Float + Into<f64>>(text: &str, file: &str, single: bool, out: &mut impl Write) -> io::Result<bool> {
    let mut lines = text.lines().enumerate().filter(|(_, l)| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().map_or("", |(_, l)| l).split('\t').collect();
    let mut count = 0;
    let mut passed = true;
    for (line, text) in lines {
        count += 1;
        let id = format!("{file}:{}", line + 1);
        match row::<T>(&columns, text, &id, single) {
            Ok(record) => writeln!(out, "{record}")?,
            Err(error) => { writeln!(io::stderr().lock(), "{id}: {error}")?; passed = false; }
        }
    }
    if count != 4026 { writeln!(io::stderr().lock(), "{file}: expected 4026 rows, got {count}")?; passed = false; }
    Ok(passed)
}
#[rustfmt::skip]
fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    if std::env::args().any(|arg| arg == "--excel") { return excel(&mut out); }
    let wide = replay::<f64>(include_str!("../../tests/fixtures/values.tsv"), "values.tsv", false, &mut out)?;
    let single = replay::<f32>(include_str!("../../tests/fixtures/values_f32.tsv"), "values_f32.tsv", true, &mut out)?;
    if !wide || !single { out.flush()?; std::process::exit(1); }
    writeln!(out, "END 8052")
}

#[rustfmt::skip]
fn excel(out: &mut impl Write) -> io::Result<()> {
    let mut count = 0;
    for line in io::stdin().lines() {
        let line = line?;
        let fields: Vec<_> = line.split('\t').collect();
        let [name, id, arguments] = fields.as_slice() else { return Err(io::Error::other("request fields")); };
        let args: Vec<f64> = arguments.split(',').map(str::parse).collect::<Result<_, _>>().map_err(io::Error::other)?;
        let number = FUNCTION_NAMES.iter().position(|n| n.to_str() == Ok(*name)).and_then(|n| u32::try_from(n).ok()).ok_or_else(|| io::Error::other("unknown function"))?;
        let (direct, names) = core_call::<f64>(name, &args);
        let expected = direct.map(|v| [v.value.to_bits(), f64::from(capi::range_code(v.out_of_range)).to_bits()]).map_err(|e| capi::error_code(&e, names));
        let mut detail = detail();
        let actual = call_f64(number, &args, &mut detail);
        if actual.map(|v| v.map(f64::to_bits)) != expected { return Err(io::Error::other("dispatcher differs from core")); }
        let (code, values) = match actual { Ok(v) => (0, hex(&v)), Err(code) => (code, "-".into()) };
        writeln!(out, "R\tf64\t{name}\t{id}\t{}\t{code}\t{values}\t-", hex(&args))?;
        count += 1;
    }
    writeln!(out, "END {count}")
}
