//! Package-local bound guards; the repository tool also prints the full inventory.
use std::path::Path;

const SPEC_VALIDATION: &str = include_str!("generated/spec_validation.txt");

fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Balanced macro bodies, retaining strings but ignoring their parentheses.
fn assertions(text: &str) -> Vec<String> {
    let mut result = Vec::new();
    for marker in ["assert!(", "assert_eq!(", "assert_ne!(", "close("] {
        for (start, _) in text.match_indices(marker) {
            let tail = &text[start + marker.len()..];
            let (mut depth, mut quoted, mut escaped) = (1, false, false);
            for (end, ch) in tail.char_indices() {
                if quoted {
                    if escaped {
                        escaped = false;
                    } else if ch == '\\' {
                        escaped = true;
                    } else if ch == '"' {
                        quoted = false;
                    }
                } else {
                    match ch {
                        '"' => quoted = true,
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        _ => {}
                    }
                }
                if depth == 0 {
                    result.push(compact(&tail[..end]));
                    break;
                }
            }
        }
    }
    result
}

/// Exact permitted RHS grammars reject appended factors and different scales.
fn allowed(body: &str, expression: &str, rhs: &str) -> bool {
    let Some((_, used)) = body.split_once(expression) else {
        return false;
    };
    used.split(',').next().unwrap() == rhs
}

fn explicit_bounds(path: &str, text: &str, validation: &str) -> bool {
    let declarations: &[&str] = match path {
        "tests/heat_flux_plate.rs" => &["8 eps", "2.5 percent"],
        "tests/rough_friction.rs" => &["5 percent", "3 percent"],
        "tests/shah_entry_mean.rs" => &["5 percent"],
        "tests/cylinder_more.rs" | "tests/natural_cylinders.rs" | "tests/liquid_metal.rs" => {
            &["1e-5"]
        }
        _ => &[],
    };
    if !declarations
        .iter()
        .all(|declaration| validation.contains(declaration))
    {
        return false;
    }
    let rules: &[(&str, &str)] = match path {
        "tests/heat_flux_plate.rs" => &[
            ("(q/t-0.453/0.332).abs()", "<=8.0*eps*(0.453/0.332)"),
            ("(co/q-1.0).abs()", "<0.025"),
        ],
        "tests/rough_friction.rs" => &[
            ("(smooth/petukhov-1.0).abs()", "<0.05"),
            ("(approx.unwrap().value/fd-1.0).abs()", "<0.03"),
        ],
        "tests/shah_entry_mean.rs" => &[("(y-exact).abs()", "<=0.05*exact")],
        "tests/cylinder_more.rs" => &[("(small-y).abs()", "<=1e-5*y")],
        "tests/natural_cylinders.rs" => &[
            ("(f64::from(single)/horizontal-1.0).abs()", "<=1e-5"),
            ("(f64::from(single)/e.value-1.0).abs()", "<=1e-5"),
        ],
        "tests/liquid_metal.rs" => &[("rel", "<=1e-5")],
        _ => return true,
    };
    let bodies = assertions(text);
    rules.iter().all(|(expression, rhs)| {
        let matching: Vec<_> = bodies
            .iter()
            .filter(|body| body.starts_with(expression))
            .collect();
        !matching.is_empty() && matching.iter().all(|body| allowed(body, expression, rhs))
    })
}

fn propagated_bounds(text: &str) -> bool {
    let steps = [
        ("excess temperature", 90),
        ("average", 4),
        ("scale", 34),
        ("enclosure", 32),
        ("plate", 32),
        ("hausen", 0),
        ("symmetry", 4),
        ("ri", 0),
        ("ratio", 0),
        ("cylinders", 32),
        ("spheres", 32),
        ("zuber", 128),
    ];
    let bodies = assertions(text);
    steps.iter().all(|(name, count)| {
        let prefix = format!("\"{}\",", compact(name));
        let matching: Vec<_> = bodies
            .iter()
            .filter(|body| body.starts_with(&prefix))
            .collect();
        !matching.is_empty()
            && matching.iter().all(|body| {
                body.trim_end_matches(',')
                    .rsplit(',')
                    .next()
                    .unwrap()
                    .parse::<u32>()
                    .is_ok_and(|used| used <= *count)
            })
    }) && compact(text).contains("(got-want).abs()<=tolerance*want.abs(),")
        && compact(text).contains("letne=f64::from(rounding_steps)*f64::EPSILON;")
        && compact(text).contains("lettolerance=ne/(1.0-ne);")
}

fn replay_comparison(text: &str) -> bool {
    let bodies = assertions(text);
    let matching: Vec<_> = bodies
        .iter()
        .filter(|body| body.starts_with("(y-oracle).abs()"))
        .collect();
    matching.len() == 1 && allowed(matching[0], "(y-oracle).abs()", "<=bound")
}

pub(super) fn check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut specs = 0;
    for section in SPEC_VALIDATION.split("\n@@ ").skip(1) {
        let (path, validation) = section.split_once('\n').unwrap();
        let original = root.join(path);
        if original.exists() {
            let text = std::fs::read_to_string(original).unwrap();
            assert_eq!(text.split_once("validation:").unwrap().1, validation);
        }
        let test_paths: Vec<_> = validation
            .lines()
            .filter_map(|line| line.trim().strip_prefix("test: "))
            .collect();
        for test in test_paths {
            let text = std::fs::read_to_string(root.join(test)).unwrap();
            assert!(
                explicit_bounds(test, &text, validation),
                "{test}: widened or missing explicit bound"
            );
        }
        specs += 1;
    }
    assert!(specs > 10);
    let text = std::fs::read_to_string(root.join("tests/properties.rs")).unwrap();
    assert!(propagated_bounds(&text));
    let text = std::fs::read_to_string(root.join("tests/sverif/bounds.rs")).unwrap();
    assert!(replay_comparison(&text));
    let text = std::fs::read_to_string(root.join("tests/sverif.rs")).unwrap();
    assert!(!text.contains("budget.max(k)"));
    assert!(!text.contains("budgets.entry(fields[0]"));
}

pub(super) fn negative_controls() {
    for (path, original, widened) in [
        ("tests/heat_flux_plate.rs", "0.025", "0.026"),
        ("tests/heat_flux_plate.rs", "8.0 * eps", "9.0 * eps"),
        ("tests/rough_friction.rs", "0.05", "0.06"),
        ("tests/cylinder_more.rs", "1e-5 * y", "1e-5 * y * 2.0"),
    ] {
        let text =
            std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
        let validation = SPEC_VALIDATION
            .split("\n@@ ")
            .find(|section| {
                section
                    .lines()
                    .any(|line| line.trim() == format!("test: {path}"))
            })
            .unwrap();
        assert!(explicit_bounds(path, &text, validation));
        assert!(
            !explicit_bounds(path, &text, &validation.replace("percent", "unknown"))
                || !validation.contains("percent")
        );
        assert!(
            !explicit_bounds(path, &text.replace(original, widened), validation),
            "{path}"
        );
    }
    assert!(replay_comparison("assert!((y - oracle).abs() <= bound);"));
    assert!(!replay_comparison(
        "assert!((y - oracle).abs() <= bound * 2.0);"
    ));
    let text = include_str!("../properties.rs");
    assert!(propagated_bounds(text));
    assert!(!propagated_bounds(&text.replace("dt, 90", "dt, 91")));
}

/// Reproduce the package's absent-interpreter environment for the six reported failures.
#[test]
fn reviewed_tests_need_no_external_executable() {
    for test in [
        "assertion_bounds_do_not_exceed_their_sources",
        "assertion_bound_negative_controls",
        "bounds::extension_rows_use_their_own_bound_f32",
        "bounds::extension_rows_use_their_own_bound_f64",
        "fresh_points_f32",
        "fresh_points_f64",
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
            "{test}"
        );
    }
}
