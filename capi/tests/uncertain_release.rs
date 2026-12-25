//! Given the release headers and the documented C example, when the example is built and run,
//! then both headers are staged by the workflow and the example reports a note after status 0.
#![cfg(all(unix, not(target_env = "musl")))]
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[test]
fn example_checks_note_and_workflow_ships_headers() {
    // Scenarios: Ship the optional header; Demonstrate a valid result with a warning.
    let flow =
        std::fs::read_to_string(root().join(".github/workflows/c-release.yml")).expect("flow");
    assert!(flow.contains("ricemath_ht_conv_uncertain.h"));
    assert!(flow.contains("ricemath_ht_conv_uncertain_calls.h"));
    let header = std::fs::read_to_string(root().join("capi/include/ricemath_ht_conv_uncertain.h"))
        .expect("h");
    assert!(header.contains("inspect note"));
    if !tool_present("cc", "--version") {
        return;
    }
    let build = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--release",
            "-p",
            "ricemath-ht-conv-capi",
        ])
        .current_dir(root())
        .status()
        .expect("cargo");
    assert!(build.success());
    let dir = root().join("target/capi");
    std::fs::create_dir_all(&dir).expect("dir");
    let exe = dir.join("uncertain_example");
    let cc = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(root().join("capi/examples/uncertain_example.c"))
        .arg(root().join("target/release/libricemath_ht_conv_capi.a"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .expect("cc");
    assert!(
        cc.status.success(),
        "{}",
        String::from_utf8_lossy(&cc.stderr)
    );
    let run = Command::new(&exe).output().expect("run");
    assert!(run.status.success());
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(text.contains("measured "), "{text}");
    assert!(text.contains("warning: near_limit"), "{text}");
}
