//! `tools/bibliography.py --check` passes on the crate and on a small good sample, and fails with the
//! name of the function and the reason for each fault of the register.

use std::path::{Path, PathBuf};
use std::process::Command;

const WORKS: &str = r#"
[smith2000]
kind = "book"
authors = ["Smith, A."]
title = "A Book"
year = 2000
checked = "no"
"#;

const FUNCTIONS: &str = r#"
["alpha"]
kind = "published"
method = "docs/methods/a.md#alpha"
refs = [{ work = "smith2000", locator = "eq. (1), p. 2", read = "direct", role = "formula" }]
"#;

const METHODS: &str = "# Methods\n\n## alpha\n\nAlpha calculates nothing.\n";
const SOURCE: &str = "/// Alpha.\npub fn alpha() {}\npub fn beta() {}\n";
const MISSING: &str = "beta\tnext part\n";
const FIRST: &str = "beta\n";

fn tool() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py")
}

/// Runs the tool on `root`; returns whether it passed and what it printed.
fn run(root: &Path, mode: &str) -> Option<(bool, String)> {
    let Ok(out) = Command::new("python3")
        .arg("-I")
        .arg(tool())
        .arg(mode)
        .arg("--root")
        .arg(root)
        .output()
    else {
        eprintln!("SKIP: python3 cannot start for the bibliography tests");
        return None;
    };
    Some((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    ))
}

/// Writes the good sample (and the files that `--write` gives when `generated`) to a new root.
fn sample(case: &str, generated: bool) -> Option<PathBuf> {
    let root =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bib-{case}-{}", std::process::id()));
    for dir in [
        "src",
        "docs/bibliography",
        "docs/methods",
        "docs/pages",
        "spec",
    ] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    let files = [
        ("src/a.rs", SOURCE),
        ("docs/bibliography/works.toml", WORKS),
        ("docs/bibliography/functions.toml", FUNCTIONS),
        ("docs/methods/a.md", METHODS),
        ("docs/missing-citations.txt", MISSING),
        ("docs/bibliography/first-gaps.txt", FIRST),
    ];
    for (name, text) in files {
        std::fs::write(root.join(name), text).unwrap();
    }
    if generated {
        let (ok, out) = run(&root, "--write")?;
        assert!(ok, "{out}");
    }
    Some(root)
}

/// Changes one file of a sample.
fn put(root: &Path, name: &str, text: &str) {
    std::fs::write(root.join(name), text).unwrap();
}

/// Asserts that the check fails and that its output has every text of `needles`.
fn fails(root: &Path, needles: &[&str]) {
    let Some((ok, out)) = run(root, "--check") else {
        return;
    };
    assert!(!ok, "the check passed but must fail: {out}");
    for needle in needles {
        assert!(out.contains(needle), "missing {needle:?} in: {out}");
    }
}

#[test]
fn passes_on_the_crate() {
    let Some((ok, out)) = run(Path::new(env!("CARGO_MANIFEST_DIR")), "--check") else {
        return;
    };
    assert!(ok, "{out}");
}

#[test]
fn passes_on_a_good_sample() {
    let Some(root) = sample("good", true) else {
        return;
    };
    let (ok, out) = run(&root, "--check").unwrap();
    assert!(ok, "{out}");
    let source = std::fs::read_to_string(root.join("src/a.rs")).unwrap();
    assert!(source.contains("/// # References"), "{source}");
}

#[test]
fn a_new_public_function_without_an_entry_fails() {
    let Some(root) = sample("noentry", true) else {
        return;
    };
    put(&root, "src/a.rs", &format!("{SOURCE}pub fn gamma() {{}}\n"));
    fails(&root, &["gamma: no entry"]);
}

#[test]
fn an_incomplete_function_must_be_in_the_gap_list() {
    let Some(root) = sample("gaplist", true) else {
        return;
    };
    let none = FUNCTIONS.replace(
        "locator = \"eq. (1), p. 2\", read = \"direct\"",
        "locator = \"missing\", read = \"none\"",
    );
    put(&root, "docs/bibliography/functions.toml", &none);
    fails(&root, &["alpha: is not complete"]);
    put(
        &root,
        "docs/missing-citations.txt",
        "alpha\tnot read\nbeta\tnext part\n",
    );
    fails(
        &root,
        &["alpha: is in docs/missing-citations.txt but not in first-gaps.txt"],
    );
}

#[test]
fn a_complete_function_in_the_gap_list_fails() {
    let Some(root) = sample("complete", true) else {
        return;
    };
    put(
        &root,
        "docs/missing-citations.txt",
        "alpha\twrong\nbeta\tnext part\n",
    );
    put(&root, "docs/bibliography/first-gaps.txt", "alpha\nbeta\n");
    fails(&root, &["alpha: is complete"]);
}

#[test]
fn a_gap_name_that_is_not_a_first_gap_fails() {
    let Some(root) = sample("firstgaps", true) else {
        return;
    };
    put(&root, "docs/bibliography/first-gaps.txt", "");
    fails(
        &root,
        &["beta: is in docs/missing-citations.txt but not in first-gaps.txt"],
    );
}

#[test]
fn a_name_that_is_not_in_src_fails() {
    let Some(root) = sample("nosrc", true) else {
        return;
    };
    put(
        &root,
        "docs/bibliography/functions.toml",
        &format!("{FUNCTIONS}\n[\"ghost\"]\nkind = \"same-as\"\nof = \"alpha\"\n"),
    );
    fails(&root, &["ghost", "no public function of this name"]);
}

#[test]
fn a_ref_without_a_work_fails() {
    let Some(root) = sample("nowork", true) else {
        return;
    };
    put(
        &root,
        "docs/bibliography/functions.toml",
        &FUNCTIONS.replace("smith2000", "nobody1999"),
    );
    fails(&root, &["nobody1999", "not in works.toml"]);
}

#[test]
fn a_missing_via_heading_or_locator_fails() {
    let Some(root) = sample("parts", true) else {
        return;
    };
    let via = FUNCTIONS.replace("read = \"direct\"", "read = \"via\"");
    put(&root, "docs/bibliography/functions.toml", &via);
    fails(&root, &["needs `via`"]);
    let heading = FUNCTIONS.replace("#alpha", "#nothing");
    put(&root, "docs/bibliography/functions.toml", &heading);
    fails(&root, &["heading `nothing` is missing"]);
    let locator = FUNCTIONS.replace("eq. (1), p. 2", "missing");
    put(&root, "docs/bibliography/functions.toml", &locator);
    fails(&root, &["needs a locator"]);
}

#[test]
fn a_made_file_is_written_and_not_compared() {
    let Some(root) = sample("differs", true) else {
        return;
    };
    put(&root, "docs/pages/bibliography.md", "edited by hand\n");
    let (ok, out) = run(&root, "--check").unwrap();
    assert!(ok, "{out}");
    let page = std::fs::read_to_string(root.join("docs/pages/bibliography.md")).unwrap();
    assert!(page.starts_with("# Bibliography"), "{page}");
}

#[test]
fn a_rustdoc_that_differs_fails() {
    let Some(root) = sample("rustdoc", true) else {
        return;
    };
    let source = std::fs::read_to_string(root.join("src/a.rs")).unwrap();
    put(
        &root,
        "src/a.rs",
        &source.replace("/// # References", "/// # Refs"),
    );
    fails(&root, &["src/a.rs: differs"]);
}

#[test]
fn a_spec_that_says_more_than_the_register_fails() {
    let Some(root) = sample("spec", true) else {
        return;
    };
    let spec = "citations:\n  - source: \"Smith\"\n    work: smith2000\n    locator: \"p. 1\"\n    read: direct\n";
    put(&root, "spec/a.yaml", spec);
    let (ok, out) = run(&root, "--check").unwrap();
    assert!(ok, "a spec within the register passes: {out}");
    let register = FUNCTIONS.replace(
        "locator = \"eq. (1), p. 2\", read = \"direct\"",
        "locator = \"missing\", read = \"none\"",
    );
    put(&root, "docs/bibliography/functions.toml", &register);
    put(
        &root,
        "docs/missing-citations.txt",
        "alpha\tnot read\nbeta\tnext part\n",
    );
    put(&root, "docs/bibliography/first-gaps.txt", "alpha\nbeta\n");
    fails(&root, &["spec may not say more than the register"]);
}
