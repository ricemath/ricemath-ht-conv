# Excel XLL

## Status

The XLL supports **64-bit x86 Excel for Windows desktop only**. It is not
published and is not signed. Owner decision D55: this add-in is never code-signed.

## Which route

Use the Office.js add-in where it exists: Excel on the web, Mac and Windows.
Use the XLL for Windows desktop when you want no web server and faster evaluation
on large sheets. Both routes use the same names, `HTCONV.<ID>`; load only one
route in an Excel session to avoid name collisions.

## Functions

The table lists every registered UDF in argument order. The C function column
names the f64 entry point in [the C library](c-api.md). The XLL returns its
numeric value as an Excel double. It does not expose the estimate's range flag:
an extrapolation remains a number. Check the validity ranges in the core
function documentation before using a result.

All arguments and results have unit 1 (dimensionless), except `width`, `height`
and the result of `RECTANGULAR_HYDRAULIC_DIAMETER`, which use the same length unit.
`rows` is an integer count. Enum arguments are numeric cells:

- `heat_flow`: 0 = to fluid (heating), 1 = from fluid (cooling).
- `layout`: 0 = aligned, 1 = staggered.
- `assisting`: 0 = opposing, 1 = assisting.

Enums must be exactly 0 or 1; fractional values, NaN and infinities are invalid.
`rows` must be an integer from 1 through 4294967295.

`re`, `pr`, `ra`, `gr` and `pe` are Reynolds, Prandtl, Rayleigh, Grashof and
Peclet numbers. `pr_wall` is Prandtl at the wall; `fd` is the Darcy friction
factor. `viscosity_ratio` is bulk viscosity / wall viscosity. `d_over_l` is
diameter / length; `h_over_l` is enclosure height / gap. `diameter_ratio` is
outer / inner diameter, and annulus Ra uses the gap. `st_over_sl` is transverse /
longitudinal pitch; `st_over_d` and `sl_over_d` are those pitches / tube diameter.
Bank Re uses tube diameter and largest bank velocity. `xi_over_x` is unheated
starting length / distance from the leading edge; `aspect` is shorter / longer
duct side; `rel_roughness` is roughness / diameter; `l_over_d` is length / diameter.
`re_c` is the transition Reynolds number. `nu_forced` and `nu_natural` are Nusselt
numbers and `exponent` is their mixing power.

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

`#NUM!` means invalid numeric input (including an invalid enum or row count),
or no finite positive value from the correlation. `#VALUE!` represents other
C-library errors, including a caught panic or an unknown error kind. Excel may
also return `#VALUE!` when it cannot convert an argument to a number. The XLL
passes numeric arguments to the core; no error detail structure is shown in cells.

## Build

From the repository root, run the declared gate:

```sh
nice -n 10 tools/gate.sh
```

For the XLL build and harness steps, provision `x86_64-w64-mingw32-gcc`, the Rust
`x86_64-pc-windows-gnu` target and Wine before running the offline gate. Without
them, the corresponding gate steps print `SKIPPED`. A successful complete gate
ends with `GATE GREEN`. Its Windows static-library command is:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-ht-conv-capi
```

The gate links `excel-xll/src/xll.c` against that static library with MinGW's
`-shared` option, producing `target/xll/ricemath_htconv.xll`. It also links
`excel-xll/tests/harness.c` to `target/xll/harness.exe`. The gate obtains native
link libraries from `cargo rustc --print native-static-libs`. No signing step or
certificate is part of the build.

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

`excel-xll/src/xll_abi.h` contains our own minimal declarations written from
the public reference names already recorded in its comments: `data-types-used-by-excel`,
`excel4v-excel12v`, `calling-into-excel-from-the-dll-or-xll` and `xlfregister-form-1`.
No Microsoft SDK file is in the tree or fetched by the build. These declarations
are repository text under MIT OR Apache-2.0, like the rest of this project;
they are not a redistributed SDK header.

Compile-time size checks pin `XCHAR` to 2 bytes, `XLOPER12` to 32 bytes and its
`xltype` field offset to 24 bytes. The header rejects targets other than 64-bit
x86 Windows. The harness supplies Excel callbacks to check registration, type
texts, names, help and module-name release; the checks do not require Excel.

## Lint and tests

The gate uses MinGW GCC with `-std=c11 -O2`, the include paths `-Icapi/include`
and `-Iexcel-xll/src`, and these flags for both the XLL and harness:

```text
-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow
-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2
-Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

When installed, clang-tidy runs with `excel-xll/.clang-tidy`, targeting
`x86_64-w64-mingw32` and the MinGW system headers. cppcheck runs with
`--platform=win64 --enable=warning,style,performance,portability --error-exitcode=1
--inline-suppr --std=c11`. Exceptions require a specific check and reason:
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.
The repository's exception baseline may only shrink.

The gate generates native C results from the existing fixtures and runs:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_htconv.xll target/xll/fixture_results.tsv tests/fixtures
```

The Wine prefix is `target/xll/wine`; the DLL overrides disable `mscoree` and
`mshtml`. Run from the repository root so the document and fixture paths resolve.
The harness checks every registration and export, compares numeric results with
the C library, checks invalid input and enum cases, and replays registered f64
fixture results bit for bit. It reports unregistered rows and skipped f32 rows.
`excel-xll/tests/docs.c` is included in the harness: it checks every function
table row and compares the example block below with the exported UDF results.
A missing document, missing or duplicate function, or changed example fails;
the first differing example line is printed to standard error.

## Example

Enter each formula below with a leading `=` in Excel (use your locale's argument
separator). The harness prints three numeric results from the internal-flow,
external-cylinder and enclosure modules with 12 significant digits, followed by
one invalid-input case. These are display values; the UDFs return full doubles.

<!-- expected output of the XLL harness example -->
```text
HTCONV.COLBURN_NUSSELT(10000,0.7) = 32.3663591822
HTCONV.CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT(10000,0.7) = 53.3277886702
HTCONV.HOLLANDS_HORIZONTAL_ENCLOSURE_NUSSELT(10000) = 2.3910930132
HTCONV.COLBURN_NUSSELT(-1,0.7) = #NUM!
```
