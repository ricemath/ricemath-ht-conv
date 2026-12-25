//! Given each C example block of docs/c-api.md, when it is built and run, then its output equals
//! the text block that follows it.
#![cfg(all(unix, not(target_env = "musl")))]

#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

#[cfg(unix)]
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[cfg(unix)]
/// Pairs of (c source, expected output): a `c` block directly followed by a `text` block.
fn pairs(page: &str) -> Vec<(String, String)> {
    let mut blocks: Vec<(String, String, usize, usize)> = Vec::new();
    let mut open: Option<(String, String, usize)> = None;
    for (n, line) in page.lines().enumerate() {
        if let Some((lang, body, start)) = open.take() {
            if line == "```" {
                blocks.push((lang, body, start, n));
            } else {
                open = Some((lang, body + line + "\n", start));
            }
        } else if let Some(lang) = line.strip_prefix("```") {
            open = Some((lang.to_string(), String::new(), n));
        }
    }
    let mut out = Vec::new();
    for pair in blocks.windows(2) {
        if let [a, b] = pair {
            if a.0 == "c" && b.0 == "text" && b.2 <= a.3 + 2 {
                out.push((a.1.clone(), b.1.clone()));
            }
        }
    }
    out
}

#[cfg(unix)]
fn library() -> std::io::Result<PathBuf> {
    let lib = root().join("target/release/libricemath_ht_conv_capi.a");
    if !lib.exists() {
        let status = Command::new("cargo")
            .args([
                "build",
                "--offline",
                "--locked",
                "--release",
                "-j",
                "2",
                "-p",
                "ricemath-ht-conv-capi",
            ])
            .current_dir(root())
            .status()?;
        assert!(status.success(), "library build");
    }
    Ok(lib)
}

#[cfg(unix)]
#[cfg(not(target_env = "musl"))]
#[test]
fn c_api_page_examples_print_what_the_page_shows() {
    if !tool_present("cc", "--version") {
        return;
    }
    if !tool_present("cc", "--version") {
        return;
    }
    let page = fs::read_to_string(root().join("docs/c-api.md")).expect("page");
    let found = pairs(&page);
    assert!(found.len() >= 50, "found {} example pairs", found.len());
    let lib = library().expect("library build runs");
    let dir = root().join("target/capi/doc_examples");
    fs::create_dir_all(&dir).expect("dir");
    for (i, (code, expected)) in found.iter().enumerate() {
        let source = if code.contains("int main") {
            code.clone()
        } else {
            let head = "#include <stdio.h>\n#include <stdint.h>\n#include \"ricemath_htconv.h\"\n";
            format!("{head}int main(void)\n{}\n{code}return 0;\n{}\n", "{", "}")
        };
        let c_file = dir.join(format!("ex{i}.c"));
        let exe = dir.join(format!("ex{i}"));
        fs::write(&c_file, source).expect("write");
        let build = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Werror", "-I"])
            .arg(root().join("capi/include"))
            .arg(&c_file)
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()
            .expect("cc runs");
        assert!(
            build.status.success(),
            "example {i} does not build:\n{code}\n{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let run = Command::new(&exe).output().expect("example runs");
        assert!(run.status.success(), "example {i} fails:\n{code}");
        assert_eq!(
            String::from_utf8_lossy(&run.stdout),
            *expected,
            "example {i}:\n{code}"
        );
    }
}
