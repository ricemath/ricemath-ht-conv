//! Offline contract checks for the platform workflows and installed wheel replay.
use std::{fs, path::Path};

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

#[test]
fn workflows_are_local_pinned_and_portable() {
    // Given all workflows, when inspected, then actions are pinned and runners and flags are portable.
    for entry in
        fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows")).unwrap()
    {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "yml") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        for retired in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
            assert!(!text.contains(retired), "{}: {retired}", path.display());
        }
        for action in text
            .lines()
            .filter_map(|line| line.trim().trim_start_matches("- ").strip_prefix("uses: "))
        {
            assert!(!action.contains(".github/workflows/"));
            let (_, pin) = action
                .split_whitespace()
                .next()
                .unwrap()
                .split_once('@')
                .unwrap();
            assert_eq!(pin.len(), 40);
            assert!(pin.bytes().all(|b| b.is_ascii_hexdigit()));
        }
    }
}

#[test]
fn platform_workflows_use_the_pinned_template_and_library_values() {
    // Given the copied template, when adapted, then matrices and library values match this library.
    for file in ["release-ci.yml", "wheels.yml", "c-release.yml"] {
        let template = read(&format!("docs/sources/ci-template/{file}"));
        let workflow = read(&format!(".github/workflows/{file}"));
        assert!(template.contains("ricemath-roots"));
        assert!(!workflow.contains("ricemath-roots"));
        assert!(!workflow.contains("pyrmathroots"));
        assert!(workflow.contains("LIB_CAPI_PACKAGE: ricemath-ht-conv-capi"));
        for setting in [
            "GIT_CONFIG_COUNT",
            "GIT_CONFIG_KEY_0",
            "GIT_CONFIG_VALUE_0",
            "GIT_CONFIG_KEY_1",
            "GIT_CONFIG_VALUE_1",
        ] {
            assert!(workflow.contains(setting));
        }
        for line in template.lines().filter(|line| {
            line.contains("os:")
                || line.contains("runner: [")
                || line.contains("-unknown-")
                || line.contains("-linux-")
                || line.contains("image:")
        }) {
            assert!(workflow.contains(line), "{file}: missing {line}");
        }
    }
    let release = read(".github/workflows/release-ci.yml");
    for required in [
        "  native:",
        "  musl:",
        "  emulated:",
        "tags: ['v*']",
        "workflow_dispatch:",
        "LIB_CRATE: ricemath-ht-conv",
        "LIB_CAPI_FILE: ricemath_ht_conv_capi",
    ] {
        assert!(release.contains(required), "missing {required}");
    }
    assert!(read(".github/workflows/c-release.yml").contains("LIB_HEADER: ricemath_htconv.h"));
    assert!(read("docs/ci-template.md").contains("15fc77b485c44db343662499f8178473234f911f"));
}

#[test]
fn wheels_replay_this_library_and_preserve_trusted_publishing() {
    // Given each wheel build, when tested, then it replays this library's fixtures before publishing.
    let workflow = read(".github/workflows/wheels.yml");
    let (build, publish) = workflow.split_once("\n  publish:\n").unwrap();
    assert!(!build.contains("catalog"));
    assert!(!build.contains("wheel_replay.py"));
    assert_eq!(build.matches("python/tests/test_replay.py").count(), 2);
    assert_eq!(build.matches("RICEMATH_HT_CONV_REQUIRE_PYO3=1").count(), 2);
    assert_eq!(build.matches("RICEMATH_HT_CONV_RESULTS=").count(), 2);
    assert_eq!(
        build.matches("--example \"$LIB_REPLAY_EXAMPLE\"").count(),
        2
    );
    assert!(build.contains("LIB_REPLAY_EXAMPLE: fixture_results"));
    assert!(build.contains("LIB_PYTHON_PACKAGE: pyrmathhtconv"));
    assert!(build.contains("LIB_WASM_PACKAGE: ricemath-ht-conv-wasm"));
    assert!(build.contains("RUSTUP_TOOLCHAIN=stable"));
    assert!(!build.contains("id-token:"));
    for required in [
        "name: publish to PyPI",
        "needs: wheels",
        "name: pypi",
        "url: https://pypi.org/p/pyrmathhtconv",
        "id-token: write",
        "contents: read",
        "startsWith(github.ref, 'refs/tags/py-v')",
        "Check that the version of python/pyproject.toml equals the tag",
        "Check that every file in dist is a pyrmathhtconv wheel",
        "dist/pyrmathhtconv-*)",
        "packages-dir: dist",
    ] {
        assert!(publish.contains(required), "missing {required}");
    }
}

#[test]
fn wheels_source_package_and_free_threaded_jobs_upload_extra_artifacts() {
    // Given wheels.yml, when read, then sdist and freethreaded upload only extra- artifacts.
    let workflow = read(".github/workflows/wheels.yml");
    let (_, extra) = workflow.split_once("\n  sdist:\n").unwrap();
    assert!(extra.contains("\n  freethreaded:\n"));
    assert!(extra.contains("name: extra-sdist"));
    assert!(extra.contains("name: extra-freethreaded-${{ matrix.python }}-${{ matrix.os }}"));
    assert!(!extra.contains("name: wheels-"));
    assert!(extra.contains("--no-default-features --features free-threaded"));
    let sdist_job = extra.split_once("\n  freethreaded:\n").unwrap().0;
    assert!(
        !sdist_job.contains("_lib/"),
        "the sdist job builds or copies no C library"
    );
    assert!(!sdist_job.contains("-p \"$LIB_CAPI_PACKAGE\""));
}

#[test]
fn nuget_workflow_publishes_only_on_a_version_tag_from_the_nuget_environment() {
    // Given nuget.yml, when read, then only a v* tag publishes, from the nuget environment, with pinned actions.
    let workflow = read(".github/workflows/nuget.yml");
    assert!(workflow.contains("tags: ['v*']"));
    assert!(workflow.contains("environment: nuget"));
    assert_eq!(workflow.matches("dotnet nuget push").count(), 1);
    let (before, publish) = workflow.split_once("  publish:").unwrap();
    assert!(!before.contains("nuget push"));
    assert!(publish.contains("startsWith(github.ref, 'refs/tags/v')"));
    assert!(publish.contains("--skip-duplicate"));
    assert!(publish.contains("NUGET_API_KEY is not set"));
    for platform in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
    ] {
        assert!(workflow.contains(&format!("rid: {platform}")), "{platform}");
    }
    assert!(!workflow.contains("uses: ricemath/"));
}
