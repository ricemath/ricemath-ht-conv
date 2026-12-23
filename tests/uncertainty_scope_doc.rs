//! Checks that `docs/uncertainty-scope.md` lists each public function of `src/*.rs` with a scope
//! (`in scope`, or `not in scope` with a reason), and each seam row with a result.
//! The page is written by `python3 -I tools/oracle/gen_uncertainty_scope.py`.

fn public_function_names() -> Result<Vec<String>, Box<dyn core::error::Error>> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir("src")? {
        let path = entry?.path();
        if path.extension().is_none_or(|x| x != "rs") {
            continue;
        }
        for line in std::fs::read_to_string(&path)?.lines() {
            let rest = line
                .strip_prefix("pub fn ")
                .or_else(|| line.strip_prefix("pub const fn "));
            if let Some(rest) = rest {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                names.push(name);
            }
        }
    }
    names.sort();
    Ok(names)
}

#[test]
fn each_public_function_is_in_the_scope_table() -> Result<(), Box<dyn core::error::Error>> {
    let doc = std::fs::read_to_string("docs/uncertainty-scope.md")?;
    let names = public_function_names()?;
    assert!(names.len() > 60, "found only {} functions", names.len());
    for name in &names {
        let prefix = format!("| `{name}` | ");
        let row = doc
            .lines()
            .find(|l| l.starts_with(&prefix))
            .ok_or_else(|| format!("{name} is not in the table"))?;
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        let scope = cells.get(3).copied().unwrap_or("");
        if let Some(reason) = scope.strip_prefix("not in scope:") {
            assert!(reason.trim().len() > 5, "{name}: no reason");
        } else {
            assert_eq!(scope, "in scope", "{name}: scope cell");
        }
    }
    Ok(())
}

#[test]
fn each_seam_row_has_a_result() -> Result<(), Box<dyn core::error::Error>> {
    let doc = std::fs::read_to_string("docs/uncertainty-scope.md")?;
    let section = doc
        .split("## Seam table")
        .nth(1)
        .and_then(|s| s.split("## Domain edges").next())
        .ok_or("no seam table")?;
    let rows: Vec<_> = section.lines().filter(|l| l.starts_with("| `")).collect();
    assert!(rows.len() >= 15, "seam rows: {}", rows.len());
    for row in rows {
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        assert!(
            matches!(cells.get(11), Some(&("corner" | "jump"))),
            "no result in {row}"
        );
    }
    Ok(())
}
