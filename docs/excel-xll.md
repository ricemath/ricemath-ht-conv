# Excel XLL

## Status

The XLL supports **64-bit x86 Excel for Windows desktop only**. It is not published and is not
signed. Owner decision D55: this add-in is never code-signed.

## Which route

Use Office.js where it exists: Excel on the web, Mac and Windows. The XLL needs no web server and is
faster on large sheets in Windows desktop Excel. Both use `HTCONV.<ID>` names; load only one route
per session to avoid name collisions.

## Functions

The table lists every registered UDF in argument order and its f64 entry point in [the C
library](c-api.md). Results are Excel doubles; range flags are not exposed. Check the core validity
ranges: extrapolations remain numbers.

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

From the repository root, run the declared gate:

```sh
nice -n 10 tools/gate.sh
```

The offline gate needs `x86_64-w64-mingw32-gcc`, Rust target `x86_64-pc-windows-gnu` and Wine for
the XLL steps; missing prerequisites produce `SKIPPED`. Success ends with `GATE GREEN`. The Windows
static-library command is:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-ht-conv-capi
```

MinGW links `excel-xll/src/xll.c` with `-shared` and the static library to produce
`target/xll/ricemath_htconv.xll`, and `excel-xll/tests/harness.c` to produce
`target/xll/harness.exe`. Native libraries come from `cargo rustc --print native-static-libs`. There
is no signing step or certificate.

## Install and unblock (owner steps)

1. Build and test the XLL, then copy `ricemath_htconv.xll` to a trusted folder
   on the Windows computer with 64-bit Excel. Keep it in that folder.
2. The add-in is never signed (D55). For a downloaded file, right-click the XLL,
   choose **Properties**, tick **Unblock** on the General tab, then choose
   **Apply** and **OK** before adding it to Excel. The Unblock option appears
   when Windows has marked the file as downloaded.
3. In Excel, select **File > Options > Add-ins**. At **Manage**, choose
   **Excel Add-ins**, then **Go > Browse**. Select the copied XLL, select its
   checkbox, and confirm with **OK**.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Follow the
   owner's local trust policy; unblocking does not sign the file. If policy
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

## Lint and tests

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

## Fin efficiencies

Lengths use one common length unit. Areas use its square. Other inputs and efficiencies have no unit.
The result holds a value and a range flag, except the XLL, which returns the value.
Invalid inputs report InvalidInput; an unusable result reports NoValue. The XLL gives #NUM!.

### straight_fin_efficiency_adiabatic_tip

`=HTCONV.STRAIGHT_FIN_EFFICIENCY_ADIABATIC_TIP(0)` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The one-dimensional constant-section fin equation.

| `HTCONV.STRAIGHT_FIN_EFFICIENCY_ADIABATIC_TIP` | ml | `rm_htconv_straight_fin_efficiency_adiabatic_tip` |

### straight_fin_efficiency_convective_tip

`=HTCONV.STRAIGHT_FIN_EFFICIENCY_CONVECTIVE_TIP(0, 0)` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The one-dimensional constant-section fin equation.

| `HTCONV.STRAIGHT_FIN_EFFICIENCY_CONVECTIVE_TIP` | ml, tip_parameter | `rm_htconv_straight_fin_efficiency_convective_tip` |

### pin_fin_efficiency_adiabatic_tip

`=HTCONV.PIN_FIN_EFFICIENCY_ADIABATIC_TIP(0)` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The one-dimensional constant-section fin equation.

| `HTCONV.PIN_FIN_EFFICIENCY_ADIABATIC_TIP` | ml | `rm_htconv_pin_fin_efficiency_adiabatic_tip` |

### pin_fin_efficiency_convective_tip

`=HTCONV.PIN_FIN_EFFICIENCY_CONVECTIVE_TIP(0, 0)` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The one-dimensional constant-section fin equation.

| `HTCONV.PIN_FIN_EFFICIENCY_CONVECTIVE_TIP` | ml, tip_parameter | `rm_htconv_pin_fin_efficiency_convective_tip` |

### corrected_fin_length

`=HTCONV.CORRECTED_FIN_LENGTH(1, 1)` gives `2`.

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m).

**Result:** Corrected length in the input length unit, including zero.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** Add tip area divided by perimeter to the physical length. For a thin plate the correction is thickness/2; for a pin it is diameter/4.

| `HTCONV.CORRECTED_FIN_LENGTH` | length, area_over_perimeter | `rm_htconv_corrected_fin_length` |

### overall_surface_efficiency

`=HTCONV.OVERALL_SURFACE_EFFICIENCY(0.5, 1, 2)` gives `0.75`.

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient.

**Result:** Dimensionless surface efficiency in [0,1].

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** Add the heat rates of the exposed base and all fins: 1 - (fin_area/total_area)(1 - fin_efficiency).

| `HTCONV.OVERALL_SURFACE_EFFICIENCY` | fin_efficiency, fin_area, total_area | `rm_htconv_overall_surface_efficiency` |

### annular_fin_efficiency_adiabatic_tip

`=HTCONV.ANNULAR_FIN_EFFICIENCY_ADIABATIC_TIP(1, 1)` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The radial fin equation with modified Bessel functions.

| `HTCONV.ANNULAR_FIN_EFFICIENCY_ADIABATIC_TIP` | inner_mr, outer_mr | `rm_htconv_annular_fin_efficiency_adiabatic_tip` |

### annular_fin_efficiency_convective_tip

`=HTCONV.ANNULAR_FIN_EFFICIENCY_CONVECTIVE_TIP(1, 1, 1)` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The radial fin equation with modified Bessel functions.

| `HTCONV.ANNULAR_FIN_EFFICIENCY_CONVECTIVE_TIP` | inner_mr, outer_mr, tip_parameter | `rm_htconv_annular_fin_efficiency_convective_tip` |

