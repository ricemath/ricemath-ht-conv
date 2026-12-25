//! Runnable Rust blocks from the README and how-to guides, one test per block.

use ricemath_ht_conv::{
    Error, HeatFlow, colburn_nusselt, dittus_boelter_nusselt, gnielinski_nusselt,
    petukhov_friction_factor,
};

/// Tested copy of the first Quick start program of the README. It returns what the program prints.
fn quick_start_result() -> String {
    let fd = petukhov_friction_factor(5e4_f64).unwrap();
    let nu = gnielinski_nusselt(5e4_f64, 3.0, fd.value).unwrap();
    assert!(nu.in_range());
    format!("Nu = {:.2}", nu.value)
}

/// Tested copy of the second Quick start program of the README. It returns what the program prints.
fn quick_start_error() -> String {
    let bad = dittus_boelter_nusselt(-1.0_f64, 3.0, HeatFlow::ToFluid);
    match bad {
        Err(Error::InvalidInput { name, reason }) => format!("{name}: {reason}"),
        other => format!("{other:?}"),
    }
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

/// Tested copy of the example of each function section of the README. It returns what the
/// `println!` line of the example prints.
fn readme_example(name: &str) -> String {
    forced_convection_example(name)
        .or_else(|| natural_convection_example(name))
        .or_else(|| duct_example(name))
        .or_else(|| extension_example(name))
        .or_else(|| method_example(name))
        .unwrap_or_else(|| panic!("no example for {name}"))
}

/// The forced convection examples of [`readme_example`]. `None` if `name` is not one of them.
fn forced_convection_example(name: &str) -> Option<String> {
    use ricemath_ht_conv::{
        HeatFlow, TubeLayout, churchill_bernstein_cylinder_nusselt,
        churchill_ozoe_flat_plate_local_nusselt, colburn_nusselt, dittus_boelter_nusselt,
        flat_plate_laminar_average_nusselt, flat_plate_laminar_local_nusselt,
        flat_plate_mixed_average_nusselt, flat_plate_turbulent_local_nusselt, gnielinski_nusselt,
        hausen_nusselt, petukhov_friction_factor, petukhov_nusselt, sieder_tate_laminar_nusselt,
        sieder_tate_turbulent_nusselt, tube_bank_max_velocity_ratio, whitaker_sphere_nusselt,
        zukauskas_cylinder_nusselt, zukauskas_row_correction, zukauskas_tube_bank_nusselt,
    };
    Some(match name {
        "dittus_boelter_nusselt" => format!(
            "{:?}",
            dittus_boelter_nusselt(50000.0_f64, 3.0, HeatFlow::ToFluid)
        ),
        "gnielinski_nusselt" => format!("{:?}", gnielinski_nusselt(50000.0_f64, 3.0, 0.02)),
        "petukhov_friction_factor" => format!("{:?}", petukhov_friction_factor(50000.0_f64)),
        "sieder_tate_turbulent_nusselt" => {
            format!("{:?}", sieder_tate_turbulent_nusselt(50000.0_f64, 3.0, 1.1))
        }
        "colburn_nusselt" => format!("{:?}", colburn_nusselt(50000.0_f64, 3.0)),
        "petukhov_nusselt" => format!("{:?}", petukhov_nusselt(50000.0_f64, 3.0, 0.02)),
        "hausen_nusselt" => format!("{:?}", hausen_nusselt(1000.0_f64, 3.0, 0.01)),
        "sieder_tate_laminar_nusselt" => format!(
            "{:?}",
            sieder_tate_laminar_nusselt(1000.0_f64, 3.0, 0.01, 1.1)
        ),
        "flat_plate_laminar_local_nusselt" => {
            format!("{:?}", flat_plate_laminar_local_nusselt(50000.0_f64, 3.0))
        }
        "flat_plate_laminar_average_nusselt" => {
            format!("{:?}", flat_plate_laminar_average_nusselt(50000.0_f64, 3.0))
        }
        "flat_plate_turbulent_local_nusselt" => {
            format!("{:?}", flat_plate_turbulent_local_nusselt(1e6_f64, 3.0))
        }
        "flat_plate_mixed_average_nusselt" => {
            format!("{:?}", flat_plate_mixed_average_nusselt(1e6_f64, 3.0, 5e5))
        }
        "churchill_ozoe_flat_plate_local_nusselt" => format!(
            "{:?}",
            churchill_ozoe_flat_plate_local_nusselt(50000.0_f64, 3.0)
        ),
        "churchill_bernstein_cylinder_nusselt" => format!(
            "{:?}",
            churchill_bernstein_cylinder_nusselt(50000.0_f64, 3.0)
        ),
        "zukauskas_cylinder_nusselt" => {
            format!("{:?}", zukauskas_cylinder_nusselt(50000.0_f64, 3.0, 3.5))
        }
        "whitaker_sphere_nusselt" => {
            format!("{:?}", whitaker_sphere_nusselt(50000.0_f64, 3.0, 1.1))
        }
        "zukauskas_tube_bank_nusselt" => format!(
            "{:?}",
            zukauskas_tube_bank_nusselt(TubeLayout::Staggered, 50000.0_f64, 3.0, 3.5, 1.5)
        ),
        "zukauskas_row_correction" => format!(
            "{:?}",
            zukauskas_row_correction::<f64>(TubeLayout::Staggered, 10)
        ),
        "tube_bank_max_velocity_ratio" => format!(
            "{:?}",
            tube_bank_max_velocity_ratio(TubeLayout::Staggered, 1.5_f64, 1.5)
        ),
        _ => return None,
    })
}

/// The natural convection examples of [`readme_example`]. `None` if `name` is not one of them.
fn natural_convection_example(name: &str) -> Option<String> {
    use ricemath_ht_conv::{
        catton_vertical_enclosure_nusselt, churchill_chu_horizontal_cylinder_nusselt,
        churchill_chu_vertical_plate_laminar_nusselt, churchill_chu_vertical_plate_nusselt,
        churchill_sphere_natural_nusselt, concentric_cylinders_conductivity_ratio,
        concentric_spheres_conductivity_ratio, globe_dropkin_horizontal_enclosure_nusselt,
        hollands_horizontal_enclosure_nusselt, horizontal_plate_lower_hot_nusselt,
        horizontal_plate_upper_hot_nusselt, macgregor_emery_vertical_enclosure_nusselt,
    };
    Some(match name {
        "churchill_chu_vertical_plate_nusselt" => {
            format!("{:?}", churchill_chu_vertical_plate_nusselt(1e6_f64, 3.0))
        }
        "churchill_chu_vertical_plate_laminar_nusselt" => format!(
            "{:?}",
            churchill_chu_vertical_plate_laminar_nusselt(1e6_f64, 3.0)
        ),
        "churchill_chu_horizontal_cylinder_nusselt" => format!(
            "{:?}",
            churchill_chu_horizontal_cylinder_nusselt(1e6_f64, 3.0)
        ),
        "churchill_sphere_natural_nusselt" => {
            format!("{:?}", churchill_sphere_natural_nusselt(1e6_f64, 3.0))
        }
        "horizontal_plate_upper_hot_nusselt" => {
            format!("{:?}", horizontal_plate_upper_hot_nusselt(1e6_f64))
        }
        "horizontal_plate_lower_hot_nusselt" => {
            format!("{:?}", horizontal_plate_lower_hot_nusselt(1e6_f64))
        }
        "hollands_horizontal_enclosure_nusselt" => {
            format!("{:?}", hollands_horizontal_enclosure_nusselt(10000.0_f64))
        }
        "globe_dropkin_horizontal_enclosure_nusselt" => format!(
            "{:?}",
            globe_dropkin_horizontal_enclosure_nusselt(1e6_f64, 3.0)
        ),
        "catton_vertical_enclosure_nusselt" => {
            format!("{:?}", catton_vertical_enclosure_nusselt(1e6_f64, 3.0, 5.0))
        }
        "macgregor_emery_vertical_enclosure_nusselt" => format!(
            "{:?}",
            macgregor_emery_vertical_enclosure_nusselt(1e6_f64, 3.0, 20.0)
        ),
        "concentric_cylinders_conductivity_ratio" => format!(
            "{:?}",
            concentric_cylinders_conductivity_ratio(1e6_f64, 3.0, 2.0)
        ),
        "concentric_spheres_conductivity_ratio" => format!(
            "{:?}",
            concentric_spheres_conductivity_ratio(1e6_f64, 3.0, 2.0)
        ),
        _ => return None,
    })
}

/// The friction and duct flow examples of [`readme_example`]. `None` if `name` is not one of them.
fn duct_example(name: &str) -> Option<String> {
    use ricemath_ht_conv::internal_classic::{
        lyon_nusselt, seban_shimazaki_nusselt, skupinski_nusselt,
    };
    use ricemath_ht_conv::internal_laminar::{
        rectangular_hydraulic_diameter, shah_entry_mean_nusselt_t,
        shah_london_rectangular_nusselt_h1, shah_london_rectangular_nusselt_t,
        vdi_laminar_mean_nusselt_t,
    };
    use ricemath_ht_conv::internal_turbulent::{
        colebrook_friction_factor, haaland_friction_factor, swamee_jain_friction_factor,
    };
    Some(match name {
        "haaland_friction_factor" => format!("{:?}", haaland_friction_factor(50000.0_f64, 0.001)),
        "swamee_jain_friction_factor" => {
            format!("{:?}", swamee_jain_friction_factor(50000.0_f64, 0.001))
        }
        "colebrook_friction_factor" => {
            format!("{:?}", colebrook_friction_factor(50000.0_f64, 0.001))
        }
        "vdi_laminar_mean_nusselt_t" => {
            format!("{:?}", vdi_laminar_mean_nusselt_t(1000.0_f64, 3.0, 0.01))
        }
        "shah_entry_mean_nusselt_t" => {
            format!("{:?}", shah_entry_mean_nusselt_t(1000.0_f64, 3.0, 0.01))
        }
        "shah_london_rectangular_nusselt_t" => {
            format!("{:?}", shah_london_rectangular_nusselt_t(0.5_f64))
        }
        "shah_london_rectangular_nusselt_h1" => {
            format!("{:?}", shah_london_rectangular_nusselt_h1(0.5_f64))
        }
        "rectangular_hydraulic_diameter" => {
            format!("{:?}", rectangular_hydraulic_diameter(0.02_f64, 0.01))
        }
        "seban_shimazaki_nusselt" => format!("{:?}", seban_shimazaki_nusselt(10000.0_f64)),
        "skupinski_nusselt" => format!("{:?}", skupinski_nusselt(10000.0_f64)),
        "lyon_nusselt" => format!("{:?}", lyon_nusselt(10000.0_f64)),
        _ => return None,
    })
}

/// The flux, start and external examples of [`readme_example`]. `None` if `name` is not one of them.
fn extension_example(name: &str) -> Option<String> {
    use ricemath_ht_conv::cylinder_sphere::{
        fand_cylinder_nusselt, perkins_leppert_cylinder_nusselt,
        sanitjai_goldstein_cylinder_nusselt,
    };
    use ricemath_ht_conv::flat_plate::{
        churchill_ozoe_heat_flux_local_nusselt, flat_plate_laminar_heat_flux_local_nusselt,
        flat_plate_turbulent_heat_flux_local_nusselt, unheated_start_laminar_factor,
        unheated_start_turbulent_factor,
    };
    use ricemath_ht_conv::natural_external::{
        kuehn_goldstein_horizontal_cylinder_nusselt, mixed_convection_nusselt,
        popiel_churchill_vertical_cylinder_nusselt, richardson_number,
    };
    Some(match name {
        "flat_plate_laminar_heat_flux_local_nusselt" => format!(
            "{:?}",
            flat_plate_laminar_heat_flux_local_nusselt(50000.0_f64, 3.0)
        ),
        "flat_plate_turbulent_heat_flux_local_nusselt" => format!(
            "{:?}",
            flat_plate_turbulent_heat_flux_local_nusselt(1e6_f64, 3.0)
        ),
        "churchill_ozoe_heat_flux_local_nusselt" => format!(
            "{:?}",
            churchill_ozoe_heat_flux_local_nusselt(50000.0_f64, 3.0)
        ),
        "unheated_start_laminar_factor" => format!("{:?}", unheated_start_laminar_factor(0.5_f64)),
        "unheated_start_turbulent_factor" => {
            format!("{:?}", unheated_start_turbulent_factor(0.5_f64))
        }
        "fand_cylinder_nusselt" => format!("{:?}", fand_cylinder_nusselt(50000.0_f64, 3.0)),
        "perkins_leppert_cylinder_nusselt" => format!(
            "{:?}",
            perkins_leppert_cylinder_nusselt(50000.0_f64, 3.0, 1.1)
        ),
        "sanitjai_goldstein_cylinder_nusselt" => format!(
            "{:?}",
            sanitjai_goldstein_cylinder_nusselt(50000.0_f64, 3.0)
        ),
        "popiel_churchill_vertical_cylinder_nusselt" => format!(
            "{:?}",
            popiel_churchill_vertical_cylinder_nusselt(1e6_f64, 3.0, 5.0)
        ),
        "kuehn_goldstein_horizontal_cylinder_nusselt" => format!(
            "{:?}",
            kuehn_goldstein_horizontal_cylinder_nusselt(1e6_f64, 3.0)
        ),
        "mixed_convection_nusselt" => {
            format!("{:?}", mixed_convection_nusselt(50.0_f64, 30.0, 3.0, true))
        }
        "richardson_number" => format!("{:?}", richardson_number(1e8_f64, 50000.0)),
        _ => return None,
    })
}

/// The result and `Float` method examples of [`readme_example`]. `None` if `name` is not one of them.
fn method_example(name: &str) -> Option<String> {
    use ricemath_ht_conv::{Float, colburn_nusselt};
    Some(match name {
        "in_range" => format!("{:?}", colburn_nusselt(5e4_f64, 3.0).unwrap().in_range()),
        "checked" => format!("{:?}", colburn_nusselt(5e4_f64, 3.0).unwrap().checked()),
        "from_f64" => format!("{:?}", <f32 as Float>::from_f64(0.1)),
        "to_f64" => format!("{:?}", Float::to_f64(0.5_f32)),
        "abs" => format!("{:?}", Float::abs(-2.5_f64)),
        "sqrt" => format!("{:?}", Float::sqrt(2.0_f64)),
        "cbrt" => format!("{:?}", Float::cbrt(27.0_f64)),
        "powf" => format!("{:?}", Float::powf(2.0_f64, 0.5)),
        "exp" => format!("{:?}", Float::exp(1.0_f64)),
        "exp_m1" => format!("{:?}", Float::exp_m1(1e-3_f64)),
        "ln" => format!("{:?}", Float::ln(10.0_f64)),
        "ln_1p" => format!("{:?}", Float::ln_1p(1e-3_f64)),
        "is_nan" => format!("{:?}", Float::is_nan(f64::NAN)),
        "is_finite" => format!("{:?}", Float::is_finite(1.0_f64)),
        _ => return None,
    })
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
    for link in readme
        .split("](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/guide/")
        .skip(1)
    {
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
            let base = "https://github.com/ricemath/ricemath-ht-conv/blob/main/";
            if page == root.join("README.md") {
                // The README has absolute links, because crates.io shows it away from the repository.
                if target.starts_with('#')
                    || target.starts_with("https://justanyone.com")
                    || target.starts_with("https://github.com/ricemath/ricemath-ht-conv/issues")
                {
                    continue;
                }
                let local = target
                    .strip_prefix(base)
                    .unwrap_or_else(|| panic!("link: {target}"));
                let file = local.split('#').next().unwrap();
                assert!(root.join(file).is_file(), "README.md: {target}");
                continue;
            }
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

#[test]
fn nusselt_number_tube_bank_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_ht_conv::{
        TubeLayout, tube_bank_max_velocity_ratio, zukauskas_row_correction,
        zukauskas_tube_bank_nusselt,
    };
    let layout = TubeLayout::Aligned;
    let transverse_pitch = 2.0_f64; // Transverse pitch / tube diameter, same length units.
    let longitudinal_pitch = 2.0; // Longitudinal pitch / tube diameter, same length units.
    let velocity_ratio =
        tube_bank_max_velocity_ratio(layout, transverse_pitch, longitudinal_pitch)?.checked()?;
    let re = 1e4 * velocity_ratio; // Dimensionless Re on maximum velocity and diameter.
    let bank =
        zukauskas_tube_bank_nusselt(layout, re, 0.7, 0.7, transverse_pitch / longitudinal_pitch)?;
    let correction = zukauskas_row_correction::<f64>(layout, 7)?.checked()?;
    let nu = bank.checked()? * correction;
    assert!(velocity_ratio > 1.0 && correction < 1.0 && nu > 0.0);
    Ok(())
}

#[test]
fn natural_convection_nusselt_number_external_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_ht_conv::{
        churchill_chu_vertical_plate_nusselt, horizontal_plate_upper_hot_nusselt,
    };
    let ra_height = 1e6_f64; // Dimensionless Rayleigh number on vertical plate height.
    let ra_area_perimeter = 1e5_f64; // Dimensionless Rayleigh number on horizontal plate A/P.
    let pr = 0.7; // Dimensionless Prandtl number at film temperature.
    let vertical = churchill_chu_vertical_plate_nusselt(ra_height, pr)?.checked()?;
    let hot_up = horizontal_plate_upper_hot_nusselt(ra_area_perimeter)?.checked()?;
    assert!(vertical > 0.0 && hot_up > 0.0);
    Ok(())
}

#[test]
fn natural_convection_enclosure_nusselt_number_block_1() -> Result<(), Box<dyn core::error::Error>>
{
    use ricemath_ht_conv::{
        catton_vertical_enclosure_nusselt, hollands_horizontal_enclosure_nusselt,
    };
    let ra_gap = 1e4_f64; // Dimensionless Rayleigh number on the plate gap.
    let pr = 0.7; // Dimensionless Prandtl number.
    let h_over_l = 5.0; // Cavity height / gap, same length units.
    let horizontal = hollands_horizontal_enclosure_nusselt(ra_gap)?.checked()?;
    let vertical = catton_vertical_enclosure_nusselt(ra_gap, pr, h_over_l)?.checked()?;
    assert!(horizontal >= 1.0 && vertical > 0.0);
    Ok(())
}

#[test]
fn natural_convection_concentric_cylinders_spheres_block_1()
-> Result<(), Box<dyn core::error::Error>> {
    use ricemath_ht_conv::{
        concentric_cylinders_conductivity_ratio, concentric_spheres_conductivity_ratio,
    };
    let ra_gap = 1e5_f64; // Dimensionless Rayleigh number on radial gap (Do - Di) / 2.
    let pr = 0.7; // Dimensionless Prandtl number.
    let diameter_ratio = 2.0; // Outer / inner diameter, same length units.
    let cylinders =
        concentric_cylinders_conductivity_ratio(ra_gap, pr, diameter_ratio)?.checked()?;
    let spheres = concentric_spheres_conductivity_ratio(ra_gap, pr, diameter_ratio)?.checked()?;
    assert!(cylinders > 0.0 && spheres > 0.0);
    Ok(())
}

/// Take the text of every fenced block of one kind that follows the line `heading`, and stop at the
/// next heading of the same or a higher level.
fn blocks_of<'a>(page: &'a str, heading: &str, kind: &str) -> Vec<&'a str> {
    let level = heading.split(' ').next().unwrap().len();
    let start = page
        .find(&format!("\n{heading}\n"))
        .unwrap_or_else(|| panic!("{heading}"))
        + 1;
    let rest = &page[start + heading.len()..];
    let mut at = 0;
    let mut stop = rest.len();
    for line in rest.lines() {
        let hashes = line.split(' ').next().unwrap_or_default();
        if !hashes.is_empty() && hashes.chars().all(|c| c == '#') && hashes.len() <= level {
            stop = at;
            break;
        }
        at += line.len() + 1;
    }
    let fence = format!("```{kind}\n");
    rest[..stop]
        .split(&fence)
        .skip(1)
        .map(|part| part.split("\n```").next().unwrap_or_default())
        .collect()
}

fn readme_text() -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join("README.md")).unwrap()
}

// Given the README, when the Quick start programs run, then they print the text after them.
#[test]
fn readme_quick_start_prints_what_the_page_shows() {
    let readme = readme_text();
    let shown = blocks_of(&readme, "## Quick start", "text");
    assert_eq!(shown, [quick_start_result(), quick_start_error()]);
}

// Given each function section of the README, when its example runs, then it prints the text after it.
#[test]
fn readme_function_examples_print_what_the_page_shows() {
    let readme = readme_text();
    // Compare without spaces and without the commas that rustfmt adds before a closing bracket.
    let squash = |text: &str| {
        text.split_whitespace()
            .collect::<String>()
            .replace(",)", ")")
    };
    let source = squash(include_str!("doc_examples.rs"));
    let start = readme.find("\n### `").expect("function sections") + 1;
    let end = readme.find("\n## Errors\n").expect("## Errors");
    let page = &readme[start..end];
    let mut count = 0;
    for section in page.split("### `").skip(1) {
        let name = section.split('`').next().unwrap();
        let heading = format!("### `{name}`");
        let code = blocks_of(&readme, &heading, "rust");
        let shown = blocks_of(&readme, &heading, "text");
        let call = code
            .iter()
            .find_map(|block| {
                let block = squash(block);
                let call = block.split("println!(\"{:?}\",").nth(1)?;
                Some(call.trim_end_matches(");").to_string())
            })
            .unwrap_or_else(|| panic!("{name}: no example"));
        assert!(
            source.contains(&format!("format!(\"{{:?}}\",{call}")),
            "{name}: no tested copy of {call}"
        );
        assert_eq!(shown, [readme_example(name)], "{name}");
        count += 1;
    }
    assert!(count >= 31, "only {count} function sections");
}

// Given the Rust example of the uncertainty guide, when it runs, then it makes no error.
#[test]
fn numbers_with_an_uncertainty_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_ht_conv::Measured;
    use ricemath_ht_conv::internal_classic::{colburn_nusselt, colburn_nusselt_u};
    use std::io::Write;

    // Plain call: numbers in, an Estimate out.
    let plain = colburn_nusselt(2.0e4_f64, 0.7)?;
    // Uncertain call: one measured number for each input, in the same order.
    let re = Measured::new(2.0e4_f64, 200.0)?;
    let uncertain = colburn_nusselt_u(re, Measured::exact(0.7))?;
    writeln!(std::io::stdout(), "plain Nu = {:.4}", plain.value)?;
    writeln!(std::io::stdout(), "uncertain Nu = {:.4}", uncertain.value)?;
    writeln!(std::io::stdout(), "std_dev = {:.4}", uncertain.std_dev)?;
    // A warning: re is 10 100, and 2 std_dev below it leaves the good range.
    let low = colburn_nusselt_u(Measured::new(1.01e4_f64, 100.0)?, Measured::exact(0.7))?;
    writeln!(std::io::stdout(), "{low}")?;
    Ok(())
}

// Given the README measured-input example, when it runs, then the values are equal.
#[test]
fn readme_measured_inputs_same_value() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_ht_conv::Measured;
    use ricemath_ht_conv::internal_classic::{colburn_nusselt, colburn_nusselt_u};

    let plain = colburn_nusselt(2.0e4_f64, 0.7)?;
    let re = Measured::new(2.0e4_f64, 200.0)?;
    let uncertain = colburn_nusselt_u(re, Measured::exact(0.7))?;
    assert_eq!(plain.value, uncertain.value);
    assert!((uncertain.std_dev - 0.4508).abs() < 5e-5);
    Ok(())
}
