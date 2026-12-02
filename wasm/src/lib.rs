#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    fn text(buf: &[core::ffi::c_char]) -> String {
        buf.iter().take_while(|b| **b != 0).map(|b| char::from(b.to_ne_bytes()[0])).collect()
    }
    #[test]
    fn errors_and_state() {
        args_ptr(2);
        STATE.with_borrow_mut(|s| s.args = vec![-1.0, 0.7]);
        assert_eq!(run(4, false), 257);
        let mut expected = zero_detail();
        let mut out = capi::RmHtconvEstimate { value: 0.0, out_of_range: 0 };
        // SAFETY: independent, aligned local outputs are valid for writes.
        unsafe { capi::rm_htconv_colburn_nusselt(-1.0, 0.7, &mut out, &mut expected); }
        STATE.with_borrow(|s| { assert!(s.results.is_empty()); assert_eq!(s.detail, expected); assert_eq!(text(&s.detail.field), "re"); });
        for single in [false, true] {
            for (function, args, code, field) in [
                (0, vec![1e4, 0.7, 2.0], 769, "heat_flow"),
                (28, vec![2.0, 1e4, 0.7, 0.7, 1.0], 257, "layout"),
                (31, vec![], 100, ""), (4, vec![1.0], 100, ""),
                (28, vec![0.5, 1e4, 0.7, 0.7, 1.0], 100, ""),
                (29, vec![0.0, -1.0], 100, ""),
                (29, vec![0.0, 4294967296.0], 100, ""),
                (0, vec![1e4, 0.7, 2147483648.0], 100, ""),
                (29, vec![f64::NAN, 1.0], 100, ""),
                (29, vec![0.0, f64::INFINITY], 100, ""),
            ] {
                STATE.with_borrow_mut(|s| s.args = args);
                assert_eq!(run(function, single), code);
                STATE.with_borrow(|s| { assert!(s.results.is_empty()); assert_eq!(s.detail.code, code); assert_eq!(text(&s.detail.field), field); assert!(!text(&s.detail.reason).is_empty()); });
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
        assert_eq!(exports.len(), FUNCTION_NAMES.len());
        for (line, name) in exports.iter().zip(FUNCTION_NAMES) {
            assert!(line.contains(&format!(", rm_htconv_{},", name.to_str().unwrap())));
        }
        assert_eq!(kind_name(100), c"bad_call".as_ptr());
        assert_eq!(range_name(1), Some(c"re"));
        // SAFETY: the C API returns a static NUL-terminated version string.
        assert_eq!(unsafe { CStr::from_ptr(capi::rm_htconv_version()) }.to_str().unwrap(), ricemath_ht_conv::VERSION);
        assert_eq!(rm_htconv_wasm_function_count(), 31);
        assert_eq!(rm_htconv_wasm_function_name(31), 0);
        assert_eq!(rm_htconv_wasm_range_name(10), 0);
    }
}
