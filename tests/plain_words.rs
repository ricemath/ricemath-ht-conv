//! Checks for the plain-word text and its repository gate step.

use std::path::Path;
use std::process::Command;

/// Repository checks do not run in the crate archive, which has no site or tools.
fn repository_root() -> Option<&'static Path> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join(".git").exists() && !root.join("tools").is_dir() {
        return None;
    }
    Some(root)
}

#[test]
fn checker_rejects_missing_empty_copied_and_repeated_texts() {
    // Given invalid texts, when the checker self-test runs, then each fault is detected.
    let Some(root) = repository_root() else {
        return;
    };
    let output = Command::new("python3")
        .args(["-I", "-c"])
        .arg("import runpy; runpy.run_path('tools/check_plain_words.py')['self_test']()")
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn function_pages_have_plain_word_texts() {
    // Given the function pages, when the checker runs, then no text is missing or copied.
    let Some(root) = repository_root() else {
        return;
    };
    let output = Command::new("python3")
        .args(["-I", "tools/check_plain_words.py"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("check_plain_words: ok,"));
}

#[test]
fn scaled_text_is_short_and_the_gate_runs_the_checker() {
    // Given the scaled page, when its text and gate part are read, then the required form holds.
    let Some(root) = repository_root() else {
        return;
    };
    let page = std::fs::read_to_string(root.join("docs/pages/plain-words/part-1.md")).unwrap();
    assert_eq!(page.matches("### ").count(), 1);
    assert!(page.contains("### scaled\n"));
    let text = page.split_once("**In plain words:** ").unwrap().1.trim();
    assert!(text.starts_with("Gives "));
    assert!(text.contains("Use it "));
    assert!(text.split_whitespace().count() <= 45);
    assert!((2..=3).contains(&text.matches('.').count()));
    let step = std::fs::read_to_string(root.join("tools/gate.d/96-plain-words.sh")).unwrap();
    assert!(
        step.lines()
            .any(|line| line == "python3 -I tools/check_plain_words.py")
    );
}
