//! Given/When/Then tests of `tools/check_ada_uncertain_coverage.py` on temporary copies.
#![cfg(unix)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn setup(tag: &str, ada_spec: &str) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("ada_cov_{}_{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("ada/src")).unwrap();
    let header = dir.join("calls.h");
    fs::write(
        &header,
        "int32_t rm_ht_conv_foo_nusselt_u(const rm_measured *re);\n\
         int32_t rm_ht_conv_foo_nusselt_propagate(const double *v);\n\
         int32_t rm_ht_conv_foo_nusselt_f32_u(const rm_measured_f32 *re);\n\
         int32_t rm_ht_conv_foo_nusselt_f32_propagate(const float *v);\n",
    )
    .unwrap();
    fs::write(dir.join("ada/src/a.ads"), ada_spec).unwrap();
    (header, dir.join("ada"))
}

fn run(header: &PathBuf, ada: &PathBuf) -> (Option<i32>, String) {
    let root = env!("CARGO_MANIFEST_DIR");
    let out = Command::new("python3")
        .args([
            "-I",
            &format!("{root}/tools/check_ada_uncertain_coverage.py"),
        ])
        .arg(header)
        .arg(ada)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// Given a header with one function (f64 and f32 forms) and an ada/ tree without it,
/// when the script runs, then it prints the name one time and exits 1.
#[test]
fn a_missing_form_is_reported() {
    if !tool_present("python3", "--version") {
        return;
    }
    let (h, a) = setup(
        "miss",
        "package P is\n   function Bar (X : Real) return Real;\nend P;\n",
    );
    assert_eq!(run(&h, &a), (Some(1), "foo_nusselt\n".to_string()));
}

/// Given an ada/ tree with a Measured form for the function, when the script runs,
/// then it prints nothing and exits 0.
#[test]
fn full_coverage_passes() {
    if !tool_present("python3", "--version") {
        return;
    }
    let (h, a) = setup(
        "full",
        "package P is\n   function Foo_Nusselt (Re : U.Measured) return U.Result;\nend P;\n",
    );
    assert_eq!(run(&h, &a), (Some(0), String::new()));
}

fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

/// Given a copy of the real ada/ tree, when one Measured form is removed from the copy,
/// then the check exits 1 and prints that name; the real tree is the same before and after.
#[test]
fn removing_one_form_from_a_copy_of_ada_fails_the_check() {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = std::env::temp_dir().join(format!("ada_cov_real_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let copy = dir.join("ada");
    copy_dir(&root.join("ada"), &copy);
    let header = dir.join("calls.h");
    fs::write(
        &header,
        "int32_t rm_ht_conv_gnielinski_nusselt_u(const rm_measured *re);\n",
    )
    .unwrap();
    assert_eq!(run(&header, &copy), (Some(0), String::new()));
    let spec = copy.join("src/ricemath_ht_conv-internal_turbulent.ads");
    let text = fs::read_to_string(&spec).unwrap();
    fs::write(&spec, text.replace("Measured", "Plain_Value")).unwrap();
    assert_eq!(
        run(&header, &copy),
        (Some(1), "gnielinski_nusselt\n".to_string())
    );
    let real =
        fs::read_to_string(root.join("ada/src/ricemath_ht_conv-internal_turbulent.ads")).unwrap();
    assert_eq!(real, text);
}

/// Given tools/gate.sh, when it is read, then it runs the check on the header and ada/,
/// and the script has `set -e`, so a non-zero exit of the check stops the gate.
#[test]
fn the_gate_runs_the_coverage_check() {
    let root = env!("CARGO_MANIFEST_DIR");
    let gate = fs::read_to_string(format!("{root}/tools/gate.sh")).unwrap();
    assert!(gate.contains(
        "\npython3 -I tools/check_ada_uncertain_coverage.py capi/include/ricemath_ht_conv_uncertain.h ada\n"
    ));
    assert!(gate.contains("set -euo pipefail"));
}
