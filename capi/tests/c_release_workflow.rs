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

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
        .unwrap_or_else(|error| std::panic::panic_any(format!("{path}: {error}")))
}

fn pinned_actions(text: &str) -> bool {
    let mut count = 0;
    for line in text.lines() {
        if let Some(action) = line.trim().strip_prefix("- uses: ") {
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
    let workflow = read(".github/workflows/c-release.yml");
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
    for required in [
        "cargo build --offline --locked --release --target",
        "-p ricemath-ht-conv-capi",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "capi/include/ricemath_htconv.h",
        "sha256sum",
        "sha256sum -c SHA256SUMS.txt",
        "--clobber",
        "contents: write",
        "${{ secrets.GITHUB_TOKEN }}",
        "capi/Cargo.toml",
        "Cargo.toml",
    ] {
        assert!(workflow.contains(required), "missing {required}");
    }
}

#[test]
fn workflow_check_rejects_manual_publication_and_unpinned_actions() {
    // Given unsafe mutations, when checked, then manual publication and missing pins are rejected.
    let workflow = read(".github/workflows/c-release.yml");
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
    let docs = read("docs/c-api.md");
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-ht-conv/releases",
        "ricemath-ht-conv-capi-<version>-<target>",
        ".tar.gz",
        ".zip",
        "sha256sum -c SHA256SUMS.txt",
    ]
    .into_iter()
    .chain(TARGETS)
    {
        assert!(docs.contains(required), "missing {required}");
    }
}
