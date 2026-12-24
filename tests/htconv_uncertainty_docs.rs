//! Checks the plain and measured call sections of the Python and R pages.

fn read(path: &str) -> Result<String, Box<dyn core::error::Error>> {
    Ok(std::fs::read_to_string(path)?)
}

fn plain_first(path: &str) -> Result<(), Box<dyn core::error::Error>> {
    let text = read(path)?;
    let plain = text.find("colburn_nusselt(1").ok_or("no plain call")?;
    let section = text
        .find("## Measured inputs")
        .ok_or("no measured section")?;
    assert!(plain < section, "{path}: plain call must come first");
    assert!(
        !text[..section].to_lowercase().contains("uncertain call"),
        "{path}: uncertainty named before its section"
    );
    let flat = text[section..]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let tail = flat.as_str();
    assert!(
        tail.contains("colburn_nusselt(1e4, 0.7)") || tail.contains("colburn_nusselt(1.0e4, 0.7)")
    );
    assert!(tail.contains("colburn_nusselt(re_m, 0.7)"));
    assert!(tail.contains("plain call does not change"));
    Ok(())
}

#[test]
fn python_readme_plain_call_first() -> Result<(), Box<dyn core::error::Error>> {
    plain_first("python/README.md")
}

#[test]
fn r_readme_plain_call_first() -> Result<(), Box<dyn core::error::Error>> {
    plain_first("r/README.md")
}

#[test]
fn python_page_shows_both_calls() -> Result<(), Box<dyn core::error::Error>> {
    let text = read("docs/python.md")?;
    let part = text
        .split("## Plain and uncertain calls")
        .nth(1)
        .ok_or("no section")?;
    let flat = part.split_whitespace().collect::<Vec<_>>().join(" ");
    let tail = flat.as_str();
    assert!(tail.contains("ht.colburn_nusselt(1.0e4, 0.7)"));
    assert!(tail.contains("ht.colburn_nusselt(re_m, 0.7)"));
    assert!(tail.contains("Plain calls do not change"));
    Ok(())
}
