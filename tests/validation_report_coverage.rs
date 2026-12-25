//! Every function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason, and no function is in both.

use std::collections::BTreeSet;

/// Functions with a section on the page that the report does not have, and why. A function with
/// no reference rows goes here. A name here that is in the report too is an error.
const NOT_IN_REPORT: &[(&str, &str)] = &[(
    "richardson_number",
    "open fault: the row gr = 0, re = 1 of tests/data/mixed_convection.tsv expects the value 0 with \
     the flag ri, and the function gives NoValue (\"no finite value greater than 0\"); the tolerance \
     is not changed and the function is not checked against reference values on a page",
)];

/// The sections of the page whose `###` entries are not correlations with reference rows: the
/// batch kernels, the `Estimate` methods, the number operations and the uncertainty type.
const OTHER_SECTIONS: &[&str] = &[
    "Batch functions",
    "Check an Estimate",
    "Number operations",
    "Numbers with an uncertainty",
    "Python names of the 19 added functions",
];

fn read(path: &str) -> String {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
}

/// The functions that have a section on the page.
fn documented() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut skip = true;
    for line in read("docs/pages/functions.md").lines() {
        if let Some(title) = line.strip_prefix("## ") {
            skip = OTHER_SECTIONS.contains(&title.trim());
        } else if let Some(name) = line.strip_prefix("### ") {
            if !skip {
                out.insert(name.trim().to_string());
            }
        }
    }
    out
}

/// The functions with a line in the report, with the number of lines of each.
fn reported() -> std::collections::BTreeMap<String, usize> {
    let mut out = std::collections::BTreeMap::new();
    for line in read("docs/validation-report.json").lines() {
        if let Some(rest) = line.strip_prefix("{\"function\":\"") {
            *out.entry(rest.split('"').next().unwrap().to_string())
                .or_insert(0) += 1;
        }
    }
    out
}

#[test]
fn every_documented_function_is_in_the_report_or_in_the_list() {
    let reported = reported();
    let listed: BTreeSet<&str> = NOT_IN_REPORT.iter().map(|(n, _)| *n).collect();
    let missing: Vec<String> = documented()
        .into_iter()
        .filter(|n| !reported.contains_key(n) && !listed.contains(n.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "documented but not in the report or NOT_IN_REPORT: {missing:?}"
    );
}

#[test]
fn a_listed_function_is_not_in_the_report_and_has_a_reason() {
    let reported = reported();
    let documented = documented();
    for (name, reason) in NOT_IN_REPORT {
        assert!(
            !reported.contains_key(*name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
        assert!(
            documented.contains(*name),
            "{name} has no section on the page"
        );
        assert!(reason.len() > 10, "{name}: no reason");
    }
}

#[test]
fn every_reported_function_has_a_section_and_both_float_types() {
    let documented = documented();
    for (name, lines) in reported() {
        assert!(
            documented.contains(&name),
            "{name} is in the report and has no section"
        );
        assert_eq!(lines, 2, "{name}: one line for f64 and one for f32");
    }
}

#[test]
fn pages_give_no_count_of_report_functions() {
    for page in ["docs/excel.md", "docs/perl.md"] {
        let text = read(page);
        assert!(!text.contains("It covers 31 functions"), "{page}");
        assert!(
            !text.contains("It covers 71 functions") || reported().len() == 71,
            "{page}"
        );
    }
}
