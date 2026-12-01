# ricemath-ht-conv

Convection heat-transfer correlations in Rust for `f32` and `f64`: forced convection in a circular
tube (Dittus-Boelter, Gnielinski, Sieder-Tate, Colburn, Petukhov, and the laminar thermal entry of
Hausen and Sieder-Tate), over a flat plate, a cylinder (Churchill-Bernstein, Zukauskas), a sphere
(Whitaker) and a tube bank (Zukauskas), and natural convection on a vertical plate, a horizontal
cylinder, a sphere (Churchill-Chu, Churchill), a horizontal plate, in enclosures and between
concentric cylinders and spheres. `no_std`, no allocation, no unsafe code, results bit-identical on
every platform (all transcendental math through `libm`).

## Status: release 0.1 prepared, nothing published

All 31 functions of release 0.1 are in the crate. The release is prepared, not published. Nothing
is on crates.io; the crate has `publish = false`. The owner publishes. See `CHANGELOG.md` and
`docs/release-checklist-0.1.md`.

Every function is checked against an mpmath oracle at 70 digits (two independent calculations that
must agree), against the Python package `ht` in float64 where it has the same correlation, and by
properties (the rise with `Re` or `Ra`, the limits, the ratios between forms). Each tolerance is
measured for the stated method.

Each correlation states its validity range. Outside it the function still gives the value, and the
result names the first input outside the range:

```rust
use ricemath_ht_conv::{dittus_boelter_nusselt, HeatFlow};

let nu = dittus_boelter_nusselt(5e4_f64, 3.0, HeatFlow::ToFluid).unwrap();
assert!(nu.in_range());
let low = dittus_boelter_nusselt(5e3_f64, 3.0, HeatFlow::ToFluid).unwrap();
assert_eq!(low.out_of_range, Some("re")); // an extrapolation; low.checked() is an error
```

The crate is unit-neutral: every input and output is a dimensionless group (Reynolds, Prandtl and
Rayleigh numbers, ratios). Form the groups in one consistent set of units; the doc of each function
names its characteristic length.

## Functions

Each row gives the validity range (the first flag name is the input that can leave it). The
agreement is the `worst` value of `docs/validation-report.json`: the largest error against the
mpmath oracle, in units of the fixture bound, in f64 and in f32. A worst value of 1 or less is
inside the fixture bound. A worst value above 1 is shown as measured; the report does not claim
that the bound holds for that row.

| Function | What it gives | Validity range | Worst, f64 / f32 (units) |
|---|---|---|---|
| `concentric_cylinders_conductivity_ratio` | Effective conductivity ratio, concentric cylinders | `1e2 <= Ra_c <= 1e7` | 1.791 / 1.670 |
| `concentric_spheres_conductivity_ratio` | Effective conductivity ratio, concentric spheres | `1e2 <= Ra_s <= 1e4` | 1.694 / 1.557 |
| `churchill_bernstein_cylinder_nusselt` | Nusselt number, cylinder in cross flow | `Re Pr >= 0.2` | 1.659 / 2.026 |
| `zukauskas_cylinder_nusselt` | Nusselt number, cylinder in cross flow (Zukauskas) | `1 <= Re <= 1e6`, `0.7 <= Pr <= 500` | 4.183 / 3.439 |
| `whitaker_sphere_nusselt` | Nusselt number, sphere in flow | `3.5 <= Re <= 7.6e4`, `0.71 <= Pr <= 380`, `1 <= mu ratio <= 3.2` | 1.745 / 1.872 |
| `hollands_horizontal_enclosure_nusselt` | Nusselt number, horizontal enclosure | `Ra <= 1e5` | 0.659 / 0.652 |
| `globe_dropkin_horizontal_enclosure_nusselt` | Nusselt number, horizontal enclosure | `3e5 <= Ra <= 7e9` | 1.218 / 1.281 |
| `catton_vertical_enclosure_nusselt` | Nusselt number, vertical enclosure | `G >= 1e3`, `Ra <= 1e10`, `1e-3 <= Pr <= 1e5`, `1 <= H/L <= 10` | 3.475 / 1.771 |
| `macgregor_emery_vertical_enclosure_nusselt` | Nusselt number, vertical enclosure | `1e4 <= Ra <= 1e7`, `1 <= Pr <= 2e4`, `10 <= H/L <= 40` | 1.175 / 2.015 |
| `flat_plate_laminar_local_nusselt` | Local Nusselt number, laminar flat plate | `Re <= 5e5`, `Pr >= 0.6` | 0.893 / 1.147 |
| `flat_plate_laminar_average_nusselt` | Mean Nusselt number, laminar flat plate | `Re <= 5e5`, `Pr >= 0.6` | 0.893 / 1.147 |
| `flat_plate_turbulent_local_nusselt` | Local Nusselt number, turbulent flat plate | `5e5 <= Re <= 1e8`, `0.6 <= Pr <= 60` | 4.747 / 2.302 |
| `flat_plate_mixed_average_nusselt` | Mean Nusselt number, mixed laminar and turbulent plate | `1e5 <= Re_c <= 3e6`, `Re <= 1e8`, `0.6 <= Pr <= 60` | 2.769 / 1.599 |
| `churchill_ozoe_flat_plate_local_nusselt` | Local Nusselt number, flat plate (all `Pr`) | `Re <= 5e5`, `Pe = Re Pr >= 100` | 1.105 / 0.979 |
| `horizontal_plate_upper_hot_nusselt` | Nusselt number, hot plate facing up | `1e4 <= Ra <= 1e11` | 0.741 / 0.799 |
| `horizontal_plate_lower_hot_nusselt` | Nusselt number, hot plate facing down | `1e5 <= Ra <= 1e10` | 0.750 / 0.871 |
| `sieder_tate_turbulent_nusselt` | Nusselt number, turbulent flow in a tube (Sieder-Tate) | `Re >= 1e4`, `0.7 <= Pr <= 16700` | 4.881 / 2.845 |
| `colburn_nusselt` | Nusselt number, turbulent flow in a tube (Colburn) | `Re >= 1e4`, `0.7 <= Pr <= 160` | 5.015 / 2.397 |
| `petukhov_nusselt` | Nusselt number, turbulent flow in a tube (Petukhov) | `1e4 <= Re <= 5e6`, `0.5 <= Pr <= 2000` | 0.683 / 0.567 |
| `hausen_nusselt` | Nusselt number, laminar flow in a tube with thermal entry | `Re <= 2300` | 1.315 / 1.162 |
| `sieder_tate_laminar_nusselt` | Nusselt number, laminar flow in a tube (Sieder-Tate) | `Re <= 2300`, `0.48 <= Pr <= 16700`, `0.0044 <= mu ratio <= 9.75`, `Gz^(1/3) mu^0.14 >= 2` | 1.183 / 1.103 |
| `dittus_boelter_nusselt` | Nusselt number, turbulent flow in a tube | `Re >= 1e4`, `0.6 <= Pr <= 160` | 6.160 / 3.887 |
| `gnielinski_nusselt` | Nusselt number, turbulent flow in a tube (Gnielinski) | `3000 <= Re <= 5e6`, `0.5 <= Pr <= 2000` | 0.669 / 0.927 |
| `petukhov_friction_factor` | Darcy friction factor, smooth tube | `3000 <= Re <= 5e6` | 1.723 / 1.683 |
| `churchill_chu_vertical_plate_nusselt` | Nusselt number, vertical plate (full range) | `Ra <= 1e12` | 2.212 / 1.669 |
| `churchill_chu_vertical_plate_laminar_nusselt` | Nusselt number, vertical plate (laminar form) | `Ra <= 1e9` | 0.837 / 0.909 |
| `churchill_chu_horizontal_cylinder_nusselt` | Nusselt number, horizontal cylinder | `Ra <= 1e12` | 2.675 / 2.559 |
| `churchill_sphere_natural_nusselt` | Nusselt number, sphere in natural convection | `Ra <= 1e11`, `Pr >= 0.7` | 0.838 / 1.240 |
| `zukauskas_tube_bank_nusselt` | Nusselt number, tube bank | `10 <= Re <= 2e6`, `0.7 <= Pr <= 500`, `S_T/S_L >= 0.7` (aligned) | 3.761 / 3.751 |
| `zukauskas_row_correction` | Correction factor for the number of rows | none | 0.519 / 0.304 |
| `tube_bank_max_velocity_ratio` | Ratio of the largest velocity in the bank to the free stream | none | 0.670 / 0.603 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
