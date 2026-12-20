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

// Given README.md, when its start is read, then the Languages line and a description come before Install.
#[test]
fn languages_and_description_come_before_install() {
    let mut text = README
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty());
    let languages = text.next().unwrap_or_default();
    assert!(
        languages.starts_with("**Languages:** [Rust]("),
        "{languages}"
    );
    let description = text.next().unwrap_or_default();
    assert!(!description.starts_with('#'), "{description}");
    assert!(description.contains("heat"), "{description}");
    let install = heading_position("## Install").expect("## Install");
    assert!(install > 2);
}

// Given README.md, when its headings are found, then they are in the planned order.
#[test]
fn main_headings_are_in_order() {
    let headings = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in headings {
        let at = heading_position(heading).unwrap_or_else(|| panic!("{heading}"));
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    assert!(heading_position("## Other languages").is_none());
    let footer = README.find("<!-- user-page -->").expect("page marker");
    assert!(footer > README.find("\n## Help\n").unwrap());
}

// Given README.md, when searched, then it has the cargo add command before the Quick start.
#[test]
fn install_has_cargo_add() {
    let at = README
        .find("cargo add ricemath-ht-conv")
        .expect("cargo add");
    let quick = README.find("\n## Quick start\n").expect("## Quick start");
    assert!(at < quick);
    assert!(README.contains("ricemath-ht-conv = \"0.1\""));
    assert!(README.contains("use ricemath_ht_conv::"));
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
        "not yet published",
        "Status: complete",
    ] {
        assert!(!README.contains(text), "README.md contains {text:?}");
    }
}

// Given README.md, when searched, then it has release notes with dates, the footer and no progress table.
#[test]
fn release_notes_and_footer_are_present() {
    let notes = README.split("\n## Release notes\n").nth(1).expect("notes");
    let notes = notes.split("\n## ").next().unwrap_or_default();
    let newest = notes.find("### 0.1.2 (2026-12-14)").expect("0.1.2");
    let first = notes.find("### 0.1.1 (2026-12-08)").expect("0.1.1");
    assert!(newest < first);
    assert!(first < notes.find("### 0.1.0 (2026-12-08)").expect("0.1.0"));
    assert!(notes.contains("/CHANGELOG.md"));
    assert!(README.contains("https://justanyone.com"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("LICENSE-MIT") && README.contains("LICENSE-APACHE"));
    assert!(!README.contains("| Part |"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

// Given README.md, when the Sources section is read, then it says no text was read and links PROVENANCE.md.
#[test]
fn sources_section_links_the_details() {
    let sources = README.split("\n## Sources\n").nth(1).expect("## Sources");
    let sources = sources.split("\n## ").next().unwrap_or_default();
    assert!(sources.contains("no source text was read"));
    assert!(sources.contains("/PROVENANCE.md"));
}

// Given README.md, when each function section is read, then it has every part in order.
#[test]
fn each_function_section_has_every_part() {
    let labels = [
        "- **In plain words:**",
        "- **Call:**",
        "- **Inputs:**",
        "- **Result:**",
        "- **Errors:**",
        "- **Example:**",
        "- **Method:**",
    ];
    let functions = README
        .split("\n## Functions\n")
        .nth(1)
        .and_then(|text| text.split("\n## Errors\n").next())
        .expect("## Functions");
    let mut count = 0;
    for section in functions.split("\n### `").skip(1) {
        let name = section.split('`').next().unwrap_or_default();
        let mut last = 0;
        for label in labels {
            let at = section
                .find(label)
                .unwrap_or_else(|| panic!("{name}: {label}"));
            assert!(at >= last, "{name}: {label} is out of order");
            last = at;
        }
        assert!(
            section
                .lines()
                .any(|line| line.starts_with("  - `") && line.contains("; unit ")),
            "{name}"
        );
        count += 1;
    }
    assert!(count >= 31, "{count}");
}

/// The text without spaces and without the commas that rustfmt adds before a closing bracket.
fn squash(text: &str) -> String {
    text.split_whitespace()
        .collect::<String>()
        .replace(",)", ")")
}

// Given README.md, when each rust block is taken, then tests/doc_examples.rs holds a runnable copy.
#[test]
fn every_rust_block_has_a_runnable_copy() {
    let tests = include_str!("doc_examples.rs");
    let mut blocks = 0;
    for block in README.split("```rust\n").skip(1) {
        let body = block.split("\n```").next().unwrap_or_default();
        if body.starts_with("pub fn ") || body.starts_with("//") || body.starts_with("impl") {
            continue;
        }
        // rustfmt can break a statement, so join its lines and compare without spaces.
        let mut statement = String::new();
        for line in body.lines().map(str::trim) {
            statement.push_str(line);
            let open = statement.matches('(').count() > statement.matches(')').count();
            let unfinished_use = statement.starts_with("use ") && !statement.ends_with(';');
            if open || unfinished_use || line.ends_with('=') {
                statement.push(' ');
                continue;
            }
            let whole = core::mem::take(&mut statement);
            let skipped = whole.is_empty()
                || whole.starts_with("use ")
                || whole.starts_with("fn main")
                || whole == "}"
                || whole.contains("println!(");
            if !skipped {
                // rustfmt puts a long match arm in braces; the copy has it without them.
                let whole = squash(&whole);
                let part = whole.strip_suffix('{').filter(|arm| arm.ends_with("=>"));
                assert!(
                    squash(tests).contains(part.unwrap_or(&whole)),
                    "no runnable copy: {whole}"
                );
            }
        }
        blocks += 1;
    }
    assert!(blocks >= 31);
}
