//! Given/When/Then checks that the Ada uncertainty tests replay `tests/data/uncertain_reference.tsv`
//! and that the gate runs them. The Ada toolchain test run (`AUnit`) is a gate step; these
//! tests read the sources, so they run in well under 1 second.

use std::collections::BTreeSet;
use std::fs;
#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn read(path: &str) -> String {
    fs::read_to_string(format!("{ROOT}/{path}")).unwrap()
}

fn ada_uncertain_tests() -> String {
    let mut all = String::new();
    for name in [
        "uncertain_tests",
        "uncertain_turbulent_tests",
        "uncertain_fin_tests",
        "uncertain_part2_tests",
        "uncertain_plate_tests",
        "uncertain_cylinder_tests",
        "uncertain_entry_tests",
        "uncertain_more_tests",
        "uncertain_seam_tests",
    ] {
        all.push_str(&read(&format!("ada/tests/{name}.adb")));
    }
    all
}

/// Camel-case an Ada name: `gnielinski_nusselt` -> `Gnielinski_Nusselt`.
fn ada_name(snake: &str) -> String {
    snake
        .split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join("_")
}

/// Given the reference table and the Ada uncertainty tests, when each function of the table is
/// looked up, then an Ada test calls its form (by name) with Measured inputs or replays it by
/// its table name.
#[cfg(unix)]
#[test]
fn every_reference_function_is_called_by_an_ada_test() {
    if !tool_present("python3", "--version") {
        return;
    }
    let ada = ada_uncertain_tests();
    let table = read("tests/data/uncertain_reference.tsv");
    let mut names = BTreeSet::new();
    for line in table.lines().skip(1) {
        names.insert(line.split('\t').next().unwrap().to_string());
    }
    assert!(names.len() > 50, "reference table is read");
    // Only functions that have a C form and an Ada form are compared; the coverage script
    // prints the names that have no Ada form (calculated here, never stored).
    let header = read("capi/include/ricemath_ht_conv_uncertain_calls.h");
    let out = std::process::Command::new("python3")
        .current_dir(ROOT)
        .args(["-I", "tools/check_ada_uncertain_coverage.py"])
        .output()
        .unwrap();
    let no_ada_form: BTreeSet<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect();
    let mut missing = Vec::new();
    let mut checked = 0;
    for full in &names {
        let base = full.split(':').next().unwrap();
        if no_ada_form.contains(base) || !header.contains(&format!("rm_ht_conv_{base}_u(")) {
            continue;
        }
        checked += 1;
        let by_table_name = ada.contains(&format!("\"{full}\""));
        let by_call = ada.contains(&ada_name(base));
        if !(by_table_name || by_call) {
            missing.push(full.clone());
        }
    }
    assert!(checked >= 10, "functions checked: {checked}");
    assert!(missing.is_empty(), "no Ada test for: {missing:?}");
}

/// Given the Ada tests, when they are read, then they read the reference table by its path (not a
/// copy) and include a correlated, a seam and a near-limit case.
#[test]
fn ada_tests_read_the_table_and_have_the_special_cases() {
    let ada = ada_uncertain_tests();
    assert!(ada.contains("tests/data/uncertain_reference.tsv"));
    assert!(ada.contains("correlated variance"));
    assert!(ada.contains("Seam"));
    assert!(ada.contains("near_limit: "));
}

/// Given the Ada test runner and the gate, when they are read, then the runner runs each
/// uncertainty test and the gate runs the Ada step with the runner and the coverage check.
#[test]
fn the_runner_and_the_gate_include_the_uncertainty_tests() {
    let runner = read("ada/tests/run_tests.adb");
    for unit in [
        "Uncertain_Tests;",
        "Uncertain_Turbulent_Tests;",
        "Uncertain_Fin_Tests;",
        "Uncertain_Part2_Tests;",
        "Uncertain_Plate_Tests;",
        "Uncertain_Cylinder_Tests;",
        "Uncertain_Entry_Tests;",
        "Uncertain_Seam_Tests;",
    ] {
        assert!(runner.contains(unit), "{unit}");
    }
    let gate = read("tools/gate.sh");
    assert!(gate.contains("node ada/tests/gate.mjs --run"));
    assert!(gate.contains("tools/check_ada_uncertain_coverage.py"));
}
