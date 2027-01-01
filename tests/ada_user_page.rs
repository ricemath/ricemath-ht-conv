//! Given/When/Then tests of the Ada user page `docs/ada.md`, the scope page and the changelog.

use std::fs;
#[cfg(unix)]
use std::path::Path;
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn read(p: &str) -> String {
    fs::read_to_string(format!("{ROOT}/{p}")).unwrap()
}

/// The base names that the coverage script finds as Ada Measured forms, by the same script.
#[cfg(unix)]
fn ada_covered() -> Vec<String> {
    let header = read("capi/include/ricemath_ht_conv_uncertain_calls.h");
    let mut names: Vec<String> = Vec::new();
    for w in header.split("rm_ht_conv_").skip(1) {
        let id: String = w
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if let Some(b) = id.strip_suffix("_u").or(id.strip_suffix("_propagate")) {
            let b = b.strip_suffix("_f32").unwrap_or(b);
            if !names.iter().any(|n| n == b) {
                names.push(b.to_string());
            }
        }
    }
    // Keep the names that the script does not report as missing.
    let out = Command::new("python3")
        .args([
            "-I",
            &format!("{ROOT}/tools/check_ada_uncertain_coverage.py"),
        ])
        .arg(format!(
            "{ROOT}/capi/include/ricemath_ht_conv_uncertain_calls.h"
        ))
        .arg(format!("{ROOT}/ada"))
        .output()
        .unwrap();
    let missing = String::from_utf8_lossy(&out.stdout).into_owned();
    let missing: Vec<&str> = missing.lines().collect();
    names.retain(|n| !missing.contains(&n.as_str()));
    names
}

#[cfg(unix)]
fn title_case(n: &str) -> String {
    n.split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join("_")
}

/// Given the C header and docs/ada.md, when they are compared, then each function with an
/// Ada uncertainty form is named on the page, and the scope page names it too.
#[cfg(unix)]
#[test]
fn the_user_page_names_each_function() {
    if !tool_present("python3", "--version") {
        return;
    }
    let names = ada_covered();
    assert!(names.len() >= 25, "found {} names", names.len());
    let page = read("docs/ada.md");
    let section = &page[page.find("## Uncertainty").unwrap()..];
    let scope = read("docs/uncertainty-scope.md");
    for n in &names {
        assert!(
            section.contains(&format!("`{}`", title_case(n))),
            "page lacks {n}"
        );
        assert!(scope.contains(&format!("`{n}`")), "scope page lacks {n}");
    }
}

/// Given the two examples in docs/ada.md, when they are compiled and run with the Ada
/// toolchain, then each gives the result that the page shows (skipped without gnatmake).
#[cfg(unix)]
#[test]
fn the_page_examples_run() {
    if !tool_present("gnatmake", "--version") {
        return;
    }
    let page = read("docs/ada.md");
    let start = page
        .find("Plain call and call with an uncertainty")
        .unwrap();
    let block = &page[start..];
    let a = block.find("```ada\n").unwrap() + 7;
    let code = &block[a..a + block[a..].find("```").unwrap()];
    let code_only: String = code
        .lines()
        .filter(|l| !l.trim_start().starts_with("--"))
        .collect::<Vec<_>>()
        .join("\n");
    let comments = code
        .lines()
        .filter(|l| l.trim_start().starts_with("--"))
        .collect::<Vec<_>>()
        .join(" ");
    let prog = format!(
        "with Ada.Text_IO; with Ricemath_Ht_Conv; use Ricemath_Ht_Conv;\n\
         with Ricemath_Ht_Conv.Internal_Classic;\nprocedure Page_Ex is\n\
         package Ic is new Ricemath_Ht_Conv.Internal_Classic (Double);\n{code_only}\n\
         begin\nAda.Text_IO.Put_Line (Long_Float'Image (Plain.Value.Value));\n\
         Ada.Text_IO.Put_Line (Long_Float'Image (Meas.Value));\n\
         Ada.Text_IO.Put_Line (Long_Float'Image (Meas.Std_Dev));\nend Page_Ex;\n"
    );
    let dir = std::env::temp_dir().join(format!("ada_page_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("page_ex.adb"), prog).unwrap();
    let b = Command::new("gnatmake")
        .current_dir(&dir)
        .args([
            "-q",
            "-gnat2022",
            &format!("-I{ROOT}/ada/src"),
            "page_ex.adb",
        ])
        .output()
        .unwrap();
    assert!(b.status.success(), "{}", String::from_utf8_lossy(&b.stderr));
    let r = Command::new(dir.join("page_ex")).output().unwrap();
    let out = String::from_utf8_lossy(&r.stdout).into_owned();
    let v: Vec<f64> = out.lines().map(|l| l.trim().parse().unwrap()).collect();
    let shown = |label: &str| -> f64 {
        let i = comments.find(label).unwrap() + label.len();
        let s: String = comments[i..]
            .chars()
            .skip_while(|c| !c.is_ascii_digit())
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        s.parse().unwrap()
    };
    assert!((v[0] - shown("Plain.Value.Value is")).abs() < 1e-9);
    assert_eq!(v[0].to_bits(), v[1].to_bits());
    assert!((v[2] - shown("Meas.Std_Dev is")).abs() < 1e-9);
    let _ = fs::remove_dir_all(&dir);
}

/// Given the finished tree, when the page check runs, then it passes and no file of
/// docs/pages/ is written (no generator writes that folder).
#[cfg(unix)]
#[test]
fn generated_pages_are_current() {
    if !tool_present("python3", "--version") {
        return;
    }
    let before = fs::read(format!("{ROOT}/docs/pages/functions.md")).unwrap();
    let o = Command::new("python3")
        .args(["-I", &format!("{ROOT}/tools/check_pages.py")])
        .current_dir(ROOT)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stdout));
    assert_eq!(
        before,
        fs::read(format!("{ROOT}/docs/pages/functions.md")).unwrap()
    );
    assert!(Path::new(&format!("{ROOT}/docs/pages")).is_dir());
}

/// Given explicit uncertainty forms, when pages are checked, then both suffixes need
/// links beside the plain function, while orphan forms remain standalone functions.
#[cfg(unix)]
#[test]
fn explicit_uncertainty_forms_need_links_beside_the_plain_function() {
    let script = r#"
import pathlib, runpy
checker = runpy.run_path('tools/check_pages.py')
check = checker['check_measured_forms']
public = {'extra', 'extra_u', 'extra_propagate', 'orphan_u', 'orphan_propagate'}
forms = {'extra_u', 'extra_propagate'}
linked = '### extra\n`extra_u` and `extra_propagate`\n'
assert check(linked, public) == (forms, [])
for form in sorted(forms):
    missing = linked.replace(f'`{form}`', '')
    found, faults = check(missing, public)
    assert found == forms, found
    assert len(faults) == 1 and form in faults[0], faults
    misplaced = missing + f'### other\n`{form}`\n'
    assert check(misplaced, public) == (forms, faults)
remaining = sorted(public - forms)
faults = checker['check_coverage']('Not in this language: extra.', 'l.md', remaining, {})
assert len(faults) == 2 and all('orphan_' in fault for fault in faults), faults
root = pathlib.Path.cwd()
source = (root / 'src/phase_change.rs').read_text()
names = set(checker['re'].findall(r'(?m)^pub fn (\w+)', source))
found, faults = check((root / 'docs/pages/functions.md').read_text(), names)
assert len([name for name in found if name.endswith('_propagate')]) == 9, found
assert not faults, faults
"#;
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(ROOT)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Given docs/uncertainty-scope.md and the coverage check, when compared, then the page lists
/// the same count as the check and CHANGELOG.md has an Ada entry for it.
#[cfg(unix)]
#[test]
fn the_scope_page_agrees_with_the_ada_coverage() {
    if !tool_present("python3", "--version") {
        return;
    }
    let n = ada_covered().len();
    let scope = read("docs/uncertainty-scope.md");
    let ada = &scope[scope.find("## Ada").unwrap()..];
    assert!(ada.contains(&format!("for {n} functions")), "count {n}");
    // CHANGELOG.md is a joined file: its text comes from the parts at run time.
    let shown = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "CHANGELOG.md"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(shown.status.success());
    let log = String::from_utf8(shown.stdout).unwrap();
    assert!(log.contains(&format!(
        "names the {n} functions that have a `Measured` form"
    )));
}
