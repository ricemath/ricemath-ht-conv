//! Given each `_ratio` and `_i64` form of the C library, when it is called with the example of
//! docs/number-forms.tsv, then it gives the result of the plain function. Edge cases: 2^53 + 1,
//! a denominator of 0 and a value above the range of `f32`. The coverage test fails when the header
//! lacks a form of the list.

const BIG: i64 = 9_007_199_254_740_993;

/// One function, its ratio form and its integer form, called with the example of the list.
macro_rules! case {
    ($plain:ident, $ratio:ident, $int:ident, [$($f:expr),+], [$(($n:expr, $d:expr)),+], [$(($i:expr, $x:expr)),+]) => {{
        let mut want = ricemath_ht_conv_capi::RmHtconvEstimate { value: 0.0_f64, out_of_range: 0 };
        let mut got = ricemath_ht_conv_capi::RmHtconvEstimate { value: 0.0_f64, out_of_range: 0 };
        // SAFETY: `want` is valid for one write and the null detail is allowed.
        let plain = unsafe { ricemath_ht_conv_capi::$plain($($f,)+ &raw mut want, core::ptr::null_mut()) };
        // SAFETY: `got` is valid for one write and the null detail is allowed.
        let ratio = unsafe { ricemath_ht_conv_capi::$ratio($(ricemath_ht_conv_capi::RmRatio { num: $n, den: $d },)+ &raw mut got, core::ptr::null_mut()) };
        assert_eq!(ratio, plain, stringify!($ratio));
        assert_eq!(got, want, stringify!($ratio));
        let mut whole_want = ricemath_ht_conv_capi::RmHtconvEstimate { value: 0.0_f64, out_of_range: 0 };
        let mut whole_got = ricemath_ht_conv_capi::RmHtconvEstimate { value: 0.0_f64, out_of_range: 0 };
        // SAFETY: `whole_want` is valid for one write and the null detail is allowed.
        let plain = unsafe { ricemath_ht_conv_capi::$plain($($x,)+ &raw mut whole_want, core::ptr::null_mut()) };
        // SAFETY: `whole_got` is valid for one write and the null detail is allowed.
        let int = unsafe { ricemath_ht_conv_capi::$int($($i,)+ &raw mut whole_got, core::ptr::null_mut()) };
        assert_eq!(int, plain, stringify!($int));
        assert_eq!(whole_got, whole_want, stringify!($int));
    }};
}

#[path = "number_forms/cases.rs"]
mod cases;

fn root(path: &str) -> std::io::Result<String> {
    std::fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR")))
}

#[test]
fn an_integer_that_f64_cannot_hold_is_an_error() {
    let mut out = ricemath_ht_conv_capi::RmHtconvEstimate {
        value: 7.0_f64,
        out_of_range: 0,
    };
    // SAFETY: `out` is valid for one write and the null detail is allowed.
    let code = unsafe {
        ricemath_ht_conv_capi::rm_htconv_petukhov_friction_factor_i64(
            BIG,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 1 + 256, "invalid input at argument 0");
    assert!(
        (out.value - 7.0).abs() < f64::EPSILON,
        "an error leaves out as it was"
    );
    // A ratio is rounded one time: 2^53 + 1 over 1 gives the result of the nearest `f64`.
    let mut want = ricemath_ht_conv_capi::RmHtconvEstimate {
        value: 0.0_f64,
        out_of_range: 0,
    };
    // SAFETY: `want` is valid for one write and the null detail is allowed.
    let a = unsafe {
        ricemath_ht_conv_capi::rm_htconv_petukhov_friction_factor(
            9_007_199_254_740_992.0,
            &raw mut want,
            core::ptr::null_mut(),
        )
    };
    // SAFETY: `out` is valid for one write and the null detail is allowed.
    let b = unsafe {
        ricemath_ht_conv_capi::rm_htconv_petukhov_friction_factor_ratio(
            ricemath_ht_conv_capi::RmRatio { num: BIG, den: 1 },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!((a, want), (b, out));
}

#[test]
fn an_integer_that_f64_holds_above_2_pow_53_is_exact() {
    let mut want = ricemath_ht_conv_capi::RmHtconvEstimate {
        value: 0.0_f64,
        out_of_range: 0,
    };
    let mut got = ricemath_ht_conv_capi::RmHtconvEstimate {
        value: 0.0_f64,
        out_of_range: 0,
    };
    let even = BIG - 1;
    // SAFETY: `want` is valid for one write and the null detail is allowed.
    let a = unsafe {
        ricemath_ht_conv_capi::rm_htconv_petukhov_friction_factor(
            9_007_199_254_740_992.0,
            &raw mut want,
            core::ptr::null_mut(),
        )
    };
    // SAFETY: `got` is valid for one write and the null detail is allowed.
    let b = unsafe {
        ricemath_ht_conv_capi::rm_htconv_petukhov_friction_factor_i64(
            even,
            &raw mut got,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(a, b);
    assert_eq!(got, want);
}

#[test]
fn a_denominator_of_zero_is_an_error() {
    let mut out = ricemath_ht_conv_capi::RmHtconvEstimate {
        value: 0.0_f64,
        out_of_range: 0,
    };
    // SAFETY: `out` is valid for one write and the null detail is allowed.
    let code = unsafe {
        ricemath_ht_conv_capi::rm_htconv_petukhov_friction_factor_ratio(
            ricemath_ht_conv_capi::RmRatio { num: 1, den: 0 },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 1 + 256);
}

#[test]
fn a_value_above_the_range_of_f32_is_an_error() {
    let mut out = ricemath_ht_conv_capi::RmHtconvEstimate {
        value: 0.0_f32,
        out_of_range: 0,
    };
    let above = f32::MAX * 2.0;
    assert!(above.is_infinite());
    // SAFETY: `out` is valid for one write and the null detail is allowed.
    let code = unsafe {
        ricemath_ht_conv_capi::rm_htconv_petukhov_friction_factor_f32(
            above,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_ne!(code, 0);
}

#[test]
fn the_header_has_each_form_of_the_list() -> std::io::Result<()> {
    let header = root("capi/include/ricemath_htconv.h")?;
    let source = root("capi/src/lib.rs")?;
    let mut found = 0;
    for line in root("docs/number-forms.tsv")?.lines().skip(1) {
        let cells: Vec<&str> = line.split('\t').collect();
        let tail = format!("::{},", cells[1]);
        let Some(export) = source.lines().find(|l| {
            l.starts_with("export! { floats")
                && l.contains(&format!("ricemath_ht_conv::{}{tail}", cells[0]))
        }) else {
            continue;
        };
        let core = export
            .find(&format!("ricemath_ht_conv::{}", cells[0]))
            .expect("core path");
        let name = export[..core]
            .trim_end_matches(", ")
            .rsplit(", ")
            .next()
            .expect("name")
            .trim_end_matches("_f32");
        for (column, suffix) in [(5, "_ratio"), (6, "_i64")] {
            if cells[column] != "-" {
                assert!(
                    header.contains(&format!("int32_t {name}{suffix}(")),
                    "{name}{suffix}"
                );
                found += 1;
            }
        }
    }
    assert!(found >= 100, "found {found} forms");
    Ok(())
}

#[test]
fn the_page_explains_each_skipped_form() -> std::io::Result<()> {
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/gen_capi_forms.py", "--skipped"])
        .current_dir(format!("{}/..", env!("CARGO_MANIFEST_DIR")))
        .output()?;
    assert!(output.status.success());
    let page = root("docs/c-api.md")?;
    let readme = root("capi/README.md")?;
    assert!(readme.contains("## Number types"));
    let skipped = String::from_utf8(output.stdout).expect("UTF-8 generator output");
    for line in skipped.lines() {
        let (name, reason) = line.split_once('\t').expect("name and reason");
        assert!(
            page.contains(&format!("| `{name}` | {reason} |")),
            "no page explanation for {name}"
        );
        assert!(
            readme.contains(&format!("| `{name}` | {reason} |")),
            "no README explanation for {name}"
        );
    }
    Ok(())
}
