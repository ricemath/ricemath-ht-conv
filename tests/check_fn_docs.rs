//! `tools/lint/check_fn_docs.py` passes on the crate and fails on a public function that lacks
//! a rustdoc section.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Runs the check on `root`; returns whether it passed and what it printed.
fn check(root: &Path) -> Option<(bool, String)> {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py");
    let Ok(out) = Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(root)
        .output()
    else {
        eprintln!("SKIP: python3 cannot start for function documentation tests");
        return None;
    };
    Some((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    ))
}

/// Writes `source` as `src/nested/lib.rs` of a new scratch root.
fn scratch(case: &str, source: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("fn-docs-{case}-{}", std::process::id()));
    std::fs::create_dir_all(root.join("src/nested")).unwrap();
    std::fs::write(root.join("src/nested/lib.rs"), source).unwrap();
    root
}

const FULL: &str = "\
/// Doc: `a`.
///
/// # Usage
/// # Errors
/// # Examples
/// # See also
#[cfg(any(
    unix,
    windows
))]
pub fn full(a: [u8; 2]) -> Result<u8, ()> {}

/// `f`.
/// # Usage
/// # Examples
/// # See also
pub const fn plain<F: Fn() -> Result<u8, ()>>(f: F) -> u8 {}

pub(crate) fn internal() {}
";

#[test]
fn passes_on_the_crate() {
    let Some((ok, out)) = check(Path::new(env!("CARGO_MANIFEST_DIR"))) else {
        return;
    };
    assert!(ok, "{out}");
}

#[test]
fn passes_on_complete_docs() {
    let Some((ok, out)) = check(&scratch("full", FULL)) else {
        return;
    };
    assert!(ok, "{out}");
    assert!(out.contains("2 public functions"), "{out}");
}

#[test]
fn fails_on_each_missing_section() {
    for (case, section) in ["Usage", "Errors", "Examples", "See also"]
        .into_iter()
        .enumerate()
    {
        let source = FULL.replacen(&format!("/// # {section}\n"), "", 1);
        let Some((ok, out)) = check(&scratch(&format!("missing{case}"), &source)) else {
            return;
        };
        assert!(!ok, "{section}: {out}");
        assert!(out.contains("src/nested/lib.rs:"), "{out}");
        assert!(
            out.contains(&format!("full: missing # {section}\n")),
            "{out}"
        );
    }
}

#[test]
fn a_heading_inside_a_code_fence_does_not_count() {
    let source = "/// # Usage\n/// ```\n/// # Examples\n/// ```\n/// # See also\npub fn f() {}\n";
    let Some((ok, out)) = check(&scratch("fence", source)) else {
        return;
    };
    assert!(!ok, "{out}");
    assert!(
        out.contains("src/nested/lib.rs:6: f: missing # Examples\n"),
        "{out}"
    );
}

#[test]
fn fails_when_there_is_no_public_function() {
    let Some((ok, out)) = check(&scratch("empty", "fn f() {}\n")) else {
        return;
    };
    assert!(!ok, "{out}");
}

// Repository audits read specs and method pages excluded from the crate package.
fn signature_tokens(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace() && *c != ',')
        .collect()
}

/// D1.1-D1.19: compare every declared signature with its module, including argument names/order.
#[test]
fn spec_signatures_match_public_declarations() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut total = 0;
    for entry in std::fs::read_dir(root.join("spec")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "yaml") {
            continue;
        }
        let spec = std::fs::read_to_string(&path).unwrap();
        let module = spec
            .lines()
            .find_map(|l| l.strip_prefix("module: "))
            .unwrap();
        let source =
            std::fs::read_to_string(root.join("src").join(format!("{module}.rs"))).unwrap();
        let mut count = 0;
        for declaration in spec
            .lines()
            .map(str::trim)
            .filter(|l| l.starts_with("pub fn "))
        {
            let name = declaration
                .strip_prefix("pub fn ")
                .unwrap()
                .split('<')
                .next()
                .unwrap();
            let marker = format!("\npub fn {name}<");
            let (_, tail) = source
                .split_once(&marker)
                .unwrap_or_else(|| panic!("{}: missing {name}", path.display()));
            let actual = format!("{marker}{}", tail.split('{').next().unwrap());
            assert_eq!(
                signature_tokens(&actual),
                signature_tokens(declaration),
                "{}: {name}",
                path.display()
            );
            count += 1;
        }
        if module != "bessel_mod" {
            let listed = spec
                .lines()
                .find_map(|l| l.strip_prefix("functions: ["))
                .unwrap();
            assert_eq!(
                count,
                listed.trim_end_matches(']').split(',').count(),
                "{}",
                path.display()
            );
        }
        total += count;
    }
    assert!(total >= 70, "only {total} signatures audited");
    assert_ne!(
        signature_tokens("fn f(x:T,y:T)"),
        signature_tokens("fn f(y:T,x:T)")
    );
}

/// D6.8: a citation explicitly described as unread cannot claim a reading through another work.
#[test]
fn unread_citations_do_not_claim_a_reading() {
    for spec in [
        include_str!("../spec/fin.yaml"),
        include_str!("../spec/phase_change.yaml"),
    ] {
        for citation in spec.split("  - source:").skip(1) {
            let citation = citation.split("\nvalidation:").next().unwrap();
            if citation.contains("source was not read") || citation.contains("read: none") {
                assert!(citation.contains("read: none"), "{citation}");
                assert!(citation.contains("locator: \"missing\""), "{citation}");
            }
        }
    }
}

/// D6.9: rustdoc links to the new method pages resolve to actual headings.
#[test]
fn new_family_method_links_resolve() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut checked = 0;
    for module in ["fin", "phase_change", "batch", "uncertain"] {
        assert!(root.join(format!("docs/methods/{module}.md")).is_file());
        let source = std::fs::read_to_string(root.join(format!("src/{module}.rs"))).unwrap();
        for link in source.split("docs/methods/").skip(1) {
            let target = link.split([')', ']', ' ']).next().unwrap();
            let (file, anchor) = target.split_once('#').unwrap();
            let page = std::fs::read_to_string(root.join("docs/methods").join(file)).unwrap();
            assert!(
                page.lines().any(|l| l.strip_prefix("## ") == Some(anchor)),
                "{target}"
            );
            checked += 1;
        }
    }
    assert!(checked >= 18, "only {checked} method links");
}

#[test]
fn rejects_undocumented_signature_argument() {
    let source = FULL.replace(
        "/// # Usage\n/// # Examples",
        "/// `f`.\n/// # Usage\n/// # Examples",
    );
    let Some((ok, out)) = check(&scratch("arguments-ok", &source)) else {
        return;
    };
    assert!(ok, "{out}");
    let source = source.replace("/// Doc: `a`.", "/// Doc.");
    let Some((ok, out)) = check(&scratch("arguments-missing", &source)) else {
        return;
    };
    assert!(!ok, "{out}");
    assert!(out.contains("argument `a`"), "{out}");
}

#[test]
fn rejects_missing_spec_property_location() {
    let source = FULL
        .replace("/// Doc: `a`.", "/// `a`, properties at film temperature.")
        .replace(
            "/// # Usage\n/// # Examples",
            "/// `f`.\n/// # Usage\n/// # Examples",
        );
    let source = source.replace("/// `f`.", "/// `f`, properties at film temperature.");
    let root = scratch("property", &source);
    std::fs::create_dir_all(root.join("spec")).unwrap();
    std::fs::write(
        root.join("spec/lib.yaml"),
        "module: lib\nrange_note: \"properties at film temperature\"\n",
    )
    .unwrap();
    let Some((ok, out)) = check(&root) else {
        return;
    };
    assert!(ok, "{out}");
    std::fs::write(
        root.join("src/nested/lib.rs"),
        source.replace(
            "properties at film temperature",
            "properties at bulk temperature",
        ),
    )
    .unwrap();
    let Some((ok, out)) = check(&root) else {
        return;
    };
    assert!(!ok, "{out}");
    assert!(out.contains("property location `film`"), "{out}");
}

#[test]
fn spec_validation_routes_name_existing_tests() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for entry in std::fs::read_dir(root.join("spec")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "yaml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let (_, routes) = text.split_once("\nvalidation:\n").unwrap();
        for route in routes.split("  - route: ").skip(1) {
            let name = route.lines().next().unwrap();
            if !["O", "X", "P"].contains(&name) {
                continue;
            }
            let target = route
                .lines()
                .find_map(|l| l.trim().strip_prefix("test: "))
                .unwrap_or_else(|| panic!("{}: route {name} has no test", path.display()));
            assert!(
                root.join(target).is_file(),
                "{}: route {name}: missing {target}",
                path.display()
            );
        }
    }
}

#[test]
fn rejects_removed_generator_and_each_metadata_field() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let original = std::fs::read_to_string(root.join("tests/data/fin/fin.tsv")).unwrap();
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("data-header-{}.tsv", std::process::id()));
    for field in [
        "generator:",
        "version",
        "Python=",
        "mpmath=",
        "numpy=",
        "ht=",
        "date=",
        "precision=",
    ] {
        let broken = original.replacen(field, "removed", 1);
        std::fs::write(&scratch, broken).unwrap();
        let out = Command::new("python3")
            .arg("-I")
            .arg(root.join("tools/check_fixtures.py"))
            .arg(&scratch)
            .output()
            .unwrap();
        assert!(!out.status.success(), "accepted missing {field}");
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(
            error.contains(scratch.file_name().unwrap().to_str().unwrap()),
            "{error}"
        );
        assert!(error.contains("header"), "{error}");
    }
    std::fs::write(&scratch, &original).unwrap();
    let out = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/check_fixtures.py"))
        .arg(&scratch)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn repository_data_headers_are_complete() {
    let out = Command::new("python3")
        .arg("-I")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_fixtures.py"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn core_dependencies_follow_owner_policy() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("bash")
        .arg(root.join("tools/gate.d/45-document-audit.sh"))
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn documented_examples_compile_and_run() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("cargo")
        .args(["test", "--offline", "--locked", "-j", "2", "--doc"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn generic_bounds_and_callback_names_are_not_arguments() {
    let source = "\
/// `callback` receives a byte.
/// # Usage
/// # Examples
/// # See also
pub fn callback<T: Copy, U: Copy>(callback: fn(inner: T) -> U) {}
";
    let Some((ok, out)) = check(&scratch("nested-signature", source)) else {
        return;
    };
    assert!(ok, "{out}");
    let source = source.replace("/// `callback` receives a byte.", "/// Receives a byte.");
    let Some((ok, out)) = check(&scratch("nested-missing", &source)) else {
        return;
    };
    assert!(!ok, "{out}");
    assert!(out.contains("argument `callback`"), "{out}");
}

#[test]
fn property_temperature_phrasings_require_documentation() {
    for (index, note) in [
        "properties evaluated at the bulk temperature",
        "bulk properties are used",
        "properties evaluated at film temperature",
        "fluid properties are taken at wall temperature",
        "properties at the mean film temperature",
    ]
    .into_iter()
    .enumerate()
    {
        let root = scratch(&format!("location-phrasing-{index}"), FULL);
        std::fs::create_dir_all(root.join("spec")).unwrap();
        std::fs::write(
            root.join("spec/lib.yaml"),
            format!("module: lib\nrange_note: \"{note}\"\n"),
        )
        .unwrap();
        let Some((ok, out)) = check(&root) else {
            return;
        };
        assert!(!ok, "accepted {note}: {out}");
        assert!(out.contains("property location"), "{out}");
    }
}

#[test]
fn main_fixture_metadata_is_checked_too() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let original = std::fs::read_to_string(root.join("tests/fixtures/values.tsv")).unwrap();
    let copy = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("main-header-{}.tsv", std::process::id()));
    std::fs::write(&copy, &original).unwrap();
    let run = || {
        Command::new("python3")
            .arg("-I")
            .arg(root.join("tools/check_fixtures.py"))
            .arg(&copy)
            .output()
            .unwrap()
    };
    let out = run();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    for (field, replacement) in [
        ("gen_fixtures.py 1.0", "gen_fixtures.py unknown"),
        ("mpmath 1.4.1", "mpmath unknown"),
        ("at 70 digits", "at unknown precision"),
    ] {
        std::fs::write(&copy, original.replace(field, replacement)).unwrap();
        let out = run();
        assert!(!out.status.success(), "accepted missing {field}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("header"));
    }
}

#[test]
fn every_new_family_rejects_a_removed_generator_line() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for relative in [
        "tests/data/fin/fin.tsv",
        "tests/data/fin/annular_fin.tsv",
        "tests/data/fin/bessel_mod.tsv",
        "tests/data/phase_change/phase_change.tsv",
        "tests/data/uncertain_reference.tsv",
    ] {
        let original = std::fs::read_to_string(root.join(relative)).unwrap();
        let copy = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "removed-{}-{}",
            std::process::id(),
            relative.replace('/', "-")
        ));
        std::fs::write(&copy, original.split_once('\n').unwrap().1).unwrap();
        let out = Command::new("python3")
            .arg("-I")
            .arg(root.join("tools/check_fixtures.py"))
            .arg(&copy)
            .output()
            .unwrap();
        assert!(
            !out.status.success(),
            "accepted {relative} without its generator"
        );
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(
            error.contains(copy.file_name().unwrap().to_str().unwrap()),
            "{error}"
        );
        assert!(error.contains("header missing generator"), "{error}");
    }
}

#[test]
fn document_inventory_and_printed_examples_are_current() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/oracle/gen_document_audit.py"))
        .arg("--check")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn phase_change_uncertainty_audit_distinguishes_slope_methods() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy; m = runpy.run_path('tools/oracle/gen_document_audit.py'); print(m['build']())",
        ])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let table = String::from_utf8(out.stdout).unwrap();
    for (name, method) in [
        ("rohsenow_heat_flux_u", "central-difference"),
        ("rohsenow_excess_temperature_u", "central-difference"),
        ("zuber_critical_heat_flux_u", "central-difference"),
        ("nusselt_film_thickness_u", "central-difference"),
        ("nusselt_film_local_coefficient_u", "central-difference"),
        ("nusselt_film_condensation_plate_u", "central-difference"),
        ("inclined_plate_gravity_u", "analytic"),
        ("condensate_flow_per_width_u", "analytic"),
        ("film_reynolds_number_u", "analytic"),
    ] {
        let row = table
            .lines()
            .find(|line| line.starts_with(&format!("| `{name}` (")))
            .unwrap();
        assert!(
            row.contains(&format!("Plain nominal value; f64 {method} slopes")),
            "{row}"
        );
    }
}

#[test]
fn phase_change_propagation_audit_records_full_gradient_arithmetic() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let table = std::fs::read_to_string(root.join("docs/sverif/function-audit.md")).unwrap();
    for (base, method) in [
        ("rohsenow_heat_flux", "forward differentiation"),
        ("rohsenow_excess_temperature", "forward differentiation"),
        ("zuber_critical_heat_flux", "forward differentiation"),
        ("nusselt_film_thickness", "forward differentiation"),
        ("nusselt_film_local_coefficient", "forward differentiation"),
        ("nusselt_film_condensation_plate", "forward differentiation"),
        ("inclined_plate_gravity", "analytic"),
        ("condensate_flow_per_width", "analytic"),
        ("film_reynolds_number", "analytic"),
    ] {
        let row = table
            .lines()
            .find(|line| line.starts_with(&format!("| `{base}_propagate` (")))
            .unwrap_or_else(|| panic!("missing propagation audit for {base}"));
        assert!(
            row.contains(&format!("f64 {method} full gradient")),
            "{row}"
        );
        assert!(
            row.contains("`values`") && row.contains("`std_devs`") && row.contains("`correlation`"),
            "{row}"
        );
    }
}

#[test]
fn core_dependency_policy_failure_cannot_be_hidden_by_inventory_success() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let scratch = scratch("dependency-policy", "");
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    std::fs::write(
        scratch.join("Cargo.toml"),
        manifest.replace("[dependencies]", "[dependencies]\nunapproved = \"1.0\""),
    )
    .unwrap();
    std::fs::create_dir_all(scratch.join("tools/oracle")).unwrap();
    std::fs::write(
        scratch.join("tools/oracle/gen_document_audit.py"),
        "print('inventory sentinel')\n",
    )
    .unwrap();
    let out = Command::new("bash")
        .arg(root.join("tools/gate.d/45-document-audit.sh"))
        .current_dir(&scratch)
        .output()
        .unwrap();
    assert!(!out.status.success(), "accepted an unapproved dependency");
    assert!(String::from_utf8_lossy(&out.stderr).contains("unapproved core dependency"));
    assert!(!String::from_utf8_lossy(&out.stdout).contains("inventory sentinel"));
}
