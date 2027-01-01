//! D3 endpoint table replay and runtime spec inventory.
use super::{call, common};
use ricemath_ht_conv::{Error, Float};

fn table() -> String {
    let packed = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/endpoints.tsv"
    ))
    .expect("generate the D3 endpoint table");
    let mut text = String::new();
    for line in packed.lines().filter(|l| !l.starts_with('#')) {
        let columns: Vec<_> = line.split('\t').collect();
        for case in &columns[4..] {
            let fields: Vec<_> = case.split('|').collect();
            assert_eq!(fields.len(), 7, "{case}");
            let mut row = vec![columns[0], columns[1], columns[2], fields[0], columns[3]];
            row.extend_from_slice(&fields[1..]);
            text.push_str(&row.join("\t"));
            text.push('\n');
        }
    }
    text
}

fn requirements() -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let packed =
        std::fs::read_to_string(root.join("tests/sverif/generated/endpoint_inventory.tsv"))
            .expect("committed endpoint inventory");
    let mut committed = String::new();
    for line in packed.lines() {
        let columns: Vec<_> = line.split('\t').collect();
        for case in &columns[3..] {
            let (kind, value) = case.split_once('|').expect("endpoint requirement");
            committed.push_str(&[columns[0], columns[1], kind, value, columns[2]].join("\t"));
            committed.push('\n');
        }
    }
    // With python3 and the tools the spec files are read live. The crates.io package has
    // neither, so it reads the committed copy of the same inventory.
    if !root.join("tools/sverif/endpoints.py").is_file() {
        return committed;
    }
    let live = std::process::Command::new("python3")
        .args(["-I", "tools/sverif/endpoints.py", "--inventory"])
        .current_dir(root)
        .output();
    match live {
        Ok(output) => {
            assert!(
                output.status.success(),
                "live endpoint inventory: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            let inventory = String::from_utf8(output.stdout).unwrap();
            assert!(
                inventory == committed,
                "regenerate the packaged endpoint inventory; first mismatch: {:?}",
                inventory
                    .lines()
                    .zip(committed.lines())
                    .find(|(live, saved)| live != saved)
            );
            inventory
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => committed,
        Err(error) => panic!("live endpoint inventory: {error}"),
    }
}

fn missing(text: &str, inventory: &str) -> Vec<String> {
    let rows: Vec<Vec<&str>> = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect())
        .collect();
    let present: std::collections::BTreeSet<_> = rows
        .iter()
        .map(|r| (r[0], r[1], r[2], r[3], r[4]))
        .collect();
    let mut absent = Vec::new();
    for line in inventory.lines() {
        let cells: Vec<_> = line.split('\t').collect();
        for bits in ["64", "32"] {
            for side in [-1, 0, 1] {
                let key = if cells[2] == "case" {
                    cells[3].to_string()
                } else if cells[2] == "first-invalid" {
                    format!("first-invalid:{}", cells[3])
                } else {
                    format!("{}:{}:{side}", cells[2], cells[3])
                };
                if !present.contains(&(cells[0], cells[1], bits, key.as_str(), cells[4])) {
                    absent.push(format!("{} f{bits} {key}", cells[1]));
                }
            }
        }
    }
    absent
}

#[test]
fn spec_endpoint_inventory() {
    assert_eq!(missing(&table(), &requirements()), Vec::<String>::new());
}

#[test]
fn removed_function_is_named() {
    let text = table();
    let inventory = requirements();
    let names: std::collections::BTreeSet<_> = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').nth(1).unwrap())
        .collect();
    for name in names {
        let reduced = text
            .lines()
            .filter(|l| l.split('\t').nth(1) != Some(name))
            .collect::<Vec<_>>()
            .join("\n");
        let lost = missing(&reduced, &inventory);
        assert!(
            !lost.is_empty() && lost.iter().all(|s| s.starts_with(name)),
            "{name}: {lost:?}"
        );
    }
}

/// Given no external tools, the package must still check coverage and exact outcomes.
#[test]
fn endpoint_replay_needs_no_external_tools() {
    for test in [
        "endpoints::spec_endpoint_inventory",
        "endpoints::removed_function_is_named",
        "endpoints::exact_endpoint_outcomes",
        "endpoints::exact_endpoint_outcomes_f32",
        "endpoints::negative_inclination_is_admissible",
    ] {
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .env("PATH", "")
            .args(["--exact", test])
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{test}: {}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(
            String::from_utf8_lossy(&result.stdout).contains("1 passed;"),
            "{test}: no test ran"
        );
    }
}

pub(super) fn replay<T: Float + ricemath_ht_conv::uncertain::MeasuredFloat>(bits: &str) {
    let text = table();
    let mut count = 0;
    let mut failures = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let r: Vec<_> = line.split('\t').collect();
        if r[2] != bits {
            continue;
        }
        if r[3].starts_with("saturation:") {
            saturation::<T>(&r);
            continue;
        }
        if r[3].starts_with("uncertain:") {
            uncertainty::replay::<T>(&r);
            continue;
        }
        let a: Vec<T> = r[6]
            .split(';')
            .map(|x| T::from_f64(common::num(x)))
            .collect();
        let got = if r[1] == "zukauskas_row_correction" {
            let rows = r[6].strip_suffix(".0").unwrap_or(r[6]).parse().unwrap_or(0);
            ricemath_ht_conv::zukauskas_row_correction(super::layout(r[5]), rows)
        } else {
            call(r[1], r[5], &a).unwrap_or_else(|| panic!("unknown {}", r[1]))
        };
        let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| match r[7] {
            "NoValue" => assert!(matches!(got, Err(Error::NoValue { .. })), "{line}: {got:?}"),
            error if error.starts_with("InvalidInput:") => {
                assert!(
                    matches!(got, Err(Error::InvalidInput { name, .. }) if name == &error[13..]),
                    "{line}: {got:?}"
                );
            }
            flag => {
                let est = got.unwrap_or_else(|e| panic!("{line}: {e:?}"));
                assert_eq!(
                    est.out_of_range,
                    if flag == "in" { None } else { Some(flag) },
                    "{line}"
                );
                let oracle = common::num(r[8]);
                let bound = common::num(r[9]) * common::num(r[10]) * T::EPSILON.to_f64();
                assert!(
                    (est.value.to_f64() - oracle).abs() <= bound,
                    "{line}: {} bound {bound}",
                    est.value.to_f64()
                );
            }
        }));
        if result.is_err() {
            failures.push(format!("{} {} {}", r[1], r[2], r[3]));
        }
        count += 1;
    }
    assert!(count > 300);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn exact_endpoint_outcomes() {
    replay::<f64>("64");
}

#[test]
fn exact_endpoint_outcomes_f32() {
    replay::<f32>("32");
}

#[test]
fn negative_inclination_is_admissible() {
    let g = 9.81_f64;
    let angle = -0.5;
    let result = ricemath_ht_conv::phase_change::inclined_plate_gravity(g, angle).unwrap();
    assert_eq!(result.value.to_bits(), (g * libm::cos(angle)).to_bits());
    assert_eq!(result.out_of_range, None);
    let below = f64::from_bits(core::f64::consts::FRAC_PI_2.to_bits() - 1);
    let near_horizontal = ricemath_ht_conv::phase_change::inclined_plate_gravity(g, below).unwrap();
    assert_eq!(
        near_horizontal.value.to_bits(),
        (g * libm::cos(below)).to_bits()
    );
}

#[path = "uncertainty_endpoints.rs"]
mod uncertainty;

fn saturation<T: Float>(r: &[&str]) {
    let index: usize = r[9].parse().unwrap();
    let inputs: Vec<T> = r[6]
        .split(';')
        .map(|s| T::from_f64(common::num(s)))
        .collect();
    for bad in r[8].split(';') {
        let mut fluid: Vec<_> = r[5].split(';').map(str::to_string).collect();
        fluid[index] = match bad {
            "equal" => fluid[1].clone(),
            "inverted" => (common::num(&fluid[1]) * 0.5).to_string(),
            _ => bad.to_string(),
        };
        let got = call(r[1], &fluid.join(";"), &inputs).unwrap();
        assert!(
            matches!(got, Err(Error::InvalidInput { name, .. }) if name == &r[7][13..]),
            "{r:?} {bad}: {got:?}"
        );
    }
}
