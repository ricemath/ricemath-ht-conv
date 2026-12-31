//! Checks that docs/pages/examples.md shows what its Rust examples print.
//!
//! Each example has a tested copy below, as in `tests/doc_examples.rs`. The test reads the page at
//! run time from `CARGO_MANIFEST_DIR`. When the folder `docs/pages` is not in the copy, the test prints
//! a message and passes.

use ricemath_ht_conv::{
    HeatFlow, churchill_chu_vertical_plate_nusselt, dittus_boelter_nusselt,
    flat_plate_turbulent_local_nusselt,
};

const PAGE: &str = "docs/pages/examples.md";

/// Tested copy of the first example of the page. It returns what its `println!` prints.
fn tube_water_output() -> String {
    let nu = dittus_boelter_nusselt(20000.0_f64, 5.0, HeatFlow::ToFluid).unwrap();
    format!("Nu = {:.1}", nu.value)
}

/// Tested copy of the second example of the page. It returns what its `println!` prints.
fn flat_plate_air_output() -> String {
    let nu = flat_plate_turbulent_local_nusselt(1e6_f64, 0.7).unwrap();
    format!("Nu = {:.1}", nu.value)
}

/// Tested copy of the third example of the page. It returns what its `println!` prints.
fn tall_wall_output() -> String {
    let nu = churchill_chu_vertical_plate_nusselt(1e6_f64, 0.7).unwrap();
    format!("Nu = {:.1}", nu.value)
}

/// The printed line of the example with this heading, from its tested copy.
fn output(heading: &str) -> Option<String> {
    Some(match heading {
        "Estimate heat transfer of water in a tube" => tube_water_output(),
        "Estimate heat transfer of air over a flat plate" => flat_plate_air_output(),
        "Estimate heat transfer from a tall hot wall in still air" => tall_wall_output(),
        _ => return None,
    })
}

/// The sections of the page: each heading (after `## `) with the text of its section.
fn sections(page: &str) -> Vec<(&str, &str)> {
    page.split("\n## ")
        .skip(1)
        .map(|section| {
            let heading = section.lines().next().unwrap_or_default();
            (heading, section)
        })
        .collect()
}

/// The text of the first fenced block of kind `kind` in a section, without the fences.
fn block<'a>(section: &'a str, kind: &str) -> Option<&'a str> {
    let fence = format!("```{kind}\n");
    section.split(&fence).nth(1)?.split("\n```").next()
}

/// Compare every example of the page with its tested copy. It returns the number of examples
/// checked, or the first fault.
fn check(page: &str) -> Result<usize, String> {
    let mut count = 0;
    for (heading, body) in sections(page) {
        let rust = block(body, "rust").ok_or(format!("{heading}: no rust block"))?;
        let python = block(body, "python").ok_or(format!("{heading}: no python block"))?;
        let shown = block(body, "text").ok_or(format!("{heading}: no result block"))?;
        if !rust.contains("println!") {
            return Err(format!("{heading}: the rust block prints nothing"));
        }
        if !python.contains("print(") {
            return Err(format!("{heading}: the python block prints nothing"));
        }
        let printed = output(heading).ok_or(format!("{heading}: no tested copy"))?;
        if shown != printed {
            return Err(format!(
                "{heading}: the page shows {shown:?}, the program prints {printed:?}"
            ));
        }
        count += 1;
    }
    if count < 3 {
        return Err(format!("only {count} examples"));
    }
    Ok(count)
}

fn page_text() -> Option<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/pages").is_dir() {
        println!("SKIP: docs/pages is not in this copy");
        return None;
    }
    Some(std::fs::read_to_string(root.join(PAGE)).unwrap_or_else(|e| panic!("{PAGE}: {e}")))
}

// Given docs/pages/examples.md, when each example runs, then it prints the text after it.
#[test]
fn examples_print_what_the_page_shows() {
    let Some(page) = page_text() else { return };
    let count = check(&page).unwrap_or_else(|fault| panic!("{fault}"));
    assert!(count >= 3);
}

// Given a wrong number in an example of the page, when it is checked, then the check fails.
#[test]
fn a_wrong_number_in_an_example_fails() {
    let Some(page) = page_text() else { return };
    assert!(check(&page).is_ok());
    let wrong = page.replacen("\nNu = ", "\nNu = 9", 1);
    assert_ne!(wrong, page);
    assert!(check(&wrong).is_err());
}
