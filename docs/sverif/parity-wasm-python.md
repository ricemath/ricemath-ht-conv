# Exact-parity exclusions: wasm and the two Python packages

Each listed function is a surface that the package does not offer. The Rust corpus
`tests/sverif/generated/rust_parity.tsv` has rows for it; the tests compare every other row
bit for bit, with no tolerance (`wasm/tests/parity.mjs`, `python/tests/test_parity.py`).

- wasm: `zuber_large_plate_constant` (both widths). The constant with no argument has no numbered
  entry in the wasm module. This exclusion remains.
- wasm: every `_batch` function. The module has no batch entry point.
- wasm: every `_u` function. Measured inputs go through the numbered `_propagate` call only, and
  `_propagate` rows are compared in f64 with no correlation matrix; f32 rows and the bad-correlation
  case (mode 2) are excluded because the wasm call takes neither.
- wasm: uncertainty warning kinds and encoded input positions are compared. A derived warning
  input (such as `pe` for a two-input correlation) has no position in the ABI, so its name cannot
  be compared. Bad-standard-deviation input names are decoded and compared in full.
- Python (ctypes layer and pyo3): none for `zuber_large_plate_constant`; both layers offer it and are compared.
- Python (ctypes layer and pyo3): the `_batch`, `_u` and `_propagate` names are not functions of the
  package. A measured input goes through the plain name and is built by the caller's own measured
  class, so the uncertainty result has no bits that the package alone produces.
- wasm and Python: an input name outside the nine coded names is reported as `other`, as in the C ABI.

## Per-function exclusions

- ctypes, pyo3: `annular_fin_efficiency_adiabatic_tip_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `annular_fin_efficiency_adiabatic_tip_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `annular_fin_efficiency_convective_tip_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `annular_fin_efficiency_convective_tip_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `catton_vertical_enclosure_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `catton_vertical_enclosure_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `churchill_bernstein_cylinder_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `churchill_bernstein_cylinder_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `churchill_chu_horizontal_cylinder_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `churchill_chu_horizontal_cylinder_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `churchill_chu_vertical_plate_laminar_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `churchill_chu_vertical_plate_laminar_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `churchill_chu_vertical_plate_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `churchill_chu_vertical_plate_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `churchill_ozoe_flat_plate_local_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `churchill_ozoe_flat_plate_local_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `churchill_ozoe_heat_flux_local_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `churchill_ozoe_heat_flux_local_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `churchill_sphere_natural_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `churchill_sphere_natural_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `colburn_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `colburn_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `colebrook_friction_factor_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `colebrook_friction_factor_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `concentric_cylinders_conductivity_ratio_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `concentric_cylinders_conductivity_ratio_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `concentric_spheres_conductivity_ratio_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `concentric_spheres_conductivity_ratio_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `corrected_fin_length_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `corrected_fin_length_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `dittus_boelter_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `dittus_boelter_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `fand_cylinder_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `fand_cylinder_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `flat_plate_laminar_average_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `flat_plate_laminar_average_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `flat_plate_laminar_heat_flux_local_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `flat_plate_laminar_heat_flux_local_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- wasm, ctypes, pyo3: `flat_plate_laminar_local_nusselt_batch`: no batch entry point.
- ctypes, pyo3: `flat_plate_laminar_local_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `flat_plate_laminar_local_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `flat_plate_mixed_average_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `flat_plate_mixed_average_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `flat_plate_turbulent_heat_flux_local_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `flat_plate_turbulent_heat_flux_local_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `flat_plate_turbulent_local_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `flat_plate_turbulent_local_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `globe_dropkin_horizontal_enclosure_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `globe_dropkin_horizontal_enclosure_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `gnielinski_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `gnielinski_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `haaland_friction_factor_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `haaland_friction_factor_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `hausen_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `hausen_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `hollands_horizontal_enclosure_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `hollands_horizontal_enclosure_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `horizontal_plate_lower_hot_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `horizontal_plate_lower_hot_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `horizontal_plate_upper_hot_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `horizontal_plate_upper_hot_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `kuehn_goldstein_horizontal_cylinder_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `kuehn_goldstein_horizontal_cylinder_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `lyon_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `lyon_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `macgregor_emery_vertical_enclosure_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `macgregor_emery_vertical_enclosure_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `mixed_convection_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `mixed_convection_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `overall_surface_efficiency_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `overall_surface_efficiency_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `perkins_leppert_cylinder_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `perkins_leppert_cylinder_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `petukhov_friction_factor_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `petukhov_friction_factor_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- wasm, ctypes, pyo3: `petukhov_nusselt_batch`: no batch entry point.
- ctypes, pyo3: `petukhov_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `petukhov_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `pin_fin_efficiency_adiabatic_tip_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `pin_fin_efficiency_adiabatic_tip_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `pin_fin_efficiency_convective_tip_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `pin_fin_efficiency_convective_tip_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `popiel_churchill_vertical_cylinder_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `popiel_churchill_vertical_cylinder_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `rectangular_hydraulic_diameter_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `rectangular_hydraulic_diameter_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- wasm, ctypes, pyo3: `richardson_number_batch`: no batch entry point.
- ctypes, pyo3: `richardson_number_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `richardson_number_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `sanitjai_goldstein_cylinder_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `sanitjai_goldstein_cylinder_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `seban_shimazaki_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `seban_shimazaki_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `shah_entry_mean_nusselt_t_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `shah_entry_mean_nusselt_t_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `shah_london_rectangular_nusselt_h1_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `shah_london_rectangular_nusselt_h1_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `shah_london_rectangular_nusselt_t_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `shah_london_rectangular_nusselt_t_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `sieder_tate_laminar_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `sieder_tate_laminar_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `sieder_tate_turbulent_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `sieder_tate_turbulent_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `skupinski_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `skupinski_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `straight_fin_efficiency_adiabatic_tip_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `straight_fin_efficiency_adiabatic_tip_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `straight_fin_efficiency_convective_tip_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `straight_fin_efficiency_convective_tip_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `swamee_jain_friction_factor_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `swamee_jain_friction_factor_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `tube_bank_max_velocity_ratio_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `tube_bank_max_velocity_ratio_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `unheated_start_laminar_factor_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `unheated_start_laminar_factor_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `unheated_start_turbulent_factor_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `unheated_start_turbulent_factor_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `vdi_laminar_mean_nusselt_t_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `vdi_laminar_mean_nusselt_t_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `whitaker_sphere_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `whitaker_sphere_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- wasm: `zuber_large_plate_constant`: no numbered entry for a constant with no argument.
- ctypes, pyo3: `zukauskas_cylinder_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `zukauskas_cylinder_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
- ctypes, pyo3: `zukauskas_tube_bank_nusselt_propagate`: no named propagation entry point; wasm compares f64 without correlation matrices only.
- wasm, ctypes, pyo3: `zukauskas_tube_bank_nusselt_u`: no named measured-number entry point; wasm uses its numbered propagation call.
