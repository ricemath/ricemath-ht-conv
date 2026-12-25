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

fn repo(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let t = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &t);
        } else {
            fs::copy(e.path(), &t).unwrap();
        }
    }
}

/// Given the real C header and ada/, when the check runs, then it prints nothing and exits 0.
#[test]
fn real_tree_is_covered() {
    let h = repo("capi/include/ricemath_ht_conv_uncertain.h");
    assert_eq!(run(&h, &repo("ada")), (Some(0), String::new()));
}

/// Given tools/gate.sh, when it is read, then it runs the check on the real header and ada/
/// without a guard that would swallow a non-zero exit (the gate uses `set -e`).
#[test]
fn gate_runs_the_check() {
    let gate = fs::read_to_string(repo("tools/gate.sh")).unwrap();
    assert!(gate.contains("set -euo pipefail"));
    let line = gate
        .lines()
        .find(|l| l.contains("check_ada_uncertain_coverage.py"))
        .expect("gate has no Ada coverage step");
    assert!(line.starts_with("python3 -I tools/check_ada_uncertain_coverage.py "));
    assert!(line.ends_with("capi/include/ricemath_ht_conv_uncertain.h ada"));
    assert!(!line.contains("||") && !line.contains("|"));
}

/// Given a copy of ada/ with one Measured form removed, when the check runs on the copy,
/// then it exits 1 and prints the removed name; the real ada/ is not changed.
#[test]
fn removed_form_fails_on_a_copy() {
    let dir = std::env::temp_dir().join(format!("ada_cov_real_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let copy = dir.join("ada");
    copy_dir(&repo("ada"), &copy);
    let h = repo("capi/include/ricemath_ht_conv_uncertain.h");
    // Find one Ada function with a Measured input and drop its spec lines in the copy.
    let mut done = None;
    let mut stack = vec![copy.clone()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else if done.is_none() && p.extension().is_some_and(|x| x == "ads") {
                let text = fs::read_to_string(&p).unwrap();
                let hit = text.match_indices("Measured").map(|(i, _)| i).find(|&i| {
                    let ls = text[..i].rfind('\n').map_or(0, |n| n + 1);
                    !text[ls..i].contains("--")
                });
                if let Some(i) = hit {
                    let start = text[..i].rfind("function ").unwrap_or(usize::MAX);
                    if start != usize::MAX && text[start..i].find(';').is_none() {
                        let name: String = text[start + 9..]
                            .chars()
                            .take_while(|c| c.is_alphanumeric() || *c == '_')
                            .collect();
                        let r = i + text[i..].find("return").unwrap();
                        let end = r + text[r..].find(';').unwrap() + 1;
                        let cut = format!("{}{}", &text[..start], &text[end..]);
                        fs::write(&p, cut).unwrap();
                        done = Some(name.to_lowercase());
                    }
                }
            }
        }
    }
    let name = done.expect("no Measured form found");
    let (code, out) = run(&h, &copy);
    assert_eq!(code, Some(1));
    assert!(out.lines().any(|l| l == name), "{name} not in {out:?}");
    assert_eq!(run(&h, &repo("ada")), (Some(0), String::new()));
}
