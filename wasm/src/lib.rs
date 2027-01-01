//! Numbered C ABI calls over the C library. One instance is for one thread.
//! A Rust panic is a trap; the module allocates its argument and result lists.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_ht_conv_capi::{self as capi, RmHtconvErrorDetail};

mod ratio;
mod uncertain;

/// A malformed dispatch request; no C function was called.
pub const RM_HTCONV_WASM_BAD_CALL: i32 = 100;
#[rustfmt::skip]
const fn zero_detail() -> RmHtconvErrorDetail {
    RmHtconvErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0,
        expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] }
}
fn bad(detail: &mut RmHtconvErrorDetail, reason: &str) -> i32 {
    *detail = zero_detail();
    detail.code = RM_HTCONV_WASM_BAD_CALL;
    for (d, b) in detail.reason.iter_mut().zip(reason.bytes().take(127)) {
        *d = c_char::from_ne_bytes([b]);
    }
    RM_HTCONV_WASM_BAD_CALL
}
trait Argument: Sized {
    fn get(value: f64) -> Option<Self>;
}
#[rustfmt::skip]
impl Argument for f64 { fn get(value: f64) -> Option<Self> { Some(value) } }
#[rustfmt::skip]
impl Argument for f32 { fn get(value: f64) -> Option<Self> { Some(ricemath_ht_conv::Float::from_f64(value)) } }
// Decimal integer parsing rejects fractional, nonfinite and out-of-range inputs exactly.
#[rustfmt::skip]
impl Argument for i32 { fn get(value: f64) -> Option<Self> { value.to_string().parse().ok() } }
#[rustfmt::skip]
impl Argument for u32 { fn get(value: f64) -> Option<Self> { if value == 0.0 { Some(0) } else { value.to_string().parse().ok() } } }

fn argument<T: Argument>(value: f64, detail: &mut RmHtconvErrorDetail) -> Result<T, i32> {
    T::get(value).ok_or_else(|| bad(detail, "integer argument must be whole and in range"))
}
macro_rules! table {
    ($(($number:literal, $name:literal, $wide:ident, $single:ident, [$($a:ident: $kind:ident),+])),+ $(,)?) => {
        /// Function names in numbered C-export order, without the C prefix.
        pub const FUNCTION_NAMES: [&CStr; 71] = [$($name),+];
        dispatch!(call_f64, f64, $($number, $wide, [$($a: $kind),+]);+);
        dispatch!(call_f32, f32, $($number, $single, [$($a: $kind),+]);+);
    };
}
macro_rules! dispatch {
    ($call:ident, $t:ty, $($number:literal, $export:ident, [$($a:ident: $kind:ident),+]);+) => {
        /// Calls the numbered C export with arguments in C order; returns value and range code.
        /// # Errors
        /// Returns the C status, or 100 for an invalid number, count or integer argument.
        pub fn $call(function: u32, args: &[f64], detail: &mut RmHtconvErrorDetail) -> Result<[f64; 2], i32> {
            match function {
                $($number => {
                    let [$($a),+] = args else { return Err(bad(detail, "wrong argument count")); };
                    $(let $a = argument::<dispatch!(@type $t, $kind)>(*$a, detail)?;)+
                    let mut out = capi::RmHtconvEstimate { value: <$t>::default(), out_of_range: 0 };
                    // SAFETY: independent local estimate and caller-borrowed detail are valid for writes.
                    let code = unsafe { capi::$export($($a,)+ &mut out, detail) };
                    if code == 0 { Ok([f64::from(out.value), f64::from(out.out_of_range)]) } else { Err(code) }
                },)+
                _ => Err(bad(detail, "unknown function number")),
            }
        }
    };
    (@type $t:ty, float) => { $t };
    (@type $t:ty, i32) => { i32 };
    (@type $t:ty, u32) => { u32 };
}
table! {
    (0, c"dittus_boelter_nusselt", rm_htconv_dittus_boelter_nusselt, rm_htconv_dittus_boelter_nusselt_f32, [re: float, pr: float, heat_flow: i32]),
    (1, c"gnielinski_nusselt", rm_htconv_gnielinski_nusselt, rm_htconv_gnielinski_nusselt_f32, [re: float, pr: float, fd: float]),
    (2, c"petukhov_friction_factor", rm_htconv_petukhov_friction_factor, rm_htconv_petukhov_friction_factor_f32, [re: float]),
    (3, c"sieder_tate_turbulent_nusselt", rm_htconv_sieder_tate_turbulent_nusselt, rm_htconv_sieder_tate_turbulent_nusselt_f32, [re: float, pr: float, viscosity_ratio: float]),
    (4, c"colburn_nusselt", rm_htconv_colburn_nusselt, rm_htconv_colburn_nusselt_f32, [re: float, pr: float]),
    (5, c"petukhov_nusselt", rm_htconv_petukhov_nusselt, rm_htconv_petukhov_nusselt_f32, [re: float, pr: float, fd: float]),
    (6, c"hausen_nusselt", rm_htconv_hausen_nusselt, rm_htconv_hausen_nusselt_f32, [re: float, pr: float, d_over_l: float]),
    (7, c"sieder_tate_laminar_nusselt", rm_htconv_sieder_tate_laminar_nusselt, rm_htconv_sieder_tate_laminar_nusselt_f32, [re: float, pr: float, d_over_l: float, viscosity_ratio: float]),
    (8, c"flat_plate_laminar_local_nusselt", rm_htconv_flat_plate_laminar_local_nusselt, rm_htconv_flat_plate_laminar_local_nusselt_f32, [re: float, pr: float]),
    (9, c"flat_plate_laminar_average_nusselt", rm_htconv_flat_plate_laminar_average_nusselt, rm_htconv_flat_plate_laminar_average_nusselt_f32, [re: float, pr: float]),
    (10, c"flat_plate_turbulent_local_nusselt", rm_htconv_flat_plate_turbulent_local_nusselt, rm_htconv_flat_plate_turbulent_local_nusselt_f32, [re: float, pr: float]),
    (11, c"flat_plate_mixed_average_nusselt", rm_htconv_flat_plate_mixed_average_nusselt, rm_htconv_flat_plate_mixed_average_nusselt_f32, [re: float, pr: float, re_c: float]),
    (12, c"churchill_ozoe_flat_plate_local_nusselt", rm_htconv_churchill_ozoe_flat_plate_local_nusselt, rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32, [re: float, pr: float]),
    (13, c"churchill_bernstein_cylinder_nusselt", rm_htconv_churchill_bernstein_cylinder_nusselt, rm_htconv_churchill_bernstein_cylinder_nusselt_f32, [re: float, pr: float]),
    (14, c"zukauskas_cylinder_nusselt", rm_htconv_zukauskas_cylinder_nusselt, rm_htconv_zukauskas_cylinder_nusselt_f32, [re: float, pr: float, pr_wall: float]),
    (15, c"whitaker_sphere_nusselt", rm_htconv_whitaker_sphere_nusselt, rm_htconv_whitaker_sphere_nusselt_f32, [re: float, pr: float, viscosity_ratio: float]),
    (16, c"churchill_chu_vertical_plate_nusselt", rm_htconv_churchill_chu_vertical_plate_nusselt, rm_htconv_churchill_chu_vertical_plate_nusselt_f32, [ra: float, pr: float]),
    (17, c"churchill_chu_vertical_plate_laminar_nusselt", rm_htconv_churchill_chu_vertical_plate_laminar_nusselt, rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32, [ra: float, pr: float]),
    (18, c"churchill_chu_horizontal_cylinder_nusselt", rm_htconv_churchill_chu_horizontal_cylinder_nusselt, rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32, [ra: float, pr: float]),
    (19, c"churchill_sphere_natural_nusselt", rm_htconv_churchill_sphere_natural_nusselt, rm_htconv_churchill_sphere_natural_nusselt_f32, [ra: float, pr: float]),
    (20, c"horizontal_plate_upper_hot_nusselt", rm_htconv_horizontal_plate_upper_hot_nusselt, rm_htconv_horizontal_plate_upper_hot_nusselt_f32, [ra: float]),
    (21, c"horizontal_plate_lower_hot_nusselt", rm_htconv_horizontal_plate_lower_hot_nusselt, rm_htconv_horizontal_plate_lower_hot_nusselt_f32, [ra: float]),
    (22, c"hollands_horizontal_enclosure_nusselt", rm_htconv_hollands_horizontal_enclosure_nusselt, rm_htconv_hollands_horizontal_enclosure_nusselt_f32, [ra: float]),
    (23, c"globe_dropkin_horizontal_enclosure_nusselt", rm_htconv_globe_dropkin_horizontal_enclosure_nusselt, rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32, [ra: float, pr: float]),
    (24, c"catton_vertical_enclosure_nusselt", rm_htconv_catton_vertical_enclosure_nusselt, rm_htconv_catton_vertical_enclosure_nusselt_f32, [ra: float, pr: float, h_over_l: float]),
    (25, c"macgregor_emery_vertical_enclosure_nusselt", rm_htconv_macgregor_emery_vertical_enclosure_nusselt, rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32, [ra: float, pr: float, h_over_l: float]),
    (26, c"concentric_cylinders_conductivity_ratio", rm_htconv_concentric_cylinders_conductivity_ratio, rm_htconv_concentric_cylinders_conductivity_ratio_f32, [ra: float, pr: float, diameter_ratio: float]),
    (27, c"concentric_spheres_conductivity_ratio", rm_htconv_concentric_spheres_conductivity_ratio, rm_htconv_concentric_spheres_conductivity_ratio_f32, [ra: float, pr: float, diameter_ratio: float]),
    (28, c"zukauskas_tube_bank_nusselt", rm_htconv_zukauskas_tube_bank_nusselt, rm_htconv_zukauskas_tube_bank_nusselt_f32, [layout: i32, re: float, pr: float, pr_wall: float, st_over_sl: float]),
    (29, c"zukauskas_row_correction", rm_htconv_zukauskas_row_correction, rm_htconv_zukauskas_row_correction_f32, [layout: i32, rows: u32]),
    (30, c"tube_bank_max_velocity_ratio", rm_htconv_tube_bank_max_velocity_ratio, rm_htconv_tube_bank_max_velocity_ratio_f32, [layout: i32, st_over_d: float, sl_over_d: float]),
    (31, c"fand_cylinder_nusselt", rm_htconv_fand_cylinder_nusselt, rm_htconv_fand_cylinder_nusselt_f32, [re: float, pr: float]),
    (32, c"perkins_leppert_cylinder_nusselt", rm_htconv_perkins_leppert_cylinder_nusselt, rm_htconv_perkins_leppert_cylinder_nusselt_f32, [re: float, pr: float, viscosity_ratio: float]),
    (33, c"sanitjai_goldstein_cylinder_nusselt", rm_htconv_sanitjai_goldstein_cylinder_nusselt, rm_htconv_sanitjai_goldstein_cylinder_nusselt_f32, [re: float, pr: float]),
    (34, c"flat_plate_laminar_heat_flux_local_nusselt", rm_htconv_flat_plate_laminar_heat_flux_local_nusselt, rm_htconv_flat_plate_laminar_heat_flux_local_nusselt_f32, [re: float, pr: float]),
    (35, c"flat_plate_turbulent_heat_flux_local_nusselt", rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt, rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt_f32, [re: float, pr: float]),
    (36, c"churchill_ozoe_heat_flux_local_nusselt", rm_htconv_churchill_ozoe_heat_flux_local_nusselt, rm_htconv_churchill_ozoe_heat_flux_local_nusselt_f32, [re: float, pr: float]),
    (37, c"unheated_start_laminar_factor", rm_htconv_unheated_start_laminar_factor, rm_htconv_unheated_start_laminar_factor_f32, [xi_over_x: float]),
    (38, c"unheated_start_turbulent_factor", rm_htconv_unheated_start_turbulent_factor, rm_htconv_unheated_start_turbulent_factor_f32, [xi_over_x: float]),
    (39, c"seban_shimazaki_nusselt", rm_htconv_seban_shimazaki_nusselt, rm_htconv_seban_shimazaki_nusselt_f32, [pe: float]),
    (40, c"skupinski_nusselt", rm_htconv_skupinski_nusselt, rm_htconv_skupinski_nusselt_f32, [pe: float]),
    (41, c"lyon_nusselt", rm_htconv_lyon_nusselt, rm_htconv_lyon_nusselt_f32, [pe: float]),
    (42, c"vdi_laminar_mean_nusselt_t", rm_htconv_vdi_laminar_mean_nusselt_t, rm_htconv_vdi_laminar_mean_nusselt_t_f32, [re: float, pr: float, d_over_l: float]),
    (43, c"shah_entry_mean_nusselt_t", rm_htconv_shah_entry_mean_nusselt_t, rm_htconv_shah_entry_mean_nusselt_t_f32, [re: float, pr: float, d_over_l: float]),
    (44, c"shah_london_rectangular_nusselt_t", rm_htconv_shah_london_rectangular_nusselt_t, rm_htconv_shah_london_rectangular_nusselt_t_f32, [aspect: float]),
    (45, c"shah_london_rectangular_nusselt_h1", rm_htconv_shah_london_rectangular_nusselt_h1, rm_htconv_shah_london_rectangular_nusselt_h1_f32, [aspect: float]),
    (46, c"rectangular_hydraulic_diameter", rm_htconv_rectangular_hydraulic_diameter, rm_htconv_rectangular_hydraulic_diameter_f32, [width: float, height: float]),
    (47, c"haaland_friction_factor", rm_htconv_haaland_friction_factor, rm_htconv_haaland_friction_factor_f32, [re: float, rel_roughness: float]),
    (48, c"swamee_jain_friction_factor", rm_htconv_swamee_jain_friction_factor, rm_htconv_swamee_jain_friction_factor_f32, [re: float, rel_roughness: float]),
    (49, c"colebrook_friction_factor", rm_htconv_colebrook_friction_factor, rm_htconv_colebrook_friction_factor_f32, [re: float, rel_roughness: float]),
    (50, c"mixed_convection_nusselt", rm_htconv_mixed_convection_nusselt, rm_htconv_mixed_convection_nusselt_f32, [nu_forced: float, nu_natural: float, exponent: float, assisting: i32]),
    (51, c"richardson_number", rm_htconv_richardson_number, rm_htconv_richardson_number_f32, [gr: float, re: float]),
    (52, c"popiel_churchill_vertical_cylinder_nusselt", rm_htconv_popiel_churchill_vertical_cylinder_nusselt, rm_htconv_popiel_churchill_vertical_cylinder_nusselt_f32, [ra: float, pr: float, l_over_d: float]),
    (53, c"kuehn_goldstein_horizontal_cylinder_nusselt", rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt, rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt_f32, [ra: float, pr: float]),
    (54, c"straight_fin_efficiency_adiabatic_tip", rm_htconv_straight_fin_efficiency_adiabatic_tip, rm_htconv_straight_fin_efficiency_adiabatic_tip_f32, [ml: float]),
    (55, c"straight_fin_efficiency_convective_tip", rm_htconv_straight_fin_efficiency_convective_tip, rm_htconv_straight_fin_efficiency_convective_tip_f32, [ml: float, tip_parameter: float]),
    (56, c"pin_fin_efficiency_adiabatic_tip", rm_htconv_pin_fin_efficiency_adiabatic_tip, rm_htconv_pin_fin_efficiency_adiabatic_tip_f32, [ml: float]),
    (57, c"pin_fin_efficiency_convective_tip", rm_htconv_pin_fin_efficiency_convective_tip, rm_htconv_pin_fin_efficiency_convective_tip_f32, [ml: float, tip_parameter: float]),
    (58, c"corrected_fin_length", rm_htconv_corrected_fin_length, rm_htconv_corrected_fin_length_f32, [length: float, area_over_perimeter: float]),
    (59, c"overall_surface_efficiency", rm_htconv_overall_surface_efficiency, rm_htconv_overall_surface_efficiency_f32, [fin_efficiency: float, fin_area: float, total_area: float]),
    (60, c"annular_fin_efficiency_adiabatic_tip", rm_htconv_annular_fin_efficiency_adiabatic_tip, rm_htconv_annular_fin_efficiency_adiabatic_tip_f32, [inner_mr: float, outer_mr: float]),
    (61, c"annular_fin_efficiency_convective_tip", rm_htconv_annular_fin_efficiency_convective_tip, rm_htconv_annular_fin_efficiency_convective_tip_f32, [inner_mr: float, outer_mr: float, tip_parameter: float]),
    (62, c"rohsenow_heat_flux", rm_htconv_rohsenow_heat_flux, rm_htconv_rohsenow_heat_flux_f32, [rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, csf: float, n: float, delta_t: float]),
    (63, c"rohsenow_excess_temperature", rm_htconv_rohsenow_excess_temperature, rm_htconv_rohsenow_excess_temperature_f32, [rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, csf: float, n: float, heat_flux: float]),
    (64, c"zuber_critical_heat_flux", rm_htconv_zuber_critical_heat_flux, rm_htconv_zuber_critical_heat_flux_f32, [rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, constant: float]),
    (65, c"nusselt_film_thickness", rm_htconv_nusselt_film_thickness, rm_htconv_nusselt_film_thickness_f32, [rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, x: float, delta_t: float]),
    (66, c"nusselt_film_local_coefficient", rm_htconv_nusselt_film_local_coefficient, rm_htconv_nusselt_film_local_coefficient_f32, [rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, x: float, delta_t: float]),
    (67, c"nusselt_film_condensation_plate", rm_htconv_nusselt_film_condensation_plate, rm_htconv_nusselt_film_condensation_plate_f32, [rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, length: float, delta_t: float]),
    (68, c"condensate_flow_per_width", rm_htconv_condensate_flow_per_width, rm_htconv_condensate_flow_per_width_f32, [mean_coefficient: float, delta_t: float, length: float, latent_heat: float]),
    (69, c"film_reynolds_number", rm_htconv_film_reynolds_number, rm_htconv_film_reynolds_number_f32, [flow: float, liquid_viscosity: float]),
    (70, c"inclined_plate_gravity", rm_htconv_inclined_plate_gravity, rm_htconv_inclined_plate_gravity_f32, [g: float, angle: float]),
}
#[derive(Debug)]
struct State {
    args: Vec<f64>,
    sds: Vec<f64>,
    ratios: Vec<i64>,
    results: Vec<f64>,
    detail: RmHtconvErrorDetail,
}
std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), sds: Vec::new(), ratios: Vec::new(), results: Vec::new(), detail: zero_detail() }) };
}
fn args_ptr(count: u32) -> *mut f64 {
    STATE.with_borrow_mut(|s| {
        s.args.clear();
        s.args.resize(usize::try_from(count).unwrap_or(0), 0.0);
        s.args.as_mut_ptr()
    })
}
fn sds_ptr(count: u32) -> *mut f64 {
    STATE.with_borrow_mut(|s| {
        s.sds.clear();
        s.sds.resize(usize::try_from(count).unwrap_or(0), 0.0);
        s.sds.as_mut_ptr()
    })
}
fn ratios_ptr(count: u32) -> *mut i64 {
    STATE.with_borrow_mut(|s| {
        s.ratios.clear();
        s.ratios.resize(usize::try_from(count).unwrap_or(0), 0);
        s.ratios.as_mut_ptr()
    })
}
fn run_ratio(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        s.results.clear();
        match ratio::call_ratio(function, &s.ratios, &mut s.detail) {
            Ok(result) => {
                s.results.extend(result);
                s.detail = zero_detail();
                0
            }
            Err(code) => code,
        }
    })
}
fn run_u(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        s.results.clear();
        match uncertain::call_u(function, &s.args, &s.sds, &mut s.detail) {
            Ok((head, grad)) => {
                s.results.extend(head);
                s.results.extend(grad.iter().take(s.sds.len()));
                s.detail = zero_detail();
                0
            }
            Err(code) => code,
        }
    })
}
fn run(function: u32, single: bool) -> i32 {
    STATE.with_borrow_mut(|s| {
        s.results.clear();
        let call = if single { call_f32 } else { call_f64 };
        match call(function, &s.args, &mut s.detail) {
            Ok(result) => {
                s.results.extend(result);
                s.detail = zero_detail();
                0
            }
            Err(code) => code,
        }
    })
}
fn address<T>(ptr: *const T) -> u32 {
    u32::try_from(ptr as usize).unwrap_or(0)
}
fn kind_name(code: i32) -> *const c_char {
    if code & 255 == RM_HTCONV_WASM_BAD_CALL {
        c"bad_call".as_ptr()
    } else {
        capi::rm_htconv_error_kind_name(code)
    }
}
#[rustfmt::skip]
fn range_name(code: i32) -> Option<&'static CStr> {
    Some(match code {
        0 => c"in", 1 => c"re", 2 => c"pr", 3 => c"ra", 4 => c"re_c",
        5 => c"viscosity_ratio", 6 => c"h_over_l", 7 => c"st_over_sl", 8 => c"pe", 9 => c"gz", 255 => c"other",
        _ => return None,
    })
}
macro_rules! exports {
    ($($doc:literal, $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty, $body:expr);+ $(;)?) => {
        $(#[doc = $doc]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $body })+
    };
}
exports! {
    "Resizes and zeros the argument list; returns its byte address.", rm_htconv_wasm_args(count: u32) -> u32, address(args_ptr(count));
    "Runs an f64 call over the argument list.", rm_htconv_wasm_call(function: u32) -> i32, run(function, false);
    "Resizes and zeros the standard deviation list; returns its byte address.", rm_htconv_wasm_sds(count: u32) -> u32, address(sds_ptr(count));
    "Runs an f64 call with one deviation per real input; the result list is value, deviation, note, gradient.", rm_htconv_wasm_call_u(function: u32) -> i32, run_u(function);
    "Resizes and zeros the ratio list (a numerator and a denominator for each real input); returns its byte address.", rm_htconv_wasm_ratio_args(count: u32) -> u32, address(ratios_ptr(count));
    "Runs a `_ratio` call over the ratio list; the result list is value and range code.", rm_htconv_wasm_call_ratio(function: u32) -> i32, run_ratio(function);
    "Runs an f32 call over the f64 argument list.", rm_htconv_wasm_call_f32(function: u32) -> i32, run(function, true);
    "Returns the result list byte address.", rm_htconv_wasm_result_ptr() -> u32, STATE.with_borrow(|s| address(s.results.as_ptr()));
    "Returns the result count (two on success, zero on error).", rm_htconv_wasm_result_len() -> u32, STATE.with_borrow(|s| u32::try_from(s.results.len()).unwrap_or(0));
    "Returns the last call detail byte address.", rm_htconv_wasm_detail_ptr() -> u32, STATE.with_borrow(|s| address(&raw const s.detail));
    "Returns the number of numbered functions.", rm_htconv_wasm_function_count() -> u32, 71;
    "Returns a static C function-name address, or zero for an unknown number.", rm_htconv_wasm_function_name(function: u32) -> u32, usize::try_from(function).ok().and_then(|n| FUNCTION_NAMES.get(n)).map_or(0, |s| address(s.as_ptr()));
    "Returns a static C error-kind name address.", rm_htconv_wasm_kind_name(code: i32) -> u32, address(kind_name(code));
    "Returns a static C range-name address, or zero for an unknown code.", rm_htconv_wasm_range_name(code: i32) -> u32, range_name(code).map_or(0, |s| address(s.as_ptr()));
    "Returns the static C core-version address.", rm_htconv_wasm_version() -> u32, address(capi::rm_htconv_version());
}
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    fn text(buf: &[c_char]) -> String {
        buf.iter().take_while(|b| **b != 0).map(|b| char::from(b.to_ne_bytes()[0])).collect()
    }
    macro_rules! c_call {
        ($function:ident, $($a:expr),+) => {{
            // SAFETY: each direct test call uses independent, aligned local outputs.
            unsafe { capi::$function($($a),+) }
        }};
    }
    macro_rules! compare {
        ($number:expr, $f64:ident, $f32:ident, $cases:expr, $wide:expr, $single:expr) => {
            #[test]
            fn $f64() {
            for a in $cases {
                let mut detail = zero_detail();
                let mut out = capi::RmHtconvEstimate { value: 0.0, out_of_range: 0 };
                let wide = $wide;
                let single = $single;
                assert_eq!(wide(a, &mut out, &mut detail), 0);
                assert_eq!(call_f64($number, &a, &mut detail).unwrap().map(f64::to_bits), [out.value, f64::from(out.out_of_range)].map(f64::to_bits));
                let mut out = capi::RmHtconvEstimate { value: 0.0_f32, out_of_range: 0 };
                assert_eq!(single(a, &mut out, &mut detail), 0);
                assert_eq!(call_f32($number, &a, &mut detail).unwrap().map(f64::to_bits), [f64::from(out.value), f64::from(out.out_of_range)].map(f64::to_bits));
            }
            }
        };
    }
        compare!(0, rm_htconv_dittus_boelter_nusselt, rm_htconv_dittus_boelter_nusselt_f32, [[10_000.0, 0.7, 0.0], [20_000.0, 2.0, 1.0]], |a: [f64; 3], out, detail| c_call!(rm_htconv_dittus_boelter_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <i32 as Argument>::get(a[2]).unwrap(), out, detail), |a: [f64; 3], out, detail| c_call!(rm_htconv_dittus_boelter_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <i32 as Argument>::get(a[2]).unwrap(), out, detail));
        compare!(1, rm_htconv_gnielinski_nusselt, rm_htconv_gnielinski_nusselt_f32, [[10_000.0, 0.7, 0.03], [20_000.0, 2.0, 0.04]], |a: [f64; 3], out, detail| c_call!(rm_htconv_gnielinski_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail), |a: [f64; 3], out, detail| c_call!(rm_htconv_gnielinski_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail));
        compare!(2, rm_htconv_petukhov_friction_factor, rm_htconv_petukhov_friction_factor_f32, [[10_000.0], [20_000.0]], |a: [f64; 1], out, detail| c_call!(rm_htconv_petukhov_friction_factor, <f64 as Argument>::get(a[0]).unwrap(), out, detail), |a: [f64; 1], out, detail| c_call!(rm_htconv_petukhov_friction_factor_f32, <f32 as Argument>::get(a[0]).unwrap(), out, detail));
        compare!(3, rm_htconv_sieder_tate_turbulent_nusselt, rm_htconv_sieder_tate_turbulent_nusselt_f32, [[10_000.0, 0.7, 1.0], [20_000.0, 2.0, 1.5]], |a: [f64; 3], out, detail| c_call!(rm_htconv_sieder_tate_turbulent_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail), |a: [f64; 3], out, detail| c_call!(rm_htconv_sieder_tate_turbulent_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail));
        compare!(4, rm_htconv_colburn_nusselt, rm_htconv_colburn_nusselt_f32, [[10_000.0, 0.7], [20_000.0, 2.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_colburn_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_colburn_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(5, rm_htconv_petukhov_nusselt, rm_htconv_petukhov_nusselt_f32, [[10_000.0, 0.7, 0.03], [20_000.0, 2.0, 0.04]], |a: [f64; 3], out, detail| c_call!(rm_htconv_petukhov_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail), |a: [f64; 3], out, detail| c_call!(rm_htconv_petukhov_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail));
        compare!(6, rm_htconv_hausen_nusselt, rm_htconv_hausen_nusselt_f32, [[10_000.0, 0.7, 0.1], [20_000.0, 2.0, 0.2]], |a: [f64; 3], out, detail| c_call!(rm_htconv_hausen_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail), |a: [f64; 3], out, detail| c_call!(rm_htconv_hausen_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail));
        compare!(7, rm_htconv_sieder_tate_laminar_nusselt, rm_htconv_sieder_tate_laminar_nusselt_f32, [[10_000.0, 0.7, 0.1, 1.0], [20_000.0, 2.0, 0.2, 1.5]], |a: [f64; 4], out, detail| c_call!(rm_htconv_sieder_tate_laminar_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), <f64 as Argument>::get(a[3]).unwrap(), out, detail), |a: [f64; 4], out, detail| c_call!(rm_htconv_sieder_tate_laminar_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), <f32 as Argument>::get(a[3]).unwrap(), out, detail));
        compare!(8, rm_htconv_flat_plate_laminar_local_nusselt, rm_htconv_flat_plate_laminar_local_nusselt_f32, [[10_000.0, 0.7], [20_000.0, 2.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_flat_plate_laminar_local_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_flat_plate_laminar_local_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(9, rm_htconv_flat_plate_laminar_average_nusselt, rm_htconv_flat_plate_laminar_average_nusselt_f32, [[10_000.0, 0.7], [20_000.0, 2.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_flat_plate_laminar_average_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_flat_plate_laminar_average_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(10, rm_htconv_flat_plate_turbulent_local_nusselt, rm_htconv_flat_plate_turbulent_local_nusselt_f32, [[10_000.0, 0.7], [20_000.0, 2.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_flat_plate_turbulent_local_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_flat_plate_turbulent_local_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(11, rm_htconv_flat_plate_mixed_average_nusselt, rm_htconv_flat_plate_mixed_average_nusselt_f32, [[1_000_000.0, 0.7, 100_000.0], [2_000_000.0, 2.0, 200_000.0]], |a: [f64; 3], out, detail| c_call!(rm_htconv_flat_plate_mixed_average_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail), |a: [f64; 3], out, detail| c_call!(rm_htconv_flat_plate_mixed_average_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail));
        compare!(12, rm_htconv_churchill_ozoe_flat_plate_local_nusselt, rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32, [[10_000.0, 0.7], [20_000.0, 2.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_churchill_ozoe_flat_plate_local_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(13, rm_htconv_churchill_bernstein_cylinder_nusselt, rm_htconv_churchill_bernstein_cylinder_nusselt_f32, [[10_000.0, 0.7], [20_000.0, 2.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_churchill_bernstein_cylinder_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_churchill_bernstein_cylinder_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(14, rm_htconv_zukauskas_cylinder_nusselt, rm_htconv_zukauskas_cylinder_nusselt_f32, [[10_000.0, 0.7, 0.7], [20_000.0, 2.0, 1.0]], |a: [f64; 3], out, detail| c_call!(rm_htconv_zukauskas_cylinder_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail), |a: [f64; 3], out, detail| c_call!(rm_htconv_zukauskas_cylinder_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail));
        compare!(15, rm_htconv_whitaker_sphere_nusselt, rm_htconv_whitaker_sphere_nusselt_f32, [[10_000.0, 0.7, 1.0], [20_000.0, 2.0, 1.5]], |a: [f64; 3], out, detail| c_call!(rm_htconv_whitaker_sphere_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail), |a: [f64; 3], out, detail| c_call!(rm_htconv_whitaker_sphere_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail));
        compare!(16, rm_htconv_churchill_chu_vertical_plate_nusselt, rm_htconv_churchill_chu_vertical_plate_nusselt_f32, [[10_000.0, 0.7], [20_000.0, 2.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_churchill_chu_vertical_plate_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_churchill_chu_vertical_plate_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(17, rm_htconv_churchill_chu_vertical_plate_laminar_nusselt, rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32, [[10_000.0, 0.7], [20_000.0, 2.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_churchill_chu_vertical_plate_laminar_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(18, rm_htconv_churchill_chu_horizontal_cylinder_nusselt, rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32, [[10_000.0, 0.7], [20_000.0, 2.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_churchill_chu_horizontal_cylinder_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(19, rm_htconv_churchill_sphere_natural_nusselt, rm_htconv_churchill_sphere_natural_nusselt_f32, [[10_000.0, 0.7], [20_000.0, 2.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_churchill_sphere_natural_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_churchill_sphere_natural_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(20, rm_htconv_horizontal_plate_upper_hot_nusselt, rm_htconv_horizontal_plate_upper_hot_nusselt_f32, [[10_000.0], [20_000.0]], |a: [f64; 1], out, detail| c_call!(rm_htconv_horizontal_plate_upper_hot_nusselt, <f64 as Argument>::get(a[0]).unwrap(), out, detail), |a: [f64; 1], out, detail| c_call!(rm_htconv_horizontal_plate_upper_hot_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), out, detail));
        compare!(21, rm_htconv_horizontal_plate_lower_hot_nusselt, rm_htconv_horizontal_plate_lower_hot_nusselt_f32, [[10_000.0], [20_000.0]], |a: [f64; 1], out, detail| c_call!(rm_htconv_horizontal_plate_lower_hot_nusselt, <f64 as Argument>::get(a[0]).unwrap(), out, detail), |a: [f64; 1], out, detail| c_call!(rm_htconv_horizontal_plate_lower_hot_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), out, detail));
        compare!(22, rm_htconv_hollands_horizontal_enclosure_nusselt, rm_htconv_hollands_horizontal_enclosure_nusselt_f32, [[10_000.0], [20_000.0]], |a: [f64; 1], out, detail| c_call!(rm_htconv_hollands_horizontal_enclosure_nusselt, <f64 as Argument>::get(a[0]).unwrap(), out, detail), |a: [f64; 1], out, detail| c_call!(rm_htconv_hollands_horizontal_enclosure_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), out, detail));
        compare!(23, rm_htconv_globe_dropkin_horizontal_enclosure_nusselt, rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32, [[10_000.0, 0.7], [20_000.0, 2.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_globe_dropkin_horizontal_enclosure_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(24, rm_htconv_catton_vertical_enclosure_nusselt, rm_htconv_catton_vertical_enclosure_nusselt_f32, [[10_000.0, 0.7, 10.0], [20_000.0, 2.0, 12.0]], |a: [f64; 3], out, detail| c_call!(rm_htconv_catton_vertical_enclosure_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail), |a: [f64; 3], out, detail| c_call!(rm_htconv_catton_vertical_enclosure_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail));
        compare!(25, rm_htconv_macgregor_emery_vertical_enclosure_nusselt, rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32, [[10_000.0, 0.7, 10.0], [20_000.0, 2.0, 12.0]], |a: [f64; 3], out, detail| c_call!(rm_htconv_macgregor_emery_vertical_enclosure_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail), |a: [f64; 3], out, detail| c_call!(rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail));
        compare!(26, rm_htconv_concentric_cylinders_conductivity_ratio, rm_htconv_concentric_cylinders_conductivity_ratio_f32, [[10_000.0, 0.7, 2.0], [20_000.0, 2.0, 3.0]], |a: [f64; 3], out, detail| c_call!(rm_htconv_concentric_cylinders_conductivity_ratio, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail), |a: [f64; 3], out, detail| c_call!(rm_htconv_concentric_cylinders_conductivity_ratio_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail));
        compare!(27, rm_htconv_concentric_spheres_conductivity_ratio, rm_htconv_concentric_spheres_conductivity_ratio_f32, [[10_000.0, 0.7, 2.0], [20_000.0, 2.0, 3.0]], |a: [f64; 3], out, detail| c_call!(rm_htconv_concentric_spheres_conductivity_ratio, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail), |a: [f64; 3], out, detail| c_call!(rm_htconv_concentric_spheres_conductivity_ratio_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail));
        compare!(28, rm_htconv_zukauskas_tube_bank_nusselt, rm_htconv_zukauskas_tube_bank_nusselt_f32, [[0.0, 10_000.0, 0.7, 0.7, 1.0], [1.0, 20_000.0, 2.0, 1.0, 1.5]], |a: [f64; 5], out, detail| c_call!(rm_htconv_zukauskas_tube_bank_nusselt, <i32 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), <f64 as Argument>::get(a[3]).unwrap(), <f64 as Argument>::get(a[4]).unwrap(), out, detail), |a: [f64; 5], out, detail| c_call!(rm_htconv_zukauskas_tube_bank_nusselt_f32, <i32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), <f32 as Argument>::get(a[3]).unwrap(), <f32 as Argument>::get(a[4]).unwrap(), out, detail));
        compare!(29, rm_htconv_zukauskas_row_correction, rm_htconv_zukauskas_row_correction_f32, [[0.0, 5.0], [1.0, 20.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_zukauskas_row_correction, <i32 as Argument>::get(a[0]).unwrap(), <u32 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_zukauskas_row_correction_f32, <i32 as Argument>::get(a[0]).unwrap(), <u32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(30, rm_htconv_tube_bank_max_velocity_ratio, rm_htconv_tube_bank_max_velocity_ratio_f32, [[0.0, 2.0, 2.0], [1.0, 3.0, 3.0]], |a: [f64; 3], out, detail| c_call!(rm_htconv_tube_bank_max_velocity_ratio, <i32 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail), |a: [f64; 3], out, detail| c_call!(rm_htconv_tube_bank_max_velocity_ratio_f32, <i32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail));
        compare!(31, rm_htconv_fand_cylinder_nusselt, rm_htconv_fand_cylinder_nusselt_f32, [[10_000.0, 0.7], [20_000.0, 2.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_fand_cylinder_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_fand_cylinder_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(32, rm_htconv_perkins_leppert_cylinder_nusselt, rm_htconv_perkins_leppert_cylinder_nusselt_f32, [[10_000.0, 0.7, 1.0], [20_000.0, 2.0, 1.5]], |a: [f64; 3], out, detail| c_call!(rm_htconv_perkins_leppert_cylinder_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail), |a: [f64; 3], out, detail| c_call!(rm_htconv_perkins_leppert_cylinder_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail));
        compare!(33, rm_htconv_sanitjai_goldstein_cylinder_nusselt, rm_htconv_sanitjai_goldstein_cylinder_nusselt_f32, [[10_000.0, 0.7], [20_000.0, 2.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_sanitjai_goldstein_cylinder_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_sanitjai_goldstein_cylinder_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(34, rm_htconv_flat_plate_laminar_heat_flux_local_nusselt, rm_htconv_flat_plate_laminar_heat_flux_local_nusselt_f32, [[10_000.0, 0.7], [20_000.0, 2.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_flat_plate_laminar_heat_flux_local_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_flat_plate_laminar_heat_flux_local_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(35, rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt, rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt_f32, [[10_000.0, 0.7], [20_000.0, 2.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(36, rm_htconv_churchill_ozoe_heat_flux_local_nusselt, rm_htconv_churchill_ozoe_heat_flux_local_nusselt_f32, [[10_000.0, 0.7], [20_000.0, 2.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_churchill_ozoe_heat_flux_local_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_churchill_ozoe_heat_flux_local_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(37, rm_htconv_unheated_start_laminar_factor, rm_htconv_unheated_start_laminar_factor_f32, [[0.0], [0.5]], |a: [f64; 1], out, detail| c_call!(rm_htconv_unheated_start_laminar_factor, <f64 as Argument>::get(a[0]).unwrap(), out, detail), |a: [f64; 1], out, detail| c_call!(rm_htconv_unheated_start_laminar_factor_f32, <f32 as Argument>::get(a[0]).unwrap(), out, detail));
        compare!(38, rm_htconv_unheated_start_turbulent_factor, rm_htconv_unheated_start_turbulent_factor_f32, [[0.0], [0.5]], |a: [f64; 1], out, detail| c_call!(rm_htconv_unheated_start_turbulent_factor, <f64 as Argument>::get(a[0]).unwrap(), out, detail), |a: [f64; 1], out, detail| c_call!(rm_htconv_unheated_start_turbulent_factor_f32, <f32 as Argument>::get(a[0]).unwrap(), out, detail));
        compare!(39, rm_htconv_seban_shimazaki_nusselt, rm_htconv_seban_shimazaki_nusselt_f32, [[0.0], [1000.0]], |a: [f64; 1], out, detail| c_call!(rm_htconv_seban_shimazaki_nusselt, <f64 as Argument>::get(a[0]).unwrap(), out, detail), |a: [f64; 1], out, detail| c_call!(rm_htconv_seban_shimazaki_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), out, detail));
        compare!(40, rm_htconv_skupinski_nusselt, rm_htconv_skupinski_nusselt_f32, [[0.0], [1000.0]], |a: [f64; 1], out, detail| c_call!(rm_htconv_skupinski_nusselt, <f64 as Argument>::get(a[0]).unwrap(), out, detail), |a: [f64; 1], out, detail| c_call!(rm_htconv_skupinski_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), out, detail));
        compare!(41, rm_htconv_lyon_nusselt, rm_htconv_lyon_nusselt_f32, [[100.0], [10_000.0]], |a: [f64; 1], out, detail| c_call!(rm_htconv_lyon_nusselt, <f64 as Argument>::get(a[0]).unwrap(), out, detail), |a: [f64; 1], out, detail| c_call!(rm_htconv_lyon_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), out, detail));
        compare!(42, rm_htconv_vdi_laminar_mean_nusselt_t, rm_htconv_vdi_laminar_mean_nusselt_t_f32, [[1000.0, 7.0, 0.0], [2000.0, 1.0, 0.1]], |a: [f64; 3], out, detail| c_call!(rm_htconv_vdi_laminar_mean_nusselt_t, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail), |a: [f64; 3], out, detail| c_call!(rm_htconv_vdi_laminar_mean_nusselt_t_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail));
        compare!(43, rm_htconv_shah_entry_mean_nusselt_t, rm_htconv_shah_entry_mean_nusselt_t_f32, [[1000.0, 7.0, 0.0], [2000.0, 1.0, 0.1]], |a: [f64; 3], out, detail| c_call!(rm_htconv_shah_entry_mean_nusselt_t, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail), |a: [f64; 3], out, detail| c_call!(rm_htconv_shah_entry_mean_nusselt_t_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail));
        compare!(44, rm_htconv_shah_london_rectangular_nusselt_t, rm_htconv_shah_london_rectangular_nusselt_t_f32, [[0.0], [1.0]], |a: [f64; 1], out, detail| c_call!(rm_htconv_shah_london_rectangular_nusselt_t, <f64 as Argument>::get(a[0]).unwrap(), out, detail), |a: [f64; 1], out, detail| c_call!(rm_htconv_shah_london_rectangular_nusselt_t_f32, <f32 as Argument>::get(a[0]).unwrap(), out, detail));
        compare!(45, rm_htconv_shah_london_rectangular_nusselt_h1, rm_htconv_shah_london_rectangular_nusselt_h1_f32, [[0.0], [1.0]], |a: [f64; 1], out, detail| c_call!(rm_htconv_shah_london_rectangular_nusselt_h1, <f64 as Argument>::get(a[0]).unwrap(), out, detail), |a: [f64; 1], out, detail| c_call!(rm_htconv_shah_london_rectangular_nusselt_h1_f32, <f32 as Argument>::get(a[0]).unwrap(), out, detail));
        compare!(46, rm_htconv_rectangular_hydraulic_diameter, rm_htconv_rectangular_hydraulic_diameter_f32, [[2.0, 2.0], [1.0, 3.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_rectangular_hydraulic_diameter, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_rectangular_hydraulic_diameter_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(47, rm_htconv_haaland_friction_factor, rm_htconv_haaland_friction_factor_f32, [[100_000.0, 0.0], [200_000.0, 0.01]], |a: [f64; 2], out, detail| c_call!(rm_htconv_haaland_friction_factor, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_haaland_friction_factor_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(48, rm_htconv_swamee_jain_friction_factor, rm_htconv_swamee_jain_friction_factor_f32, [[100_000.0, 1e-06], [200_000.0, 0.01]], |a: [f64; 2], out, detail| c_call!(rm_htconv_swamee_jain_friction_factor, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_swamee_jain_friction_factor_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(49, rm_htconv_colebrook_friction_factor, rm_htconv_colebrook_friction_factor_f32, [[100_000.0, 0.0], [200_000.0, 0.01]], |a: [f64; 2], out, detail| c_call!(rm_htconv_colebrook_friction_factor, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_colebrook_friction_factor_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(50, rm_htconv_mixed_convection_nusselt, rm_htconv_mixed_convection_nusselt_f32, [[10.0, 5.0, 3.0, 1.0], [10.0, 5.0, 4.0, 0.0]], |a: [f64; 4], out, detail| c_call!(rm_htconv_mixed_convection_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), <i32 as Argument>::get(a[3]).unwrap(), out, detail), |a: [f64; 4], out, detail| c_call!(rm_htconv_mixed_convection_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), <i32 as Argument>::get(a[3]).unwrap(), out, detail));
        compare!(51, rm_htconv_richardson_number, rm_htconv_richardson_number_f32, [[1_000_000.0, 1000.0], [2_000_000.0, 1000.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_richardson_number, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_richardson_number_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
        compare!(52, rm_htconv_popiel_churchill_vertical_cylinder_nusselt, rm_htconv_popiel_churchill_vertical_cylinder_nusselt_f32, [[1_000_000.0, 0.7, 10.0], [10_000_000.0, 7.0, 2.0]], |a: [f64; 3], out, detail| c_call!(rm_htconv_popiel_churchill_vertical_cylinder_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail), |a: [f64; 3], out, detail| c_call!(rm_htconv_popiel_churchill_vertical_cylinder_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail));
        compare!(53, rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt, rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt_f32, [[1_000_000.0, 0.7], [10_000_000.0, 7.0]], |a: [f64; 2], out, detail| c_call!(rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt, <f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail), |a: [f64; 2], out, detail| c_call!(rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt_f32, <f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail));
    #[test]
    fn errors_and_state() {
        args_ptr(2);
        STATE.with_borrow_mut(|s| s.args = vec![-1.0, 0.7]);
        assert_eq!(run(4, false), 257);
        let mut expected = zero_detail();
        let mut out = capi::RmHtconvEstimate { value: 0.0, out_of_range: 0 };
        // SAFETY: independent, aligned local outputs are valid for writes.
        unsafe { capi::rm_htconv_colburn_nusselt(-1.0, 0.7, &raw mut out, &raw mut expected); }
        STATE.with_borrow(|s| { assert_eq!(s.results, Vec::<f64>::new()); assert_eq!(s.detail, expected); assert_eq!(text(&s.detail.field), "re"); });
        for single in [false, true] {
            for (function, args, code, field) in [
                (0, vec![1e4, 0.7, 2.0], 769, "heat_flow"),
                (28, vec![2.0, 1e4, 0.7, 0.7, 1.0], 257, "layout"),
                (31, vec![], 100, ""), (4, vec![1.0], 100, ""),
                (28, vec![0.5, 1e4, 0.7, 0.7, 1.0], 100, ""),
                (29, vec![0.0, -1.0], 100, ""),
                (29, vec![0.0, 4_294_967_296.0], 100, ""),
                (0, vec![1e4, 0.7, 2_147_483_648.0], 100, ""),
                (29, vec![f64::NAN, 1.0], 100, ""),
                (29, vec![0.0, f64::INFINITY], 100, ""),
            ] {
                STATE.with_borrow_mut(|s| s.args = args);
                assert_eq!(run(function, single), code);
                STATE.with_borrow(|s| { assert_eq!(s.results, Vec::<f64>::new()); assert_eq!(s.detail.code, code); assert_eq!(text(&s.detail.field), field); assert_ne!(text(&s.detail.reason), ""); });
            }
            STATE.with_borrow_mut(|s| s.args = vec![1e4, 0.7]);
            assert_eq!(run(4, single), 0);
            STATE.with_borrow(|s| { assert_eq!(s.results.len(), 2); assert_eq!(s.detail, zero_detail()); });
        }
    }
    #[test]
    fn names_and_metadata() {
        let source = include_str!("../../capi/src/lib.rs");
        let exports: Vec<_> = source.lines().filter(|l| l.starts_with("export! {")).collect();
        // The C ABI may append exports beyond the stable WebAssembly function table.
        assert!(exports.len() >= FUNCTION_NAMES.len());
        for (line, name) in exports.iter().zip(FUNCTION_NAMES) {
            assert!(line.contains(&format!(", rm_htconv_{},", name.to_str().unwrap())));
        }
        // SAFETY: kind_name returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(kind_name(100)) }, c"bad_call");
        assert_eq!(range_name(1), Some(c"re"));
        // SAFETY: the C API returns a static NUL-terminated version string.
        assert_eq!(unsafe { CStr::from_ptr(capi::rm_htconv_version()) }.to_str().unwrap(), ricemath_ht_conv::VERSION);
        assert_eq!(rm_htconv_wasm_function_count(), 71);
        assert_eq!(rm_htconv_wasm_function_name(71), 0);
        assert_eq!(rm_htconv_wasm_range_name(10), 0);
    }
}
