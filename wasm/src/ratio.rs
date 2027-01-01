//! Numbered calls of the `_ratio` forms of the C library. The caller passes a numerator and a
//! denominator (two `i64`) for each real input, in the C order. The result is value and range code.
use super::bad;
use ricemath_ht_conv_capi::{self as capi, RmHtconvErrorDetail, RmRatio};

macro_rules! rtable {
    ($(($number:literal, $export:ident, [$($a:ident),+])),+ $(,)?) => {
        /// Calls the numbered `_ratio` export; returns value and range code.
        /// # Errors
        /// Returns the C status, or 100 for an invalid count or number.
        pub(crate) fn call_ratio(function: u32, args: &[i64], detail: &mut RmHtconvErrorDetail) -> Result<[f64; 2], i32> {
            match function {
                $($number => {
                    let mut pairs = args.chunks_exact(2).filter_map(|p| match *p {
                        [num, den] => Some(RmRatio { num, den }),
                        _ => None,
                    });
                    if args.len() != 2 * [$(stringify!($a)),+].len() {
                        return Err(bad(detail, "wrong argument count"));
                    }
                    $(let $a = pairs.next().unwrap_or(RmRatio { num: 0, den: 1 });)+
                    let mut out = capi::RmHtconvEstimate { value: 0.0_f64, out_of_range: 0 };
                    // SAFETY: independent local estimate and caller-borrowed detail are valid for writes.
                    let code = unsafe { capi::$export($($a,)+ &mut out, detail) };
                    if code == 0 { Ok([out.value, f64::from(out.out_of_range)]) } else { Err(code) }
                },)+
                _ => Err(bad(detail, "unknown function number")),
            }
        }
    };
}
include!("ratio_table.inc");
