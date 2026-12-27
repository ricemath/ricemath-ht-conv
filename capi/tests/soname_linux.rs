//! Linux only: the shared library names itself (SONAME), and a program linked with its full path
//! records only the short name, so it finds the library where it is installed.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_ht_conv_capi.so";

fn manifest() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn shared_library() -> PathBuf {
    // The test binary lives in <target>/<profile>/build/<pkg>/<hash>/out; the cdylib is built
    // into <target>/<profile>, which cargo test does not build for an integration test.
    let exe = std::env::current_exe().expect("test binary path");
    let (target_dir, release) = exe
        .ancestors()
        .find_map(|dir| match dir.file_name()?.to_str()? {
            "debug" => Some((dir.parent()?, false)),
            "release" => Some((dir.parent()?, true)),
            _ => None,
        })
        .expect("target profile folder");
    let mut build = Command::new("cargo");
    build
        .args(["build", "--offline", "-p", "ricemath-ht-conv-capi", "--lib"])
        .env("CARGO_TARGET_DIR", target_dir);
    if release {
        build.arg("--release");
    }
    let status = build.status().expect("cargo must run");
    assert!(status.success(), "building the shared library failed");
    let lib = target_dir
        .join(if release { "release" } else { "debug" })
        .join(SHORT);
    assert!(lib.exists(), "shared library not built: {}", lib.display());
    lib
}

fn readelf_dynamic(path: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf must run");
    assert!(out.status.success(), "readelf -d failed");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn needed_entries(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| line.split('[').nth(1)?.strip_suffix(']').map(str::to_owned))
        .collect()
}

#[test]
fn soname_is_the_short_name() {
    let lib = shared_library();
    let dynamic = readelf_dynamic(&lib);
    let soname = dynamic
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .and_then(|line| line.split('[').nth(1)?.strip_suffix(']').map(str::to_owned));
    assert_eq!(soname.as_deref(), Some(SHORT), "SONAME of {}", lib.display());
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() {
    let lib = shared_library();
    let out_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let prog = out_dir.join("soname_smoke");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Werror", "-I"])
        .arg(manifest().join("include"))
        .arg(manifest().join("tests/smoke.c"))
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&prog)
        .status()
        .expect("cc must run");
    assert!(status.success(), "cc failed to link with the full path");
    let needed = needed_entries(&readelf_dynamic(&prog));
    assert!(needed.iter().any(|n| n == SHORT), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
}
