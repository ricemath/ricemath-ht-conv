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
    let mut count = 0;
    for line in text.lines() {
        let trimmed = line.trim().strip_prefix("- ").unwrap_or(line.trim());
        if let Some(action) = trimmed.strip_prefix("uses: ") {
            count += 1;
            let Some((_, revision)) = action
                .split_whitespace()
                .next()
                .and_then(|v| v.split_once('@'))
            else {
                return false;
            };
            if revision.len() != 40 || !revision.bytes().all(|b| b.is_ascii_hexdigit()) {
                return false;
            }
        }
    }
    count >= 3
}

fn guarded_release(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let Some((settings, _)) = release.split_once("    steps:\n") else {
        return false;
    };
    let conditions: Vec<_> = settings
        .lines()
        .filter_map(|line| line.strip_prefix("    if: "))
        .collect();
    conditions == [RELEASE_GUARD]
        && settings.contains("    needs: build\n")
        && !build.contains("gh release")
        && release.contains("gh release view")
        && release.contains("gh release create")
        && release.contains("gh release upload")
}

#[test]
fn c_archives_have_pins_targets_checksums_and_tag_only_release() {
    // Given the workflow, when inspected, then builds cover each target and release requires a tag push.
    let workflow = read(".github/workflows/c-release.yml").expect("read C release workflow");
    assert!(workflow.contains("tags: [\"v*\", \"c-v*\"]"));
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
    assert!(workflow.contains(checkout));
    for replacement in [
        "actions/checkout@v7",
        "actions/checkout@3d3c42e",
        "actions/checkout",
    ] {
        assert!(!pinned_actions(&workflow.replace(checkout, replacement)));
    }
}

#[test]
fn prebuilt_archive_docs_give_targets_names_and_verification() {
    // Given the C guide, when read, then users can select and verify a prebuilt archive.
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
pack = script('Stage and pack the archive')
validate = script('Check version and archive set')
os.environ['GIT_DIR'] = subprocess.check_output(['git', 'rev-parse', '--absolute-git-dir'], text=True).strip()
version = tomllib.loads((root / 'Cargo.toml').read_text())['package']['version']
expected_targets = ('x86_64-unknown-linux-gnu', 'aarch64-unknown-linux-gnu',
                    'x86_64-apple-darwin', 'aarch64-apple-darwin', 'x86_64-pc-windows-msvc')

def accepts(tag):
    os.environ['GITHUB_REF_NAME'] = tag
    try:
        exec(validate, {})
    except SystemExit:
        return False
    return True

(root / 'target/capi').mkdir(parents=True, exist_ok=True)
with tempfile.TemporaryDirectory(dir=root / 'target/capi') as directory:
    os.chdir(directory)
    Path('capi/include').mkdir(parents=True)
    for name in ('Cargo.toml', 'capi/Cargo.toml', 'capi/include/ricemath_htconv.h',
                 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'):
        Path(name).write_bytes((root / name).read_bytes())
    os.environ['GITHUB_ENV'] = str(Path('env').resolve())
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
        os.environ.update(TARGET=target, SHARED=shared)
        exec(pack, {})
        extension = '.zip' if target.endswith('msvc') else '.tar.gz'
        name = f'ricemath-ht-conv-capi-{version}-{target}'
        archive = Path('dist') / (name + extension)
        first = hashlib.sha256(archive.read_bytes()).digest()
        # Repack unchanged staged inputs to check stable metadata and compression headers.
        stage = Path('stage') / name
        stage.rename(Path('stage') / (name + '-first'))
        exec(pack, {})
        assert hashlib.sha256(archive.read_bytes()).digest() == first
        expected = {f'{name}/{path}' for path in
                    ('include/ricemath_htconv.h', 'lib/' + shared, 'lib/' + static,
                     'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE')}
        packed = zipfile.ZipFile(archive) if extension == '.zip' else tarfile.open(archive)
        with packed:
            members = packed.namelist() if extension == '.zip' else packed.getnames()
            assert set(members) == expected
    assert accepts('v' + version)
    assert accepts('c-v' + version)
    assert not accepts('v0.0.0-invalid')
    archive.rename(archive.with_suffix('.missing'))
    assert not accepts('v' + version)
    archive.with_suffix('.missing').rename(archive)
    os.chdir(root)
"#;
#[test]
fn archive_scripts_pack_reproducibly_and_reject_invalid_releases() {
    // Given staged files, when the real workflow scripts run, then archives are stable and invalid releases fail.
    let result = std::process::Command::new("python3")
        .args(["-c", PACK_CHECK])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .output()
        .expect("Python runs the offline workflow script checks");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
