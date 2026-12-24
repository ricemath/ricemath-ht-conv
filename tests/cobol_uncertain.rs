//! Checks the COBOL `-U` copybook: one paragraph for each in-scope function that has a C
//! `_propagate` call, the example, and that the plain example is unchanged.

use std::fs::read_to_string;

type R = Result<(), Box<dyn core::error::Error>>;

fn in_scope_names() -> Result<Vec<String>, Box<dyn core::error::Error>> {
    let scope = read_to_string("docs/uncertainty-scope.md")?;
    Ok(scope
        .lines()
        .filter(|l| l.starts_with("| `") && l.contains("| in scope |"))
        .filter_map(|l| l.split('`').nth(1).map(str::to_owned))
        .collect())
}

#[test]
fn every_in_scope_function_has_a_u_paragraph() -> R {
    let proc = read_to_string("cobol/copy/htconv_u_proc.cpy")?;
    let header = read_to_string("capi/include/ricemath_ht_conv_uncertain_calls.h")?;
    let names = in_scope_names()?;
    assert!(names.len() >= 60, "scope table read: {}", names.len());
    for name in names {
        let call = format!("rm_ht_conv_{name}_propagate(");
        if !header.contains(&call) {
            continue;
        }
        let para = format!("\n       {}-U.\n", name.to_uppercase().replace('_', "-"));
        assert!(proc.contains(&para), "no paragraph for {name}");
        assert!(
            proc.contains(&format!("CALL \"rm_ht_conv_{name}_propagate\"")),
            "{name}"
        );
    }
    Ok(())
}

#[test]
fn paragraph_count_equals_propagate_count() -> R {
    let proc = read_to_string("cobol/copy/htconv_u_proc.cpy")?;
    let header = read_to_string("capi/include/ricemath_ht_conv_uncertain_calls.h")?;
    let paragraphs = proc
        .lines()
        .filter(|l| l.starts_with("       ") && l.ends_with("-U.") && !l.contains("NOTE-TEXT"))
        .count();
    let propagate = header
        .lines()
        .filter(|l| l.contains("_propagate(") && !l.contains("_f32_propagate("))
        .count();
    assert_eq!(paragraphs, propagate);
    Ok(())
}

#[test]
fn example_uses_arrays_notes_and_note_text() -> R {
    let src = read_to_string("cobol/examples/uncertain.cob")?;
    for part in [
        "U-OUT-NOTE",
        "NOTE-TEXT-U",
        "U-USE-CORR",
        "U-GRAD(1)",
        "DET-FIELD",
    ] {
        assert!(src.contains(part), "{part}");
    }
    let out = read_to_string("cobol/examples/uncertain.out")?;
    assert!(out.contains("note near_limit"), "{out}");
    assert!(out.contains("input std_dev"), "{out}");
    Ok(())
}

#[test]
fn plain_example_is_unchanged() -> R {
    let out = read_to_string("cobol/examples/nusselt.out")?;
    assert!(out.starts_with("Nusselt number:"), "{out}");
    let src = read_to_string("cobol/examples/nusselt.cob")?;
    assert!(!src.contains("-U"));
    Ok(())
}
