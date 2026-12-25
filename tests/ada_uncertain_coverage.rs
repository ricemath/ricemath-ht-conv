//! Given/When/Then tests of `tools/check_ada_uncertain_coverage.py` on temporary copies.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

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
    let (h, a) = setup(
        "full",
        "package P is\n   function Foo_Nusselt (Re : U.Measured) return U.Result;\nend P;\n",
    );
    assert_eq!(run(&h, &a), (Some(0), String::new()));
}
