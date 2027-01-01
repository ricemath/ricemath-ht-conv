//! Focused Python number-form tests, callable through the project's Rust test runner.

#[test]
fn python_number_forms() -> Result<(), Box<dyn std::error::Error>> {
    let root = env!("CARGO_MANIFEST_DIR");
    let status = std::process::Command::new("python3")
        .current_dir(root)
        .env("PYTHONPATH", format!("{root}/python"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .args([
            "-m", "pytest", "-q", "-p", "no:cacheprovider",
            "python/tests/test_number_forms.py",
        ])
        .status()?;
    assert!(status.success(), "Python number forms failed");
    Ok(())
}
