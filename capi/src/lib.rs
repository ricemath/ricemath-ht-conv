//! Stateless C interface of `ricemath-ht-conv`: no error record, no `thread_local`, no allocation.
//!
//! Each function returns an `int32_t` code and writes the estimate (value and range code of the
//! first input outside the validity range) through `out`. Code 0 is success; any other code is
//! `kind + 256 * (k + 1)`, `k` the 0-based position of the failing argument (no shift when no
//! argument is named). Output rule: `*out` is written once on success, never on an error.
#![cfg_attr(not(feature = "std"), no_std)]

// Hosted C artifacts need the platform panic runtime even with the std feature disabled.
// Bare-metal artifacts use the handler below; the core remains built without std.
#[cfg(all(not(feature = "std"), not(target_os = "none")))]
extern crate std;

use core::ffi::{CStr, c_char};

pub mod uncertain;
pub mod uncertain_calls;

use ricemath_ht_conv::{Error, Estimate, Float, HeatFlow, TubeLayout};

// The core functions return errors and do not panic; a static library is the last Rust artifact
// of a firmware image, so it must hold the handler.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_HTCONV_OK: i32 = 0;
/// An input is invalid (`Error::InvalidInput`).
pub const RM_HTCONV_INVALID_INPUT: i32 = 1;
/// The inputs are valid but there is no value (`Error::NoValue`).
pub const RM_HTCONV_NO_VALUE: i32 = 2;
/// An input is out of range (`Error::OutOfRange`); the functions report the range in the
/// estimate, so this kind appears only if a later core version returns it.
pub const RM_HTCONV_OUT_OF_RANGE: i32 = 3;
/// A pointer argument is null.
pub const RM_HTCONV_NULL_POINTER: i32 = 4;
/// The core function panicked.
pub const RM_HTCONV_PANIC: i32 = 5;
/// An error variant that this version does not know.
pub const RM_HTCONV_UNKNOWN_ERROR: i32 = 6;
/// Heat flow code: the wall heats the fluid.
pub const RM_HTCONV_HEAT_FLOW_TO_FLUID: i32 = 0;
/// Heat flow code: the wall cools the fluid.
pub const RM_HTCONV_HEAT_FLOW_FROM_FLUID: i32 = 1;
/// Tube layout code: in-line tubes.
pub const RM_HTCONV_TUBE_LAYOUT_ALIGNED: i32 = 0;
/// Tube layout code: staggered tubes.
pub const RM_HTCONV_TUBE_LAYOUT_STAGGERED: i32 = 1;
/// Range code: no input outside the validity range.
pub const RM_HTCONV_RANGE_IN: i32 = 0;
/// Range code: the Reynolds number `re`.
pub const RM_HTCONV_RANGE_RE: i32 = 1;
/// Range code: the Prandtl number `pr`.
pub const RM_HTCONV_RANGE_PR: i32 = 2;
/// Range code: the Rayleigh number `ra`.
pub const RM_HTCONV_RANGE_RA: i32 = 3;
/// Range code: the critical Reynolds number `re_c`.
pub const RM_HTCONV_RANGE_RE_C: i32 = 4;
/// Range code: `viscosity_ratio`.
pub const RM_HTCONV_RANGE_VISCOSITY_RATIO: i32 = 5;
/// Range code: `h_over_l`.
pub const RM_HTCONV_RANGE_H_OVER_L: i32 = 6;
/// Range code: `st_over_sl`.
pub const RM_HTCONV_RANGE_ST_OVER_SL: i32 = 7;
/// Range code: the Peclet number `re pr` (name `pe`).
pub const RM_HTCONV_RANGE_PE: i32 = 8;
/// Range code: the Graetz number (name `gz`).
pub const RM_HTCONV_RANGE_GZ: i32 = 9;
/// Range code: a name that this table does not know.
pub const RM_HTCONV_RANGE_OTHER: i32 = 255;
/// The estimate as the C caller sees it.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmHtconvEstimate<T> {
    /// The value of the correlation.
    pub value: T,
    /// The range code of `Estimate::out_of_range`; 0 when it is `None`.
    pub out_of_range: i32,
}

/// The `expected` member is valid.
pub const RM_HTCONV_DETAIL_EXPECTED: u32 = 1;
/// The `found` member is valid.
pub const RM_HTCONV_DETAIL_FOUND: u32 = 2;
/// The `index` member is valid.
pub const RM_HTCONV_DETAIL_INDEX: u32 = 4;
/// The `expected_value` member is valid.
pub const RM_HTCONV_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The `found_value` member is valid.
pub const RM_HTCONV_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned error details shared by the f64 and f32 interfaces.
/// Numeric members are zero unless their bit in `set` is set; this version sets no bits.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmHtconvErrorDetail {
    /// The same status code returned by the function.
    pub code: i32,
    /// Bits identifying valid numeric members.
    pub set: u32,
    /// Expected integer, when its bit is set.
    pub expected: u64,
    /// Observed integer, when its bit is set.
    pub found: u64,
    /// Failing index, when its bit is set.
    pub index: u64,
    /// Expected real value, when its bit is set.
    pub expected_value: f64,
    /// Observed real value, when its bit is set.
    pub found_value: f64,
    /// Core input name as zero-terminated UTF-8, at most 31 bytes.
    pub field: [c_char; 32],
    /// Core reason as zero-terminated UTF-8, at most 127 bytes.
    pub reason: [c_char; 128],
}

impl RmHtconvErrorDetail {
    const ZERO: Self = Self {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
}

/// Compact error used until the final write to the caller's detail struct.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

/// Converts a core error to a compact fault, preserving the C argument position.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        Error::OutOfRange { name } => (*name, ""),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

impl Fault {
    /// Builds zero-padded UTF-8 details without allocating or storing state.
    #[must_use]
    pub fn detail(&self) -> RmHtconvErrorDetail {
        let mut d = RmHtconvErrorDetail::ZERO;
        d.code = self.code;
        copy_text(self.field, &mut d.field);
        copy_text(self.reason, &mut d.reason);
        d
    }
}

fn copy_text(text: &str, dest: &mut [c_char]) {
    let mut len = text.len().min(dest.len().saturating_sub(1));
    while !text.is_char_boundary(len) {
        len -= 1;
    }
    for (d, b) in dest.iter_mut().zip(text.bytes().take(len)) {
        *d = c_char::from_ne_bytes([b]);
    }
}

/// Writes the caller-owned detail after the guarded call has finished.
fn finish(result: Result<(), Fault>, detail: *mut RmHtconvErrorDetail) -> i32 {
    let (code, d) = match result {
        Ok(()) => (RM_HTCONV_OK, RmHtconvErrorDetail::ZERO),
        Err(fault) => (fault.code, fault.detail()),
    };
    if !detail.is_null() {
        // SAFETY: the caller guarantees alignment, validity and no overlapping argument.
        unsafe { detail.write(d) };
    }
    code
}

/// The range code of an input name (`None` gives 0, an unknown name gives 255).
#[must_use]
#[rustfmt::skip]
pub fn range_code(name: Option<&str>) -> i32 {
    const NAMES: [&str; 9] = [
        "re",
        "pr",
        "ra",
        "re_c",
        "viscosity_ratio",
        "h_over_l",
        "st_over_sl",
        "pe",
        "gz",
    ];
    name.map_or(RM_HTCONV_RANGE_IN, |n| {
        NAMES
            .iter()
            .position(|x| *x == n)
            .and_then(|k| i32::try_from(k + 1).ok())
            .unwrap_or(RM_HTCONV_RANGE_OTHER)
    })
}

/// Converts a core estimate to the C struct.
#[must_use]
#[rustfmt::skip]
pub fn estimate_of<T: Float>(e: &Estimate<T>) -> RmHtconvEstimate<T> {
    RmHtconvEstimate { value: e.value, out_of_range: range_code(e.out_of_range) }
}

/// Converts a heat flow code; any other code is `InvalidInput` named `heat_flow`.
///
/// # Errors
///
/// `Error::InvalidInput` when `code` is not 0 or 1.
#[rustfmt::skip]
pub fn heat_flow(code: i32) -> Result<HeatFlow, Error> {
    match code {
        RM_HTCONV_HEAT_FLOW_TO_FLUID => Ok(HeatFlow::ToFluid),
        RM_HTCONV_HEAT_FLOW_FROM_FLUID => Ok(HeatFlow::FromFluid),
        _ => Err(Error::InvalidInput { name: "heat_flow", reason: "must be 0 (to fluid) or 1 (from fluid)" }),
    }
}

/// Converts the `assisting` flag of mixed convection: 0 opposing, 1 assisting.
///
/// # Errors
///
/// `Error::InvalidInput` when `code` is not 0 or 1.
#[rustfmt::skip]
pub fn assisting_flag(code: i32) -> Result<bool, Error> {
    match code {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(Error::InvalidInput { name: "assisting", reason: "must be 0 (opposing) or 1 (assisting)" }),
    }
}

/// Converts a tube layout code; any other code is `InvalidInput` named `layout`.
///
/// # Errors
///
/// `Error::InvalidInput` when `code` is not 0 or 1.
#[rustfmt::skip]
pub fn tube_layout(code: i32) -> Result<TubeLayout, Error> {
    match code {
        RM_HTCONV_TUBE_LAYOUT_ALIGNED => Ok(TubeLayout::Aligned),
        RM_HTCONV_TUBE_LAYOUT_STAGGERED => Ok(TubeLayout::Staggered),
        _ => Err(Error::InvalidInput { name: "layout", reason: "must be 0 (aligned) or 1 (staggered)" }),
    }
}

/// The code of an error: `kind + 256 * (k + 1)`, `k` the position of the error's input name in
/// `inputs`, or `kind` alone when the error has no name or the name is not in `inputs`.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    let (kind, name) = match e {
        Error::InvalidInput { name, .. } => (RM_HTCONV_INVALID_INPUT, Some(*name)),
        Error::NoValue { .. } => (RM_HTCONV_NO_VALUE, None),
        Error::OutOfRange { name } => (RM_HTCONV_OUT_OF_RANGE, Some(*name)),
        _ => (RM_HTCONV_UNKNOWN_ERROR, None),
    };
    with_position(kind, name, inputs)
}

#[rustfmt::skip]
fn with_position(kind: i32, name: Option<&str>, inputs: &[&str]) -> i32 {
    let pos = name.and_then(|n| inputs.iter().position(|i| *i == n));
    pos.and_then(|k| i32::try_from(k + 1).ok()).and_then(|k| k.checked_mul(256)).map_or(kind, |shift| kind + shift)
}

/// Runs one export: null check, core call (guarded against panics with `std`), one write.
fn run<T: Float, F>(out: *mut RmHtconvEstimate<T>, names: &[&str], f: F) -> Result<(), Fault>
where
    F: FnOnce() -> Result<Estimate<T>, Error>,
{
    if out.is_null() {
        return Err(Fault {
            code: with_position(RM_HTCONV_NULL_POINTER, Some("out"), names),
            field: "out",
            reason: "the pointer is null",
        });
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return Err(Fault {
            code: RM_HTCONV_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(est) => {
            // SAFETY: `out` is not null, and the caller guarantees it is valid for one write.
            unsafe { out.write(estimate_of(&est)) };
            Ok(())
        }
        Err(e) => Err(fault_of(&e, names)),
    }
}

macro_rules! emit {
    ($doc:expr, $name:ident, $t:ty, [$($a:ident : $at:ty),*], $body:expr) => {
        #[doc = $doc]
        ///
        /// Returns a code (0 on success) and writes the estimate through `out` on success only.
        ///
        /// # Safety
        ///
        /// `out` must be null or valid for the write of one estimate.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does
        /// not overlap another argument. Overlap is not checked. Each call in progress
        /// uses its own struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($a: $at,)* out: *mut RmHtconvEstimate<$t>, detail: *mut RmHtconvErrorDetail) -> i32 {
            finish(run(out, &[$(stringify!($a),)* "out"], || $body), detail)
        }
    };
}

macro_rules! export {
    (floats, $doc:expr, $n64:ident, $n32:ident, $core:path, $($a:ident),+) => {
        emit!($doc, $n64, f64, [$($a: f64),+], $core($($a),+));
        emit!($doc, $n32, f32, [$($a: f32),+], $core($($a),+));
    };
    (flow, $doc:expr, $n64:ident, $n32:ident, $core:path, $re:ident, $pr:ident, $h:ident) => {
        emit!($doc, $n64, f64, [$re: f64, $pr: f64, $h: i32], {
            let flow = heat_flow($h)?;
            $core($re, $pr, flow)
        });
        emit!($doc, $n32, f32, [$re: f32, $pr: f32, $h: i32], {
            let flow = heat_flow($h)?;
            $core($re, $pr, flow)
        });
    };
    (assist, $doc:expr, $n64:ident, $n32:ident, $core:path, $x:ident, $y:ident, $e:ident, $s:ident) => {
        emit!($doc, $n64, f64, [$x: f64, $y: f64, $e: f64, $s: i32], {
            let flag = assisting_flag($s)?;
            $core($x, $y, $e, flag)
        });
        emit!($doc, $n32, f32, [$x: f32, $y: f32, $e: f32, $s: i32], {
            let flag = assisting_flag($s)?;
            $core($x, $y, $e, flag)
        });
    };
    (layout, $doc:expr, $n64:ident, $n32:ident, $core:ident, $layout:ident, $($a:ident : $kind:ident),+) => {
        emit!($doc, $n64, f64, [$layout: i32, $($a: export!(@type f64, $kind)),+], {
            let layout = tube_layout($layout)?;
            ricemath_ht_conv::tube_bank::$core::<f64>(layout, $($a),+)
        });
        emit!($doc, $n32, f32, [$layout: i32, $($a: export!(@type f32, $kind)),+], {
            let layout = tube_layout($layout)?;
            ricemath_ht_conv::tube_bank::$core::<f32>(layout, $($a),+)
        });
    };
    (@type $t:ty, float) => { $t };
    (@type $t:ty, rows) => { u32 };

}

/// The error kind of a code (`code & 255`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_htconv_error_kind(code: i32) -> i32 {
    code & 255
}

/// The name of the error kind of a code, as a static C string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_htconv_error_kind_name(code: i32) -> *const c_char {
    let s: &'static CStr = match code & 255 {
        RM_HTCONV_OK => c"ok",
        RM_HTCONV_INVALID_INPUT => c"invalid_input",
        RM_HTCONV_NO_VALUE => c"no_value",
        RM_HTCONV_OUT_OF_RANGE => c"out_of_range",
        RM_HTCONV_NULL_POINTER => c"null_pointer",
        RM_HTCONV_PANIC => c"panic",
        RM_HTCONV_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    };
    s.as_ptr()
}

const VERSION_LEN: usize = ricemath_ht_conv::VERSION.len() + 1;

static VERSION_C: [u8; VERSION_LEN] = {
    let mut buf = [0_u8; VERSION_LEN];
    let mut rest: &mut [u8] = &mut buf;
    let mut src = ricemath_ht_conv::VERSION.as_bytes();
    while let (Some((d, d_rest)), Some((s, s_rest))) = (rest.split_first_mut(), src.split_first()) {
        *d = *s;
        rest = d_rest;
        src = s_rest;
    }
    buf
};

/// The version of the core crate as a static, zero-terminated C string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_htconv_version() -> *const c_char {
    VERSION_C.as_ptr().cast()
}

export! { flow, "Dittus-Boelter Nusselt number; `heat_flow` is 0 (to fluid) or 1 (from fluid).", rm_htconv_dittus_boelter_nusselt, rm_htconv_dittus_boelter_nusselt_f32, ricemath_ht_conv::internal_turbulent::dittus_boelter_nusselt, re, pr, heat_flow }
export! { floats, "Gnielinski Nusselt number for a Darcy friction factor `fd`.", rm_htconv_gnielinski_nusselt, rm_htconv_gnielinski_nusselt_f32, ricemath_ht_conv::internal_turbulent::gnielinski_nusselt, re, pr, fd }
export! { floats, "Petukhov friction factor of smooth tubes.", rm_htconv_petukhov_friction_factor, rm_htconv_petukhov_friction_factor_f32, ricemath_ht_conv::internal_turbulent::petukhov_friction_factor, re }
export! { floats, "Sieder-Tate Nusselt number for turbulent flow.", rm_htconv_sieder_tate_turbulent_nusselt, rm_htconv_sieder_tate_turbulent_nusselt_f32, ricemath_ht_conv::internal_classic::sieder_tate_turbulent_nusselt, re, pr, viscosity_ratio }
export! { floats, "Colburn Nusselt number.", rm_htconv_colburn_nusselt, rm_htconv_colburn_nusselt_f32, ricemath_ht_conv::internal_classic::colburn_nusselt, re, pr }
export! { floats, "Petukhov Nusselt number for a Darcy friction factor `fd`.", rm_htconv_petukhov_nusselt, rm_htconv_petukhov_nusselt_f32, ricemath_ht_conv::internal_classic::petukhov_nusselt, re, pr, fd }
export! { floats, "Hausen Nusselt number for laminar thermal entry flow.", rm_htconv_hausen_nusselt, rm_htconv_hausen_nusselt_f32, ricemath_ht_conv::internal_laminar::hausen_nusselt, re, pr, d_over_l }
export! { floats, "Sieder-Tate Nusselt number for laminar thermal entry flow.", rm_htconv_sieder_tate_laminar_nusselt, rm_htconv_sieder_tate_laminar_nusselt_f32, ricemath_ht_conv::internal_laminar::sieder_tate_laminar_nusselt, re, pr, d_over_l, viscosity_ratio }

/// Builds the saturated fluid of the boiling and film functions from seven flat properties.
#[rustfmt::skip]
fn saturation<T: Float>(rl: T, rv: T, ml: T, kl: T, cpl: T, hfg: T, st: T) -> ricemath_ht_conv::phase_change::Saturation<T> {
    ricemath_ht_conv::phase_change::Saturation { liquid_density: rl, vapour_density: rv, liquid_viscosity: ml, liquid_conductivity: kl, liquid_heat_capacity: cpl, latent_heat: hfg, surface_tension: st }
}

/// Flat forms of the `phase_change` functions that take a `Saturation`.
mod flat {
    use super::{Error, Estimate, Float, saturation};
    use ricemath_ht_conv::phase_change as pc;
    macro_rules! flat {
        ($name:ident, $core:ident, [$($x:ident),*]) => {
            #[rustfmt::skip]
            #[expect(clippy::too_many_arguments, reason = "flat C form: seven fluid properties, gravity and the case inputs; stays because the export! macro passes the flat C arguments one by one, and an extern \"C\" form fails improper_ctypes on Result")]
            pub(crate) fn $name<T: Float>(rl: T, rv: T, ml: T, kl: T, cpl: T, hfg: T, st: T, g: T, $($x: T),*) -> Result<Estimate<T>, Error> {
                pc::$core(&saturation(rl, rv, ml, kl, cpl, hfg, st), g, $($x),*)
            }
        };
    }
    flat!(rohsenow_heat_flux, rohsenow_heat_flux, [csf, n, delta_t]);
    flat!(
        rohsenow_excess_temperature,
        rohsenow_excess_temperature,
        [csf, n, heat_flux]
    );
    flat!(
        zuber_critical_heat_flux,
        zuber_critical_heat_flux,
        [constant]
    );
    flat!(nusselt_film_thickness, nusselt_film_thickness, [x, delta_t]);
    flat!(
        nusselt_film_local_coefficient,
        nusselt_film_local_coefficient,
        [x, delta_t]
    );
    flat!(
        nusselt_film_condensation_plate,
        nusselt_film_condensation_plate,
        [length, delta_t]
    );
}

/// The Zuber constant of a large flat plate, `f64`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_htconv_zuber_large_plate_constant() -> f64 {
    ricemath_ht_conv::phase_change::zuber_large_plate_constant::<f64>()
}

/// The Zuber constant of a large flat plate, `f32`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_htconv_zuber_large_plate_constant_f32() -> f32 {
    ricemath_ht_conv::phase_change::zuber_large_plate_constant::<f32>()
}

export! { floats, "The laminar local Nusselt number, `Nu_x = 0.332 Re_x^(1/2) Pr^(1/3)`.", rm_htconv_flat_plate_laminar_local_nusselt, rm_htconv_flat_plate_laminar_local_nusselt_f32, ricemath_ht_conv::flat_plate::flat_plate_laminar_local_nusselt, re, pr }
export! { floats, "The laminar mean Nusselt number, `Nu_L = 0.664 Re_L^(1/2) Pr^(1/3)`.", rm_htconv_flat_plate_laminar_average_nusselt, rm_htconv_flat_plate_laminar_average_nusselt_f32, ricemath_ht_conv::flat_plate::flat_plate_laminar_average_nusselt, re, pr }
export! { floats, "The turbulent local Nusselt number, `Nu_x = 0.0296 Re_x^0.8 Pr^(1/3)`.", rm_htconv_flat_plate_turbulent_local_nusselt, rm_htconv_flat_plate_turbulent_local_nusselt_f32, ricemath_ht_conv::flat_plate::flat_plate_turbulent_local_nusselt, re, pr }
export! { floats, "The mixed mean Nusselt number, `Nu_L = (0.037 Re_L^0.8 - A) Pr^(1/3)`", rm_htconv_flat_plate_mixed_average_nusselt, rm_htconv_flat_plate_mixed_average_nusselt_f32, ricemath_ht_conv::flat_plate::flat_plate_mixed_average_nusselt, re, pr, re_c }
export! { floats, "The Churchill-Ozoe laminar local Nusselt number", rm_htconv_churchill_ozoe_flat_plate_local_nusselt, rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32, ricemath_ht_conv::flat_plate::churchill_ozoe_flat_plate_local_nusselt, re, pr }
export! { floats, "The mean Churchill-Bernstein cylinder Nusselt number", rm_htconv_churchill_bernstein_cylinder_nusselt, rm_htconv_churchill_bernstein_cylinder_nusselt_f32, ricemath_ht_conv::cylinder_sphere::churchill_bernstein_cylinder_nusselt, re, pr }
export! { floats, "The mean Zukauskas cylinder Nusselt number, `C Re^m Pr^n (Pr/Pr_wall)^(1/4)`.", rm_htconv_zukauskas_cylinder_nusselt, rm_htconv_zukauskas_cylinder_nusselt_f32, ricemath_ht_conv::cylinder_sphere::zukauskas_cylinder_nusselt, re, pr, pr_wall }
export! { floats, "The mean Whitaker sphere Nusselt number", rm_htconv_whitaker_sphere_nusselt, rm_htconv_whitaker_sphere_nusselt_f32, ricemath_ht_conv::cylinder_sphere::whitaker_sphere_nusselt, re, pr, viscosity_ratio }
export! { floats, "The mean Nusselt number of natural convection on an isothermal vertical plate", rm_htconv_churchill_chu_vertical_plate_nusselt, rm_htconv_churchill_chu_vertical_plate_nusselt_f32, ricemath_ht_conv::natural_external::churchill_chu_vertical_plate_nusselt, ra, pr }
export! { floats, "The mean Nusselt number of laminar natural convection on an isothermal vertical plate", rm_htconv_churchill_chu_vertical_plate_laminar_nusselt, rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32, ricemath_ht_conv::natural_external::churchill_chu_vertical_plate_laminar_nusselt, ra, pr }
export! { floats, "The mean Nusselt number of natural convection on an isothermal horizontal cylinder", rm_htconv_churchill_chu_horizontal_cylinder_nusselt, rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32, ricemath_ht_conv::natural_external::churchill_chu_horizontal_cylinder_nusselt, ra, pr }
export! { floats, "The mean Nusselt number of natural convection on an isothermal sphere", rm_htconv_churchill_sphere_natural_nusselt, rm_htconv_churchill_sphere_natural_nusselt_f32, ricemath_ht_conv::natural_external::churchill_sphere_natural_nusselt, ra, pr }
export! { floats, "The mean Nusselt number for a hot horizontal surface facing up (or a cold surface down).", rm_htconv_horizontal_plate_upper_hot_nusselt, rm_htconv_horizontal_plate_upper_hot_nusselt_f32, ricemath_ht_conv::horizontal_plate::horizontal_plate_upper_hot_nusselt, ra }
export! { floats, "The mean Nusselt number for a hot horizontal surface facing down (or a cold surface up).", rm_htconv_horizontal_plate_lower_hot_nusselt, rm_htconv_horizontal_plate_lower_hot_nusselt_f32, ricemath_ht_conv::horizontal_plate::horizontal_plate_lower_hot_nusselt, ra }
export! { floats, "Hollands' horizontal air-layer Nusselt number", rm_htconv_hollands_horizontal_enclosure_nusselt, rm_htconv_hollands_horizontal_enclosure_nusselt_f32, ricemath_ht_conv::enclosure::hollands_horizontal_enclosure_nusselt, ra }
export! { floats, "Globe-Dropkin's horizontal enclosure Nusselt number, `0.069 Ra^(1/3) Pr^0.074`.", rm_htconv_globe_dropkin_horizontal_enclosure_nusselt, rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32, ricemath_ht_conv::enclosure::globe_dropkin_horizontal_enclosure_nusselt, ra, pr }
export! { floats, "Catton's vertical cavity Nusselt number, with `g = (Pr/(0.2 + Pr)) Ra`:", rm_htconv_catton_vertical_enclosure_nusselt, rm_htconv_catton_vertical_enclosure_nusselt_f32, ricemath_ht_conv::enclosure::catton_vertical_enclosure_nusselt, ra, pr, h_over_l }
export! { floats, "MacGregor-Emery's vertical cavity Nusselt number, `0.42 Ra^(1/4) Pr^0.012 / (H/L)^0.3`.", rm_htconv_macgregor_emery_vertical_enclosure_nusselt, rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32, ricemath_ht_conv::enclosure::macgregor_emery_vertical_enclosure_nusselt, ra, pr, h_over_l }
export! { floats, "The effective conductivity ratio `k_eff / k` between concentric cylinders", rm_htconv_concentric_cylinders_conductivity_ratio, rm_htconv_concentric_cylinders_conductivity_ratio_f32, ricemath_ht_conv::annulus::concentric_cylinders_conductivity_ratio, ra, pr, diameter_ratio }
export! { floats, "The effective conductivity ratio `k_eff / k` between concentric spheres", rm_htconv_concentric_spheres_conductivity_ratio, rm_htconv_concentric_spheres_conductivity_ratio_f32, ricemath_ht_conv::annulus::concentric_spheres_conductivity_ratio, ra, pr, diameter_ratio }
export! { layout, "The mean Nusselt number of a tube bank in cross flow (Zukauskas).", rm_htconv_zukauskas_tube_bank_nusselt, rm_htconv_zukauskas_tube_bank_nusselt_f32, zukauskas_tube_bank_nusselt, layout, re: float, pr: float, pr_wall: float, st_over_sl: float }
export! { layout, "The Zukauskas correction for a tube bank with fewer than 20 rows; 1 from 20 rows.", rm_htconv_zukauskas_row_correction, rm_htconv_zukauskas_row_correction_f32, zukauskas_row_correction, layout, rows: rows }
export! { layout, "The largest velocity in a tube bank over the approach velocity, `V_max / V`.", rm_htconv_tube_bank_max_velocity_ratio, rm_htconv_tube_bank_max_velocity_ratio_f32, tube_bank_max_velocity_ratio, layout, st_over_d: float, sl_over_d: float }

export! { floats, "fand cylinder nusselt; Re from 0.1 to 1e5.", rm_htconv_fand_cylinder_nusselt, rm_htconv_fand_cylinder_nusselt_f32, ricemath_ht_conv::cylinder_sphere::fand_cylinder_nusselt, re, pr }
export! { floats, "perkins leppert cylinder nusselt; Re from 2e3 to 1.2e5; Pr from 1 to 7.", rm_htconv_perkins_leppert_cylinder_nusselt, rm_htconv_perkins_leppert_cylinder_nusselt_f32, ricemath_ht_conv::cylinder_sphere::perkins_leppert_cylinder_nusselt, re, pr, viscosity_ratio }
export! { floats, "sanitjai goldstein cylinder nusselt; Re from 2e3 to 9e4; Pr from 0.7 to 176.", rm_htconv_sanitjai_goldstein_cylinder_nusselt, rm_htconv_sanitjai_goldstein_cylinder_nusselt_f32, ricemath_ht_conv::cylinder_sphere::sanitjai_goldstein_cylinder_nusselt, re, pr }
export! { floats, "flat plate laminar heat flux local nusselt; Re below 5e5; Pr at least 0.6.", rm_htconv_flat_plate_laminar_heat_flux_local_nusselt, rm_htconv_flat_plate_laminar_heat_flux_local_nusselt_f32, ricemath_ht_conv::flat_plate::flat_plate_laminar_heat_flux_local_nusselt, re, pr }
export! { floats, "flat plate turbulent heat flux local nusselt; Re from 5e5 to 1e8; Pr from 0.6 to 60.", rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt, rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt_f32, ricemath_ht_conv::flat_plate::flat_plate_turbulent_heat_flux_local_nusselt, re, pr }
export! { floats, "churchill ozoe heat flux local nusselt; Re below 5e5.", rm_htconv_churchill_ozoe_heat_flux_local_nusselt, rm_htconv_churchill_ozoe_heat_flux_local_nusselt_f32, ricemath_ht_conv::flat_plate::churchill_ozoe_heat_flux_local_nusselt, re, pr }
fn unheated_start_laminar_factor_estimate<T: Float>(xi_over_x: T) -> Result<Estimate<T>, Error> {
    ricemath_ht_conv::flat_plate::unheated_start_laminar_factor(xi_over_x).map(|value| Estimate {
        value,
        out_of_range: None,
    })
}
export! { floats, "unheated start laminar factor; No range flag; returns a multiplier; 0 <= `xi_over_x` < 1.", rm_htconv_unheated_start_laminar_factor, rm_htconv_unheated_start_laminar_factor_f32, unheated_start_laminar_factor_estimate, xi_over_x }
fn unheated_start_turbulent_factor_estimate<T: Float>(xi_over_x: T) -> Result<Estimate<T>, Error> {
    ricemath_ht_conv::flat_plate::unheated_start_turbulent_factor(xi_over_x).map(|value| Estimate {
        value,
        out_of_range: None,
    })
}
export! { floats, "unheated start turbulent factor; No range flag; returns a multiplier; 0 <= `xi_over_x` < 1.", rm_htconv_unheated_start_turbulent_factor, rm_htconv_unheated_start_turbulent_factor_f32, unheated_start_turbulent_factor_estimate, xi_over_x }
export! { floats, "seban shimazaki nusselt; Pe from 100 to 1e4.", rm_htconv_seban_shimazaki_nusselt, rm_htconv_seban_shimazaki_nusselt_f32, ricemath_ht_conv::internal_classic::seban_shimazaki_nusselt, pe }
export! { floats, "skupinski nusselt; Pe from 100 to 1e4.", rm_htconv_skupinski_nusselt, rm_htconv_skupinski_nusselt_f32, ricemath_ht_conv::internal_classic::skupinski_nusselt, pe }
export! { floats, "lyon nusselt; Pe from 100 to 1e4.", rm_htconv_lyon_nusselt, rm_htconv_lyon_nusselt_f32, ricemath_ht_conv::internal_classic::lyon_nusselt, pe }
export! { floats, "VDI laminar mean Nusselt number at constant wall temperature.", rm_htconv_vdi_laminar_mean_nusselt_t, rm_htconv_vdi_laminar_mean_nusselt_t_f32, ricemath_ht_conv::internal_laminar::vdi_laminar_mean_nusselt_t, re, pr, d_over_l }
export! { floats, "Shah entry-length mean Nusselt number at constant wall temperature.", rm_htconv_shah_entry_mean_nusselt_t, rm_htconv_shah_entry_mean_nusselt_t_f32, ricemath_ht_conv::internal_laminar::shah_entry_mean_nusselt_t, re, pr, d_over_l }
export! { floats, "Shah-London rectangular duct Nusselt number at constant wall temperature.", rm_htconv_shah_london_rectangular_nusselt_t, rm_htconv_shah_london_rectangular_nusselt_t_f32, ricemath_ht_conv::internal_laminar::shah_london_rectangular_nusselt_t, aspect }
export! { floats, "Shah-London rectangular duct Nusselt number at constant heat flux.", rm_htconv_shah_london_rectangular_nusselt_h1, rm_htconv_shah_london_rectangular_nusselt_h1_f32, ricemath_ht_conv::internal_laminar::shah_london_rectangular_nusselt_h1, aspect }
fn rectangular_hydraulic_diameter_estimate<T: Float>(
    width: T,
    height: T,
) -> Result<Estimate<T>, Error> {
    ricemath_ht_conv::internal_laminar::rectangular_hydraulic_diameter(width, height).map(|value| {
        Estimate {
            value,
            out_of_range: None,
        }
    })
}
export! { floats, "Hydraulic diameter of a rectangular duct; no range flag.", rm_htconv_rectangular_hydraulic_diameter, rm_htconv_rectangular_hydraulic_diameter_f32, rectangular_hydraulic_diameter_estimate, width, height }
export! { floats, "Haaland friction factor for a rough tube.", rm_htconv_haaland_friction_factor, rm_htconv_haaland_friction_factor_f32, ricemath_ht_conv::internal_turbulent::haaland_friction_factor, re, rel_roughness }
export! { floats, "Swamee-Jain friction factor for a rough tube.", rm_htconv_swamee_jain_friction_factor, rm_htconv_swamee_jain_friction_factor_f32, ricemath_ht_conv::internal_turbulent::swamee_jain_friction_factor, re, rel_roughness }
export! { floats, "Colebrook friction factor for a rough tube.", rm_htconv_colebrook_friction_factor, rm_htconv_colebrook_friction_factor_f32, ricemath_ht_conv::internal_turbulent::colebrook_friction_factor, re, rel_roughness }
export! { assist, "Mixed convection Nusselt number; `assisting` is 0 (opposing) or 1 (assisting).", rm_htconv_mixed_convection_nusselt, rm_htconv_mixed_convection_nusselt_f32, ricemath_ht_conv::natural_external::mixed_convection_nusselt, nu_forced, nu_natural, exponent, assisting }
export! { floats, "Richardson number `Gr / Re^2`.", rm_htconv_richardson_number, rm_htconv_richardson_number_f32, ricemath_ht_conv::natural_external::richardson_number, gr, re }
export! { floats, "Popiel-Churchill vertical cylinder natural convection Nusselt number.", rm_htconv_popiel_churchill_vertical_cylinder_nusselt, rm_htconv_popiel_churchill_vertical_cylinder_nusselt_f32, ricemath_ht_conv::natural_external::popiel_churchill_vertical_cylinder_nusselt, ra, pr, l_over_d }
export! { floats, "Kuehn-Goldstein horizontal cylinder natural convection Nusselt number.", rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt, rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt_f32, ricemath_ht_conv::natural_external::kuehn_goldstein_horizontal_cylinder_nusselt, ra, pr }

export! { floats, "Straight fin efficiency adiabatic tip; see fin input units and limits.", rm_htconv_straight_fin_efficiency_adiabatic_tip, rm_htconv_straight_fin_efficiency_adiabatic_tip_f32, ricemath_ht_conv::fin::straight_fin_efficiency_adiabatic_tip, ml }
export! { floats, "Straight fin efficiency convective tip; see fin input units and limits.", rm_htconv_straight_fin_efficiency_convective_tip, rm_htconv_straight_fin_efficiency_convective_tip_f32, ricemath_ht_conv::fin::straight_fin_efficiency_convective_tip, ml, tip_parameter }
export! { floats, "Pin fin efficiency adiabatic tip; see fin input units and limits.", rm_htconv_pin_fin_efficiency_adiabatic_tip, rm_htconv_pin_fin_efficiency_adiabatic_tip_f32, ricemath_ht_conv::fin::pin_fin_efficiency_adiabatic_tip, ml }
export! { floats, "Pin fin efficiency convective tip; see fin input units and limits.", rm_htconv_pin_fin_efficiency_convective_tip, rm_htconv_pin_fin_efficiency_convective_tip_f32, ricemath_ht_conv::fin::pin_fin_efficiency_convective_tip, ml, tip_parameter }
export! { floats, "Corrected fin length; see fin input units and limits.", rm_htconv_corrected_fin_length, rm_htconv_corrected_fin_length_f32, ricemath_ht_conv::fin::corrected_fin_length, length, area_over_perimeter }
export! { floats, "Overall surface efficiency; see fin input units and limits.", rm_htconv_overall_surface_efficiency, rm_htconv_overall_surface_efficiency_f32, ricemath_ht_conv::fin::overall_surface_efficiency, fin_efficiency, fin_area, total_area }
export! { floats, "Annular fin efficiency adiabatic tip; see fin input units and limits.", rm_htconv_annular_fin_efficiency_adiabatic_tip, rm_htconv_annular_fin_efficiency_adiabatic_tip_f32, ricemath_ht_conv::fin::annular_fin_efficiency_adiabatic_tip, inner_mr, outer_mr }
export! { floats, "Annular fin efficiency convective tip; see fin input units and limits.", rm_htconv_annular_fin_efficiency_convective_tip, rm_htconv_annular_fin_efficiency_convective_tip_f32, ricemath_ht_conv::fin::annular_fin_efficiency_convective_tip, inner_mr, outer_mr, tip_parameter }
export! { floats, "Rohsenow nucleate boiling heat flux from the wall excess temperature `delta_t`.", rm_htconv_rohsenow_heat_flux, rm_htconv_rohsenow_heat_flux_f32, flat::rohsenow_heat_flux, rl, rv, ml, kl, cpl, hfg, st, g, csf, n, delta_t }
export! { floats, "Rohsenow wall excess temperature for a given heat flux.", rm_htconv_rohsenow_excess_temperature, rm_htconv_rohsenow_excess_temperature_f32, flat::rohsenow_excess_temperature, rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heat_flux }
export! { floats, "Zuber critical heat flux with a given constant.", rm_htconv_zuber_critical_heat_flux, rm_htconv_zuber_critical_heat_flux_f32, flat::zuber_critical_heat_flux, rl, rv, ml, kl, cpl, hfg, st, g, constant }
export! { floats, "Nusselt condensate film thickness at distance `x` from the top.", rm_htconv_nusselt_film_thickness, rm_htconv_nusselt_film_thickness_f32, flat::nusselt_film_thickness, rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t }
export! { floats, "Nusselt local film condensation coefficient at distance `x` from the top.", rm_htconv_nusselt_film_local_coefficient, rm_htconv_nusselt_film_local_coefficient_f32, flat::nusselt_film_local_coefficient, rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t }
export! { floats, "Nusselt mean film condensation coefficient of a plate of height `length`.", rm_htconv_nusselt_film_condensation_plate, rm_htconv_nusselt_film_condensation_plate_f32, flat::nusselt_film_condensation_plate, rl, rv, ml, kl, cpl, hfg, st, g, length, delta_t }
export! { floats, "Condensate mass flow per unit width of a plate.", rm_htconv_condensate_flow_per_width, rm_htconv_condensate_flow_per_width_f32, ricemath_ht_conv::phase_change::condensate_flow_per_width, mean_coefficient, delta_t, length, latent_heat }
export! { floats, "Film Reynolds number of a condensate flow per unit width.", rm_htconv_film_reynolds_number, rm_htconv_film_reynolds_number_f32, ricemath_ht_conv::phase_change::film_reynolds_number, flow, liquid_viscosity }
export! { floats, "Gravity component along an inclined plate; `angle` in radian from the vertical.", rm_htconv_inclined_plate_gravity, rm_htconv_inclined_plate_gravity_f32, ricemath_ht_conv::phase_change::inclined_plate_gravity, g, angle }

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use ricemath_ht_conv::internal_classic as cl;
    use ricemath_ht_conv::internal_laminar as la;
    use ricemath_ht_conv::internal_turbulent as tu;
    fn marker<T: Float>() -> RmHtconvEstimate<T> {
        RmHtconvEstimate { value: T::from_f64(-7.0), out_of_range: -7 }
    }
    fn dirty_detail() -> RmHtconvErrorDetail {
        RmHtconvErrorDetail { code: -7, set: u32::MAX, expected: 7, found: 7, index: 7,
            expected_value: 7.0, found_value: 7.0, field: [7; 32], reason: [7; 128] }
    }
    fn check_text<const N: usize>(buf: &[c_char; N], want: &str) {
        let bytes = buf.map(|b| b.to_ne_bytes()[0]);
        let end = bytes.iter().position(|b| *b == 0).unwrap();
        assert_eq!(core::str::from_utf8(&bytes[..end]).unwrap(), want);
        assert!(bytes[end..].iter().all(|b| *b == 0));
    }
    fn check_detail(d: &RmHtconvErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
        assert_eq!((d.expected_value.to_bits(), d.found_value.to_bits()), (0, 0));
        check_text(&d.field, field);
        check_text(&d.reason, reason);
    }
    #[test]
    fn copy_text_cuts_at_a_char_boundary_and_keeps_the_nul() {
        let mut buf = [7; 3];
        copy_text("a\u{e9}", &mut buf);
        assert_eq!(buf[0].to_ne_bytes()[0], b'a');
        assert_eq!(buf[1], 7);
    }
    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmHtconvErrorDetail>(), 208);
        assert_eq!([offset_of!(RmHtconvErrorDetail, code), offset_of!(RmHtconvErrorDetail, set),
            offset_of!(RmHtconvErrorDetail, expected), offset_of!(RmHtconvErrorDetail, found),
            offset_of!(RmHtconvErrorDetail, index), offset_of!(RmHtconvErrorDetail, expected_value),
            offset_of!(RmHtconvErrorDetail, found_value), offset_of!(RmHtconvErrorDetail, field),
            offset_of!(RmHtconvErrorDetail, reason)], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
        assert_eq!([RM_HTCONV_DETAIL_EXPECTED, RM_HTCONV_DETAIL_FOUND, RM_HTCONV_DETAIL_INDEX,
            RM_HTCONV_DETAIL_EXPECTED_VALUE, RM_HTCONV_DETAIL_FOUND_VALUE], [1, 2, 4, 8, 16]);
    }
    #[test]
    fn faults_and_text_boundaries() {
        for (e, names, code, field, reason) in [
            (Error::OutOfRange { name: "pr" }, &["re", "pr"][..], 515, "pr", ""),
            (Error::NoValue { reason: "r" }, &[][..], 2, "", "r"),
            (Error::InvalidInput { name: "fd", reason: "x" }, &["re", "pr", "fd"][..], 769, "fd", "x"),
        ] { check_detail(&fault_of(&e, names).detail(), code, field, reason); }
        for text in ["1234567890123456789012345678901", "12345678901234567890123456789012",
            "1234567890123456789012345678901234567890", "123456789012345678901234567890é"] {
            let d = Fault { code: 1, field: text, reason: text }.detail();
            let want = if text.ends_with('é') { &text[..30] } else { &text[..31] };
            check_detail(&d, 1, want, text);
        }
        let e = tube_layout(2).unwrap_err();
        check_detail(&fault_of(&e, &["layout"]).detail(), 257, "layout",
            "must be 0 (aligned) or 1 (staggered)");
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_detail() {
        fn check<T: Float>() {
            let mut out = marker::<T>();
            let mut d = dirty_detail();
            let result = run(&raw mut out, &["re", "out"], || panic!("test panic"));
            assert_eq!(finish(result, &raw mut d), 5);
            check_detail(&d, 5, "", "the library had an internal error");
            assert_eq!(out, marker::<T>());
        }
        check::<f64>();
        check::<f32>();
    }
    macro_rules! failed_call {
        ($out:ident, $d:ident, $fun:ident, [$($a:expr),*], $ptr:expr, $code:expr, $field:expr, $reason:expr) => {
            $d = dirty_detail();
            // SAFETY: pointers are distinct valid locals or null.
            let code = unsafe { $fun($($a,)* $ptr, &raw mut $d) };
            assert_eq!(code, $code);
            check_detail(&$d, $code, $field, $reason);
            assert_eq!($out, marker());
            // SAFETY: the output pointer is valid or null; no detail is requested.
            assert_eq!(unsafe { $fun($($a,)* $ptr, core::ptr::null_mut()) }, $code);
            assert_eq!($out, marker());
        };
    }
    macro_rules! same {
        ($t:ty, $cfn:ident, $core:expr, [$(($($x:expr),+)),+]) => {$({
            let mut out = marker::<$t>();
            // SAFETY: `out` is a valid local.
            let code = unsafe { $cfn($($x,)+ &raw mut out, core::ptr::null_mut()) };
            let want = estimate_of(&$core($($x),+).unwrap());
            assert_eq!(code, 0);
            assert_eq!(out.value.to_bits(), want.value.to_bits());
            assert_eq!(out.out_of_range, want.out_of_range);
        })+};
    }
    macro_rules! suite {
        ($m:ident, $t:ty,
         $db:ident, $gn:ident, $pf:ident, $st:ident, $co:ident, $pn:ident, $ha:ident, $sl:ident) => {
            mod $m {
                use super::*;
                #[test]
                fn values_match_core() {
                    let h = |c: i32| heat_flow(c).unwrap();
                    for c in [0, 1] {
                        let mut out = marker::<$t>();
                        // SAFETY: `out` is a valid local.
                        assert_eq!(unsafe { $db(1e5, 1.0, c, &raw mut out, core::ptr::null_mut()) }, 0);
                        let want =
                            estimate_of(&tu::dittus_boelter_nusselt::<$t>(1e5, 1.0, h(c)).unwrap());
                        assert_eq!(out.value.to_bits(), want.value.to_bits());
                        assert!((f64::from(out.value) - 230.0).abs() < 1e-3);
                    }
                    same!($t, $gn, tu::gnielinski_nusselt::<$t>, [(5e4, 3.0, 0.02), (2e3, 3.0, 0.03), (1e4, 1.0, 0.03)]);
                    same!($t, $pf, tu::petukhov_friction_factor::<$t>, [(5e4), (1e2), (1e5)]);
                    same!($t, $st, cl::sieder_tate_turbulent_nusselt::<$t>, [(5e4, 3.0, 1.1), (50.0, 3.0, 1.1), (1e5, 1.0, 1.0)]);
                    same!($t, $co, cl::colburn_nusselt::<$t>, [(5e4, 3.0), (1e3, 1.0), (1e5, 1.0)]);
                    same!($t, $pn, cl::petukhov_nusselt::<$t>, [(5e4, 3.0, 0.02), (2e3, 3.0, 0.03), (1e4, 1.0, 0.03)]);
                    same!($t, $ha, la::hausen_nusselt::<$t>, [(1e3, 3.0, 0.01), (1e5, 3.0, 0.5), (500.0, 1.0, 0.05)]);
                    same!($t, $sl, la::sieder_tate_laminar_nusselt::<$t>, [(1e3, 3.0, 0.01, 1.1), (1e5, 3.0, 0.5, 1.0), (500.0, 1.0, 0.05, 1.0)]);
                }
                #[test]
                fn error_details_and_success_clear() {
                    let mut out = marker::<$t>();
                    let mut d;
                    failed_call!(out, d, $co, [-1.0, 1.0], &raw mut out, 257, "re", "must be finite and greater than 0");
                    failed_call!(out, d, $ha, [1e3, 1.0, -1.0], &raw mut out, 769, "d_over_l", "must be finite and at least 0");
                    failed_call!(out, d, $db, [1e5, 1.0, 2], &raw mut out, 769, "heat_flow", "must be 0 (to fluid) or 1 (from fluid)");
                    failed_call!(out, d, $pf, [1.0], &raw mut out, 2, "", "the correlation gives no finite value greater than 0 here");
                    failed_call!(out, d, $co, [1e5, 1.0], core::ptr::null_mut(), 772, "out", "the pointer is null");
                    // SAFETY: output and detail are distinct valid locals.
                    assert_eq!(unsafe { $co(1e5, 1.0, &raw mut out, &raw mut d) }, 0);
                    check_detail(&d, 0, "", "");
                    out = marker::<$t>();
                    failed_call!(out, d, $db, [1e5, 1.0, 2], core::ptr::null_mut(), 1028, "out", "the pointer is null");
                }
                #[test]
                fn uninitialized_detail_is_written() {
                    let mut out = marker::<$t>();
                    let mut d = core::mem::MaybeUninit::<RmHtconvErrorDetail>::uninit();
                    // SAFETY: output and uninitialized detail are distinct aligned writable locals.
                    assert_eq!(unsafe { $co(-1.0, 1.0, &raw mut out, d.as_mut_ptr()) }, 257);
                    // SAFETY: the call above writes every member of the detail struct.
                    let d = unsafe { d.assume_init() };
                    check_detail(&d, 257, "re", "must be finite and greater than 0");
                }
                #[cfg(feature = "std")]
                #[test]
                fn independent_thread_details() {
                    std::thread::scope(|scope| {
                        let jobs: [_; 4] = core::array::from_fn(|i| scope.spawn(move || {
                            let mut out = marker::<$t>();
                            let mut d = dirty_detail();
                            let ptr = &raw mut out;
                            let detail = &raw mut d;
                            let code = match i {
                                // SAFETY: pointers name distinct valid locals.
                                0 => unsafe { $co(-1.0, 1.0, ptr, detail) },
                                // SAFETY: pointers name distinct valid locals.
                                1 => unsafe { $ha(1e3, 1.0, -1.0, ptr, detail) },
                                // SAFETY: pointers name distinct valid locals.
                                2 => unsafe { $db(1e5, 1.0, 2, ptr, detail) },
                                // SAFETY: pointers name distinct valid locals.
                                _ => unsafe { $pf(1.0, ptr, detail) },
                            };
                            (code, d)
                        }));
                        for (job, (code, field)) in jobs.into_iter().zip([(257, "re"), (769, "d_over_l"), (769, "heat_flow"), (2, "")]) {
                            let (actual, d) = job.join().unwrap();
                            assert_eq!((actual, d.code), (code, code));
                            check_text(&d.field, field);
                        }
                    });
                }
                #[test]
                fn colburn_values() {
                    let mut out = marker::<$t>();
                    // SAFETY: `out` is a valid local; detail is null.
                    let a = unsafe { $co(1e5, 1.0, &raw mut out, core::ptr::null_mut()) };
                    // SAFETY: `out` is a valid local; detail is null.
                    let b = unsafe { $co(1e3, 1.0, &raw mut out, core::ptr::null_mut()) };
                    assert_eq!((a, b), (0, 0));
                    assert_eq!(out.out_of_range, RM_HTCONV_RANGE_RE);
                }
                #[test]
                fn errors_leave_out_unchanged() {
                    let mut out = marker::<$t>();
                    let c = [
                        // SAFETY: `out` is a valid local; detail is null.
                        unsafe { $db(1e5, 1.0, 2, &raw mut out, core::ptr::null_mut()) },
                        // SAFETY: `out` is a valid local; detail is null.
                        unsafe { $db(1e5, 1.0, -1, &raw mut out, core::ptr::null_mut()) },
                        // SAFETY: `out` is a valid local; detail is null.
                        unsafe { $co(-1.0, 1.0, &raw mut out, core::ptr::null_mut()) },
                        // SAFETY: `out` is a valid local; detail is null.
                        unsafe { $co(1e5, <$t>::NAN, &raw mut out, core::ptr::null_mut()) },
                        // SAFETY: `out` is a valid local; detail is null.
                        unsafe { $gn(1e5, 1.0, 0.0, &raw mut out, core::ptr::null_mut()) },
                    ];
                    assert_eq!(c, [769, 769, 257, 513, 769]);
                    assert_eq!(out, marker::<$t>());
                    // SAFETY: a null `out` is allowed and gives the null code.
                    assert_eq!(unsafe { $co(1e5, 1.0, core::ptr::null_mut(), core::ptr::null_mut()) }, 772);
                }
            }
        };
    }
    suite!(f64s, f64, rm_htconv_dittus_boelter_nusselt, rm_htconv_gnielinski_nusselt, rm_htconv_petukhov_friction_factor, rm_htconv_sieder_tate_turbulent_nusselt, rm_htconv_colburn_nusselt, rm_htconv_petukhov_nusselt, rm_htconv_hausen_nusselt, rm_htconv_sieder_tate_laminar_nusselt);
    suite!(f32s, f32, rm_htconv_dittus_boelter_nusselt_f32, rm_htconv_gnielinski_nusselt_f32, rm_htconv_petukhov_friction_factor_f32, rm_htconv_sieder_tate_turbulent_nusselt_f32, rm_htconv_colburn_nusselt_f32, rm_htconv_petukhov_nusselt_f32, rm_htconv_hausen_nusselt_f32, rm_htconv_sieder_tate_laminar_nusselt_f32);
    #[test]
    fn range_and_error_codes() {
        let names = ["re", "pr", "ra", "re_c", "viscosity_ratio", "h_over_l", "st_over_sl", "pe", "gz"];
        for (i, n) in names.iter().enumerate() {
            assert_eq!(range_code(Some(n)), i32::try_from(i + 1).unwrap());
        }
        assert_eq!(range_code(None), 0);
        assert_eq!(range_code(Some("x")), 255);
        assert_eq!(error_code(&Error::OutOfRange { name: "pr" }, &["re", "pr"]), 515);
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["re"]), 2);
        assert_eq!(tube_layout(1), Ok(TubeLayout::Staggered));
        assert!(matches!(tube_layout(2), Err(Error::InvalidInput { name: "layout", .. })));
    }
    #[test]
    fn kind_names_and_version() {
        // SAFETY: the function returns a static zero-terminated string.
        let text = |c: i32| unsafe { CStr::from_ptr(rm_htconv_error_kind_name(c)) }.to_str().unwrap();
        let want = ["ok", "invalid_input", "no_value", "out_of_range", "null_pointer", "panic", "unknown_error"];
        for (i, w) in want.iter().enumerate() {
            assert_eq!(text(i32::try_from(i).unwrap()), *w);
        }
        assert_eq!(text(769), "invalid_input");
        assert_eq!(text(99), "unknown");
        assert_eq!(rm_htconv_error_kind(769), 1);
        // SAFETY: the function returns a static zero-terminated string.
        let v = unsafe { CStr::from_ptr(rm_htconv_version()) };
        assert_eq!(v.to_str().unwrap(), ricemath_ht_conv::VERSION);
    }
    #[test]
    fn layouts() {
        assert_eq!(size_of::<RmHtconvEstimate<f64>>(), 16);
        assert_eq!(offset_of!(RmHtconvEstimate<f64>, out_of_range), 8);
        assert_eq!(size_of::<RmHtconvEstimate<f32>>(), 8);
        assert_eq!(offset_of!(RmHtconvEstimate<f32>, out_of_range), 4);
    }

    // Given example and extrapolation inputs, both C precisions preserve core bits and range codes.
    macro_rules! external_suite {
        ($m:ident, $t:ty, $fixture:literal, $bank:ident, $rows:ident, $velocity:ident;
         $(($cfn:ident, $module:ident, $fun:ident, [$($x:expr),+], [$($y:expr),+])),+) => {
            mod $m {
                use super::*;
                use ricemath_ht_conv::tube_bank as bank;
                #[test]
                fn external_values_and_fixture_errors() {
                    $({
                        for (input, flagged) in [([$($x),+], false), ([$($y),+], true)] {
                            let mut args = input.into_iter();
                            let mut out = marker::<$t>();
                            let mut d = dirty_detail();
                            // SAFETY: output and detail are distinct writable locals.
                            let code = unsafe { $cfn($({ let _ = $x; args.next().unwrap() },)+ &raw mut out, &raw mut d) };
                            let mut args = input.into_iter();
                            let want = estimate_of(&ricemath_ht_conv::$module::$fun::<$t>($({ let _ = $x; args.next().unwrap() }),+).unwrap());
                            assert_eq!(code, 0);
                            assert_eq!(out.value.to_bits(), want.value.to_bits());
                            assert_eq!(out.out_of_range, want.out_of_range);
                            assert_eq!(out.out_of_range != 0, flagged);
                            check_detail(&d, 0, "", "");
                        }
                        let fixture = include_str!($fixture);
                        if let Some(row) = fixture.lines().find(|line| line.split('\t').next() == Some(stringify!($fun))
                            && line.split('\t').nth(7) == Some("NoValue")) {
                            let mut args = row.split('\t').skip(2);
                            let mut out = marker::<$t>();
                            // SAFETY: the output is a valid local and detail is null.
                            let code = unsafe { $cfn($({ let _ = $x; args.next().unwrap().parse::<$t>().unwrap() },)+ &raw mut out, core::ptr::null_mut()) };
                            assert_eq!(code, 2);
                            assert_eq!(out, marker());
                        }
                    })+
                }
                #[test]
                fn tube_bank_values_and_row_boundaries() {
                    for layout in [0, 1] {
                        let core_layout = tube_layout(layout).unwrap();
                        for (re, flagged) in [(1e4, false), (1.0, true)] {
                            same!($t, $bank, |l, r, p, w, s| bank::zukauskas_tube_bank_nusselt::<$t>(tube_layout(l).unwrap(), r, p, w, s), [(layout, re, 0.7, 0.7, 1.0)]);
                            let mut out = marker::<$t>();
                            // SAFETY: the output is a valid local and detail is null.
                            assert_eq!(unsafe { $bank(layout, re, 0.7, 0.7, 1.0, &raw mut out, core::ptr::null_mut()) }, 0);
                            assert_eq!(out.out_of_range != 0, flagged);
                        }
                        for rows in [1, 19, 20, 100] {
                            same!($t, $rows, |l, r| bank::zukauskas_row_correction::<$t>(tube_layout(l).unwrap(), r), [(layout, rows)]);
                            if rows >= 20 { assert_eq!(bank::zukauskas_row_correction::<$t>(core_layout, rows).unwrap().value.to_bits(), <$t>::from_f64(1.0).to_bits()); }
                        }
                        same!($t, $velocity, |l, t, s| bank::tube_bank_max_velocity_ratio::<$t>(tube_layout(l).unwrap(), t, s), [(layout, 2.0, 2.0), (layout, 1.5, 1.0)]);
                        assert_eq!(bank::tube_bank_max_velocity_ratio::<$t>(core_layout, 2.0, 2.0).unwrap().out_of_range, None);
                    }
                }
                #[test]
                fn tube_bank_errors_and_details() {
                    let mut out = marker::<$t>();
                    let mut d;
                    failed_call!(out, d, $bank, [2, 1e4, 0.7, 0.7, 1.0], &raw mut out, 257, "layout", "must be 0 (aligned) or 1 (staggered)");
                    failed_call!(out, d, $rows, [2, 1], &raw mut out, 257, "layout", "must be 0 (aligned) or 1 (staggered)");
                    failed_call!(out, d, $velocity, [2, 2.0, 2.0], &raw mut out, 257, "layout", "must be 0 (aligned) or 1 (staggered)");
                    for layout in [0, 1] {
                        failed_call!(out, d, $rows, [layout, 0], &raw mut out, 513, "rows", "must be at least 1");
                    }
                    failed_call!(out, d, $velocity, [1, 1.5, 0.1], &raw mut out, 769, "sl_over_d", "the diagonal pitch must be greater than the tube diameter");
                    // Null checks precede layout conversion, even for invalid layouts.
                    failed_call!(out, d, $bank, [2, 1e4, 0.7, 0.7, 1.0], core::ptr::null_mut(), 1540, "out", "the pointer is null");
                    failed_call!(out, d, $rows, [2, 0], core::ptr::null_mut(), 772, "out", "the pointer is null");
                    failed_call!(out, d, $velocity, [2, 1.5, 0.1], core::ptr::null_mut(), 1028, "out", "the pointer is null");
                }
            }
        };
    }
    external_suite!(external_f64, f64, "../../tests/fixtures/values.tsv", rm_htconv_zukauskas_tube_bank_nusselt, rm_htconv_zukauskas_row_correction, rm_htconv_tube_bank_max_velocity_ratio;
        (rm_htconv_flat_plate_laminar_local_nusselt, flat_plate, flat_plate_laminar_local_nusselt, [1e5, 0.7], [1e6, 0.7]),
        (rm_htconv_flat_plate_laminar_average_nusselt, flat_plate, flat_plate_laminar_average_nusselt, [1e5, 0.7], [1e6, 0.7]),
        (rm_htconv_flat_plate_turbulent_local_nusselt, flat_plate, flat_plate_turbulent_local_nusselt, [1e6, 0.7], [1e4, 0.7]),
        (rm_htconv_flat_plate_mixed_average_nusselt, flat_plate, flat_plate_mixed_average_nusselt, [1e6, 0.7, 5e5], [1e6, 0.1, 5e5]),
        (rm_htconv_churchill_ozoe_flat_plate_local_nusselt, flat_plate, churchill_ozoe_flat_plate_local_nusselt, [1e5, 0.7], [1.0, 0.7]),
        (rm_htconv_churchill_bernstein_cylinder_nusselt, cylinder_sphere, churchill_bernstein_cylinder_nusselt, [1e4, 0.7], [0.1, 0.7]),
        (rm_htconv_zukauskas_cylinder_nusselt, cylinder_sphere, zukauskas_cylinder_nusselt, [1e4, 0.7, 0.7], [0.1, 0.7, 0.7]),
        (rm_htconv_whitaker_sphere_nusselt, cylinder_sphere, whitaker_sphere_nusselt, [1e4, 0.71, 1.0], [1.0, 0.71, 1.0]),
        (rm_htconv_churchill_chu_vertical_plate_nusselt, natural_external, churchill_chu_vertical_plate_nusselt, [1e6, 0.7], [1e13, 0.7]),
        (rm_htconv_churchill_chu_vertical_plate_laminar_nusselt, natural_external, churchill_chu_vertical_plate_laminar_nusselt, [1e6, 0.7], [1e13, 0.7]),
        (rm_htconv_churchill_chu_horizontal_cylinder_nusselt, natural_external, churchill_chu_horizontal_cylinder_nusselt, [1e6, 0.7], [1e13, 0.7]),
        (rm_htconv_churchill_sphere_natural_nusselt, natural_external, churchill_sphere_natural_nusselt, [1e6, 0.7], [1e13, 0.7]),
        (rm_htconv_horizontal_plate_upper_hot_nusselt, horizontal_plate, horizontal_plate_upper_hot_nusselt, [1e8], [1.0]),
        (rm_htconv_horizontal_plate_lower_hot_nusselt, horizontal_plate, horizontal_plate_lower_hot_nusselt, [1e8], [1.0]),
        (rm_htconv_hollands_horizontal_enclosure_nusselt, enclosure, hollands_horizontal_enclosure_nusselt, [1e4], [1e6]),
        (rm_htconv_globe_dropkin_horizontal_enclosure_nusselt, enclosure, globe_dropkin_horizontal_enclosure_nusselt, [1e6, 7.0], [1.0, 7.0]),
        (rm_htconv_catton_vertical_enclosure_nusselt, enclosure, catton_vertical_enclosure_nusselt, [1e6, 0.7, 5.0], [1e6, 0.7, 20.0]),
        (rm_htconv_macgregor_emery_vertical_enclosure_nusselt, enclosure, macgregor_emery_vertical_enclosure_nusselt, [1e6, 7.0, 20.0], [1e6, 7.0, 5.0]),
        (rm_htconv_concentric_cylinders_conductivity_ratio, annulus, concentric_cylinders_conductivity_ratio, [1e5, 0.7, 2.0], [1.0, 0.7, 2.0]),
        (rm_htconv_concentric_spheres_conductivity_ratio, annulus, concentric_spheres_conductivity_ratio, [1e5, 0.7, 2.0], [1.0, 0.7, 2.0])
    );
    external_suite!(external_f32, f32, "../../tests/fixtures/values_f32.tsv", rm_htconv_zukauskas_tube_bank_nusselt_f32, rm_htconv_zukauskas_row_correction_f32, rm_htconv_tube_bank_max_velocity_ratio_f32;
        (rm_htconv_flat_plate_laminar_local_nusselt_f32, flat_plate, flat_plate_laminar_local_nusselt, [1e5, 0.7], [1e6, 0.7]),
        (rm_htconv_flat_plate_laminar_average_nusselt_f32, flat_plate, flat_plate_laminar_average_nusselt, [1e5, 0.7], [1e6, 0.7]),
        (rm_htconv_flat_plate_turbulent_local_nusselt_f32, flat_plate, flat_plate_turbulent_local_nusselt, [1e6, 0.7], [1e4, 0.7]),
        (rm_htconv_flat_plate_mixed_average_nusselt_f32, flat_plate, flat_plate_mixed_average_nusselt, [1e6, 0.7, 5e5], [1e6, 0.1, 5e5]),
        (rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32, flat_plate, churchill_ozoe_flat_plate_local_nusselt, [1e5, 0.7], [1.0, 0.7]),
        (rm_htconv_churchill_bernstein_cylinder_nusselt_f32, cylinder_sphere, churchill_bernstein_cylinder_nusselt, [1e4, 0.7], [0.1, 0.7]),
        (rm_htconv_zukauskas_cylinder_nusselt_f32, cylinder_sphere, zukauskas_cylinder_nusselt, [1e4, 0.7, 0.7], [0.1, 0.7, 0.7]),
        (rm_htconv_whitaker_sphere_nusselt_f32, cylinder_sphere, whitaker_sphere_nusselt, [1e4, 0.71, 1.0], [1.0, 0.71, 1.0]),
        (rm_htconv_churchill_chu_vertical_plate_nusselt_f32, natural_external, churchill_chu_vertical_plate_nusselt, [1e6, 0.7], [1e13, 0.7]),
        (rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32, natural_external, churchill_chu_vertical_plate_laminar_nusselt, [1e6, 0.7], [1e13, 0.7]),
        (rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32, natural_external, churchill_chu_horizontal_cylinder_nusselt, [1e6, 0.7], [1e13, 0.7]),
        (rm_htconv_churchill_sphere_natural_nusselt_f32, natural_external, churchill_sphere_natural_nusselt, [1e6, 0.7], [1e13, 0.7]),
        (rm_htconv_horizontal_plate_upper_hot_nusselt_f32, horizontal_plate, horizontal_plate_upper_hot_nusselt, [1e8], [1.0]),
        (rm_htconv_horizontal_plate_lower_hot_nusselt_f32, horizontal_plate, horizontal_plate_lower_hot_nusselt, [1e8], [1.0]),
        (rm_htconv_hollands_horizontal_enclosure_nusselt_f32, enclosure, hollands_horizontal_enclosure_nusselt, [1e4], [1e6]),
        (rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32, enclosure, globe_dropkin_horizontal_enclosure_nusselt, [1e6, 7.0], [1.0, 7.0]),
        (rm_htconv_catton_vertical_enclosure_nusselt_f32, enclosure, catton_vertical_enclosure_nusselt, [1e6, 0.7, 5.0], [1e6, 0.7, 20.0]),
        (rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32, enclosure, macgregor_emery_vertical_enclosure_nusselt, [1e6, 7.0, 20.0], [1e6, 7.0, 5.0]),
        (rm_htconv_concentric_cylinders_conductivity_ratio_f32, annulus, concentric_cylinders_conductivity_ratio, [1e5, 0.7, 2.0], [1.0, 0.7, 2.0]),
        (rm_htconv_concentric_spheres_conductivity_ratio_f32, annulus, concentric_spheres_conductivity_ratio, [1e5, 0.7, 2.0], [1.0, 0.7, 2.0])
    );
    macro_rules! external_faults {
        ($test:ident, $t:ty, $ho:ident, $ca:ident, $fp:ident) => {
            #[test]
            fn $test() {
                let mut out = marker::<$t>();
                let mut d;
                failed_call!(out, d, $ho, [-1.0], &raw mut out, 257, "ra", "must be finite and at least 0");
                failed_call!(out, d, $ca, [1e6, 0.7, 0.0], &raw mut out, 769, "h_over_l", "must be finite and greater than 0");
                failed_call!(out, d, $ho, [-1.0], core::ptr::null_mut(), 516, "out", "the pointer is null");
                failed_call!(out, d, $fp, [1e5, 0.7], core::ptr::null_mut(), 772, "out", "the pointer is null");
                failed_call!(out, d, $ca, [1e6, 0.7, 0.0], core::ptr::null_mut(), 1028, "out", "the pointer is null");
            }
        };
    }
    external_faults!(external_faults_f64, f64, rm_htconv_hollands_horizontal_enclosure_nusselt, rm_htconv_catton_vertical_enclosure_nusselt, rm_htconv_flat_plate_laminar_local_nusselt);
    external_faults!(external_faults_f32, f32, rm_htconv_hollands_horizontal_enclosure_nusselt_f32, rm_htconv_catton_vertical_enclosure_nusselt_f32, rm_htconv_flat_plate_laminar_local_nusselt_f32);

}
