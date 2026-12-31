//! The names of the plain public functions: each one is in the pins, in the edge test and in the validation report.
//! A name that is not there needs a line `// not here: NAME: REASON` in the test, or a row in `docs/validation-gaps.tsv`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// The start of each function name of the C header.
const PREFIX: &str = "rm_htconv_";
/// Endings of a second form of a function. The plain function has the test.
const FORMS: [&str; 5] = ["_u", "_propagate", "_f32", "_batch", "_exact"];

fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(path).unwrap_or_default()
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
}

/// Names declared in generated Rust files, including their C integer aliases.
fn generated_forms() -> BTreeSet<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_dir(root.join("src/generated"))
        .into_iter()
        .flatten()
        .filter_map(|file| fs::read_to_string(file.ok()?.path()).ok())
        .flat_map(|text| {
            text.lines()
                .filter_map(|line| line.strip_prefix("pub fn "))
                .filter_map(|rest| rest.split(['(', '<']).next())
                .flat_map(|name| {
                    let mut names = vec![name.to_owned()];
                    if let Some(base) = name.strip_suffix("_ratio") {
                        names.push(format!("{base}_i64"));
                    }
                    names
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The plain functions of the C header and of the register of the sources; empty in the crate package.
fn plain_functions() -> BTreeSet<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let header: String = fs::read_dir(root.join("capi/include"))
        .into_iter()
        .flatten()
        .filter_map(|file| fs::read_to_string(file.ok()?.path()).ok())
        .collect();
    let register: String = fs::read_dir(root.join("docs/bibliography/functions.d"))
        .into_iter()
        .flatten()
        .filter_map(|file| fs::read_to_string(file.ok()?.path()).ok())
        .collect();
    let exports = header
        .split(PREFIX)
        .skip(1)
        .filter_map(|rest| rest.split_once('(').map(|(name, _)| name));
    let entries = register
        .lines()
        .filter_map(|line| line.strip_prefix("[\"")?.strip_suffix("\"]"));
    let all: BTreeSet<&str> = exports
        .chain(entries)
        .map(|name| name.rsplit("::").next().unwrap_or(name))
        .filter(|name| words(name).count() == 1)
        .collect();
    let second = |name: &str| {
        FORMS.iter().any(|form| {
            name.strip_suffix(form)
                .is_some_and(|base| all.contains(base))
        })
    };
    let generated = generated_forms();
    all.iter()
        .filter(|name| !second(name) && !generated.contains(**name))
        .map(ToString::to_string)
        .collect()
}

fn missing(text: &str) -> Vec<String> {
    let there: BTreeSet<&str> = words(text).collect();
    plain_functions()
        .into_iter()
        .filter(|name| !there.contains(name.as_str()))
        .collect()
}

#[test]
fn each_function_has_a_pin_an_edge_test_and_a_place_in_the_report() {
    let report = read("docs/validation-report.json") + &read("docs/validation-gaps.tsv");
    for (what, text) in [
        (
            "tests/plain_api_unchanged.rs and its pin data",
            read("tests/plain_api_unchanged.rs") + &read("tests/data/plain_api.txt"),
        ),
        ("tests/edge_inputs.rs", read("tests/edge_inputs.rs")),
        ("the validation report", report),
    ] {
        let lost = missing(&text);
        assert!(lost.is_empty(), "{what} lacks {lost:?}");
    }
}

#[test]
fn a_function_that_is_absent_is_named() {
    let all = plain_functions();
    let Some(first) = all.first() else {
        return;
    };
    let rest: Vec<String> = all.iter().skip(1).cloned().collect();
    assert_eq!(missing(&rest.join(" ")), core::slice::from_ref(first));
}

#[test]
fn generated_number_forms_have_their_own_tests() {
    let all = plain_functions();
    if read("src/generated/fin.rs").is_empty() {
        return;
    }
    assert!(all.contains("annular_fin_efficiency_adiabatic_tip"));
    for form in [
        "annular_fin_efficiency_adiabatic_tip_ratio",
        "annular_fin_efficiency_adiabatic_tip_i64",
    ] {
        assert!(!all.contains(form), "{form} has generated tests");
    }
}
