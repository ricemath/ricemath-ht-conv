//! Runnable Rust blocks from the README and how-to guides, one test per block.

use ricemath_ht_conv::{
    Error, HeatFlow, colburn_nusselt, dittus_boelter_nusselt, gnielinski_nusselt,
    petukhov_friction_factor,
};

#[test]
fn readme_block_1_quick_start() {
    let fd = petukhov_friction_factor(5e4_f64).unwrap();
    let nu = gnielinski_nusselt(5e4_f64, 3.0, fd.value).unwrap();
    assert!(nu.in_range());
    assert!((nu.value - 226.25).abs() < 0.01);
}

#[test]
fn readme_block_2_errors() {
    let low = dittus_boelter_nusselt(5e3_f64, 3.0, HeatFlow::ToFluid).unwrap();
    assert_eq!(low.out_of_range, Some("re"));
    assert_eq!(low.checked(), Err(Error::OutOfRange { name: "re" }));
    let bad = dittus_boelter_nusselt(-1.0_f64, 3.0, HeatFlow::ToFluid);
    assert!(matches!(bad, Err(Error::InvalidInput { name: "re", .. })));
}

#[test]
fn readme_block_3_f32_and_f64() {
    let nu32 = colburn_nusselt(5e4_f32, 3.0).unwrap();
    let nu64 = colburn_nusselt(5e4_f64, 3.0).unwrap();
    assert!((f64::from(nu32.value) / nu64.value - 1.0).abs() < 1e-4);
}

#[test]
fn nusselt_number_turbulent_tube_flow_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_ht_conv::{gnielinski_nusselt, petukhov_friction_factor};
    use std::io::Write;

    let re = 5e4_f64; // Reynolds number, dimensionless, on inner diameter.
    let pr = 3.0; // Prandtl number, dimensionless, at bulk temperature.
    let fd = petukhov_friction_factor(re)?.checked()?;
    let nu = gnielinski_nusselt(re, pr, fd)?.checked()?;
    assert!(nu.is_finite() && nu > 0.0);
    writeln!(std::io::stdout(), "Darcy factor = {fd}, Nu = {nu}")?;
    Ok(())
}

#[test]
fn nusselt_number_laminar_tube_flow_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_ht_conv::{hausen_nusselt, sieder_tate_laminar_nusselt};
    use std::io::Write;

    let re = 1000.0_f64; // Reynolds number, dimensionless, on inner diameter.
    let pr = 1.0; // Prandtl number, dimensionless.
    let d_over_l = 0.008; // Inner diameter / length, same length units.
    let viscosity_ratio = 1.0; // Bulk / wall viscosity, same viscosity units.
    let hausen = hausen_nusselt(re, pr, d_over_l)?.checked()?;
    let sieder = sieder_tate_laminar_nusselt(re, pr, d_over_l, viscosity_ratio)?.checked()?;
    assert!(hausen > 3.66 && sieder > 0.0);
    writeln!(
        std::io::stdout(),
        "Hausen Nu = {hausen}, Sieder-Tate Nu = {sieder}"
    )?;
    Ok(())
}

#[test]
fn nusselt_number_flat_plate_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_ht_conv::{flat_plate_laminar_average_nusselt, flat_plate_laminar_local_nusselt};
    use std::io::Write;

    let re = 1e5_f64; // Dimensionless Re at x (local) or L (mean).
    let pr = 0.7; // Dimensionless Pr at film temperature.
    let local = flat_plate_laminar_local_nusselt(re, pr)?.checked()?;
    let mean = flat_plate_laminar_average_nusselt(re, pr)?.checked()?;
    assert!((mean / local - 2.0).abs() < f64::EPSILON);
    writeln!(std::io::stdout(), "Local Nu = {local}, mean Nu = {mean}")?;
    Ok(())
}

#[test]
fn nusselt_number_cylinder_sphere_cross_flow_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_ht_conv::{churchill_bernstein_cylinder_nusselt, whitaker_sphere_nusselt};
    use std::io::Write;

    let re = 1e4_f64; // Reynolds number, dimensionless, on diameter.
    let pr = 0.71; // Prandtl number, dimensionless.
    let viscosity_ratio = 1.0; // Free-stream / wall viscosity, same units.
    let cylinder = churchill_bernstein_cylinder_nusselt(re, pr)?.checked()?;
    let sphere = whitaker_sphere_nusselt(re, pr, viscosity_ratio)?.checked()?;
    assert!(cylinder > 0.0 && sphere > 2.0);
    writeln!(
        std::io::stdout(),
        "Cylinder Nu = {cylinder}, sphere Nu = {sphere}"
    )?;
    Ok(())
}

// Given a guide block, when its example changes, then its runnable test must change too.
fn assert_guide_block(guide: &str) {
    let tests = include_str!("doc_examples.rs");
    assert_eq!(guide.matches("```rust\n").count(), 1);
    for block in guide.split("```rust\n").skip(1) {
        let body = block.split("\n```").next().unwrap();
        let indented = body
            .lines()
            .map(|line| {
                if line.is_empty() {
                    String::new()
                } else {
                    format!("    {line}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            tests.contains(&indented),
            "guide block differs from its test"
        );
    }
}

#[test]
fn guide_blocks_match_runnable_tests() {
    assert_guide_block(include_str!(
        "../docs/guide/nusselt-number-turbulent-tube-flow.md"
    ));
    assert_guide_block(include_str!(
        "../docs/guide/nusselt-number-laminar-tube-flow.md"
    ));
    assert_guide_block(include_str!("../docs/guide/nusselt-number-flat-plate.md"));
    assert_guide_block(include_str!(
        "../docs/guide/nusselt-number-cylinder-sphere-cross-flow.md"
    ));
}

// Given README task links, when the index is read, then every task has a linked page.
#[test]
fn guide_index_covers_readme_tasks() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("Which function do I need?"));
    for link in readme.split("](docs/guide/").skip(1) {
        let page = link.split(')').next().unwrap();
        assert!(root.join("docs/guide").join(page).is_file(), "{page}");
        assert!(index.contains(&format!("]({page})")), "{page}");
    }
}

// Given README and guide links, when resolved relative to each page, then targets exist locally.
#[test]
fn readme_and_guide_links_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let source = std::fs::read_to_string(&page).unwrap();
        for link in source.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            assert!(!target.contains("://"), "external target: {target}");
            let file = target.split('#').next().unwrap();
            assert!(
                page.parent().unwrap().join(file).is_file(),
                "{}: {target}",
                page.display()
            );
        }
        if page.parent() == Some(root.join("docs/guide").as_path())
            && page.file_name().unwrap() != "index.md"
        {
            assert_guide_block(&source);
        }
    }
}
