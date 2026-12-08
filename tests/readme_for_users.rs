//! Checks that README.md (the crates.io page) is written for users of the crate.

const README: &str = include_str!("../README.md");

fn heading_position(heading: &str) -> Option<usize> {
    README.lines().position(|line| line.trim_end() == heading)
}

// Given README.md, when its first line is read, then it is the crate name only.
#[test]
fn first_line_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-ht-conv"));
}

// Given README.md, when the line after the title is read, then it is a description paragraph.
#[test]
fn description_comes_after_the_title() {
    let first_text = README.lines().skip(1).find(|line| !line.trim().is_empty());
    let first_text = first_text.unwrap_or_default();
    assert!(!first_text.starts_with('#'), "{first_text}");
    assert!(first_text.contains("Nusselt number"), "{first_text}");
}

// Given README.md, when its headings are found, then Install, Example and Citations are in order.
#[test]
fn main_headings_are_in_order() {
    let install = heading_position("## Install").expect("## Install");
    let example = heading_position("## Example").expect("## Example");
    let citations = heading_position("## Citations and licence").expect("## Citations and licence");
    assert!(install < example && example < citations);
    if let Some(other) = heading_position("## Other languages") {
        assert!(example < other);
    }
}

// Given README.md, when searched, then it has the cargo add command before the example.
#[test]
fn install_has_cargo_add() {
    let at = README
        .find("cargo add ricemath-ht-conv")
        .expect("cargo add");
    let example = README.find("\n## Example\n").expect("## Example");
    assert!(at < example);
    assert!(README.contains("ricemath-ht-conv = \"0.1\""));
}

// Given README.md, when searched, then no text about the work on the repository is in it.
#[test]
fn no_factory_text() {
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README.md contains {text:?}");
    }
}

// Given README.md, when Other languages is read, then each language has a header, status and link.
#[test]
fn each_language_has_a_section() {
    let other = README
        .split("\n## Other languages\n")
        .nth(1)
        .expect("## Other languages");
    let other = other.split("\n## ").next().unwrap_or_default();
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let mut last = 0;
    for (header, document) in languages {
        let start = other
            .find(&format!("{header}\n"))
            .unwrap_or_else(|| panic!("{header}"));
        assert!(start >= last, "{header} is out of order");
        last = start;
        let body = other[start + header.len()..]
            .split("\n### ")
            .next()
            .unwrap_or_default();
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{header} has no status"
        );
        assert!(
            body.contains(&format!("[{document}]({document})")),
            "{header} has no link"
        );
    }
}

// Given README.md, when each rust block is taken, then tests/doc_examples.rs holds a runnable copy.
#[test]
fn every_rust_block_has_a_runnable_copy() {
    let tests = include_str!("doc_examples.rs");
    let mut blocks = 0;
    for block in README.split("```rust\n").skip(1) {
        let body = block.split("\n```").next().unwrap_or_default();
        for line in body.lines().filter(|line| !line.starts_with("use ")) {
            if !line.is_empty() {
                assert!(
                    tests.contains(&format!("    {line}\n")),
                    "no runnable copy: {line}"
                );
            }
        }
        blocks += 1;
    }
    assert!(blocks >= 1);
}
