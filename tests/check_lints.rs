//! Regression tests for lint standard v1 enforcement.

use std::path::Path;
use std::process::Command;

/// Run a standard-library probe against the lint checker without importing project code.
fn probe(body: &str) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_lints.py");
    let Ok(output) = Command::new("python3")
        .args(["-I", "-c"])
        .arg(format!(
            "import pathlib, runpy, tempfile\nchecker = runpy.run_path({:?})\n{body}",
            script.to_str().unwrap()
        ))
        .output()
    else {
        eprintln!("SKIP: python3 cannot start for lint checker tests");
        return;
    };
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
fn brackets_in_attribute_strings_do_not_hide_exceptions() {
    // Given brackets in an attribute string, when R3 runs, then it sees every exception.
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
with tempfile.TemporaryDirectory() as tmp:
    root = pathlib.Path(tmp)
    (root / 'tools/lint').mkdir(parents=True)
    (root / 'tools/probe.py').write_text('')
    (root / 'tools/lint/ruff-baseline.toml').write_text(
        'extend = "ruff.toml"\n[lint.extend-per-file-ignores]\n')
    failed = (2, '', 'invalid configuration')
    scope = checker['rule_r5'].__globals__
    with patch('shutil.which', return_value='/ruff'), patch.dict(scope, spawn=lambda argv: failed):
        faults = checker['rule_r5'](root)
    assert faults, 'a failed Ruff invocation passed'
    assert any('invalid configuration' in fault for fault in faults), faults
"#,
    );
}

#[test]
fn only_the_gated_simd_module_can_expect_unsafe() {
    // Given the SIMD policy, when R1 checks mutations, then misplaced or missing rules fail.
    probe(
        r#"
source = pathlib.Path(checker['__file__']).resolve().parents[2]
with tempfile.TemporaryDirectory() as tmp:
    root = pathlib.Path(tmp)
    (root / 'src').mkdir()
    (root / 'Cargo.toml').write_text((source / 'Cargo.toml').read_text())
    original = (source / 'src/lib.rs').read_text()
    lib = root / 'src/lib.rs'
    lib.write_text(original)
    assert not checker['rule_r1'](root)
    for old, new in [
        ('#[cfg(feature = "simd")]', ''),
        ('#![cfg_attr(feature = "simd", deny(unsafe_code))]', ''),
        ('#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]', '#![deny(unsafe_code)]'),
    ]:
        assert old in original
        lib.write_text(original.replace(old, new))
        assert checker['rule_r1'](root), (old, new)
    lib.write_text(original)
    (root / 'src/other.rs').write_text(
        '#[expect(unsafe_code, reason = "wrong place")] fn other() {}')
    assert checker['rule_r1'](root)
"#,
    );
}
