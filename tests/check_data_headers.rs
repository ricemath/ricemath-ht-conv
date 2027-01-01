//! Provenance checks include extension data, independently of manifest hashes.
use std::path::Path;
use std::process::Command;

#[test]
fn rejects_removed_generator_and_each_metadata_field() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let original = std::fs::read_to_string(root.join("tests/data/fin/fin.tsv")).unwrap();
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("data-header-{}.tsv", std::process::id()));
    for field in ["generator:", "version", "Python=", "mpmath=", "numpy=", "ht=", "date=", "precision="] {
        let broken = original.replacen(field, "removed", 1);
        std::fs::write(&scratch, broken).unwrap();
        let out = Command::new("python3").arg("-I").arg(root.join("tools/check_fixtures.py")).arg(&scratch).output().unwrap();
        assert!(!out.status.success(), "accepted missing {field}");
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(error.contains(scratch.file_name().unwrap().to_str().unwrap()), "{error}");
        assert!(error.contains("header"), "{error}");
    }
    std::fs::write(&scratch, &original).unwrap();
    let out = Command::new("python3").arg("-I").arg(root.join("tools/check_fixtures.py")).arg(&scratch).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn repository_data_headers_are_complete() {
    let out = Command::new("python3").arg("-I").arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_fixtures.py")).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}
