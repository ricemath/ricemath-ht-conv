//! Numbered calls of the uncertainty forms of the C library (`_propagate`, independent inputs).
//! The caller passes the plain argument list (fixed choices and real values in the C order) and
//! one standard deviation for each real input. The result list is: value, standard deviation,
//! note, then the gradient with one entry for each real input.
use super::{RM_HTCONV_WASM_BAD_CALL, bad, argument};
use ricemath_ht_conv_capi::{self as capi, RmHtconvErrorDetail};

/// The most real inputs of one function.
pub const MAX_INPUTS: usize = 8;

macro_rules! ucall {
    ($export:ident, 0, 0, $pre:expr, $post:expr, $v:expr, $s:expr, $ov:expr, $os:expr, $on:expr, $og:expr, $d:expr) => {
        capi::uncertain_calls::$export($v, $s, core::ptr::null(), $ov, $os, $on, $og, $d)
    };
    ($export:ident, 1, 0, $pre:expr, $post:expr, $v:expr, $s:expr, $ov:expr, $os:expr, $on:expr, $og:expr, $d:expr) => {
        capi::uncertain_calls::$export($pre, $v, $s, core::ptr::null(), $ov, $os, $on, $og, $d)
    };
    ($export:ident, 0, 1, $pre:expr, $post:expr, $v:expr, $s:expr, $ov:expr, $os:expr, $on:expr, $og:expr, $d:expr) => {
        capi::uncertain_calls::$export($v, $s, core::ptr::null(), $ov, $os, $on, $og, $post, $d)
    };
}
macro_rules! utable {
    ($(($number:literal, $export:ident, $n:literal, $pre:tt, $post:tt)),+ $(,)?) => {
        /// Calls the numbered `_propagate` export; returns value, deviation, note and gradient.
        /// # Errors
        /// Returns the C status, or 100 for an invalid count, number or integer argument.
        pub fn call_u(function: u32, args: &[f64], sds: &[f64], detail: &mut RmHtconvErrorDetail) -> Result<([f64; 3], [f64; MAX_INPUTS]), i32> {
            match function {
                $($number => {
                    if args.len() != $n + $pre + $post || sds.len() != $n {
                        return Err(bad(detail, "wrong argument count"));
                    }
                    let mut it = args.iter().copied();
                    let mut choice = 0_i32;
                    if $pre == 1 { choice = argument::<i32>(it.next().unwrap_or(0.0), detail)?; }
                    let mut values = [0.0_f64; $n];
                    for v in &mut values { *v = it.next().unwrap_or(0.0); }
                    if $post == 1 { choice = argument::<i32>(it.next().unwrap_or(0.0), detail)?; }
                    let (mut value, mut std_dev, mut note) = (0.0_f64, 0.0_f64, 0_i32);
                    let mut grad = [0.0_f64; MAX_INPUTS];
                    // SAFETY: every pointer is to an independent local of the stated length.
                    let code = unsafe {
                        ucall!($export, $pre, $post, choice, choice, values.as_ptr(), sds.as_ptr(),
                            &raw mut value, &raw mut std_dev, &raw mut note, grad.as_mut_ptr(), detail)
                    };
                    if code == 0 { Ok(([value, std_dev, f64::from(note)], grad)) } else { Err(code) }
                },)+
                _ => Err(bad(detail, "unknown function number")),
            }
        }
    };
}
include!("uncertain_table.inc");

/// A bad-call status for a function with no uncertainty form.
pub const NO_FORM: i32 = RM_HTCONV_WASM_BAD_CALL;
