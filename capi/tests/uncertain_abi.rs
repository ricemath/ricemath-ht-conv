//! Given the uncertainty header and shared support, the plain header is unchanged, the
//! measured layouts are frozen, two headers share the types, notes decode, the full gradient
//! propagates and seams classify.
use core::ffi::CStr;
use ricemath_ht_conv_capi::uncertain::*;
#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::{path::Path, process::Command};

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

fn text(note: i32) -> String {
    // SAFETY: the function returns a static zero-terminated string.
    unsafe { CStr::from_ptr(rm_ht_conv_note_text(note)) }
        .to_str()
        .unwrap_or("")
        .to_string()
}

#[cfg(unix)]
fn syntax(compiler: &str, std: &str, dir: &Path, file: &str) -> Result<(), String> {
    let out = Command::new(compiler)
        .args([
            std,
            "-Wall",
            "-Werror",
            "-fsyntax-only",
            "-I",
            concat!(env!("CARGO_MANIFEST_DIR"), "/include"),
            "-I",
        ])
        .arg(dir)
        .arg(dir.join(file))
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

/// Scenario: Preserve the plain C ABI.
#[cfg(unix)]
#[test]
fn plain_header_is_included_and_unchanged() {
    let new = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/include/ricemath_ht_conv_uncertain.h"
    ))
    .expect("header");
    assert!(new.contains("#include \"ricemath_htconv.h\""));
    // Later tasks may add exports. No line of the base header may change or go.
    if !tool_present("git", "--version") {
        return;
    }
    let out = Command::new("git")
        .args([
            "diff",
            "--unified=0",
            "cfc2f6f6",
            "--",
            concat!(env!("CARGO_MANIFEST_DIR"), "/include/ricemath_htconv.h"),
        ])
        .output()
        .expect("git");
    assert!(out.status.success());
    let diff = String::from_utf8_lossy(&out.stdout);
    let removed = diff
        .lines()
        .filter(|l| l.starts_with('-') && !l.starts_with("---"))
        .count();
    assert_eq!(
        removed, 0,
        "plain header lost or changed a line of the base commit cfc2f6f6"
    );
}

/// Scenario: Verify frozen measured layouts.
#[test]
fn rust_layouts_are_frozen() {
    use core::mem::{offset_of, size_of};
    assert_eq!(size_of::<RmMeasured>(), 16);
    assert_eq!(size_of::<RmMeasuredOut>(), 24);
    assert_eq!(size_of::<RmMeasuredF32>(), 8);
    assert_eq!(size_of::<RmMeasuredOutF32>(), 12);
    assert_eq!(offset_of!(RmMeasured, std_dev), 8);
    assert_eq!(offset_of!(RmMeasuredOut, note), 16);
    assert_eq!(offset_of!(RmMeasuredF32, std_dev), 4);
    assert_eq!(offset_of!(RmMeasuredOutF32, note), 8);
}

#[cfg(unix)]
const LAYOUT_C: &str = r#"#include "ricemath_ht_conv_uncertain.h"
#include <stddef.h>
typedef char s1[(sizeof(rm_measured) == 16 && offsetof(rm_measured, std_dev) == 8) ? 1 : -1];
typedef char s2[(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16) ? 1 : -1];
typedef char s3[(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4) ? 1 : -1];
typedef char s4[(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8) ? 1 : -1];
"#;

/// Scenario: Verify frozen measured layouts (C99 compile-time size and offset checks).
#[cfg(unix)]
#[cfg(not(target_env = "musl"))]
#[test]
fn c99_layouts_match() {
    if !tool_present("cc", "--version") {
        return;
    }
    let dir = std::env::temp_dir().join("rm_htconv_layout");
    fs::create_dir_all(&dir).expect("dir");
    fs::write(dir.join("t.c"), LAYOUT_C).expect("write");
    syntax("cc", "-std=c99", &dir, "t.c").expect("layouts");
}

#[cfg(unix)]
const OTHER_H: &str = r"#ifndef OTHER_H
#define OTHER_H
#include <stdint.h>
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
#endif
";

#[cfg(unix)]
const BODY: &str = r"static double take(rm_measured m) { return m.value + m.std_dev; }
int main(void) {
    rm_measured m = {1.0, 2.0}; rm_measured_out o = {1.0, 2.0, 0};
    rm_measured_f32 f = {1.0f, 2.0f}; rm_measured_out_f32 g = {1.0f, 2.0f, 0};
    (void)o; (void)f; (void)g; return take(m) == 3.0 ? 0 : 1;
}
";

/// Scenario: Share measured types across libraries.
#[cfg(unix)]
#[cfg(not(target_env = "musl"))]
#[test]
fn two_headers_in_either_order_compile_in_c_and_cpp() {
    if !tool_present("cc", "--version") || !tool_present("c++", "--version") {
        return;
    }
    let dir = std::env::temp_dir().join("rm_htconv_share");
    fs::create_dir_all(&dir).expect("dir");
    fs::write(dir.join("other.h"), OTHER_H).expect("write");
    for order in [
        "#include \"other.h\"\n#include \"ricemath_ht_conv_uncertain.h\"\n",
        "#include \"ricemath_ht_conv_uncertain.h\"\n#include \"other.h\"\n",
    ] {
        for (compiler, std, file) in [("cc", "-std=c99", "t.c"), ("c++", "-std=c++11", "t.cpp")] {
            fs::write(dir.join(file), format!("{order}{BODY}")).expect("write");
            syntax(compiler, std, &dir, file).expect("compiles");
        }
    }
}

/// Scenario: Decode uncertainty notes.
#[test]
fn note_text_distinguishes_kinds_and_inputs() {
    assert_eq!(text(0), "no report");
    let near = text(encode(RM_HTCONV_NOTE_NEAR_LIMIT, Some(2)));
    let na = text(encode(RM_HTCONV_NOTE_UNAVAILABLE, Some(2)));
    assert!(near.starts_with("near_limit") && near.contains("input 2"));
    assert!(na.starts_with("unavailable") && na.contains("input 2"));
    assert!(text(encode(1, Some(0))).contains("input 0"));
    assert_ne!(text(1), text(2));
    assert!(text(1).contains("no input named"));
    assert_eq!(encode(1, Some(0)), 257);
    assert_eq!(encode(2, None), 2);
    assert_eq!(text(-5), "unknown note");
}

/// Scenario: Propagate the full gradient.
#[test]
fn propagation_is_the_full_double_sum() {
    let g = [2.0, -3.0, 5.0];
    let u = [0.5, 0.25, 0.0];
    let id = propagate(&g, &u, None);
    assert!((id - (1.0_f64 + 0.5625).sqrt()).abs() < 1e-15);
    let r = [1.0, 0.5, 0.0, 0.5, 1.0, 0.0, 0.0, 0.0, 1.0];
    let want = (1.0_f64 + 0.5625 + 2.0 * (2.0 * -3.0 * 0.5 * 0.25 * 0.5)).sqrt();
    assert!((propagate(&g, &u, Some(&r)) - want).abs() < 1e-15);
    assert_eq!(propagate(&g, &[0.0; 3], Some(&r)), 0.0);
    assert_eq!(validate_correlation(&r, 3), Ok(()));
    assert!(validate_correlation(&[1.0, 2.0, 2.0, 1.0], 2).is_err());
    let not_psd = [1.0, 0.9, -0.9, 0.9, 1.0, 0.9, -0.9, 0.9, 1.0];
    assert!(validate_correlation(&not_psd, 3).is_err());
    assert_eq!(
        validate_inputs(&[1.0, 2.0], &[0.0, -1.0]),
        Err(encode(RM_HTCONV_BAD_STD_DEV, Some(1)))
    );
    assert_eq!(validate_inputs(&[f64::NAN], &[0.0]), Err(257));
    assert_eq!(
        near_limit(&[10.0, 5.0], &[1.0, 1.0], &[(0.0, 100.0), (4.0, 100.0)]),
        Some(1)
    );
    assert_eq!(near_limit(&[10.0], &[0.0], &[(10.0, 10.0)]), None);
}

/// Scenario: Classify seams using complete side gradients.
#[test]
fn seams_use_step_and_side_gradients() {
    let u = [1.0, 0.0];
    let a: &[f64] = &[1.0, 7.0];
    let b: &[f64] = &[2.0, 9.0];
    assert_eq!(classify_seam(0.0, &[a], &u, None), Seam::None);
    assert_eq!(classify_seam(0.01, &[a, b], &u, None), Seam::Corner);
    assert_eq!(classify_seam(0.0201, &[a, b], &u, None), Seam::Jump);
    assert_eq!(classify_seam(0.0, &[a, b], &[0.0, 0.0], None), Seam::Corner);
    assert_eq!(classify_seam(1e-30, &[a, b], &[0.0, 0.0], None), Seam::Jump);
    assert!(near_seam(1.9, 0.0, 1.0) && !near_seam(2.1, 0.0, 1.0) && !near_seam(0.0, 0.0, 0.0));
    assert_eq!(seam_step(3.0, 2.5), 0.5);
}

/// Scenario: Respect shared guardrails; outputs are written once, on success.
#[test]
fn outputs_are_written_once_on_success() {
    let mut o = RmMeasuredOut {
        value: -7.0,
        std_dev: -7.0,
        note: -7,
    };
    // SAFETY: `o` is a valid writable value; null is handled.
    unsafe { assert_eq!(commit(core::ptr::null_mut(), 1.0, 2.0, 0), 4) };
    // SAFETY: as above.
    unsafe { assert_eq!(commit(&raw mut o, 1.0, 2.0, 257), 0) };
    assert_eq!(
        o,
        RmMeasuredOut {
            value: 1.0,
            std_dev: 2.0,
            note: 257
        }
    );
    // SAFETY: as above.
    unsafe { assert_eq!(commit_unavailable(&raw mut o, Some(1)), 0) };
    assert!(o.value.is_nan() && o.std_dev.is_nan() && o.note == 2 + 512);
    let mut f = RmMeasuredOutF32 {
        value: 0.0,
        std_dev: 0.0,
        note: 0,
    };
    // SAFETY: as above.
    unsafe { assert_eq!(commit_f32(&raw mut f, 1.5, 0.25, 1), 0) };
    assert_eq!((f.value, f.std_dev, f.note), (1.5, 0.25, 1));
}
