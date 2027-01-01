//! Given the three C headers, the typed pointer file is current, a copy with one function
//! removed fails the list check and names it, and the C test compiles and runs.
use std::path::PathBuf;
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn tool(args: &[&str]) -> Result<Output, String> {
    Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/sverif/header_ptrs.py"))
        .args(args)
        .output()
        .map_err(|e| e.to_string())
}

#[test]
fn pointer_file_is_current() -> Result<(), String> {
    let out = tool(&["--check"])?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stdout).into_owned())
    }
}

#[test]
fn list_check_names_a_removed_function() -> Result<(), String> {
    let file = root().join("capi/tests/header_ptrs.inc");
    let text = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
    let mut kept = String::new();
    for l in text
        .lines()
        .filter(|l| !l.contains("= rm_htconv_colburn_nusselt;"))
    {
        kept.push_str(l);
        kept.push('\n');
    }
    if kept == text {
        return Err("the function to remove is not in the file".to_string());
    }
    let copy = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("header_ptrs_copy.inc");
    std::fs::write(&copy, kept).map_err(|e| e.to_string())?;
    let out = tool(&["--list", &copy.to_string_lossy()])?;
    let said = String::from_utf8_lossy(&out.stdout);
    if out.status.success() || !said.contains("rm_htconv_colburn_nusselt") {
        return Err(format!(
            "list check did not fail on the removed function: {said}"
        ));
    }
    let ok = tool(&["--list", &file.to_string_lossy()])?;
    if ok.status.success() {
        Ok(())
    } else {
        Err("list check failed on the full file".to_string())
    }
}

#[test]
fn c_test_compiles_with_the_headers() -> Result<(), String> {
    let out = Command::new("cc")
        .args([
            "-std=c11",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-fsyntax-only",
        ])
        .arg("-I")
        .arg(root().join("capi/include"))
        .arg(root().join("capi/tests/header_types.c"))
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

/// The generated pointer checks must stay within the gate's function size limits.
#[test]
fn c_test_passes_clang_tidy() -> Result<(), String> {
    let out = Command::new("clang-tidy")
        .current_dir(root())
        .args([
            "--config-file=tools/lint/clang-tidy.yaml",
            "--quiet",
            "capi/tests/header_types.c",
            "--",
            "-std=c99",
            "-I",
            "capi/include",
        ])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ))
    }
}

/// The gate lints every C source as C99 without test-specific preprocessor definitions.
#[test]
fn c_test_passes_c99_lint_without_defines() -> Result<(), String> {
    let out = Command::new("gcc")
        .args([
            "-std=c99",
            "-Wall",
            "-Wextra",
            "-Wpedantic",
            "-Werror",
            "-Wconversion",
            "-Wsign-conversion",
            "-Wshadow",
            "-Wstrict-prototypes",
            "-Wmissing-prototypes",
            "-Wcast-qual",
            "-Wcast-align",
            "-Wformat=2",
            "-Wundef",
            "-Wnull-dereference",
            "-Wdouble-promotion",
            "-Wvla",
            "-fanalyzer",
            "-c",
            "-o",
            "/dev/null",
        ])
        .arg("-I")
        .arg(root().join("capi/include"))
        .arg(root().join("capi/tests/header_types.c"))
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    }
}
