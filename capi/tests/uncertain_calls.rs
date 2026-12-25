//! Given the C99 test `uncertain_calls.c`, when it is built against the static library and run
//! on `tests/data/uncertain_reference.tsv`, then every in-scope function passes both call forms
//! in both precisions: coverage, reference replay, linked and exact inputs, errors with
//! unchanged outputs, near-limit notes, corners and four concurrent threads.
#![cfg(all(unix, not(target_env = "musl")))]
use core::time::Duration;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Scenarios: Cover every in-scope C function; Replay the uncertainty reference in C; Handle
/// linked and exact inputs; Leave outputs untouched on errors; Warn when an input crosses its
/// limit; Return a consistent corner gradient; Isolate results across four threads; Respect C
/// export guardrails (the run is under one minute).
#[test]
fn c99_uncertainty_calls_pass() {
    if !tool_present("cc", "--version") {
        return;
    }
    let start = Instant::now();
    let build = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--release",
            "-p",
            "ricemath-ht-conv-capi",
        ])
        .current_dir(root())
        .status()
        .expect("cargo runs");
    assert!(build.success(), "library build");
    let dir = root().join("target/capi");
    std::fs::create_dir_all(&dir).expect("dir");
    let exe = dir.join("uncertain_calls_test");
    let cc = Command::new("cc")
        .args([
            "-std=c99",
            "-D_POSIX_C_SOURCE=200809L",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-I",
        ])
        .arg(root().join("capi/include"))
        .arg("-I")
        .arg(root().join("capi/tests"))
        .arg(root().join("capi/tests/uncertain_calls.c"))
        .arg(root().join("target/release/libricemath_ht_conv_capi.a"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .expect("cc runs");
    assert!(
        cc.status.success(),
        "{}",
        String::from_utf8_lossy(&cc.stderr)
    );
    let run = Command::new(&exe)
        .arg(root().join("tests/data/uncertain_reference.tsv"))
        .output()
        .expect("test runs");
    let text = String::from_utf8_lossy(&run.stdout);
    let shown: Vec<&str> = text.lines().take(40).collect();
    assert!(run.status.success(), "{}", shown.join("\n"));
    assert!(text.starts_with("ok "), "{text}");
    assert!(
        start.elapsed() < Duration::from_secs(60),
        "under one minute"
    );
}

/// Guardrail: the generated files are current (run `python3 -I tools/gen_capi_uncertain.py`).
#[test]
fn generated_files_are_current() {
    if !tool_present("python3", "--version") {
        return;
    }
    let status = Command::new("python3")
        .args(["-I", "tools/gen_capi_uncertain.py", "--check"])
        .current_dir(root())
        .status()
        .expect("python runs");
    assert!(status.success(), "tools/gen_capi_uncertain.py --check");
}
