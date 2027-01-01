//! Focused Python number-form tests, callable through the project's Rust test runner.

#[test]
fn rust_package_needs_no_python_tools() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("python/pyrmathhtconv/_numbers.py").exists() {
        return; // The published Rust package omits Python bindings.
    }
    let package = root
        .join("target/python-number-forms-package")
        .join(std::process::id().to_string());
    // Cargo includes python/tests, but omits the binding and its type stubs.
    std::fs::create_dir_all(package.join("python/tests")).expect("create package layout");
    let executable = package.join(format!("bridge-tests{}", std::env::consts::EXE_SUFFIX));
    let compiled = std::process::Command::new("rustc")
        .args(["--edition=2024", "--test"])
        .arg(root.join("tests/python_number_forms.rs"))
        .arg("-o")
        .arg(&executable)
        .env("CARGO_MANIFEST_DIR", &package)
        .output()
        .expect("rustc is required to test the packaged bridge");
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr),
    );
    let ran = std::process::Command::new(executable)
        .args(["--exact", "python_number_forms", "generated_type_overloads"])
        .env("PATH", "")
        .output()
        .expect("run packaged bridge tests without Python tools");
    assert!(
        ran.status.success(),
        "{}{}",
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr),
    );
    assert!(String::from_utf8_lossy(&ran.stdout).contains("2 passed; 0 failed"));
}

#[test]
fn generated_type_overloads() {
    let root = env!("CARGO_MANIFEST_DIR");
    if !std::path::Path::new(root)
        .join("python/pyrmathhtconv/__init__.pyi")
        .exists()
    {
        return; // The published Rust package omits Python bindings.
    }
    let output = std::process::Command::new("pyright")
        .current_dir(root)
        .env("PYTHONPATH", format!("{root}/python"))
        .args([
            "python/pyrmathhtconv/__init__.pyi",
            "python/tests/number_types.py",
        ])
        .output()
        .expect("pyright is required to check the Python binding type hints");
    assert!(
        output.status.success(),
        "Generated type hints failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

#[test]
fn python_number_forms() {
    let root = env!("CARGO_MANIFEST_DIR");
    if !std::path::Path::new(root)
        .join("python/pyrmathhtconv/_numbers.py")
        .exists()
    {
        return; // The published Rust package omits Python bindings.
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
        ])
        .status()
        .expect("python3 is required to test the Python bindings");
    assert!(status.success(), "Python number forms failed");
}
