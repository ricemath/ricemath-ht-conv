//! temp
fn example(name: &str) -> String {
    use ricemath_ht_conv::{Float, HeatFlow, TubeLayout, catton_vertical_enclosure_nusselt, churchill_bernstein_cylinder_nusselt, churchill_chu_horizontal_cylinder_nusselt, churchill_chu_vertical_plate_laminar_nusselt, churchill_chu_vertical_plate_nusselt, churchill_ozoe_flat_plate_local_nusselt, churchill_sphere_natural_nusselt, colburn_nusselt, concentric_cylinders_conductivity_ratio, concentric_spheres_conductivity_ratio, dittus_boelter_nusselt, flat_plate_laminar_average_nusselt, flat_plate_laminar_local_nusselt, flat_plate_mixed_average_nusselt, flat_plate_turbulent_local_nusselt, globe_dropkin_horizontal_enclosure_nusselt, gnielinski_nusselt, hausen_nusselt, hollands_horizontal_enclosure_nusselt, horizontal_plate_lower_hot_nusselt, horizontal_plate_upper_hot_nusselt, macgregor_emery_vertical_enclosure_nusselt, petukhov_friction_factor, petukhov_nusselt, sieder_tate_laminar_nusselt, sieder_tate_turbulent_nusselt, tube_bank_max_velocity_ratio, whitaker_sphere_nusselt, zukauskas_cylinder_nusselt, zukauskas_row_correction, zukauskas_tube_bank_nusselt};
    use ricemath_ht_conv::cylinder_sphere::{fand_cylinder_nusselt, perkins_leppert_cylinder_nusselt, sanitjai_goldstein_cylinder_nusselt};
    use ricemath_ht_conv::flat_plate::{churchill_ozoe_heat_flux_local_nusselt, flat_plate_laminar_heat_flux_local_nusselt, flat_plate_turbulent_heat_flux_local_nusselt, unheated_start_laminar_factor, unheated_start_turbulent_factor};
    use ricemath_ht_conv::internal_classic::{lyon_nusselt, seban_shimazaki_nusselt, skupinski_nusselt};
    use ricemath_ht_conv::internal_laminar::{rectangular_hydraulic_diameter, shah_entry_mean_nusselt_t, shah_london_rectangular_nusselt_h1, shah_london_rectangular_nusselt_t, vdi_laminar_mean_nusselt_t};
    use ricemath_ht_conv::internal_turbulent::{colebrook_friction_factor, haaland_friction_factor, swamee_jain_friction_factor};
    use ricemath_ht_conv::natural_external::{kuehn_goldstein_horizontal_cylinder_nusselt, mixed_convection_nusselt, popiel_churchill_vertical_cylinder_nusselt, richardson_number};
    match name {
        "dittus_boelter_nusselt" => format!("{:?}", dittus_boelter_nusselt(50000.0_f64, 3.0, HeatFlow::ToFluid)),
        "gnielinski_nusselt" => format!("{:?}", gnielinski_nusselt(50000.0_f64, 3.0, 0.02)),
        "petukhov_friction_factor" => format!("{:?}", petukhov_friction_factor(50000.0_f64)),
        "sieder_tate_turbulent_nusselt" => format!("{:?}", sieder_tate_turbulent_nusselt(50000.0_f64, 3.0, 1.1)),
        "colburn_nusselt" => format!("{:?}", colburn_nusselt(50000.0_f64, 3.0)),
        "petukhov_nusselt" => format!("{:?}", petukhov_nusselt(50000.0_f64, 3.0, 0.02)),
        "hausen_nusselt" => format!("{:?}", hausen_nusselt(1000.0_f64, 3.0, 0.01)),
        "sieder_tate_laminar_nusselt" => format!("{:?}", sieder_tate_laminar_nusselt(1000.0_f64, 3.0, 0.01, 1.1)),
        "flat_plate_laminar_local_nusselt" => format!("{:?}", flat_plate_laminar_local_nusselt(50000.0_f64, 3.0)),
        "flat_plate_laminar_average_nusselt" => format!("{:?}", flat_plate_laminar_average_nusselt(50000.0_f64, 3.0)),
        "flat_plate_turbulent_local_nusselt" => format!("{:?}", flat_plate_turbulent_local_nusselt(1000000.0_f64, 3.0)),
        "flat_plate_mixed_average_nusselt" => format!("{:?}", flat_plate_mixed_average_nusselt(1000000.0_f64, 3.0, 500000.0)),
        "churchill_ozoe_flat_plate_local_nusselt" => format!("{:?}", churchill_ozoe_flat_plate_local_nusselt(50000.0_f64, 3.0)),
        "churchill_bernstein_cylinder_nusselt" => format!("{:?}", churchill_bernstein_cylinder_nusselt(50000.0_f64, 3.0)),
        "zukauskas_cylinder_nusselt" => format!("{:?}", zukauskas_cylinder_nusselt(50000.0_f64, 3.0, 3.5)),
        "whitaker_sphere_nusselt" => format!("{:?}", whitaker_sphere_nusselt(50000.0_f64, 3.0, 1.1)),
        "zukauskas_tube_bank_nusselt" => format!("{:?}", zukauskas_tube_bank_nusselt(TubeLayout::Staggered, 50000.0_f64, 3.0, 3.5, 1.5)),
        "zukauskas_row_correction" => format!("{:?}", zukauskas_row_correction::<f64>(TubeLayout::Staggered, 10)),
        "tube_bank_max_velocity_ratio" => format!("{:?}", tube_bank_max_velocity_ratio(TubeLayout::Staggered, 1.5_f64, 1.5)),
        "churchill_chu_vertical_plate_nusselt" => format!("{:?}", churchill_chu_vertical_plate_nusselt(1000000.0_f64, 3.0)),
        "churchill_chu_vertical_plate_laminar_nusselt" => format!("{:?}", churchill_chu_vertical_plate_laminar_nusselt(1000000.0_f64, 3.0)),
        "churchill_chu_horizontal_cylinder_nusselt" => format!("{:?}", churchill_chu_horizontal_cylinder_nusselt(1000000.0_f64, 3.0)),
        "churchill_sphere_natural_nusselt" => format!("{:?}", churchill_sphere_natural_nusselt(1000000.0_f64, 3.0)),
        "horizontal_plate_upper_hot_nusselt" => format!("{:?}", horizontal_plate_upper_hot_nusselt(1000000.0_f64)),
        "horizontal_plate_lower_hot_nusselt" => format!("{:?}", horizontal_plate_lower_hot_nusselt(1000000.0_f64)),
        "hollands_horizontal_enclosure_nusselt" => format!("{:?}", hollands_horizontal_enclosure_nusselt(10000.0_f64)),
        "globe_dropkin_horizontal_enclosure_nusselt" => format!("{:?}", globe_dropkin_horizontal_enclosure_nusselt(1000000.0_f64, 3.0)),
        "catton_vertical_enclosure_nusselt" => format!("{:?}", catton_vertical_enclosure_nusselt(1000000.0_f64, 3.0, 5.0)),
        "macgregor_emery_vertical_enclosure_nusselt" => format!("{:?}", macgregor_emery_vertical_enclosure_nusselt(1000000.0_f64, 3.0, 20.0)),
        "concentric_cylinders_conductivity_ratio" => format!("{:?}", concentric_cylinders_conductivity_ratio(1000000.0_f64, 3.0, 2.0)),
        "concentric_spheres_conductivity_ratio" => format!("{:?}", concentric_spheres_conductivity_ratio(1000000.0_f64, 3.0, 2.0)),
        "haaland_friction_factor" => format!("{:?}", haaland_friction_factor(50000.0_f64, 0.001)),
        "swamee_jain_friction_factor" => format!("{:?}", swamee_jain_friction_factor(50000.0_f64, 0.001)),
        "colebrook_friction_factor" => format!("{:?}", colebrook_friction_factor(50000.0_f64, 0.001)),
        "vdi_laminar_mean_nusselt_t" => format!("{:?}", vdi_laminar_mean_nusselt_t(1000.0_f64, 3.0, 0.01)),
        "shah_entry_mean_nusselt_t" => format!("{:?}", shah_entry_mean_nusselt_t(1000.0_f64, 3.0, 0.01)),
        "shah_london_rectangular_nusselt_t" => format!("{:?}", shah_london_rectangular_nusselt_t(0.5_f64)),
        "shah_london_rectangular_nusselt_h1" => format!("{:?}", shah_london_rectangular_nusselt_h1(0.5_f64)),
        "rectangular_hydraulic_diameter" => format!("{:?}", rectangular_hydraulic_diameter(0.02_f64, 0.01)),
        "seban_shimazaki_nusselt" => format!("{:?}", seban_shimazaki_nusselt(10000.0_f64)),
        "skupinski_nusselt" => format!("{:?}", skupinski_nusselt(10000.0_f64)),
        "lyon_nusselt" => format!("{:?}", lyon_nusselt(10000.0_f64)),
        "flat_plate_laminar_heat_flux_local_nusselt" => format!("{:?}", flat_plate_laminar_heat_flux_local_nusselt(50000.0_f64, 3.0)),
        "flat_plate_turbulent_heat_flux_local_nusselt" => format!("{:?}", flat_plate_turbulent_heat_flux_local_nusselt(1000000.0_f64, 3.0)),
        "churchill_ozoe_heat_flux_local_nusselt" => format!("{:?}", churchill_ozoe_heat_flux_local_nusselt(50000.0_f64, 3.0)),
        "unheated_start_laminar_factor" => format!("{:?}", unheated_start_laminar_factor(0.5_f64)),
        "unheated_start_turbulent_factor" => format!("{:?}", unheated_start_turbulent_factor(0.5_f64)),
        "fand_cylinder_nusselt" => format!("{:?}", fand_cylinder_nusselt(50000.0_f64, 3.0)),
        "perkins_leppert_cylinder_nusselt" => format!("{:?}", perkins_leppert_cylinder_nusselt(50000.0_f64, 3.0, 1.1)),
        "sanitjai_goldstein_cylinder_nusselt" => format!("{:?}", sanitjai_goldstein_cylinder_nusselt(50000.0_f64, 3.0)),
        "popiel_churchill_vertical_cylinder_nusselt" => format!("{:?}", popiel_churchill_vertical_cylinder_nusselt(1000000.0_f64, 3.0, 5.0)),
        "kuehn_goldstein_horizontal_cylinder_nusselt" => format!("{:?}", kuehn_goldstein_horizontal_cylinder_nusselt(1000000.0_f64, 3.0)),
        "mixed_convection_nusselt" => format!("{:?}", mixed_convection_nusselt(50.0_f64, 30.0, 3.0, true)),
        "richardson_number" => format!("{:?}", richardson_number(100000000.0_f64, 50000.0)),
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
        _ => panic!("no example for {name}"),
    }

}
#[test]
fn dump() {
    for n in ["dittus_boelter_nusselt", "gnielinski_nusselt", "petukhov_friction_factor", "sieder_tate_turbulent_nusselt", "colburn_nusselt", "petukhov_nusselt", "hausen_nusselt", "sieder_tate_laminar_nusselt", "flat_plate_laminar_local_nusselt", "flat_plate_laminar_average_nusselt", "flat_plate_turbulent_local_nusselt", "flat_plate_mixed_average_nusselt", "churchill_ozoe_flat_plate_local_nusselt", "churchill_bernstein_cylinder_nusselt", "zukauskas_cylinder_nusselt", "whitaker_sphere_nusselt", "zukauskas_tube_bank_nusselt", "zukauskas_row_correction", "tube_bank_max_velocity_ratio", "churchill_chu_vertical_plate_nusselt", "churchill_chu_vertical_plate_laminar_nusselt", "churchill_chu_horizontal_cylinder_nusselt", "churchill_sphere_natural_nusselt", "horizontal_plate_upper_hot_nusselt", "horizontal_plate_lower_hot_nusselt", "hollands_horizontal_enclosure_nusselt", "globe_dropkin_horizontal_enclosure_nusselt", "catton_vertical_enclosure_nusselt", "macgregor_emery_vertical_enclosure_nusselt", "concentric_cylinders_conductivity_ratio", "concentric_spheres_conductivity_ratio", "haaland_friction_factor", "swamee_jain_friction_factor", "colebrook_friction_factor", "vdi_laminar_mean_nusselt_t", "shah_entry_mean_nusselt_t", "shah_london_rectangular_nusselt_t", "shah_london_rectangular_nusselt_h1", "rectangular_hydraulic_diameter", "seban_shimazaki_nusselt", "skupinski_nusselt", "lyon_nusselt", "flat_plate_laminar_heat_flux_local_nusselt", "flat_plate_turbulent_heat_flux_local_nusselt", "churchill_ozoe_heat_flux_local_nusselt", "unheated_start_laminar_factor", "unheated_start_turbulent_factor", "fand_cylinder_nusselt", "perkins_leppert_cylinder_nusselt", "sanitjai_goldstein_cylinder_nusselt", "popiel_churchill_vertical_cylinder_nusselt", "kuehn_goldstein_horizontal_cylinder_nusselt", "mixed_convection_nusselt", "richardson_number", "in_range", "checked", "from_f64", "to_f64", "abs", "sqrt", "cbrt", "powf", "exp", "exp_m1", "ln", "ln_1p", "is_nan", "is_finite"] {
        println!("@@{}\t{}", n, example(n));
    }
}
#[test]
fn qs() {
    use ricemath_ht_conv::{gnielinski_nusselt, petukhov_friction_factor, dittus_boelter_nusselt, Error, HeatFlow};
    let fd = petukhov_friction_factor(5e4_f64).unwrap();
    let nu = gnielinski_nusselt(5e4_f64, 3.0, fd.value).unwrap();
    println!("@@__qs1\tNu = {:.2}", nu.value);
    let bad = dittus_boelter_nusselt(-1.0_f64, 3.0, HeatFlow::ToFluid);
    match bad {
        Err(Error::InvalidInput { name, reason }) => println!("@@__qs2\t{name}: {reason}"),
        other => println!("@@__qs2\t{other:?}"),
    }
}
