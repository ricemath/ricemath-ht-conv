//! Compile the C shared-corpus consumer and its missing-function mutation.
use std::path::Path;
use std::process::Command;

#[test]
fn shared_rust_bits_and_missing_function() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let status = Command::new("python3")
        .args(["-I", "tools/sverif/check_parity.py"])
        .current_dir(root)
        .status()
        .expect("run the C exact-parity check");
    assert!(
        status.success(),
        "C exact parity or missing-function check failed"
    );
}
