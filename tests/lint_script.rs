//! Tests of `tools/lint.sh` in a temporary git repository with the script, two language folders
//! (`capi` and `wasm`) and a small PATH of its own with false linters. No real linter is needed.
//! The crate package has no tools/ folder, no git and no sh: then the tests pass with a message.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const TOOLS: [&str; 14] = [
    "git", "sh", "mktemp", "sort", "grep", "cut", "dirname", "rm", "cat", "touch", "tee", "sed",
    "env", "uniq",
];

fn find(tool: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(tool))
        .find(|p| p.is_file())
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A fake linter: it fails when a file that it gets as an argument contains BAD.
const FAKE: &str = "#!/bin/sh\nfor a in \"$@\"; do [ -f \"$a\" ] && grep -q BAD \"$a\" && exit 1; done\nexit 0\n";

struct Fixture {
    repo: PathBuf,
    bin: PathBuf,
}

impl Fixture {
    fn git(&self, args: &[&str]) {
        let out = Command::new(self.bin.join("git"))
            .args(args)
            .current_dir(&self.repo)
            .env("PATH", &self.bin)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    }

    fn lint(&self, args: &[&str]) -> (bool, String) {
        let out = Command::new(self.bin.join("sh"))
            .arg("tools/lint.sh")
            .args(args)
            .current_dir(&self.repo)
            .env("PATH", &self.bin)
            .env("HOME", &self.repo)
            .env("RICEMATH_JS_TOOLS", self.repo.join("no-js-tools"))
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        (out.status.success(), text)
    }
}

fn fixture(name: &str, with_cc: bool) -> Option<Fixture> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/lint.sh");
    if !script.is_file() {
        println!("lint script test skipped: tools/lint.sh is not in this package");
        return None;
    }
    let base = std::env::temp_dir().join(format!("htconv-lint-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let bin = base.join("bin");
    fs::create_dir_all(&bin).unwrap();
    for tool in TOOLS {
        match find(tool) {
            Some(real) => std::os::unix::fs::symlink(real, bin.join(tool)).unwrap(),
            None => {
                println!("lint script test skipped: {tool} is not on PATH");
                return None;
            }
        }
    }
    let fake_tools: &[&str] = if with_cc {
        &["cc", "c++", "node", "tsc"]
    } else {
        &["c++", "node", "tsc"]
    };
    for tool in fake_tools {
        write(&bin.join(tool), FAKE);
        fs::set_permissions(
            bin.join(tool),
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .unwrap();
    }
    let repo = base.join("repo");
    write(
        &repo.join("tools/lint.sh"),
        &fs::read_to_string(script).unwrap(),
    );
    write(&repo.join("capi/src/a.c"), "int a;\n");
    write(&repo.join("wasm/js/a.js"), "var a;\n");
    let f = Fixture { repo, bin };
    f.git(&["init", "-q"]);
    f.git(&["config", "user.email", "t@example.invalid"]);
    f.git(&["config", "user.name", "t"]);
    f.git(&["add", "-A"]);
    f.git(&["commit", "-q", "-m", "start"]);
    // The start commit counts as shared: no branch of its own has a change.
    f.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Some(f)
}

#[test]
fn clean_branch_names_no_language() {
    let Some(f) = fixture("clean", true) else {
        return;
    };
    let (ok, text) = f.lint(&[]);
    assert!(ok, "{text}");
    assert!(!text.contains("lint:"), "{text}");
}

#[test]
fn new_file_lints_only_its_language() {
    let Some(f) = fixture("new", true) else {
        return;
    };
    write(&f.repo.join("wasm/js/b.js"), "var b;\n");
    let (ok, text) = f.lint(&[]);
    assert!(ok, "{text}");
    assert!(text.contains("lint: wasm is done"), "{text}");
    assert!(!text.contains("capi"), "{text}");
}

#[test]
fn finding_exits_1_and_names_the_language() {
    let Some(f) = fixture("finding", true) else {
        return;
    };
    write(&f.repo.join("capi/src/b.c"), "BAD\n");
    let (ok, text) = f.lint(&[]);
    assert!(!ok, "{text}");
    assert!(text.contains("lint: capi has findings"), "{text}");
    assert!(!text.contains("wasm"), "{text}");
}

#[test]
fn missing_tool_fails() {
    let Some(f) = fixture("missing", false) else {
        return;
    };
    let (ok, text) = f.lint(&["capi"]);
    assert!(!ok, "{text}");
    assert!(text.contains("lint: capi has findings"), "{text}");
}
