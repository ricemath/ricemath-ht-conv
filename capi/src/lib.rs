//! Stateless C interface of `ricemath-ht-conv`.
//!
//! Each function returns an `int32_t` code and writes the estimate (the value and the range
//! code of the first input outside the validity range) through the `out` pointer. The library
//! keeps no error record, uses no `thread_local` and allocates nothing.
//!
//! Codes: `0` is success. Any other code is `kind + 256 * (k + 1)`, where `kind` is one of the
//! `RM_HTCONV_*` kinds and `k` is the 0-based position of the failing argument (the `+ 256 * ..`
//! part is absent when no argument is named).
//!
//! Output rule: `*out` is written once on success and is not touched on any error.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::{CStr, c_char};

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

/// The range code of an input name (`None` gives 0, an unknown name gives 255).
#[must_use]
pub fn range_code(name: Option<&str>) -> i32 {
    match name {
        None => RM_HTCONV_RANGE_IN,
        Some("re") => RM_HTCONV_RANGE_RE,
        Some("pr") => RM_HTCONV_RANGE_PR,
        Some("ra") => RM_HTCONV_RANGE_RA,
        Some("re_c") => RM_HTCONV_RANGE_RE_C,
        Some("viscosity_ratio") => RM_HTCONV_RANGE_VISCOSITY_RATIO,
        Some("h_over_l") => RM_HTCONV_RANGE_H_OVER_L,
        Some("st_over_sl") => RM_HTCONV_RANGE_ST_OVER_SL,
        Some("pe") => RM_HTCONV_RANGE_PE,
        Some("gz") => RM_HTCONV_RANGE_GZ,
        Some(_) => RM_HTCONV_RANGE_OTHER,
    }
}

/// Converts a core estimate to the C struct.
#[must_use]
pub fn estimate_of<T: Float>(e: &Estimate<T>) -> RmHtconvEstimate<T> {
    RmHtconvEstimate {
        value: e.value,
        out_of_range: range_code(e.out_of_range),
    }
}

/// Converts a heat flow code; any other code is `InvalidInput` named `heat_flow`.
///
/// # Errors
///
/// `Error::InvalidInput` when `code` is not 0 or 1.
pub fn heat_flow(code: i32) -> Result<HeatFlow, Error> {
    match code {
        RM_HTCONV_HEAT_FLOW_TO_FLUID => Ok(HeatFlow::ToFluid),
        RM_HTCONV_HEAT_FLOW_FROM_FLUID => Ok(HeatFlow::FromFluid),
        _ => Err(Error::InvalidInput {
            name: "heat_flow",
            reason: "must be 0 (to fluid) or 1 (from fluid)",
        }),
    }
}

/// Converts a tube layout code; any other code is `InvalidInput` named `layout`.
///
/// # Errors
///
/// `Error::InvalidInput` when `code` is not 0 or 1.
pub fn tube_layout(code: i32) -> Result<TubeLayout, Error> {
    match code {
        RM_HTCONV_TUBE_LAYOUT_ALIGNED => Ok(TubeLayout::Aligned),
        RM_HTCONV_TUBE_LAYOUT_STAGGERED => Ok(TubeLayout::Staggered),
        _ => Err(Error::InvalidInput {
            name: "layout",
            reason: "must be 0 (aligned) or 1 (staggered)",
        }),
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

fn with_position(kind: i32, name: Option<&str>, inputs: &[&str]) -> i32 {
    let pos = name.and_then(|n| inputs.iter().position(|i| *i == n));
    match pos
        .and_then(|k| i32::try_from(k + 1).ok())
        .and_then(|k| k.checked_mul(256))
    {
        Some(shift) => kind + shift,
        None => kind,
    }
}

/// Runs one export: null check, core call (guarded against panics with `std`), one write.
fn run<T: Float, F>(out: *mut RmHtconvEstimate<T>, names: &[&str], f: F) -> i32
where
    F: FnOnce() -> Result<Estimate<T>, Error>,
{
    if out.is_null() {
        return with_position(RM_HTCONV_NULL_POINTER, Some("out"), names);
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return RM_HTCONV_PANIC;
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(est) => {
            // SAFETY: `out` is not null, and the caller guarantees it is valid for one write.
            unsafe { out.write(estimate_of(&est)) };
            RM_HTCONV_OK
        }
        Err(e) => error_code(&e, names),
    }
}

/// Emits one export for one float type.
macro_rules! emit {
    ($doc:expr, $name:ident, $t:ty, [$($a:ident : $at:ty),*], $body:expr) => {
        #[doc = $doc]
        ///
        /// Returns a code (0 on success) and writes the estimate through `out` on success only.
        ///
        /// # Safety
        ///
        /// `out` must be null or valid for the write of one estimate.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($a: $at,)* out: *mut RmHtconvEstimate<$t>) -> i32 {
            run(out, &[$(stringify!($a),)* "out"], || $body)
        }
    };
}

/// One export line of a shape gives the `f64` and the `_f32` function.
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

export!(
    flow,
    "Dittus-Boelter Nusselt number; `heat_flow` is 0 (to fluid) or 1 (from fluid).",
    rm_htconv_dittus_boelter_nusselt,
    rm_htconv_dittus_boelter_nusselt_f32,
    ricemath_ht_conv::internal_turbulent::dittus_boelter_nusselt,
    re,
    pr,
    heat_flow
);
export!(
    floats,
    "Gnielinski Nusselt number for a Darcy friction factor `fd`.",
    rm_htconv_gnielinski_nusselt,
    rm_htconv_gnielinski_nusselt_f32,
    ricemath_ht_conv::internal_turbulent::gnielinski_nusselt,
    re,
    pr,
    fd
);
export!(
    floats,
    "Petukhov friction factor of smooth tubes.",
    rm_htconv_petukhov_friction_factor,
    rm_htconv_petukhov_friction_factor_f32,
    ricemath_ht_conv::internal_turbulent::petukhov_friction_factor,
    re
);
export!(
    floats,
    "Sieder-Tate Nusselt number for turbulent flow.",
    rm_htconv_sieder_tate_turbulent_nusselt,
    rm_htconv_sieder_tate_turbulent_nusselt_f32,
    ricemath_ht_conv::internal_classic::sieder_tate_turbulent_nusselt,
    re,
    pr,
    viscosity_ratio
);
export!(
    floats,
    "Colburn Nusselt number.",
    rm_htconv_colburn_nusselt,
    rm_htconv_colburn_nusselt_f32,
    ricemath_ht_conv::internal_classic::colburn_nusselt,
    re,
    pr
);
export!(
    floats,
    "Petukhov Nusselt number for a Darcy friction factor `fd`.",
    rm_htconv_petukhov_nusselt,
    rm_htconv_petukhov_nusselt_f32,
    ricemath_ht_conv::internal_classic::petukhov_nusselt,
    re,
    pr,
    fd
);
export!(
    floats,
    "Hausen Nusselt number for laminar thermal entry flow.",
    rm_htconv_hausen_nusselt,
    rm_htconv_hausen_nusselt_f32,
    ricemath_ht_conv::internal_laminar::hausen_nusselt,
    re,
    pr,
    d_over_l
);
export!(
    floats,
    "Sieder-Tate Nusselt number for laminar thermal entry flow.",
    rm_htconv_sieder_tate_laminar_nusselt,
    rm_htconv_sieder_tate_laminar_nusselt_f32,
    ricemath_ht_conv::internal_laminar::sieder_tate_laminar_nusselt,
    re,
    pr,
    d_over_l,
    viscosity_ratio
);

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use ricemath_ht_conv::internal_classic as cl;
    use ricemath_ht_conv::internal_laminar as la;
    use ricemath_ht_conv::internal_turbulent as tu;

    fn marker<T: Float>() -> RmHtconvEstimate<T> {
        RmHtconvEstimate {
            value: T::from_f64(-7.0),
            out_of_range: -7,
        }
    }

    // Calls the C function and the core function at (in range, out of range, doc example) and
    // compares the codes and the bits.
    macro_rules! same {
        ($t:ty, $cfn:ident, $core:expr, [$(($($x:expr),+)),+]) => {$({
            let mut out = marker::<$t>();
            // SAFETY: `out` is a valid local.
            let code = unsafe { $cfn($($x,)+ &raw mut out) };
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
                        assert_eq!(unsafe { $db(1e5, 1.0, c, &raw mut out) }, 0);
                        let want =
                            estimate_of(&tu::dittus_boelter_nusselt::<$t>(1e5, 1.0, h(c)).unwrap());
                        assert_eq!(out.value.to_bits(), want.value.to_bits());
                        assert!((f64::from(out.value) - 230.0).abs() < 1e-3);
                    }
                    same!(
                        $t,
                        $gn,
                        tu::gnielinski_nusselt::<$t>,
                        [(5e4, 3.0, 0.02), (2e3, 3.0, 0.03), (1e4, 1.0, 0.03)]
                    );
                    same!(
                        $t,
                        $pf,
                        tu::petukhov_friction_factor::<$t>,
                        [(5e4), (1e2), (1e5)]
                    );
                    same!(
                        $t,
                        $st,
                        cl::sieder_tate_turbulent_nusselt::<$t>,
                        [(5e4, 3.0, 1.1), (50.0, 3.0, 1.1), (1e5, 1.0, 1.0)]
                    );
                    same!(
                        $t,
                        $co,
                        cl::colburn_nusselt::<$t>,
                        [(5e4, 3.0), (1e3, 1.0), (1e5, 1.0)]
                    );
                    same!(
                        $t,
                        $pn,
                        cl::petukhov_nusselt::<$t>,
                        [(5e4, 3.0, 0.02), (2e3, 3.0, 0.03), (1e4, 1.0, 0.03)]
                    );
                    same!(
                        $t,
                        $ha,
                        la::hausen_nusselt::<$t>,
                        [(1e3, 3.0, 0.01), (1e5, 3.0, 0.5), (500.0, 1.0, 0.05)]
                    );
                    same!(
                        $t,
                        $sl,
                        la::sieder_tate_laminar_nusselt::<$t>,
                        [
                            (1e3, 3.0, 0.01, 1.1),
                            (1e5, 3.0, 0.5, 1.0),
                            (500.0, 1.0, 0.05, 1.0)
                        ]
                    );
                }

                #[test]
                fn colburn_values() {
                    let mut out = marker::<$t>();
                    // SAFETY: `out` is a valid local.
                    assert_eq!(unsafe { $co(1e5, 1.0, &raw mut out) }, 0);
                    assert!((f64::from(out.value) - 230.0).abs() < 1e-3);
                    assert_eq!(out.out_of_range, RM_HTCONV_RANGE_IN);
                    // SAFETY: `out` is a valid local.
                    assert_eq!(unsafe { $co(1e3, 1.0, &raw mut out) }, 0);
                    assert_eq!(out.out_of_range, RM_HTCONV_RANGE_RE);
                }

                #[test]
                fn errors_leave_out_unchanged() {
                    let mut out = marker::<$t>();
                    for c in [2, -1] {
                        // SAFETY: `out` is a valid local.
                        assert_eq!(unsafe { $db(1e5, 1.0, c, &raw mut out) }, 769);
                    }
                    // SAFETY: `out` is a valid local.
                    assert_eq!(unsafe { $co(-1.0, 1.0, &raw mut out) }, 257);
                    // SAFETY: `out` is a valid local.
                    assert_eq!(unsafe { $co(1e5, <$t>::NAN, &raw mut out) }, 513);
                    // SAFETY: `out` is a valid local.
                    assert_eq!(unsafe { $gn(1e5, 1.0, 0.0, &raw mut out) }, 769);
                    assert_eq!(out, marker::<$t>());
                    // SAFETY: a null `out` is allowed and gives the null code.
                    assert_eq!(unsafe { $co(1e5, 1.0, core::ptr::null_mut()) }, 772);
                }
            }
        };
    }
    suite!(
        f64s,
        f64,
        rm_htconv_dittus_boelter_nusselt,
        rm_htconv_gnielinski_nusselt,
        rm_htconv_petukhov_friction_factor,
        rm_htconv_sieder_tate_turbulent_nusselt,
        rm_htconv_colburn_nusselt,
        rm_htconv_petukhov_nusselt,
        rm_htconv_hausen_nusselt,
        rm_htconv_sieder_tate_laminar_nusselt
    );
    suite!(
        f32s,
        f32,
        rm_htconv_dittus_boelter_nusselt_f32,
        rm_htconv_gnielinski_nusselt_f32,
        rm_htconv_petukhov_friction_factor_f32,
        rm_htconv_sieder_tate_turbulent_nusselt_f32,
        rm_htconv_colburn_nusselt_f32,
        rm_htconv_petukhov_nusselt_f32,
        rm_htconv_hausen_nusselt_f32,
        rm_htconv_sieder_tate_laminar_nusselt_f32
    );

    #[test]
    fn range_and_error_codes() {
        let names = [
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
        for (i, n) in names.iter().enumerate() {
            assert_eq!(range_code(Some(n)), i32::try_from(i + 1).unwrap());
        }
        assert_eq!(range_code(None), 0);
        assert_eq!(range_code(Some("x")), 255);
        assert_eq!(
            error_code(&Error::OutOfRange { name: "pr" }, &["re", "pr"]),
            515
        );
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["re"]), 2);
        assert_eq!(tube_layout(1), Ok(TubeLayout::Staggered));
        assert_eq!(
            tube_layout(2),
            Err(Error::InvalidInput {
                name: "layout",
                reason: "must be 0 (aligned) or 1 (staggered)"
            })
        );
    }

    #[test]
    fn kind_names_and_version() {
        let text = |c: i32| {
            // SAFETY: the function returns a static zero-terminated string.
            unsafe { CStr::from_ptr(rm_htconv_error_kind_name(c)) }
                .to_str()
                .unwrap()
        };
        let want = [
            "ok",
            "invalid_input",
            "no_value",
            "out_of_range",
            "null_pointer",
            "panic",
            "unknown_error",
        ];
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
}
