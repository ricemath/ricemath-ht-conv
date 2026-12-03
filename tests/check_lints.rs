//! Regression tests for lint standard v1 enforcement.

use std::path::Path;
use std::process::Command;

/// Run a standard-library probe against the lint checker without importing project code.
fn probe(body: &str) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_lints.py");
    let output = Command::new("python3")
        .args(["-I", "-c"])
        .arg(format!(
            "import pathlib, runpy, tempfile\nchecker = runpy.run_path({:?})\n{body}",
            script.to_str().unwrap()
        ))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn nested_exceptions_are_counted_and_each_needs_a_reason() {
    // Given nested lint attributes, when R3/R4 run, then every exception is checked.
    probe(
        r#"
with tempfile.TemporaryDirectory() as tmp:
    root = pathlib.Path(tmp)
    source = root / 'probe.rs'
    source.write_text('''#[cfg_attr(test, expect(dead_code), expect(unused_imports, reason = "why"))]
fn probe() {}
''')
    faults, counts = checker['rule_r3_r4'](root)
    assert counts == {'probe.rs': 2}, counts
    assert any('without reason' in fault for fault in faults), faults
    source.write_text('''#[cfg_attr(test, expect(dead_code, reason = "why"), expect(unused_imports, reason = "why"))]
fn probe() {}
''')
    faults, counts = checker['rule_r3_r4'](root)
    assert not faults, faults
    assert counts == {'probe.rs': 2}, counts
"#,
    );
}

#[test]
fn brackets_in_exception_reasons_do_not_hide_attributes() {
    // Given a reason containing brackets, when R3 runs, then it still sees the full attribute.
    probe(
        r#"
with tempfile.TemporaryDirectory() as tmp:
    root = pathlib.Path(tmp)
    (root / 'probe.rs').write_text('''#[cfg_attr(feature = "slice ] boundary", expect(dead_code, reason = "why"))]
fn probe() {}
''')
    faults, counts = checker['rule_r3_r4'](root)
    assert not faults, faults
    assert counts == {'probe.rs': 1}, counts
"#,
    );
}

#[test]
fn a_failed_ruff_invocation_cannot_pass_the_baseline_check() {
    // Given an unavailable Ruff configuration, when R5 invokes Ruff, then it reports failure.
    probe(
        r#"
from unittest.mock import patch
import subprocess
with tempfile.TemporaryDirectory() as tmp:
    root = pathlib.Path(tmp)
    (root / 'tools/lint').mkdir(parents=True)
    (root / 'tools/probe.py').write_text('')
    (root / 'tools/lint/ruff-baseline.toml').write_text(
        'extend = "ruff.toml"\n[lint.extend-per-file-ignores]\n')
    failed = subprocess.CompletedProcess([], 2, '', 'invalid configuration')
    with patch('shutil.which', return_value='/ruff'), patch('subprocess.run', return_value=failed):
        faults = checker['rule_r5'](root)
    assert faults, 'a failed Ruff invocation passed'
    assert any('invalid configuration' in fault for fault in faults), faults
"#,
    );
}
