//! Release 0.1 checks: the crate version and the function table of the README.

/// The 31 public functions of the crate, one per README table line.
const FUNCTIONS: [&str; 31] = [
    "concentric_cylinders_conductivity_ratio",
    "concentric_spheres_conductivity_ratio",
    "churchill_bernstein_cylinder_nusselt",
    "zukauskas_cylinder_nusselt",
    "whitaker_sphere_nusselt",
    "hollands_horizontal_enclosure_nusselt",
    "globe_dropkin_horizontal_enclosure_nusselt",
    "catton_vertical_enclosure_nusselt",
    "macgregor_emery_vertical_enclosure_nusselt",
    "flat_plate_laminar_local_nusselt",
    "flat_plate_laminar_average_nusselt",
    "flat_plate_turbulent_local_nusselt",
    "flat_plate_mixed_average_nusselt",
    "churchill_ozoe_flat_plate_local_nusselt",
    "horizontal_plate_upper_hot_nusselt",
    "horizontal_plate_lower_hot_nusselt",
    "sieder_tate_turbulent_nusselt",
    "colburn_nusselt",
    "petukhov_nusselt",
    "hausen_nusselt",
    "sieder_tate_laminar_nusselt",
    "dittus_boelter_nusselt",
    "gnielinski_nusselt",
    "petukhov_friction_factor",
    "churchill_chu_vertical_plate_nusselt",
    "churchill_chu_vertical_plate_laminar_nusselt",
    "churchill_chu_horizontal_cylinder_nusselt",
    "churchill_sphere_natural_nusselt",
    "zukauskas_tube_bank_nusselt",
    "zukauskas_row_correction",
    "tube_bank_max_velocity_ratio",
];

#[test]
fn version_is_0_1_0() {
    assert_eq!(ricemath_ht_conv::VERSION, "0.1.0");
}

#[test]
fn readme_table_names_every_public_function() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/README.md");
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let table: Vec<&str> = text.lines().filter(|line| line.starts_with('|')).collect();
    for name in FUNCTIONS {
        assert!(
            table.iter().any(|line| line.contains(name)),
            "no README table line names {name}"
        );
    }
}
