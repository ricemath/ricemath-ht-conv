//! `tools/lint/check_fn_docs.py` passes on the crate and fails on a public function that lacks
//! a rustdoc section.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Runs the check on `root`; returns whether it passed and what it printed.
fn check(root: &Path) -> Option<(bool, String)> {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py");
    let Ok(out) = Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(root)
        .output()
    else {
        eprintln!("SKIP: python3 cannot start for function documentation tests");
        return None;
    };
    Some((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    ))
}

/// Writes `source` as `src/nested/lib.rs` of a new scratch root.
fn scratch(case: &str, source: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("fn-docs-{case}-{}", std::process::id()));
    std::fs::create_dir_all(root.join("src/nested")).unwrap();
    std::fs::write(root.join("src/nested/lib.rs"), source).unwrap();
    root
}

const FULL: &str = "\
/// Doc.
///
/// # Usage
/// # Errors
/// # Examples
/// # See also
#[cfg(any(
    unix,
    windows
))]
pub fn full(a: [u8; 2]) -> Result<u8, ()> {}

/// # Usage
/// # Examples
/// # See also
pub const fn plain<F: Fn() -> Result<u8, ()>>(f: F) -> u8 {}

pub(crate) fn internal() {}
";

#[test]
fn passes_on_the_crate() {
    let Some((ok, out)) = check(Path::new(env!("CARGO_MANIFEST_DIR"))) else {
        return;
    };
    assert!(ok, "{out}");
}

#[test]
fn passes_on_complete_docs() {
    let Some((ok, out)) = check(&scratch("full", FULL)) else {
        return;
    };
    assert!(ok, "{out}");
    assert!(out.contains("2 public functions"), "{out}");
}

#[test]
fn fails_on_each_missing_section() {
    for (case, section) in ["Usage", "Errors", "Examples", "See also"]
        .into_iter()
        .enumerate()
    {
        let source = FULL.replacen(&format!("/// # {section}\n"), "", 1);
        let Some((ok, out)) = check(&scratch(&format!("missing{case}"), &source)) else {
            return;
        };
        assert!(!ok, "{section}: {out}");
        assert!(out.contains("src/nested/lib.rs:"), "{out}");
        assert!(
            out.contains(&format!("full: missing # {section}\n")),
            "{out}"
        );
    }
}

#[test]
fn a_heading_inside_a_code_fence_does_not_count() {
    let source = "/// # Usage\n/// ```\n/// # Examples\n/// ```\n/// # See also\npub fn f() {}\n";
    let Some((ok, out)) = check(&scratch("fence", source)) else {
        return;
    };
    assert!(!ok, "{out}");
    assert!(
        out.contains("src/nested/lib.rs:6: f: missing # Examples\n"),
        "{out}"
    );
}

#[test]
fn fails_when_there_is_no_public_function() {
    let Some((ok, out)) = check(&scratch("empty", "fn f() {}\n")) else {
        return;
    };
    assert!(!ok, "{out}");
}
