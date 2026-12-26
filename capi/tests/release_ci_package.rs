//! Contract checks: release-ci.yml tests the unpacked crate package in the jobs native, musl (Alpine)
//! and emulated. These tests need no network or YAML dependency.
use std::{fs, path::Path};

fn read(path: &str) -> std::io::Result<String> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
}

/// The text of one top-level job: from its header line to the next job header.
fn job<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let header = format!("\n  {name}:\n");
    let start = text.find(&header)? + 1;
    let rest = &text[start..];
    let end = rest
        .match_indices("\n  ")
        .find(|(at, _)| {
            rest[at + 3..]
                .chars()
                .next()
                .is_some_and(|c| c != ' ' && *at > 0)
                && rest[at + 3..]
                    .lines()
                    .next()
                    .is_some_and(|line| line.ends_with(':'))
        })
        .map_or(rest.len(), |(at, _)| at);
    rest.get(..end)
}

fn unpacked_package_steps(text: &str, name: &str) -> bool {
    let Some(body) = job(text, name) else {
        return false;
    };
    body.contains("cargo package --no-verify --allow-dirty --locked --config \"$LIB_CORE_PATCH\"")
        && body.contains("expected exactly one")
        && body.contains("tar -xzf")
        && body.contains("vendor/generated/num-core")
}

// Given release-ci.yml, when the jobs are read, then each of them tests the unpacked package.
#[test]
fn native_musl_and_emulated_jobs_test_the_unpacked_package() -> std::io::Result<()> {
    let text = read(".github/workflows/release-ci.yml")?;
    for name in ["native", "musl", "emulated"] {
        assert!(unpacked_package_steps(&text, name), "{name}");
    }
    assert!(text.contains(
        "LIB_CORE_PATCH: 'patch.crates-io.ricemath-core.path=\"vendor/generated/num-core\"'"
    ));
    Ok(())
}

// Given the native job, when read, then the workspace tests leave out the crate, the test uses
// --release, and the Windows folder goes through cygpath -u.
#[test]
fn native_job_excludes_the_crate_and_converts_the_windows_folder() -> std::io::Result<()> {
    let text = read(".github/workflows/release-ci.yml")?;
    let native = job(&text, "native").unwrap_or_default();
    assert!(native.contains("cargo test --release --locked --workspace --exclude \"$LIB_CRATE\""));
    assert!(native.contains("cygpath -u"));
    assert!(native.contains("cargo test --release --config \"$LIB_CORE_PATCH\""));
    Ok(())
}

// Given the Alpine job, when read, then it uses sh and the package folder of CARGO_TARGET_DIR.
#[test]
fn musl_job_uses_sh_and_the_package_folder() -> std::io::Result<()> {
    let text = read(".github/workflows/release-ci.yml")?;
    let musl = job(&text, "musl").unwrap_or_default();
    assert!(musl.contains("sh -eu -c"));
    assert!(musl.contains("\"${CARGO_TARGET_DIR:-target}/package/$LIB_CRATE\"-*.crate"));
    assert!(musl.contains("--workspace --exclude \"$LIB_CRATE\""));
    assert!(musl.contains("cargo test --release --config \"$LIB_CORE_PATCH\""));
    Ok(())
}

// Given the emulated job, when read, then cross tests the unpacked folder with CROSS_CONFIG, and
// the cross.toml file has a table for each target and the native runner for s390x and powerpc64le.
#[test]
fn emulated_job_runs_cross_with_the_full_path_of_cross_toml() -> std::io::Result<()> {
    let text = read(".github/workflows/release-ci.yml")?;
    let emulated = job(&text, "emulated").unwrap_or_default();
    assert!(emulated.contains("CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml"));
    assert!(emulated.contains("cross test --release --target ${{ matrix.target }}"));
    let cross = read(".github/cross.toml")?;
    let targets: Vec<&str> = emulated
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- "))
        .filter(|name| name.contains("-unknown-linux-"))
        .collect();
    assert_eq!(targets.len(), 5);
    for target in targets {
        let table = format!("[target.{target}]\n");
        let at = cross.find(&table).unwrap_or(usize::MAX);
        assert_ne!(at, usize::MAX, "{target}");
        let body = cross[at + table.len()..]
            .split('[')
            .next()
            .unwrap_or_default();
        let native = target.starts_with("s390x") || target.starts_with("powerpc64le");
        assert_eq!(body.contains("runner = \"native\""), native, "{target}");
    }
    Ok(())
}
