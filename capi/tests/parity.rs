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

/// Given number-form exports, keep the floating corpus inventory strict.
#[test]
fn floating_inventory_requires_plain_counterparts() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r#"
import runpy
check = runpy.run_path('tools/sverif/check_parity.py')['check_declarations']
plain = 'rm_htconv_concentric_cylinders_conductivity_ratio'
calls = {plain, plain + '_f32'}
forms = {plain + '_i64', plain + '_ratio'}
check(calls, calls)
check(calls | forms, calls)
for declarations, dispatch in (
    (calls | forms, {plain + '_f32'}),
    (calls | forms | {'rm_htconv_unknown_ratio'}, calls),
    (calls | forms | {'rm_htconv_unknown'}, calls),
    ({plain}, calls),
):
    try:
        check(declarations, dispatch)
    except AssertionError:
        pass
    else:
        raise AssertionError('incomplete inventory passed')
"#,
        ])
        .current_dir(root)
        .output()
        .expect("check the floating export inventory");
    assert!(output.status.success(), "{output:?}");
}
