//! Test helper: skip a test when the program it needs is not installed.

use std::io::Write;

/// True when `program` starts. In the gate a missing program is an error, not a skip.
pub(crate) fn tool_present(program: &str, version_argument: &str) -> bool {
    let starts = std::process::Command::new(program)
        .arg(version_argument)
        .output()
        .is_ok_and(|o| o.status.success());
    assert!(
        starts || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "the gate needs {program}"
    );
    if !starts {
        // A failed write to stderr changes nothing for the test.
        let _ = writeln!(std::io::stderr(), "SKIP: {program} is not installed");
    }
    starts
}
