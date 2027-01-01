//! Focused Python number-form tests, callable through the project's Rust test runner.

#[test]
fn generated_type_overloads() -> Result<(), Box<dyn core::error::Error>> {
    let root = env!("CARGO_MANIFEST_DIR");
    if !std::path::Path::new(root)
        .join("python/tests/number_types.py")
        .exists()
    {
        return Ok(()); // The published Rust package omits Python bindings.
    }
    let output = std::process::Command::new("pyright")
        .current_dir(root)
        .env("PYTHONPATH", format!("{root}/python"))
        .args([
            "python/pyrmathhtconv/__init__.pyi",
            "python/tests/number_types.py",
        ])
        .output();
    let Ok(output) = output else {
        return Ok(()); // No pyright on PATH: the package check cannot run here.
    };
    assert!(
        output.status.success(),
        "Generated type hints failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    Ok(())
}

#[test]
fn python_number_forms() -> Result<(), Box<dyn core::error::Error>> {
    let root = env!("CARGO_MANIFEST_DIR");
    if !std::path::Path::new(root)
        .join("python/tests/test_number_forms.py")
        .exists()
    {
        return Ok(()); // The published Rust package omits Python bindings.
    }
    let status = std::process::Command::new("python3")
        .current_dir(root)
        .env("PYTHONPATH", format!("{root}/python"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .args([
            "-m",
            "pytest",
            "-q",
            "-p",
            "no:cacheprovider",
            "python/tests/test_number_forms.py",
            "python/tests/test_replay.py",
        ])
        .status();
    let Ok(status) = status else {
        return Ok(()); // No python3 on PATH: the package check cannot run here.
    };
    assert!(
        status.success(),
        "Python number forms or fixture replay failed"
    );
    Ok(())
}
