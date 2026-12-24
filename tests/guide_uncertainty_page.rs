//! Runs the Rust blocks of the guide page "Numbers with an uncertainty" and compares each
//! output with the text block that follows it on the page.

use ricemath_ht_conv::Measured;
use ricemath_ht_conv::internal_classic::{colburn_nusselt, colburn_nusselt_u};

const PAGE: &str = "docs/guide/numbers-with-an-uncertainty.md";

/// The text block that follows the marker line `<!-- expected output of {name} -->`.
fn expected(name: &str) -> Result<String, Box<dyn core::error::Error>> {
    let text = std::fs::read_to_string(PAGE)?;
    let marker = format!("<!-- expected output of {name} -->");
    let after = text.split(&marker).nth(1).ok_or("no marker")?;
    let block = after.split("```text\n").nth(1).ok_or("no text block")?;
    Ok(block.split("```").next().ok_or("no end")?.to_string())
}

/// The plain and uncertain call of the first example, as the page prints them.
fn worked_example() -> Result<String, Box<dyn core::error::Error>> {
    let plain = colburn_nusselt(2.0e4_f64, 0.7)?;
    let re = Measured::new(2.0e4_f64, 200.0)?;
    let uncertain = colburn_nusselt_u(re, Measured::exact(0.7))?;
    Ok(format!(
        "plain Nu = {:.4}\nuncertain Nu = {:.4}\nstd_dev = {:.4}\n",
        plain.value, uncertain.value, uncertain.std_dev
    ))
}

/// The warning example: the Reynolds number is 1.01e4 with a std_dev of 100.
fn warning_example() -> Result<String, Box<dyn core::error::Error>> {
    let re = Measured::new(1.01e4_f64, 100.0)?;
    let result = colburn_nusselt_u(re, Measured::exact(0.7))?;
    Ok(format!("{result}\n"))
}

#[test]
fn worked_example_matches_the_page() -> Result<(), Box<dyn core::error::Error>> {
    assert_eq!(worked_example()?, expected("the worked Rust example")?);
    Ok(())
}

#[test]
fn warning_example_matches_the_page() -> Result<(), Box<dyn core::error::Error>> {
    assert_eq!(warning_example()?, expected("the Rust warning example")?);
    Ok(())
}

#[test]
fn second_section_says_nothing_changes() -> Result<(), Box<dyn core::error::Error>> {
    let text = std::fs::read_to_string(PAGE)?;
    let heads: Vec<&str> = text.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(heads.get(1), Some(&"## Without uncertainty nothing changes"));
    Ok(())
}
