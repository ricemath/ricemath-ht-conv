//! Offline checks that the release workflows install what they call and run to their end.
use std::{fs, path::Path, process::Command};

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// Split a workflow into jobs: (job name, text). Jobs sit under the top-level `jobs:` key.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if !line.starts_with(' ') && !line.is_empty() && !line.starts_with('#') {
            in_jobs = line.starts_with("jobs:");
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

/// The unpacked crate file has no `.github/`: then print a note and let the test pass.
fn have_workflows() -> bool {
    let ok = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".github/workflows")
        .is_dir();
    if !ok {
        eprintln!("no .github/workflows here: skipped");
    }
    ok
}

fn workflow_files() -> Vec<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| {
            Path::new(n)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("yml"))
        })
        .collect();
    names.sort();
    names
}

/// Names of `LIB_*` variables that a workflow uses but does not define.
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut undefined = Vec::new();
    let bytes: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i + 4 < bytes.len() {
        let start_ok = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == '_');
        if start_ok && bytes[i..i + 4].iter().collect::<String>() == "LIB_" {
            let mut j = i;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j] == '_' || bytes[j].is_ascii_digit())
            {
                j += 1;
            }
            let name: String = bytes[i..j].iter().collect();
            let defined = text
                .lines()
                .any(|l| l.trim_start().starts_with(&format!("{name}:")));
            if !defined && !undefined.contains(&name) {
                undefined.push(name);
            }
            i = j;
        } else {
            i += 1;
        }
    }
    undefined
}

#[test]
fn every_lib_name_is_defined() {
    if !have_workflows() {
        return;
    }
    // Given each workflow, when a `LIB_` name is used, then the workflow defines it.
    for file in workflow_files() {
        let missing = undefined_lib_names(&read(&format!(".github/workflows/{file}")));
        assert!(missing.is_empty(), "{file}: undefined {missing:?}");
    }
}

#[test]
fn undefined_lib_name_is_named() {
    if !have_workflows() {
        return;
    }
    // Given a workflow with an undefined `LIB_` name, when checked, then the name is reported.
    let text = "env:\n  LIB_A: 1\njobs:\n  x:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_lib_names(text), vec!["LIB_B".to_string()]);
}

#[test]
fn tools_are_installed_before_use() {
    if !have_workflows() {
        return;
    }
    // Given each job, when it calls cpanm, pytest or Java tools, then an earlier step installs them.
    for file in workflow_files() {
        for (job, text) in jobs(&read(&format!(".github/workflows/{file}"))) {
            let at = |needle: &str| text.find(needle);
            if let Some(first) = at("cpanm --notest") {
                let install = text
                    .find("apt-get install -y cpanminus")
                    .unwrap_or(usize::MAX);
                assert!(install < first, "{file}:{job}: cpanm not installed first");
                assert!(
                    text.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
                    "{file}:{job}: no PERL5LIB"
                );
            }
            if let Some(first) = at("-m pytest") {
                let install = text.find("pip install").unwrap_or(usize::MAX);
                assert!(install < first, "{file}:{job}: pytest not installed first");
            }
            let uses_java = ["javac ", "java --", "mvn ", "java/package.sh"]
                .iter()
                .any(|n| text.contains(n));
            if uses_java {
                let setup = text.find("actions/setup-java@").unwrap_or(usize::MAX);
                let first = ["javac ", "java --", "mvn ", "java/package.sh"]
                    .iter()
                    .filter_map(|n| text.find(n))
                    .min()
                    .unwrap();
                assert!(setup < first, "{file}:{job}: no setup-java before Java use");
                assert!(
                    !text.contains("JAVA_HOME_"),
                    "{file}:{job}: searches for a machine Java"
                );
            }
        }
    }
}

#[test]
fn c_release_makes_target_before_rustc() {
    if !have_workflows() {
        return;
    }
    // Given the cpu-level step, when read, then `mkdir -p target` comes before the rustc call.
    let text = read(".github/workflows/c-release.yml");
    let mk = text
        .find("mkdir -p target\n          rustc")
        .expect("mkdir before rustc");
    assert!(mk < text.find("-o target/cpu-level").unwrap());
}

fn verify_step_script() -> String {
    let text = read(".github/workflows/cpan.yml");
    let start = text.find("name: Verify the tag version").unwrap();
    let rest = &text[start..];
    let run = rest.find("run: |\n").unwrap() + "run: |\n".len();
    let body = &rest[run..];
    let end = body.find("      - name:").unwrap_or(body.len());
    body[..end]
        .lines()
        .map(|l| l.strip_prefix("          ").unwrap_or(l))
        .collect::<Vec<_>>()
        .join("\n")
}

fn run_verify(tag: &str, tarball: &str) -> bool {
    let tmp = std::env::temp_dir().join(format!(
        "htconv-cpan-{}-{}",
        std::process::id(),
        tag.replace('/', "_")
    ));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("dist")).unwrap();
    fs::write(tmp.join("dist").join(tarball), "").unwrap();
    fs::write(tmp.join("env"), "").unwrap();
    let ok = Command::new("bash")
        .arg("-c")
        .arg(verify_step_script())
        .current_dir(&tmp)
        .env("TAG", tag)
        .env("GITHUB_ENV", tmp.join("env"))
        .output()
        .unwrap()
        .status
        .success();
    let _ = fs::remove_dir_all(&tmp);
    ok
}

#[test]
fn cpan_tag_check_compares_with_the_v_on_both_sides() {
    if !have_workflows() {
        return;
    }
    // Given tarball ...-v0.2.0, when the step runs, then v0.2.0 and perl-v0.2.0 pass and v0.2.1 fails.
    let name = "Math-RiceMath-HtConv-v0.2.0.tar.gz";
    assert!(run_verify("v0.2.0", name));
    assert!(run_verify("perl-v0.2.0", name));
    assert!(!run_verify("v0.2.1", name));
    // A tarball with no v also passes for the same tag.
    assert!(run_verify("v0.2.0", "Math-RiceMath-HtConv-0.2.0.tar.gz"));
}
