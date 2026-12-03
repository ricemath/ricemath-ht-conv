# Changelog

## Unreleased

- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_htconv.h`, every function in f64 and f32, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/ht-conv`, private, not published) for the 31 functions of the C library; every fixture row replays under Node with the bits of the native build.
- Python package `python/ricemath_ht_conv` (ctypes over the C library, standard library only, not published); every fixture row replays with the bits of the Rust core.

## 0.1.0 (not published)

Function groups of `PLAN.md`:

- Forced convection in a smooth circular tube, turbulent: `dittus_boelter_nusselt`,
  `gnielinski_nusselt`, `petukhov_friction_factor`, `sieder_tate_turbulent_nusselt`,
  `colburn_nusselt`, `petukhov_nusselt`.
- Forced convection in a circular tube, laminar with a thermal entry length: `hausen_nusselt`,
  `sieder_tate_laminar_nusselt`.
- Forced convection over a flat plate: `flat_plate_laminar_local_nusselt`,
  `flat_plate_laminar_average_nusselt`, `flat_plate_turbulent_local_nusselt`,
  `flat_plate_mixed_average_nusselt`, `churchill_ozoe_flat_plate_local_nusselt`.
- Forced convection over a cylinder and a sphere: `churchill_bernstein_cylinder_nusselt`,
  `zukauskas_cylinder_nusselt`, `whitaker_sphere_nusselt`.
- Forced convection over a tube bank: `zukauskas_tube_bank_nusselt`, `zukauskas_row_correction`,
  `tube_bank_max_velocity_ratio`.
- Natural convection on plates, cylinders and spheres: `churchill_chu_vertical_plate_nusselt`,
  `churchill_chu_vertical_plate_laminar_nusselt`, `churchill_chu_horizontal_cylinder_nusselt`,
  `churchill_sphere_natural_nusselt`.
- Natural convection on a horizontal plate: `horizontal_plate_upper_hot_nusselt`,
  `horizontal_plate_lower_hot_nusselt`.
- Natural convection in enclosures: `hollands_horizontal_enclosure_nusselt`,
  `globe_dropkin_horizontal_enclosure_nusselt`, `catton_vertical_enclosure_nusselt`,
  `macgregor_emery_vertical_enclosure_nusselt`.
- Natural convection between concentric cylinders and spheres:
  `concentric_cylinders_conductivity_ratio`, `concentric_spheres_conductivity_ratio`.

Earlier work of the seed:

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input check, the result
  type `Estimate` (the value and its validity-range flag) with `checked`, and the enums `HeatFlow`
  and `TubeLayout`.
- `dittus_boelter_nusselt`, `gnielinski_nusselt` and `petukhov_friction_factor`, with unit tests and
  the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 28 functions; fixtures for all 31 functions with an mpmath
  oracle, a second mpmath route and values of the Python package `ht`; fixture, spec and lint checks
  in the gate.
