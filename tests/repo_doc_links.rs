//! Repository tests of the README and guide links. They read files outside the crate package, so Cargo.toml leaves this file out of the package.

fn assert_guide_block(guide: &str) {
    let tests = include_str!("doc_examples.rs");
    assert_eq!(guide.matches("```rust\n").count(), 1);
    for block in guide.split("```rust\n").skip(1) {
        let body = block.split("\n```").next().unwrap();
        let indented = body
            .lines()
            .map(|line| {
                if line.is_empty() {
                    String::new()
                } else {
                    format!("    {line}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            tests.contains(&indented),
            "guide block differs from its test"
        );
    }
}

#[test]
fn readme_and_guide_links_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let source = std::fs::read_to_string(&page).unwrap();
        for link in source.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            let base = "https://github.com/ricemath/ricemath-ht-conv/blob/main/";
            if page == root.join("README.md") {
                // The README has absolute links, because crates.io shows it away from the repository.
                if target.starts_with('#')
                    || target.starts_with("https://justanyone.com")
                    || target.starts_with("https://github.com/ricemath/ricemath-ht-conv/issues")
                {
                    continue;
                }
                let local = target
                    .strip_prefix(base)
                    .unwrap_or_else(|| panic!("link: {target}"));
                let file = local.split('#').next().unwrap();
                assert!(root.join(file).is_file(), "README.md: {target}");
                continue;
            }
            assert!(!target.contains("://"), "external target: {target}");
            let file = target.split('#').next().unwrap();
            assert!(
                page.parent().unwrap().join(file).is_file(),
                "{}: {target}",
                page.display()
            );
        }
        if page.parent() == Some(root.join("docs/guide").as_path())
            && page.file_name().unwrap() != "index.md"
        {
            assert_guide_block(&source);
        }
    }
}
