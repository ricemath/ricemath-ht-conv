//! Contract checks for the C archive workflow. These tests need no network or YAML dependency.
use std::{fs, path::Path};

const RELEASE_GUARD: &str = "github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn read(path: &str) -> std::io::Result<String> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
}

fn pinned_actions(text: &str) -> bool {
    let actions: Vec<_> = text
        .lines()
        .filter_map(|line| line.trim().trim_start_matches("- ").strip_prefix("uses: "))
        .collect();
    actions.len() >= 3
        && actions.iter().all(|action| {
            action
                .split_whitespace()
                .next()
                .and_then(|v| v.split_once('@'))
                .is_some_and(|(_, pin)| {
                    pin.len() == 40 && pin.bytes().all(|b| b.is_ascii_hexdigit())
                })
        })
}

fn guarded_release(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let Some((settings, _)) = release.split_once("    steps:\n") else {
        return false;
    };
    settings
        .lines()
        .filter(|line| line.starts_with("    if:"))
        .eq([format!("    if: {RELEASE_GUARD}")]
            .iter()
            .map(String::as_str))
        && settings.contains("    needs: build\n")
        && !build.contains("gh release")
        && ["view", "create", "upload"]
            .iter()
            .all(|verb| release.contains(&format!("gh release {verb}")))
}

#[test]
fn c_archives_have_pins_targets_checksums_and_tag_only_release() {
    // Given the workflow, when inspected, then builds cover each target and release requires a tag push.
    let workflow = read(".github/workflows/c-release.yml").expect("read C release workflow");
    assert!(workflow.contains("tags: ['v*', 'c-v*']"));
    assert!(workflow.contains("  workflow_dispatch:\n"));
    assert!(workflow.contains("permissions:\n  contents: read\n"));
    assert!(workflow.contains("fail-fast: false"));
    assert!(pinned_actions(&workflow));
    assert!(guarded_release(&workflow));
    for target in TARGETS {
        assert!(
            workflow.contains(&format!("target: {target}")),
            "missing {target}"
        );
    }
    assert!(workflow.contains("sha256sum *.tar.gz *.zip > SHA256SUMS.txt"));
    assert!(workflow.contains("sha256sum -c SHA256SUMS.txt"));
    let docs = read("docs/c-api.md").expect("read C guide");
    for required in TARGETS.into_iter().chain([
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-ht-conv/releases",
        "ricemath-ht-conv-capi-<version>-<target>",
        ".tar.gz",
        ".zip",
        "sha256sum -c SHA256SUMS.txt",
    ]) {
        assert!(docs.contains(required), "missing {required}");
    }
}

#[test]
fn workflow_check_rejects_manual_publication_and_unpinned_actions() {
    // Given unsafe mutations, when checked, then manual publication and missing pins are rejected.
    let workflow = read(".github/workflows/c-release.yml").expect("read C release workflow");
    assert!(guarded_release(&workflow));
    for replacement in [
        "always()",
        "github.event_name == 'workflow_dispatch'",
        "startsWith(github.ref, 'refs/tags/v')",
    ] {
        assert!(!guarded_release(
            &workflow.replace(RELEASE_GUARD, replacement)
        ));
    }
    let checkout = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1";
    for replacement in ["actions/checkout@v7", "actions/checkout"] {
        assert!(!pinned_actions(&workflow.replace(checkout, replacement)));
    }
}

const PACK_CHECK: &str = r#"
import hashlib
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import tomllib
import zipfile
root = Path.cwd()
workflow = (root / '.github/workflows/c-release.yml').read_text()
def script(step):
    block = workflow.split('      - name: ' + step + '\n', 1)[1]
    body = block.split('        run: |\n', 1)[1].split('\n      - ', 1)[0]
    return '\n'.join(line[10:] for line in body.splitlines())
stage_script = script('Stage the archive files')
pack = script('Pack with stable entry order and timestamps').split("python - <<'PY'\n", 1)[1].rsplit('\nPY', 1)[0]
version = tomllib.loads((root / 'Cargo.toml').read_text())['package']['version']
expected_targets = ('x86_64-unknown-linux-gnu', 'aarch64-unknown-linux-gnu',
                    'x86_64-apple-darwin', 'aarch64-apple-darwin', 'x86_64-pc-windows-msvc')
(root / 'target/capi').mkdir(parents=True, exist_ok=True)
with tempfile.TemporaryDirectory(dir=root / 'target/capi') as directory:
    os.chdir(directory)
    Path('capi/include').mkdir(parents=True)
    for name in ('Cargo.toml', 'capi/Cargo.toml', 'capi/include/ricemath_htconv.h',
                 'capi/include/ricemath_ht_conv_uncertain.h', 'capi/include/ricemath_ht_conv_uncertain_calls.h',
                 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'):
        Path(name).write_bytes((root / name).read_bytes())
    os.environ.update(GITHUB_ENV=str(Path('env').resolve()),
                      LIB_CAPI_PACKAGE='ricemath-ht-conv-capi',
                      LIB_CAPI_FILE='ricemath_ht_conv_capi', LIB_HEADER='ricemath_htconv.h')
    header = Path('capi/include/ricemath_htconv.h').read_bytes()
    for target in expected_targets:
        shared = ('ricemath_ht_conv_capi.dll' if target.endswith('msvc') else
                  'libricemath_ht_conv_capi.dylib' if 'apple' in target else
                  'libricemath_ht_conv_capi.so')
        static = 'ricemath_ht_conv_capi.dll.lib' if target.endswith('msvc') else 'libricemath_ht_conv_capi.a'
        libraries = Path('target') / target / 'release'
        libraries.mkdir(parents=True)
        for name in (shared, static):
            (libraries / name).write_bytes(header)
        name = f'ricemath-ht-conv-capi-{version}-{target}'
        os.environ.update(TARGET=target, SHARED=shared, STATIC='ricemath_ht_conv_capi.lib' if target.endswith('msvc') else static,
                          PACKAGE=name, RUNNER_OS='Windows' if target.endswith('msvc') else 'Linux')
        subprocess.run(['bash', '-eu', '-c', stage_script], check=True)
        exec(pack, {})
        extension = '.zip' if target.endswith('msvc') else '.tar.gz'
        name = f'ricemath-ht-conv-capi-{version}-{target}'
        archive = Path('dist') / (name + extension)
        first = hashlib.sha256(archive.read_bytes()).digest()
        # Repack unchanged staged inputs to check stable metadata and compression headers.
        exec(pack, {})
        assert hashlib.sha256(archive.read_bytes()).digest() == first
        expected = {f'{name}/{path}' for path in
                    ('include/ricemath_htconv.h', 'include/ricemath_ht_conv_uncertain.h',
                     'include/ricemath_ht_conv_uncertain_calls.h', 'lib/' + shared, 'lib/' + static,
                     'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE')}
        packed = zipfile.ZipFile(archive) if extension == '.zip' else tarfile.open(archive)
        with packed:
            members = packed.namelist() if extension == '.zip' else [member.name for member in packed.getmembers() if member.isfile()]
            assert set(members) == expected
    os.chdir(root)
"#;
// Only on Linux: the workflow runs its own scripts on each system, and on Windows the `bash` that
// Rust finds is not the shell of the workflow.
#[cfg(target_os = "linux")]
#[test]
fn archive_scripts_pack_reproducibly() {
    // Given staged files, when the real workflow scripts run, then archives contain the required files and are stable.
    let Ok(result) = std::process::Command::new("python3")
        .args(["-c", PACK_CHECK])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .output()
    else {
        eprintln!("SKIP: python3 cannot start for offline archive script checks");
        return;
    };
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn c_archives_have_ten_entries_levels_and_no_fma() {
    // Given the workflow, when read, then it has 10 matrix entries, the level flags and the count 10.
    let workflow = read(".github/workflows/c-release.yml").expect("read C release workflow");
    let matrix = workflow
        .split("        include:\n")
        .nth(1)
        .and_then(|rest| rest.split("    runs-on:").next())
        .expect("matrix");
    assert_eq!(matrix.matches("          - target: ").count(), 10);
    assert_eq!(matrix.matches("level: baseline").count(), 6);
    for level in ["x86-64-v3", "x86-64-v4"] {
        assert_eq!(matrix.matches(&format!("level: {level}")).count(), 2);
    }
    assert!(matrix.contains("target: aarch64-pc-windows-msvc\n            os: windows-11-arm"));
    assert!(workflow.contains("RUSTFLAGS=\"-C target-cpu=$LEVEL -C target-feature=-fma\""));
    assert!(!workflow.contains("target-cpu=native"));
    assert!(workflow.contains("-arch=$arch -host_arch=$arch"));
    assert!(workflow.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(workflow.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(workflow.contains("built and not run"));
    assert!(workflow.contains("RICEMATH_HT_CONV_LIB=\"$PWD/$PACKAGE/lib/$SHARED\""));
    let docs = read("docs/c-api.md").expect("read C guide");
    let normal = docs.find("| Normal, recommended").expect("normal row");
    assert!(normal < docs.find("| Fixed level").expect("level row"));
    assert!(docs.contains("/lib64/ld-linux-x86-64.so.2 --help"));
}
