# Excel XLL

## Which route

Use Office.js where it exists: Excel on the web, Mac and Windows. The XLL needs no web server and is
faster on large sheets in Windows desktop Excel. Both use `HTCONV.<ID>` names; load only one route
per session to avoid name collisions.

## Functions

The table lists every registered UDF in argument order and its f64 entry point in [the C
library](c-api.md). Numeric results are Excel doubles; `HTCONV.VERSION()` returns text.
Range flags are not exposed. Check the core validity ranges: extrapolations remain numbers.

All arguments and results have unit 1 (dimensionless), except `width`, `height` and the result of
`RECTANGULAR_HYDRAULIC_DIAMETER`, which use the same length unit. `length`, `area_over_perimeter` and the result of
`CORRECTED_FIN_LENGTH` also use one common length unit. `fin_area` and `total_area` use
one common area unit. `rows` is an integer count from 1
through 4294967295. Numeric enum cells use: `heat_flow`: 0 = to fluid (heating), 1 = from fluid
(cooling); `layout`: 0 = aligned, 1 = staggered; `assisting`: 0 = opposing, 1 = assisting. Enums
must be exactly 0 or 1; fractional values, NaN and infinities are invalid.

`re`, `pr`, `ra`, `gr` and `pe` are Reynolds, Prandtl, Rayleigh, Grashof and Peclet numbers.
`pr_wall` is Prandtl at the wall; `fd` is the Darcy friction factor. `viscosity_ratio` is bulk
viscosity / wall viscosity. `d_over_l` is diameter / length; `h_over_l` is enclosure height / gap.
`diameter_ratio` is outer / inner diameter, and annulus Ra uses the gap. `st_over_sl` is transverse
/ longitudinal pitch; `st_over_d` and `sl_over_d` are those pitches / tube diameter. Bank Re uses
tube diameter and largest bank velocity. `xi_over_x` is unheated starting length / distance from the
leading edge; `aspect` is shorter / longer duct side; `rel_roughness` is roughness / diameter;
`l_over_d` is length / diameter. `re_c` is the transition Reynolds number. `nu_forced` and
`nu_natural` are Nusselt numbers and `exponent` is their mixing power.

| Excel name | Arguments (unit 1 unless stated) | C function |
|---|---|---|
| `HTCONV.VERSION` | none; returns the core version as text | `rm_htconv_version` |
| `HTCONV.CONCENTRIC_CYLINDERS_CONDUCTIVITY_RATIO` | ra, pr, diameter_ratio | `rm_htconv_concentric_cylinders_conductivity_ratio` |
| `HTCONV.CONCENTRIC_SPHERES_CONDUCTIVITY_RATIO` | ra, pr, diameter_ratio | `rm_htconv_concentric_spheres_conductivity_ratio` |
| `HTCONV.CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT` | re, pr | `rm_htconv_churchill_bernstein_cylinder_nusselt` |
| `HTCONV.ZUKAUSKAS_CYLINDER_NUSSELT` | re, pr, pr_wall | `rm_htconv_zukauskas_cylinder_nusselt` |
| `HTCONV.DITTUS_BOELTER_NUSSELT` | re, pr, heat_flow | `rm_htconv_dittus_boelter_nusselt` |
| `HTCONV.GNIELINSKI_NUSSELT` | re, pr, fd | `rm_htconv_gnielinski_nusselt` |
| `HTCONV.PETUKHOV_FRICTION_FACTOR` | re | `rm_htconv_petukhov_friction_factor` |
| `HTCONV.SIEDER_TATE_TURBULENT_NUSSELT` | re, pr, viscosity_ratio | `rm_htconv_sieder_tate_turbulent_nusselt` |
| `HTCONV.COLBURN_NUSSELT` | re, pr | `rm_htconv_colburn_nusselt` |
| `HTCONV.PETUKHOV_NUSSELT` | re, pr, fd | `rm_htconv_petukhov_nusselt` |
| `HTCONV.HAUSEN_NUSSELT` | re, pr, d_over_l | `rm_htconv_hausen_nusselt` |
| `HTCONV.SIEDER_TATE_LAMINAR_NUSSELT` | re, pr, d_over_l, viscosity_ratio | `rm_htconv_sieder_tate_laminar_nusselt` |
| `HTCONV.FLAT_PLATE_LAMINAR_LOCAL_NUSSELT` | re, pr | `rm_htconv_flat_plate_laminar_local_nusselt` |
| `HTCONV.FLAT_PLATE_LAMINAR_AVERAGE_NUSSELT` | re, pr | `rm_htconv_flat_plate_laminar_average_nusselt` |
| `HTCONV.FLAT_PLATE_TURBULENT_LOCAL_NUSSELT` | re, pr | `rm_htconv_flat_plate_turbulent_local_nusselt` |
| `HTCONV.FLAT_PLATE_MIXED_AVERAGE_NUSSELT` | re, pr, re_c | `rm_htconv_flat_plate_mixed_average_nusselt` |
| `HTCONV.CHURCHILL_OZOE_FLAT_PLATE_LOCAL_NUSSELT` | re, pr | `rm_htconv_churchill_ozoe_flat_plate_local_nusselt` |
| `HTCONV.WHITAKER_SPHERE_NUSSELT` | re, pr, viscosity_ratio | `rm_htconv_whitaker_sphere_nusselt` |
| `HTCONV.CHURCHILL_CHU_VERTICAL_PLATE_NUSSELT` | ra, pr | `rm_htconv_churchill_chu_vertical_plate_nusselt` |
| `HTCONV.CHURCHILL_CHU_VERTICAL_PLATE_LAMINAR_NUSSELT` | ra, pr | `rm_htconv_churchill_chu_vertical_plate_laminar_nusselt` |
| `HTCONV.CHURCHILL_CHU_HORIZONTAL_CYLINDER_NUSSELT` | ra, pr | `rm_htconv_churchill_chu_horizontal_cylinder_nusselt` |
| `HTCONV.CHURCHILL_SPHERE_NATURAL_NUSSELT` | ra, pr | `rm_htconv_churchill_sphere_natural_nusselt` |
| `HTCONV.HORIZONTAL_PLATE_UPPER_HOT_NUSSELT` | ra | `rm_htconv_horizontal_plate_upper_hot_nusselt` |
| `HTCONV.HORIZONTAL_PLATE_LOWER_HOT_NUSSELT` | ra | `rm_htconv_horizontal_plate_lower_hot_nusselt` |
| `HTCONV.HOLLANDS_HORIZONTAL_ENCLOSURE_NUSSELT` | ra | `rm_htconv_hollands_horizontal_enclosure_nusselt` |
| `HTCONV.GLOBE_DROPKIN_HORIZONTAL_ENCLOSURE_NUSSELT` | ra, pr | `rm_htconv_globe_dropkin_horizontal_enclosure_nusselt` |
| `HTCONV.CATTON_VERTICAL_ENCLOSURE_NUSSELT` | ra, pr, h_over_l | `rm_htconv_catton_vertical_enclosure_nusselt` |
| `HTCONV.MACGREGOR_EMERY_VERTICAL_ENCLOSURE_NUSSELT` | ra, pr, h_over_l | `rm_htconv_macgregor_emery_vertical_enclosure_nusselt` |
| `HTCONV.ZUKAUSKAS_TUBE_BANK_NUSSELT` | layout, re, pr, pr_wall, st_over_sl | `rm_htconv_zukauskas_tube_bank_nusselt` |
| `HTCONV.ZUKAUSKAS_ROW_CORRECTION` | layout, rows | `rm_htconv_zukauskas_row_correction` |
| `HTCONV.TUBE_BANK_MAX_VELOCITY_RATIO` | layout, st_over_d, sl_over_d | `rm_htconv_tube_bank_max_velocity_ratio` |
| `HTCONV.FAND_CYLINDER_NUSSELT` | re, pr | `rm_htconv_fand_cylinder_nusselt` |
| `HTCONV.PERKINS_LEPPERT_CYLINDER_NUSSELT` | re, pr, viscosity_ratio | `rm_htconv_perkins_leppert_cylinder_nusselt` |
| `HTCONV.SANITJAI_GOLDSTEIN_CYLINDER_NUSSELT` | re, pr | `rm_htconv_sanitjai_goldstein_cylinder_nusselt` |
| `HTCONV.FLAT_PLATE_LAMINAR_HEAT_FLUX_LOCAL_NUSSELT` | re, pr | `rm_htconv_flat_plate_laminar_heat_flux_local_nusselt` |
| `HTCONV.FLAT_PLATE_TURBULENT_HEAT_FLUX_LOCAL_NUSSELT` | re, pr | `rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt` |
| `HTCONV.CHURCHILL_OZOE_HEAT_FLUX_LOCAL_NUSSELT` | re, pr | `rm_htconv_churchill_ozoe_heat_flux_local_nusselt` |
| `HTCONV.UNHEATED_START_LAMINAR_FACTOR` | xi_over_x | `rm_htconv_unheated_start_laminar_factor` |
| `HTCONV.UNHEATED_START_TURBULENT_FACTOR` | xi_over_x | `rm_htconv_unheated_start_turbulent_factor` |
| `HTCONV.SEBAN_SHIMAZAKI_NUSSELT` | pe | `rm_htconv_seban_shimazaki_nusselt` |
| `HTCONV.SKUPINSKI_NUSSELT` | pe | `rm_htconv_skupinski_nusselt` |
| `HTCONV.LYON_NUSSELT` | pe | `rm_htconv_lyon_nusselt` |
| `HTCONV.VDI_LAMINAR_MEAN_NUSSELT_T` | re, pr, d_over_l | `rm_htconv_vdi_laminar_mean_nusselt_t` |
| `HTCONV.SHAH_ENTRY_MEAN_NUSSELT_T` | re, pr, d_over_l | `rm_htconv_shah_entry_mean_nusselt_t` |
| `HTCONV.SHAH_LONDON_RECTANGULAR_NUSSELT_T` | aspect | `rm_htconv_shah_london_rectangular_nusselt_t` |
| `HTCONV.SHAH_LONDON_RECTANGULAR_NUSSELT_H1` | aspect | `rm_htconv_shah_london_rectangular_nusselt_h1` |
| `HTCONV.RECTANGULAR_HYDRAULIC_DIAMETER` | width (length), height (same length unit) | `rm_htconv_rectangular_hydraulic_diameter` |
| `HTCONV.HAALAND_FRICTION_FACTOR` | re, rel_roughness | `rm_htconv_haaland_friction_factor` |
| `HTCONV.SWAMEE_JAIN_FRICTION_FACTOR` | re, rel_roughness | `rm_htconv_swamee_jain_friction_factor` |
| `HTCONV.COLEBROOK_FRICTION_FACTOR` | re, rel_roughness | `rm_htconv_colebrook_friction_factor` |
| `HTCONV.MIXED_CONVECTION_NUSSELT` | nu_forced, nu_natural, exponent, assisting | `rm_htconv_mixed_convection_nusselt` |
| `HTCONV.RICHARDSON_NUMBER` | gr, re | `rm_htconv_richardson_number` |
| `HTCONV.POPIEL_CHURCHILL_VERTICAL_CYLINDER_NUSSELT` | ra, pr, l_over_d | `rm_htconv_popiel_churchill_vertical_cylinder_nusselt` |
| `HTCONV.KUEHN_GOLDSTEIN_HORIZONTAL_CYLINDER_NUSSELT` | ra, pr | `rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt` |

## Errors

`#NUM!` means invalid numeric input (including enums and row counts) or no finite positive
correlation value. `#VALUE!` means another C-library error, including a caught panic or unknown
error kind, or Excel cannot convert an argument to a number. Cells do not expose the C error detail
structure.

## Build

The Windows static-library command is:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-ht-conv-capi
```

MinGW links `excel-xll/src/xll.c` with `-shared` and the static library to produce
`target/xll/ricemath_htconv.xll`. Native libraries come from `cargo rustc --print native-static-libs`.
There is no signing step or certificate.

## Install

The XLL supports **64-bit x86 Excel for Windows desktop only**. It is not
signed. The add-in is never code-signed.

Build the XLL as shown above. Then follow these steps by hand on your computer.

1. Copy `ricemath_htconv.xll` to a trusted folder
   on the Windows computer with 64-bit Excel. Keep it in that folder.
2. The add-in is never signed. For a downloaded file, right-click the XLL,
   choose **Properties**, tick **Unblock** on the General tab, then choose
   **Apply** and **OK** before adding it to Excel. The Unblock option appears
   when Windows has marked the file as downloaded.
3. In Excel, select **File > Options > Add-ins**. At **Manage**, choose
   **Excel Add-ins**, then **Go > Browse**. Select the copied XLL, select its
   checkbox, and confirm with **OK**.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Follow the
   local trust policy of your site; unblocking does not sign the file. If policy
   blocks unsigned add-ins, ask the local administrator about permitted use.
5. Enter an example formula below. To unload, clear the add-in checkbox. Load
   only one of the Office.js and XLL routes because their function names match.

## The declarations

`excel-xll/src/xll_abi.h` contains our own minimal declarations written from the public reference
names already recorded in its comments: `data-types-used-by-excel`, `excel4v-excel12v`,
`calling-into-excel-from-the-dll-or-xll` and `xlfregister-form-1`. No Microsoft SDK file is in the
tree or fetched. These declarations are our own repository text under MIT OR Apache-2.0, not a
redistributed SDK header.

Compile-time checks pin `XCHAR` to 2 bytes, `XLOPER12` to 32 bytes and `xltype` to offset 24; only
64-bit x86 Windows is accepted. Harness callbacks check registration, type texts, names, help and
module-name release without Excel.

## Example

Enter formulas with a leading `=` and your locale's argument separator. The harness prints
internal-flow, external-cylinder and enclosure results with 12 significant digits, then an
invalid-input case. UDFs return full doubles.

<!-- expected output of the XLL harness example -->
```text
HTCONV.COLBURN_NUSSELT(10000,0.7) = 32.3663591822
HTCONV.CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT(10000,0.7) = 53.3277886702
HTCONV.HOLLANDS_HORIZONTAL_ENCLOSURE_NUSSELT(10000) = 2.3910930132
HTCONV.COLBURN_NUSSELT(-1,0.7) = #NUM!
```

## Boiling and film condensation

The correlations take 2 to 11 numbers; the constant takes no arguments. All units are SI, and the caller gives the fluid properties; no
property table is built in. The inputs `rl, rv, ml, kl, cpl, hfg, st, g` are the liquid density, the
vapour density, the liquid viscosity, the liquid conductivity, the liquid specific heat, the latent
heat, the surface tension and the gravity. An input outside the stated limits gives #NUM!.
`HTCONV.ZUBER_LARGE_PLATE_CONSTANT()` returns the large flat plate constant from the C library.
Give it as the constant of `HTCONV.ZUBER_CRITICAL_HEAT_FLUX`. These functions have no `_U` twin,
because the C library has no measured form for them.

| Function | Arguments | C function |
| --- | --- | --- |
| `HTCONV.ROHSENOW_HEAT_FLUX` | rl, rv, ml, kl, cpl, hfg, st, g, csf, n, delta_t | `rm_htconv_rohsenow_heat_flux` |
| `HTCONV.ROHSENOW_EXCESS_TEMPERATURE` | rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heat_flux | `rm_htconv_rohsenow_excess_temperature` |
| `HTCONV.ZUBER_LARGE_PLATE_CONSTANT` | none | `rm_htconv_zuber_large_plate_constant` |
| `HTCONV.ZUBER_CRITICAL_HEAT_FLUX` | rl, rv, ml, kl, cpl, hfg, st, g, constant | `rm_htconv_zuber_critical_heat_flux` |
| `HTCONV.NUSSELT_FILM_THICKNESS` | rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t | `rm_htconv_nusselt_film_thickness` |
| `HTCONV.NUSSELT_FILM_LOCAL_COEFFICIENT` | rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t | `rm_htconv_nusselt_film_local_coefficient` |
| `HTCONV.NUSSELT_FILM_CONDENSATION_PLATE` | rl, rv, ml, kl, cpl, hfg, st, g, length, delta_t | `rm_htconv_nusselt_film_condensation_plate` |
| `HTCONV.CONDENSATE_FLOW_PER_WIDTH` | mean_coefficient, delta_t, length, latent_heat | `rm_htconv_condensate_flow_per_width` |
| `HTCONV.FILM_REYNOLDS_NUMBER` | flow, liquid_viscosity | `rm_htconv_film_reynolds_number` |
| `HTCONV.INCLINED_PLATE_GRAVITY` | g, angle | `rm_htconv_inclined_plate_gravity` |

## Fin efficiencies

Lengths use one common length unit. Areas use its square. Other inputs and efficiencies have no unit.
Inputs outside the stated limits or an unrepresentable result give #NUM!.
The result is the value. Straight and pin fins use the constant-section fin equation; annular fins use its radial form.

### straight_fin_efficiency_adiabatic_tip

`=HTCONV.STRAIGHT_FIN_EFFICIENCY_ADIABATIC_TIP(0)` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

| `HTCONV.STRAIGHT_FIN_EFFICIENCY_ADIABATIC_TIP` | ml | `rm_htconv_straight_fin_efficiency_adiabatic_tip` |

### straight_fin_efficiency_convective_tip

`=HTCONV.STRAIGHT_FIN_EFFICIENCY_CONVECTIVE_TIP(0, 0)` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

| `HTCONV.STRAIGHT_FIN_EFFICIENCY_CONVECTIVE_TIP` | ml, tip_parameter | `rm_htconv_straight_fin_efficiency_convective_tip` |

### pin_fin_efficiency_adiabatic_tip

`=HTCONV.PIN_FIN_EFFICIENCY_ADIABATIC_TIP(0)` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

| `HTCONV.PIN_FIN_EFFICIENCY_ADIABATIC_TIP` | ml | `rm_htconv_pin_fin_efficiency_adiabatic_tip` |

### pin_fin_efficiency_convective_tip

`=HTCONV.PIN_FIN_EFFICIENCY_CONVECTIVE_TIP(0, 0)` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

| `HTCONV.PIN_FIN_EFFICIENCY_CONVECTIVE_TIP` | ml, tip_parameter | `rm_htconv_pin_fin_efficiency_convective_tip` |

### corrected_fin_length

`=HTCONV.CORRECTED_FIN_LENGTH(1, 1)` gives `2`.

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m). **Result:** Length plus area/perimeter, in the input length unit, including zero. The correction is thickness/2 for a thin plate and diameter/4 for a pin.

| `HTCONV.CORRECTED_FIN_LENGTH` | length, area_over_perimeter | `rm_htconv_corrected_fin_length` |

### overall_surface_efficiency

`=HTCONV.OVERALL_SURFACE_EFFICIENCY(0.5, 1, 2)` gives `0.75`.

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient. **Result:** Dimensionless surface efficiency: 1 - (fin_area/total_area)(1 - fin_efficiency), in [0,1].

| `HTCONV.OVERALL_SURFACE_EFFICIENCY` | fin_efficiency, fin_area, total_area | `rm_htconv_overall_surface_efficiency` |

### annular_fin_efficiency_adiabatic_tip

`=HTCONV.ANNULAR_FIN_EFFICIENCY_ADIABATIC_TIP(1, 1)` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

| `HTCONV.ANNULAR_FIN_EFFICIENCY_ADIABATIC_TIP` | inner_mr, outer_mr | `rm_htconv_annular_fin_efficiency_adiabatic_tip` |

### annular_fin_efficiency_convective_tip

`=HTCONV.ANNULAR_FIN_EFFICIENCY_CONVECTIVE_TIP(1, 1, 1)` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

| `HTCONV.ANNULAR_FIN_EFFICIENCY_CONVECTIVE_TIP` | inner_mr, outer_mr, tip_parameter | `rm_htconv_annular_fin_efficiency_convective_tip` |

## Uncertainty

Read this section only if your inputs are measured numbers that each have a standard deviation. Existing formulas do not change: every function above gives the same result as before.

A cell holds one number, so a function with the same name cannot also return a standard deviation. Each function in the table below has a twin with `_U` at the end of its name, for example `HTCONV.COLBURN_NUSSELT_U`. The arguments are the inputs in the same order as the plain function, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.

```text
=HTCONV.COLBURN_NUSSELT(20000,1)  ->  63.4675644272
=HTCONV.COLBURN_NUSSELT_U(20000,1,200,0.02)  ->  63.4675644272 | 0.660930032664 | (empty)
```

The result is a row of three cells: value, std_dev, note. The note is empty, or it is `near_limit: <input name>` when an input moved by two standard deviations leaves its range. A negative, infinite or not-a-number standard deviation gives `#NUM!`. If a result has no valid standard deviation, the first two cells are `#N/A` and the note cell has the reason. The XLL cannot show the reason of an error cell. `ZUKAUSKAS_ROW_CORRECTION` has no `_U` twin: its only number input is a whole row count.

<!-- BEGIN generated by tools/excel/gen_excel_u.mjs -->

| Excel name | Arguments | C function |
|---|---|---|
| `HTCONV.CONCENTRIC_CYLINDERS_CONDUCTIVITY_RATIO_U` | ra, pr, diameter_ratio, ra_std_dev, pr_std_dev, diameter_ratio_std_dev | `rm_ht_conv_concentric_cylinders_conductivity_ratio_propagate` |
| `HTCONV.CONCENTRIC_SPHERES_CONDUCTIVITY_RATIO_U` | ra, pr, diameter_ratio, ra_std_dev, pr_std_dev, diameter_ratio_std_dev | `rm_ht_conv_concentric_spheres_conductivity_ratio_propagate` |
| `HTCONV.CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT_U` | re, pr, re_std_dev, pr_std_dev | `rm_ht_conv_churchill_bernstein_cylinder_nusselt_propagate` |
| `HTCONV.ZUKAUSKAS_CYLINDER_NUSSELT_U` | re, pr, pr_wall, re_std_dev, pr_std_dev, pr_wall_std_dev | `rm_ht_conv_zukauskas_cylinder_nusselt_propagate` |
| `HTCONV.DITTUS_BOELTER_NUSSELT_U` | re, pr, re_std_dev, pr_std_dev | `rm_ht_conv_dittus_boelter_nusselt_propagate` |
| `HTCONV.GNIELINSKI_NUSSELT_U` | re, pr, fd, re_std_dev, pr_std_dev, fd_std_dev | `rm_ht_conv_gnielinski_nusselt_propagate` |
| `HTCONV.PETUKHOV_FRICTION_FACTOR_U` | re, re_std_dev | `rm_ht_conv_petukhov_friction_factor_propagate` |
| `HTCONV.SIEDER_TATE_TURBULENT_NUSSELT_U` | re, pr, viscosity_ratio, re_std_dev, pr_std_dev, viscosity_ratio_std_dev | `rm_ht_conv_sieder_tate_turbulent_nusselt_propagate` |
| `HTCONV.COLBURN_NUSSELT_U` | re, pr, re_std_dev, pr_std_dev | `rm_ht_conv_colburn_nusselt_propagate` |
| `HTCONV.PETUKHOV_NUSSELT_U` | re, pr, fd, re_std_dev, pr_std_dev, fd_std_dev | `rm_ht_conv_petukhov_nusselt_propagate` |
| `HTCONV.HAUSEN_NUSSELT_U` | re, pr, d_over_l, re_std_dev, pr_std_dev, d_over_l_std_dev | `rm_ht_conv_hausen_nusselt_propagate` |
| `HTCONV.SIEDER_TATE_LAMINAR_NUSSELT_U` | re, pr, d_over_l, viscosity_ratio, re_std_dev, pr_std_dev, d_over_l_std_dev, viscosity_ratio_std_dev | `rm_ht_conv_sieder_tate_laminar_nusselt_propagate` |
| `HTCONV.FLAT_PLATE_LAMINAR_LOCAL_NUSSELT_U` | re, pr, re_std_dev, pr_std_dev | `rm_ht_conv_flat_plate_laminar_local_nusselt_propagate` |
| `HTCONV.FLAT_PLATE_LAMINAR_AVERAGE_NUSSELT_U` | re, pr, re_std_dev, pr_std_dev | `rm_ht_conv_flat_plate_laminar_average_nusselt_propagate` |
| `HTCONV.FLAT_PLATE_TURBULENT_LOCAL_NUSSELT_U` | re, pr, re_std_dev, pr_std_dev | `rm_ht_conv_flat_plate_turbulent_local_nusselt_propagate` |
| `HTCONV.FLAT_PLATE_MIXED_AVERAGE_NUSSELT_U` | re, pr, re_c, re_std_dev, pr_std_dev, re_c_std_dev | `rm_ht_conv_flat_plate_mixed_average_nusselt_propagate` |
| `HTCONV.CHURCHILL_OZOE_FLAT_PLATE_LOCAL_NUSSELT_U` | re, pr, re_std_dev, pr_std_dev | `rm_ht_conv_churchill_ozoe_flat_plate_local_nusselt_propagate` |
| `HTCONV.WHITAKER_SPHERE_NUSSELT_U` | re, pr, viscosity_ratio, re_std_dev, pr_std_dev, viscosity_ratio_std_dev | `rm_ht_conv_whitaker_sphere_nusselt_propagate` |
| `HTCONV.CHURCHILL_CHU_VERTICAL_PLATE_NUSSELT_U` | ra, pr, ra_std_dev, pr_std_dev | `rm_ht_conv_churchill_chu_vertical_plate_nusselt_propagate` |
| `HTCONV.CHURCHILL_CHU_VERTICAL_PLATE_LAMINAR_NUSSELT_U` | ra, pr, ra_std_dev, pr_std_dev | `rm_ht_conv_churchill_chu_vertical_plate_laminar_nusselt_propagate` |
| `HTCONV.CHURCHILL_CHU_HORIZONTAL_CYLINDER_NUSSELT_U` | ra, pr, ra_std_dev, pr_std_dev | `rm_ht_conv_churchill_chu_horizontal_cylinder_nusselt_propagate` |
| `HTCONV.CHURCHILL_SPHERE_NATURAL_NUSSELT_U` | ra, pr, ra_std_dev, pr_std_dev | `rm_ht_conv_churchill_sphere_natural_nusselt_propagate` |
| `HTCONV.HORIZONTAL_PLATE_UPPER_HOT_NUSSELT_U` | ra, ra_std_dev | `rm_ht_conv_horizontal_plate_upper_hot_nusselt_propagate` |
| `HTCONV.HORIZONTAL_PLATE_LOWER_HOT_NUSSELT_U` | ra, ra_std_dev | `rm_ht_conv_horizontal_plate_lower_hot_nusselt_propagate` |
| `HTCONV.HOLLANDS_HORIZONTAL_ENCLOSURE_NUSSELT_U` | ra, ra_std_dev | `rm_ht_conv_hollands_horizontal_enclosure_nusselt_propagate` |
| `HTCONV.GLOBE_DROPKIN_HORIZONTAL_ENCLOSURE_NUSSELT_U` | ra, pr, ra_std_dev, pr_std_dev | `rm_ht_conv_globe_dropkin_horizontal_enclosure_nusselt_propagate` |
| `HTCONV.CATTON_VERTICAL_ENCLOSURE_NUSSELT_U` | ra, pr, h_over_l, ra_std_dev, pr_std_dev, h_over_l_std_dev | `rm_ht_conv_catton_vertical_enclosure_nusselt_propagate` |
| `HTCONV.MACGREGOR_EMERY_VERTICAL_ENCLOSURE_NUSSELT_U` | ra, pr, h_over_l, ra_std_dev, pr_std_dev, h_over_l_std_dev | `rm_ht_conv_macgregor_emery_vertical_enclosure_nusselt_propagate` |
| `HTCONV.ZUKAUSKAS_TUBE_BANK_NUSSELT_U` | re, pr, pr_wall, st_over_sl, re_std_dev, pr_std_dev, pr_wall_std_dev, st_over_sl_std_dev | `rm_ht_conv_zukauskas_tube_bank_nusselt_propagate` |
| `HTCONV.TUBE_BANK_MAX_VELOCITY_RATIO_U` | st_over_d, sl_over_d, st_over_d_std_dev, sl_over_d_std_dev | `rm_ht_conv_tube_bank_max_velocity_ratio_propagate` |
| `HTCONV.FAND_CYLINDER_NUSSELT_U` | re, pr, re_std_dev, pr_std_dev | `rm_ht_conv_fand_cylinder_nusselt_propagate` |
| `HTCONV.PERKINS_LEPPERT_CYLINDER_NUSSELT_U` | re, pr, viscosity_ratio, re_std_dev, pr_std_dev, viscosity_ratio_std_dev | `rm_ht_conv_perkins_leppert_cylinder_nusselt_propagate` |
| `HTCONV.SANITJAI_GOLDSTEIN_CYLINDER_NUSSELT_U` | re, pr, re_std_dev, pr_std_dev | `rm_ht_conv_sanitjai_goldstein_cylinder_nusselt_propagate` |
| `HTCONV.FLAT_PLATE_LAMINAR_HEAT_FLUX_LOCAL_NUSSELT_U` | re, pr, re_std_dev, pr_std_dev | `rm_ht_conv_flat_plate_laminar_heat_flux_local_nusselt_propagate` |
| `HTCONV.FLAT_PLATE_TURBULENT_HEAT_FLUX_LOCAL_NUSSELT_U` | re, pr, re_std_dev, pr_std_dev | `rm_ht_conv_flat_plate_turbulent_heat_flux_local_nusselt_propagate` |
| `HTCONV.CHURCHILL_OZOE_HEAT_FLUX_LOCAL_NUSSELT_U` | re, pr, re_std_dev, pr_std_dev | `rm_ht_conv_churchill_ozoe_heat_flux_local_nusselt_propagate` |
| `HTCONV.UNHEATED_START_LAMINAR_FACTOR_U` | xi_over_x, xi_over_x_std_dev | `rm_ht_conv_unheated_start_laminar_factor_propagate` |
| `HTCONV.UNHEATED_START_TURBULENT_FACTOR_U` | xi_over_x, xi_over_x_std_dev | `rm_ht_conv_unheated_start_turbulent_factor_propagate` |
| `HTCONV.SEBAN_SHIMAZAKI_NUSSELT_U` | pe, pe_std_dev | `rm_ht_conv_seban_shimazaki_nusselt_propagate` |
| `HTCONV.SKUPINSKI_NUSSELT_U` | pe, pe_std_dev | `rm_ht_conv_skupinski_nusselt_propagate` |
| `HTCONV.LYON_NUSSELT_U` | pe, pe_std_dev | `rm_ht_conv_lyon_nusselt_propagate` |
| `HTCONV.VDI_LAMINAR_MEAN_NUSSELT_T_U` | re, pr, d_over_l, re_std_dev, pr_std_dev, d_over_l_std_dev | `rm_ht_conv_vdi_laminar_mean_nusselt_t_propagate` |
| `HTCONV.SHAH_ENTRY_MEAN_NUSSELT_T_U` | re, pr, d_over_l, re_std_dev, pr_std_dev, d_over_l_std_dev | `rm_ht_conv_shah_entry_mean_nusselt_t_propagate` |
| `HTCONV.SHAH_LONDON_RECTANGULAR_NUSSELT_T_U` | aspect, aspect_std_dev | `rm_ht_conv_shah_london_rectangular_nusselt_t_propagate` |
| `HTCONV.SHAH_LONDON_RECTANGULAR_NUSSELT_H1_U` | aspect, aspect_std_dev | `rm_ht_conv_shah_london_rectangular_nusselt_h1_propagate` |
| `HTCONV.RECTANGULAR_HYDRAULIC_DIAMETER_U` | width, height, width_std_dev, height_std_dev | `rm_ht_conv_rectangular_hydraulic_diameter_propagate` |
| `HTCONV.HAALAND_FRICTION_FACTOR_U` | re, rel_roughness, re_std_dev, rel_roughness_std_dev | `rm_ht_conv_haaland_friction_factor_propagate` |
| `HTCONV.SWAMEE_JAIN_FRICTION_FACTOR_U` | re, rel_roughness, re_std_dev, rel_roughness_std_dev | `rm_ht_conv_swamee_jain_friction_factor_propagate` |
| `HTCONV.COLEBROOK_FRICTION_FACTOR_U` | re, rel_roughness, re_std_dev, rel_roughness_std_dev | `rm_ht_conv_colebrook_friction_factor_propagate` |
| `HTCONV.MIXED_CONVECTION_NUSSELT_U` | nu_forced, nu_natural, exponent, nu_forced_std_dev, nu_natural_std_dev, exponent_std_dev | `rm_ht_conv_mixed_convection_nusselt_propagate` |
| `HTCONV.RICHARDSON_NUMBER_U` | gr, re, gr_std_dev, re_std_dev | `rm_ht_conv_richardson_number_propagate` |
| `HTCONV.POPIEL_CHURCHILL_VERTICAL_CYLINDER_NUSSELT_U` | ra, pr, l_over_d, ra_std_dev, pr_std_dev, l_over_d_std_dev | `rm_ht_conv_popiel_churchill_vertical_cylinder_nusselt_propagate` |
| `HTCONV.KUEHN_GOLDSTEIN_HORIZONTAL_CYLINDER_NUSSELT_U` | ra, pr, ra_std_dev, pr_std_dev | `rm_ht_conv_kuehn_goldstein_horizontal_cylinder_nusselt_propagate` |
| `HTCONV.STRAIGHT_FIN_EFFICIENCY_ADIABATIC_TIP_U` | ml, ml_std_dev | `rm_ht_conv_straight_fin_efficiency_adiabatic_tip_propagate` |
| `HTCONV.STRAIGHT_FIN_EFFICIENCY_CONVECTIVE_TIP_U` | ml, tip_parameter, ml_std_dev, tip_parameter_std_dev | `rm_ht_conv_straight_fin_efficiency_convective_tip_propagate` |
| `HTCONV.PIN_FIN_EFFICIENCY_ADIABATIC_TIP_U` | ml, ml_std_dev | `rm_ht_conv_pin_fin_efficiency_adiabatic_tip_propagate` |
| `HTCONV.PIN_FIN_EFFICIENCY_CONVECTIVE_TIP_U` | ml, tip_parameter, ml_std_dev, tip_parameter_std_dev | `rm_ht_conv_pin_fin_efficiency_convective_tip_propagate` |
| `HTCONV.CORRECTED_FIN_LENGTH_U` | length, area_over_perimeter, length_std_dev, area_over_perimeter_std_dev | `rm_ht_conv_corrected_fin_length_propagate` |
| `HTCONV.OVERALL_SURFACE_EFFICIENCY_U` | fin_efficiency, fin_area, total_area, fin_efficiency_std_dev, fin_area_std_dev, total_area_std_dev | `rm_ht_conv_overall_surface_efficiency_propagate` |
| `HTCONV.ANNULAR_FIN_EFFICIENCY_ADIABATIC_TIP_U` | inner_mr, outer_mr, inner_mr_std_dev, outer_mr_std_dev | `rm_ht_conv_annular_fin_efficiency_adiabatic_tip_propagate` |
| `HTCONV.ANNULAR_FIN_EFFICIENCY_CONVECTIVE_TIP_U` | inner_mr, outer_mr, tip_parameter, inner_mr_std_dev, outer_mr_std_dev, tip_parameter_std_dev | `rm_ht_conv_annular_fin_efficiency_convective_tip_propagate` |

<!-- END generated -->

## Technical notes

### Build with the gate

From the repository root, run the declared gate:

```sh
nice -n 10 tools/gate.sh
```

The offline gate needs `x86_64-w64-mingw32-gcc`, Rust target `x86_64-pc-windows-gnu` and Wine for
the XLL steps; missing prerequisites produce `SKIPPED`. Success ends with `GATE GREEN`. The gate
also links `excel-xll/tests/harness.c` to produce `target/xll/harness.exe`.

### Lint and tests

The gate uses MinGW GCC with `-std=c11 -O2`, the include paths `-Icapi/include` and
`-Iexcel-xll/src`, and these flags for both the XLL and harness:

```text
-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow
-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2
-Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

When installed, clang-tidy runs with `excel-xll/.clang-tidy`, targeting `x86_64-w64-mingw32` and the
MinGW system headers. cppcheck runs with `--platform=win64
--enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11`.
Exceptions require a specific check and reason: `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`. The repository's exception baseline may only shrink.

The gate generates native C results from the existing fixtures and runs:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_htconv.xll target/xll/fixture_results.tsv tests/fixtures
```

The Wine prefix is `target/xll/wine`; the DLL overrides disable `mscoree` and `mshtml`. Run from the
repository root so the document and fixture paths resolve. The harness checks registrations,
exports, C-library result bits, invalid inputs and enums, and registered f64 fixtures; it reports
unregistered and f32 rows. Its included `excel-xll/tests/docs.c` checks every function table row and
the example against exported UDFs. Missing documents, missing or duplicate functions and changed
examples fail; standard error prints the first differing line.
