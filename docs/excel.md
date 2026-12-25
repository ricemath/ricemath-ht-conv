# ricemath-ht-conv, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-conv/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-ht-conv/blob/main/cobol/README.md)

This library helps you estimate how well heat moves between a surface and a fluid.
A fluid is a gas or a liquid, such as air or water.
Heat moves by convection when the fluid flows past the surface.
Engineers use these estimates to choose the size of pipes, heaters, and coolers.
For example, you can estimate how well hot water gives heat to a pipe wall.
You supply numbers that describe the flow, the fluid, and the shape.
The library returns a value and warns you when an input is outside the range of its formula.

This page is for the Excel worksheet. You type a formula such as `=HTCONV.COLBURN_NUSSELT(A1, B1)` in a cell. The Excel add-in sends the numbers to the library and shows the result in the cell. The add-in has 62 functions. Each function has its own section in [Functions](#functions).

Not in this language: `abs`, `cbrt`, `checked`, `exp`, `exp_m1`, `from_f64`, `in_range`, `is_finite`, `is_nan`, `ln`, `ln_1p`, `powf`, `sqrt`, `to_f64`, `batch_kernel`, `flat_plate_laminar_local_nusselt_batch`, `richardson_number_batch`, `petukhov_nusselt_batch`, `new`, `exact`, `value`, `std_dev`, `dittus_boelter_nusselt_u`, `dittus_boelter_nusselt_propagate`, `zuber_large_plate_constant`

The Excel add-in has the nine boiling and film condensation functions that take arguments. It does not offer `zuber_large_plate_constant` (pi/24 = 0.1309): the wasm module calls only functions with at least one argument. Give 0.1309 as the constant of `HTCONV.ZUBER_CRITICAL_HEAT_FLUX`. The wave flag (film Reynolds number above 30) is not shown in a cell. The XLL (`excel-xll/`) has the nine functions that take arguments (2 to 11 numbers); it does not offer `zuber_large_plate_constant`, because each XLL function has at least one argument.

The batch functions are in the Rust library only.

## Install

The Excel functions are in this repository. They are in no package registry and in no add-in store. You build them from a checkout of the repository. You can choose one of two routes:

- **Office add-in (Office.js).** Use it in Excel on the web, on a Mac or on Windows. It needs a local web server over HTTPS and Excel with `CustomFunctionsRuntime` 1.1 and `SharedRuntime` 1.1. This page gives its steps below.
- **XLL.** An XLL is a native add-in file for Excel on the desktop. Use it only in 64-bit Excel for Windows (x86). It needs no web server and it is faster on large sheets. Its steps are in [the XLL page](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel-xll.md).

Load only one route in one Excel session, because both use the names `HTCONV.<ID>`. If you have no special need, choose the Office add-in. The add-in is not published: it has no AppSource listing and no npm release.

There is no import line. After the add-in loads, the `HTCONV` names work in any cell.

### Build and sideload the Office add-in

These instructions require a suitable Excel host and a local HTTPS server. The gate builds and checks files; it does not install certificates, serve HTTPS, sideload into Excel or contact online validators.

1. Install the Rust target and host tools if absent. The host tools stay outside the repository:

   ```sh
   rustup target add wasm32-unknown-unknown
   npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
   export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
   ```

2. From the repository root, build the module and place it where the add-in builder expects it:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-ht-conv-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_ht_conv_wasm.wasm target/wasm/
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The builder reports a missing module as `SKIPPED`; confirm that `target/excel/dist/excel/src/ricemath_ht_conv_wasm.wasm` exists before sideloading.

3. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, using a certificate trusted by the Excel host. The manifest URLs are placeholders for this local setup, not deployed services. The page must be available at `https://localhost:3000/excel/src/functions.html`, with the adjacent JavaScript and wasm, and metadata at `https://localhost:3000/excel/generated/functions.json`. Choose an Excel host with `CustomFunctionsRuntime` 1.1 and `SharedRuntime` 1.1 support.
4. In Excel, use Insert > Add-ins > Upload My Add-in and select `target/excel/dist/excel/manifest.xml`. After initialization, enter a formula from the example. The Node checks do not prove host compatibility or successful sideloading.
5. The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml` is an owner check with separately installed tooling and network access. The gate runs only its local manifest checker. Do not publish the add-in as part of these steps.

## Quick start

Enter a formula in a cell. Use English function names. Some Excel locales use a different separator between arguments, for example a semicolon.

- To get a result, type `=HTCONV.COLBURN_NUSSELT(10000, 0.7)`. The cell shows `32.3663591822` (12 significant digits).
- To see an error, type `=HTCONV.CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT(-1, 0.7)`. The Reynolds number is negative, so the cell shows `#NUM!`. Hover over the cell to read the reason.

Run [excel/examples/example.ts](https://github.com/ricemath/ricemath-ht-conv/blob/main/excel/examples/example.ts) from the repository root with Node 22 supporting type stripping:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_ht_conv_wasm.wasm
```

The five successful formulas cover turbulent tube flow, laminar entry, cylinder cross flow, natural convection and tube-bank correction. Values use 12 significant digits. Formulas use English names and comma separators; Excel locales can use a different argument separator. The two final cells demonstrate the error code and hover message.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell value / hover message
=HTCONV.DITTUS_BOELTER_NUSSELT(100000,0.7,0) | 199.419237808
=HTCONV.HAUSEN_NUSSELT(1000,7,0.01) | 6.44432823199
=HTCONV.CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT(10000,0.7) | 53.3277886702
=HTCONV.HORIZONTAL_PLATE_UPPER_HOT_NUSSELT(1000000) | 17.0762993649
=HTCONV.ZUKAUSKAS_ROW_CORRECTION(0,5) | 0.920000000000
=HTCONV.CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT(-1,0.7) | #NUM!: invalid_input (status 257): re must be finite and greater than 0
=HTCONV.DITTUS_BOELTER_NUSSELT(100000,0.7,0.5) | #VALUE!: bad_call (status 100): integer argument must be whole and in range
```

## Functions

There are 62 functions. Each Excel name is `HTCONV.<ID>`. Excel uses double precision only (`f64`); there is no single-precision worksheet interface.

Inputs and results are dimensionless except `RECTANGULAR_HYDRAULIC_DIAMETER`: its two lengths must use the same unit, and its result uses that unit. Nusselt functions return a Nusselt number; friction functions return the Darcy friction factor; correction and velocity functions return ratios. Form dimensionless groups with consistent units before you enter a formula.

The table is the index. It gives the input limits and the validity range of each correlation (a correlation is a formula that was fitted to test data). A value outside a validity range is still a number: the Excel functions show only the value and hide the range warning. Check the ranges yourself. A number in a cell does not prove that the correlation applies. Conditions such as `L/D` and effective Rayleigh limits describe when a correlation applies, even when they are not direct arguments.

| Excel name | Arguments, units and ranges | Rust function name | Section |
|---|---|---|---|
| `HTCONV.CONCENTRIC_CYLINDERS_CONDUCTIVITY_RATIO` | `ra`: Dimensionless gap Rayleigh number, finite and >= 0; effective Ra_c: 1e2 to 1e7.; `pr`: Dimensionless Prandtl number, finite and > 0.; `diameter_ratio`: Dimensionless outer/inner diameter ratio, finite and > 1. | `concentric_cylinders_conductivity_ratio` | [section](#concentric_cylinders_conductivity_ratio) |
| `HTCONV.CONCENTRIC_SPHERES_CONDUCTIVITY_RATIO` | `ra`: Dimensionless gap Rayleigh number, finite and >= 0; effective Ra_s: 1e2 to 1e4.; `pr`: Dimensionless Prandtl number, finite and > 0.; `diameter_ratio`: Dimensionless outer/inner diameter ratio, finite and > 1. | `concentric_spheres_conductivity_ratio` | [section](#concentric_spheres_conductivity_ratio) |
| `HTCONV.CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT` | `re`: Dimensionless Reynolds number on the diameter, finite and > 0; re*pr >= 0.2.; `pr`: Dimensionless Prandtl number, finite and > 0; re*pr >= 0.2. | `churchill_bernstein_cylinder_nusselt` | [section](#churchill_bernstein_cylinder_nusselt) |
| `HTCONV.ZUKAUSKAS_CYLINDER_NUSSELT` | `re`: Dimensionless Reynolds number on the diameter, finite and > 0; range 1 to 1e6.; `pr`: Dimensionless Prandtl number, finite and > 0; range 0.7 to 500.; `pr_wall`: Dimensionless Prandtl number at the wall temperature, finite and > 0. | `zukauskas_cylinder_nusselt` | [section](#zukauskas_cylinder_nusselt) |
| `HTCONV.WHITAKER_SPHERE_NUSSELT` | `re`: Dimensionless diameter Reynolds number; finite > 0; 3.5 to 7.6e4.; `pr`: Dimensionless Prandtl number; finite > 0; 0.71 to 380.; `viscosity_ratio`: Dimensionless free-stream/wall viscosity ratio; finite > 0; 1 to 3.2. | `whitaker_sphere_nusselt` | [section](#whitaker_sphere_nusselt) |
| `HTCONV.FAND_CYLINDER_NUSSELT` | `re`: Dimensionless diameter Reynolds number; finite > 0; 0.1 to 1e5.; `pr`: Dimensionless Prandtl number; finite > 0. | `fand_cylinder_nusselt` | [section](#fand_cylinder_nusselt) |
| `HTCONV.PERKINS_LEPPERT_CYLINDER_NUSSELT` | `re`: Dimensionless diameter Reynolds number; finite > 0; 2e3 to 1.2e5.; `pr`: Dimensionless Prandtl number; finite > 0; 1 to 7.; `viscosity_ratio`: Dimensionless free-stream/wall viscosity ratio; finite > 0. | `perkins_leppert_cylinder_nusselt` | [section](#perkins_leppert_cylinder_nusselt) |
| `HTCONV.SANITJAI_GOLDSTEIN_CYLINDER_NUSSELT` | `re`: Dimensionless diameter Reynolds number; finite > 0; 2e3 to 9e4.; `pr`: Dimensionless Prandtl number; finite > 0; 0.7 to 176. | `sanitjai_goldstein_cylinder_nusselt` | [section](#sanitjai_goldstein_cylinder_nusselt) |
| `HTCONV.HOLLANDS_HORIZONTAL_ENCLOSURE_NUSSELT` | `ra`: Dimensionless gap Rayleigh number; finite >= 0; <= 1e5. | `hollands_horizontal_enclosure_nusselt` | [section](#hollands_horizontal_enclosure_nusselt) |
| `HTCONV.GLOBE_DROPKIN_HORIZONTAL_ENCLOSURE_NUSSELT` | `ra`: Dimensionless gap Rayleigh number; finite >= 0; 3e5 to 7e9.; `pr`: Dimensionless Prandtl number; finite > 0. | `globe_dropkin_horizontal_enclosure_nusselt` | [section](#globe_dropkin_horizontal_enclosure_nusselt) |
| `HTCONV.CATTON_VERTICAL_ENCLOSURE_NUSSELT` | `ra`: Dimensionless gap Rayleigh number; finite >= 0; <= 1e10; g = pr*ra/(0.2+pr) >= 1e3.; `pr`: Dimensionless Prandtl number; finite > 0; 1e-3 to 1e5.; `h_over_l`: Dimensionless height/gap ratio; finite > 0; 1 to 10. | `catton_vertical_enclosure_nusselt` | [section](#catton_vertical_enclosure_nusselt) |
| `HTCONV.MACGREGOR_EMERY_VERTICAL_ENCLOSURE_NUSSELT` | `ra`: Dimensionless gap Rayleigh number; finite >= 0; 1e4 to 1e7.; `pr`: Dimensionless Prandtl number; finite > 0; 1 to 2e4.; `h_over_l`: Dimensionless height/gap ratio; finite > 0; 10 to 40. | `macgregor_emery_vertical_enclosure_nusselt` | [section](#macgregor_emery_vertical_enclosure_nusselt) |
| `HTCONV.FLAT_PLATE_LAMINAR_LOCAL_NUSSELT` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; <= 5e5.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6. | `flat_plate_laminar_local_nusselt` | [section](#flat_plate_laminar_local_nusselt) |
| `HTCONV.FLAT_PLATE_LAMINAR_AVERAGE_NUSSELT` | `re`: Dimensionless Reynolds number on plate length; finite > 0; <= 5e5.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6. | `flat_plate_laminar_average_nusselt` | [section](#flat_plate_laminar_average_nusselt) |
| `HTCONV.FLAT_PLATE_TURBULENT_LOCAL_NUSSELT` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; 5e5 to 1e8.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60. | `flat_plate_turbulent_local_nusselt` | [section](#flat_plate_turbulent_local_nusselt) |
| `HTCONV.FLAT_PLATE_MIXED_AVERAGE_NUSSELT` | `re`: Dimensionless Reynolds number on plate length; finite > 0; re_c to 1e8.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60.; `re_c`: Dimensionless transition Reynolds number; finite > 0; 1e5 to 3e6. | `flat_plate_mixed_average_nusselt` | [section](#flat_plate_mixed_average_nusselt) |
| `HTCONV.CHURCHILL_OZOE_FLAT_PLATE_LOCAL_NUSSELT` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; <= 5e5; re*pr >= 100.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; re*pr >= 100. | `churchill_ozoe_flat_plate_local_nusselt` | [section](#churchill_ozoe_flat_plate_local_nusselt) |
| `HTCONV.FLAT_PLATE_LAMINAR_HEAT_FLUX_LOCAL_NUSSELT` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; < 5e5.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6. | `flat_plate_laminar_heat_flux_local_nusselt` | [section](#flat_plate_laminar_heat_flux_local_nusselt) |
| `HTCONV.FLAT_PLATE_TURBULENT_HEAT_FLUX_LOCAL_NUSSELT` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; 5e5 to 1e8.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60. | `flat_plate_turbulent_heat_flux_local_nusselt` | [section](#flat_plate_turbulent_heat_flux_local_nusselt) |
| `HTCONV.CHURCHILL_OZOE_HEAT_FLUX_LOCAL_NUSSELT` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; <= 5e5; re*pr >= 100.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; re*pr >= 100. | `churchill_ozoe_heat_flux_local_nusselt` | [section](#churchill_ozoe_heat_flux_local_nusselt) |
| `HTCONV.UNHEATED_START_LAMINAR_FACTOR` | `xi_over_x`: Dimensionless unheated length/distance from leading edge; finite >= 0 and < 1. | `unheated_start_laminar_factor` | [section](#unheated_start_laminar_factor) |
| `HTCONV.UNHEATED_START_TURBULENT_FACTOR` | `xi_over_x`: Dimensionless unheated length/distance from leading edge; finite >= 0 and < 1. | `unheated_start_turbulent_factor` | [section](#unheated_start_turbulent_factor) |
| `HTCONV.HORIZONTAL_PLATE_UPPER_HOT_NUSSELT` | `ra`: Dimensionless Rayleigh number on area/perimeter; finite >= 0; 1e4 to 1e11. | `horizontal_plate_upper_hot_nusselt` | [section](#horizontal_plate_upper_hot_nusselt) |
| `HTCONV.HORIZONTAL_PLATE_LOWER_HOT_NUSSELT` | `ra`: Dimensionless Rayleigh number on area/perimeter; finite >= 0; 1e5 to 1e10. | `horizontal_plate_lower_hot_nusselt` | [section](#horizontal_plate_lower_hot_nusselt) |
| `HTCONV.SIEDER_TATE_TURBULENT_NUSSELT` | `re`: Dimensionless inner-diameter Reynolds number; finite > 0; >= 1e4.; `pr`: Dimensionless bulk Prandtl number; finite > 0; 0.7 to 16700.; `viscosity_ratio`: Dimensionless bulk/wall viscosity ratio; finite > 0. | `sieder_tate_turbulent_nusselt` | [section](#sieder_tate_turbulent_nusselt) |
| `HTCONV.COLBURN_NUSSELT` | `re`: Dimensionless inner-diameter Reynolds number; finite > 0; >= 1e4.; `pr`: Dimensionless bulk Prandtl number; finite > 0; 0.7 to 160. | `colburn_nusselt` | [section](#colburn_nusselt) |
| `HTCONV.PETUKHOV_NUSSELT` | `re`: Dimensionless inner-diameter Reynolds number; finite > 0; 1e4 to 5e6.; `pr`: Dimensionless bulk Prandtl number; finite > 0; 0.5 to 2000.; `fd`: Dimensionless Darcy friction factor; finite > 0. | `petukhov_nusselt` | [section](#petukhov_nusselt) |
| `HTCONV.SEBAN_SHIMAZAKI_NUSSELT` | `pe`: Dimensionless bulk Peclet number; finite >= 0; 100 to 1e4. | `seban_shimazaki_nusselt` | [section](#seban_shimazaki_nusselt) |
| `HTCONV.SKUPINSKI_NUSSELT` | `pe`: Dimensionless bulk Peclet number; finite >= 0; 100 to 1e4. | `skupinski_nusselt` | [section](#skupinski_nusselt) |
| `HTCONV.LYON_NUSSELT` | `pe`: Dimensionless bulk Peclet number; finite >= 0; 100 to 1e4. | `lyon_nusselt` | [section](#lyon_nusselt) |
| `HTCONV.HAUSEN_NUSSELT` | `re`: Dimensionless diameter Reynolds number; finite > 0; <= 2300.; `pr`: Dimensionless Prandtl number; finite > 0.; `d_over_l`: Dimensionless inner diameter/length; finite >= 0. | `hausen_nusselt` | [section](#hausen_nusselt) |
| `HTCONV.SIEDER_TATE_LAMINAR_NUSSELT` | `re`: Dimensionless diameter Reynolds number; finite > 0; <= 2300.; `pr`: Dimensionless Prandtl number; finite > 0; 0.48 to 16700.; `d_over_l`: Dimensionless D/L; finite >= 0; cbrt(Gz)*viscosity_ratio^0.14 >= 2.; `viscosity_ratio`: Dimensionless bulk/wall viscosity; finite > 0; 0.0044 to 9.75. | `sieder_tate_laminar_nusselt` | [section](#sieder_tate_laminar_nusselt) |
| `HTCONV.VDI_LAMINAR_MEAN_NUSSELT_T` | `re`: Dimensionless diameter Reynolds number; finite > 0; <= 2300.; `pr`: Dimensionless Prandtl number; finite > 0; 0.1 to 1000.; `d_over_l`: Dimensionless inner diameter/length; finite >= 0. | `vdi_laminar_mean_nusselt_t` | [section](#vdi_laminar_mean_nusselt_t) |
| `HTCONV.SHAH_ENTRY_MEAN_NUSSELT_T` | `re`: Dimensionless diameter Reynolds number; finite > 0; <= 2300.; `pr`: Dimensionless Prandtl number; finite > 0.; `d_over_l`: Dimensionless inner diameter/length; finite >= 0. | `shah_entry_mean_nusselt_t` | [section](#shah_entry_mean_nusselt_t) |
| `HTCONV.SHAH_LONDON_RECTANGULAR_NUSSELT_T` | `aspect`: Dimensionless short/long side ratio; finite 0 to 1. | `shah_london_rectangular_nusselt_t` | [section](#shah_london_rectangular_nusselt_t) |
| `HTCONV.SHAH_LONDON_RECTANGULAR_NUSSELT_H1` | `aspect`: Dimensionless short/long side ratio; finite 0 to 1. | `shah_london_rectangular_nusselt_h1` | [section](#shah_london_rectangular_nusselt_h1) |
| `HTCONV.RECTANGULAR_HYDRAULIC_DIAMETER` | `width`: Length in the same unit as height; finite > 0.; `height`: Length in the same unit as width; finite > 0. | `rectangular_hydraulic_diameter` | [section](#rectangular_hydraulic_diameter) |
| `HTCONV.DITTUS_BOELTER_NUSSELT` | `re`: Dimensionless diameter Reynolds number; finite > 0; >= 1e4; L/D >= 10.; `pr`: Dimensionless bulk Prandtl number; finite > 0; 0.6 to 160.; `heat_flow`: Dimensionless enum: 0 TO_FLUID, 1 FROM_FLUID; whole and finite. | `dittus_boelter_nusselt` | [section](#dittus_boelter_nusselt) |
| `HTCONV.GNIELINSKI_NUSSELT` | `re`: Dimensionless diameter Reynolds number; finite > 0; 3000 to 5e6.; `pr`: Dimensionless Prandtl number; finite > 0; 0.5 to 2000.; `fd`: Dimensionless Darcy friction factor; finite > 0. | `gnielinski_nusselt` | [section](#gnielinski_nusselt) |
| `HTCONV.PETUKHOV_FRICTION_FACTOR` | `re`: Dimensionless diameter Reynolds number; finite > 0; 3000 to 5e6. | `petukhov_friction_factor` | [section](#petukhov_friction_factor) |
| `HTCONV.HAALAND_FRICTION_FACTOR` | `re`: Dimensionless Reynolds number; finite > 0; 4000 to 1e8.; `rel_roughness`: Dimensionless roughness/diameter; finite >= 0; 0 to 0.05. | `haaland_friction_factor` | [section](#haaland_friction_factor) |
| `HTCONV.SWAMEE_JAIN_FRICTION_FACTOR` | `re`: Dimensionless Reynolds number; finite > 0; 5000 to 1e8.; `rel_roughness`: Dimensionless roughness/diameter; finite >= 0; 1e-6 to 0.05. | `swamee_jain_friction_factor` | [section](#swamee_jain_friction_factor) |
| `HTCONV.COLEBROOK_FRICTION_FACTOR` | `re`: Dimensionless Reynolds number; finite > 0; 4000 to 1e8.; `rel_roughness`: Dimensionless roughness/diameter; finite >= 0; 0 to 0.05. | `colebrook_friction_factor` | [section](#colebrook_friction_factor) |
| `HTCONV.CHURCHILL_CHU_VERTICAL_PLATE_NUSSELT` | `ra`: Dimensionless Rayleigh number; finite >= 0; <= 1e12.; `pr`: Dimensionless film Prandtl number; finite > 0. | `churchill_chu_vertical_plate_nusselt` | [section](#churchill_chu_vertical_plate_nusselt) |
| `HTCONV.CHURCHILL_CHU_VERTICAL_PLATE_LAMINAR_NUSSELT` | `ra`: Dimensionless Rayleigh number; finite >= 0; <= 1e9.; `pr`: Dimensionless film Prandtl number; finite > 0. | `churchill_chu_vertical_plate_laminar_nusselt` | [section](#churchill_chu_vertical_plate_laminar_nusselt) |
| `HTCONV.CHURCHILL_CHU_HORIZONTAL_CYLINDER_NUSSELT` | `ra`: Dimensionless Rayleigh number; finite >= 0; <= 1e12.; `pr`: Dimensionless film Prandtl number; finite > 0. | `churchill_chu_horizontal_cylinder_nusselt` | [section](#churchill_chu_horizontal_cylinder_nusselt) |
| `HTCONV.CHURCHILL_SPHERE_NATURAL_NUSSELT` | `ra`: Dimensionless Rayleigh number; finite >= 0; <= 1e11.; `pr`: Dimensionless film Prandtl number; finite > 0. Range >= 0.7. | `churchill_sphere_natural_nusselt` | [section](#churchill_sphere_natural_nusselt) |
| `HTCONV.MIXED_CONVECTION_NUSSELT` | `nu_forced`: Dimensionless forced Nusselt number; finite >= 0.; `nu_natural`: Dimensionless natural Nusselt number; finite >= 0; same length scale.; `exponent`: Dimensionless mixing exponent; finite > 0; 3 to 4.; `assisting`: Dimensionless flag: 0 opposing, 1 assisting; whole and finite. | `mixed_convection_nusselt` | [section](#mixed_convection_nusselt) |
| `HTCONV.RICHARDSON_NUMBER` | `gr`: Dimensionless Grashof number; finite >= 0; Ri = Gr/Re^2: 0.1 to 10.; `re`: Dimensionless Reynolds number; finite > 0; same length scale as Gr. | `richardson_number` | [section](#richardson_number) |
| `HTCONV.POPIEL_CHURCHILL_VERTICAL_CYLINDER_NUSSELT` | `ra`: Dimensionless height Rayleigh number; finite > 0; <= 1e12.; `pr`: Dimensionless film Prandtl number; finite > 0; 0.01 to 100.; `l_over_d`: Dimensionless height/diameter ratio; finite > 0. | `popiel_churchill_vertical_cylinder_nusselt` | [section](#popiel_churchill_vertical_cylinder_nusselt) |
| `HTCONV.KUEHN_GOLDSTEIN_HORIZONTAL_CYLINDER_NUSSELT` | `ra`: Dimensionless diameter Rayleigh number; finite > 0.; `pr`: Dimensionless film Prandtl number; finite > 0. | `kuehn_goldstein_horizontal_cylinder_nusselt` | [section](#kuehn_goldstein_horizontal_cylinder_nusselt) |
| `HTCONV.ZUKAUSKAS_TUBE_BANK_NUSSELT` | `layout`: Dimensionless enum: 0 ALIGNED, 1 STAGGERED; whole and finite.; `re`: Dimensionless diameter Reynolds number at maximum velocity; finite > 0; 10 to 2e6.; `pr`: Dimensionless bulk Prandtl number; finite > 0; 0.7 to 500.; `pr_wall`: Dimensionless wall Prandtl number; finite > 0.; `st_over_sl`: Dimensionless transverse/longitudinal pitch; finite > 0; aligned >= 0.7. | `zukauskas_tube_bank_nusselt` | [section](#zukauskas_tube_bank_nusselt) |
| `HTCONV.ZUKAUSKAS_ROW_CORRECTION` | `layout`: Dimensionless enum: 0 ALIGNED, 1 STAGGERED; whole and finite.; `rows`: Dimensionless row count; finite integer 1 to 4294967295; factor 1 at >= 20. | `zukauskas_row_correction` | [section](#zukauskas_row_correction) |
| `HTCONV.TUBE_BANK_MAX_VELOCITY_RATIO` | `layout`: Dimensionless enum: 0 ALIGNED, 1 STAGGERED; whole and finite.; `st_over_d`: Dimensionless transverse pitch/diameter; finite > 1.; `longitudinal_pitch`: Dimensionless longitudinal pitch/diameter; finite > 0; staggered diagonal/D > 1. | `tube_bank_max_velocity_ratio` | [section](#tube_bank_max_velocity_ratio) |
| `HTCONV.STRAIGHT_FIN_EFFICIENCY_ADIABATIC_TIP` | `straight_fin_efficiency_adiabatic_tip` | `ml` |
| `HTCONV.STRAIGHT_FIN_EFFICIENCY_CONVECTIVE_TIP` | `straight_fin_efficiency_convective_tip` | `ml`, `tip_parameter` |
| `HTCONV.PIN_FIN_EFFICIENCY_ADIABATIC_TIP` | `pin_fin_efficiency_adiabatic_tip` | `ml` |
| `HTCONV.PIN_FIN_EFFICIENCY_CONVECTIVE_TIP` | `pin_fin_efficiency_convective_tip` | `ml`, `tip_parameter` |
| `HTCONV.CORRECTED_FIN_LENGTH` | `corrected_fin_length` | `length`, `area_over_perimeter` |
| `HTCONV.OVERALL_SURFACE_EFFICIENCY` | `overall_surface_efficiency` | `fin_efficiency`, `fin_area`, `total_area` |
| `HTCONV.ANNULAR_FIN_EFFICIENCY_ADIABATIC_TIP` | `annular_fin_efficiency_adiabatic_tip` | `inner_mr`, `outer_mr` |
| `HTCONV.ANNULAR_FIN_EFFICIENCY_CONVECTIVE_TIP` | `annular_fin_efficiency_convective_tip` | `inner_mr`, `outer_mr`, `tip_parameter` |
| `HTCONV.ROHSENOW_HEAT_FLUX` | `rohsenow_heat_flux` | `rl`, `rv`, `ml`, `kl`, `cpl`, `hfg`, `st`, `g`, `csf`, `n`, `delta_t` |
| `HTCONV.ROHSENOW_EXCESS_TEMPERATURE` | `rohsenow_excess_temperature` | `rl`, `rv`, `ml`, `kl`, `cpl`, `hfg`, `st`, `g`, `csf`, `n`, `heat_flux` |
| `HTCONV.ZUBER_CRITICAL_HEAT_FLUX` | `zuber_critical_heat_flux` | `rl`, `rv`, `ml`, `kl`, `cpl`, `hfg`, `st`, `g`, `constant` |
| `HTCONV.NUSSELT_FILM_THICKNESS` | `nusselt_film_thickness` | `rl`, `rv`, `ml`, `kl`, `cpl`, `hfg`, `st`, `g`, `x`, `delta_t` |
| `HTCONV.NUSSELT_FILM_LOCAL_COEFFICIENT` | `nusselt_film_local_coefficient` | `rl`, `rv`, `ml`, `kl`, `cpl`, `hfg`, `st`, `g`, `x`, `delta_t` |
| `HTCONV.NUSSELT_FILM_CONDENSATION_PLATE` | `nusselt_film_condensation_plate` | `rl`, `rv`, `ml`, `kl`, `cpl`, `hfg`, `st`, `g`, `length`, `delta_t` |
| `HTCONV.CONDENSATE_FLOW_PER_WIDTH` | `condensate_flow_per_width` | `mean_coefficient`, `delta_t`, `length`, `latent_heat` |
| `HTCONV.FILM_REYNOLDS_NUMBER` | `film_reynolds_number` | `flow`, `liquid_viscosity` |
| `HTCONV.INCLINED_PLATE_GRAVITY` | `inclined_plate_gravity` | `g`, `angle` |

Enums are numeric: `heat_flow` is 0 to fluid or 1 from fluid; `layout` is 0 aligned or 1 staggered; `assisting` is 0 opposing or 1 assisting. These values must be whole numbers. `rows` is an integer from 1 to 4294967295.

### `CONCENTRIC_CYLINDERS_CONDUCTIVITY_RATIO`

- **In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

- **Call:** `=HTCONV.CONCENTRIC_CYLINDERS_CONDUCTIVITY_RATIO(ra, pr, diameter_ratio)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | number | none | gap Rayleigh number | finite and >= 0; effective Ra_c: 1e2 to 1e7 |
  | `pr` | number | none | Prandtl number | finite and > 0 |
  | `diameter_ratio` | number | none | outer/inner diameter ratio | finite and > 1 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.CONCENTRIC_CYLINDERS_CONDUCTIVITY_RATIO(10000,0.7,2)
  ```

  Result in the cell:

  ```text
  1.95458430141
  ```

- **Method:** Uses the Raithby-Hollands cylinder formula with an effective Rayleigh number. With `r = diameter_ratio`, `x = (r - 1) / 2`, and `s = 1 + r^(-3/5)`, `Ra_c = ln(r)^4 * ra / (x^3 * s^5)`. The validity range is 100 to 10^7 for `Ra_c`; the flag names `ra`.

### `CONCENTRIC_SPHERES_CONDUCTIVITY_RATIO`

- **In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

- **Call:** `=HTCONV.CONCENTRIC_SPHERES_CONDUCTIVITY_RATIO(ra, pr, diameter_ratio)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | number | none | gap Rayleigh number | finite and >= 0; effective Ra_s: 1e2 to 1e4 |
  | `pr` | number | none | Prandtl number | finite and > 0 |
  | `diameter_ratio` | number | none | outer/inner diameter ratio | finite and > 1 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.CONCENTRIC_SPHERES_CONDUCTIVITY_RATIO(1000,0.7,2)
  ```

  Result in the cell:

  ```text
  0.958165593970
  ```

- **Method:** Uses the Raithby-Hollands sphere formula with an effective Rayleigh number. With `r = diameter_ratio`, `x = (r - 1) / 2`, and `s = 1 + r^(-7/5)`, `Ra_s = x * ra / (r^4 * s^5)`. The validity range is 100 to 10^4 for `Ra_s`; the flag names `ra`.

### `CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT`

- **In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

- **Call:** `=HTCONV.CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT(re, pr)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | Reynolds number on the diameter | finite and > 0; re*pr >= 0.2 |
  | `pr` | number | none | Prandtl number | finite and > 0; re*pr >= 0.2 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT(10000,0.7)
  ```

  Result in the cell:

  ```text
  53.3277886702
  ```

- **Method:** Uses the Churchill and Bernstein formula, which fits all flow speeds with one curve.

### `ZUKAUSKAS_CYLINDER_NUSSELT`

- **In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

- **Call:** `=HTCONV.ZUKAUSKAS_CYLINDER_NUSSELT(re, pr, pr_wall)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | Reynolds number on the diameter | finite and > 0; range 1 to 1e6 |
  | `pr` | number | none | Prandtl number | finite and > 0; range 0.7 to 500 |
  | `pr_wall` | number | none | Prandtl number at the wall temperature | finite and > 0 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The mean Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `re`, `pr` or `pr_wall` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.ZUKAUSKAS_CYLINDER_NUSSELT(10000,0.7,0.72)
  ```

  Result in the cell:

  ```text
  56.8330559115
  ```

- **Method:** Multiplies a constant, a power of the Reynolds number and a power of the Prandtl number, taken from a table for the flow range, and a factor for `pr` over `pr_wall`.

### `WHITAKER_SPHERE_NUSSELT`

- **In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

- **Call:** `=HTCONV.WHITAKER_SPHERE_NUSSELT(re, pr, viscosity_ratio)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | diameter Reynolds number | finite > 0; 3.5 to 7.6e4 |
  | `pr` | number | none | Prandtl number | finite > 0; 0.71 to 380 |
  | `viscosity_ratio` | number | none | free-stream/wall viscosity ratio | finite > 0; 1 to 3.2 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The mean Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.WHITAKER_SPHERE_NUSSELT(10000,0.7,1.2)
  ```

  Result in the cell:

  ```text
  63.5717348301
  ```

- **Method:** Uses the Whitaker formula: 2 plus a sum of two powers of the Reynolds number, times a power of the Prandtl number and a power of the viscosity ratio.

### `FAND_CYLINDER_NUSSELT`

- **In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

- **Call:** `=HTCONV.FAND_CYLINDER_NUSSELT(re, pr)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | diameter Reynolds number | finite > 0; 0.1 to 1e5 |
  | `pr` | number | none | Prandtl number | finite > 0 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number (no unit). It is the mean around the cylinder. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.FAND_CYLINDER_NUSSELT(10000,0.7)
  ```

  Result in the cell:

  ```text
  59.0235034817
  ```

- **Method:** Uses the Fand cylinder formula.

### `PERKINS_LEPPERT_CYLINDER_NUSSELT`

- **In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

- **Call:** `=HTCONV.PERKINS_LEPPERT_CYLINDER_NUSSELT(re, pr, viscosity_ratio)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | diameter Reynolds number | finite > 0; 2e3 to 1.2e5 |
  | `pr` | number | none | Prandtl number | finite > 0; 1 to 7 |
  | `viscosity_ratio` | number | none | free-stream/wall viscosity ratio | finite > 0 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number (no unit). It is the mean around the cylinder. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.PERKINS_LEPPERT_CYLINDER_NUSSELT(20000,3,1.1)
  ```

  Result in the cell:

  ```text
  202.805500519
  ```

- **Method:** Uses the Perkins-Leppert formula with the free-stream to wall viscosity ratio.

### `SANITJAI_GOLDSTEIN_CYLINDER_NUSSELT`

- **In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

- **Call:** `=HTCONV.SANITJAI_GOLDSTEIN_CYLINDER_NUSSELT(re, pr)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | diameter Reynolds number | finite > 0; 2e3 to 9e4 |
  | `pr` | number | none | Prandtl number | finite > 0; 0.7 to 176 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number (no unit). It is the mean around the cylinder. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.SANITJAI_GOLDSTEIN_CYLINDER_NUSSELT(20000,0.7)
  ```

  Result in the cell:

  ```text
  94.5484267763
  ```

- **Method:** Uses the Sanitjai-Goldstein formula with a stable exponential term.

### `HOLLANDS_HORIZONTAL_ENCLOSURE_NUSSELT`

- **In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

- **Call:** `=HTCONV.HOLLANDS_HORIZONTAL_ENCLOSURE_NUSSELT(ra)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | number | none | gap Rayleigh number | finite >= 0; <= 1e5 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.HOLLANDS_HORIZONTAL_ENCLOSURE_NUSSELT(10000)
  ```

  Result in the cell:

  ```text
  2.39109301320
  ```

- **Method:** Uses the Hollands formula, a sum of terms in the Rayleigh number.

### `GLOBE_DROPKIN_HORIZONTAL_ENCLOSURE_NUSSELT`

- **In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

- **Call:** `=HTCONV.GLOBE_DROPKIN_HORIZONTAL_ENCLOSURE_NUSSELT(ra, pr)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | number | none | gap Rayleigh number | finite >= 0; 3e5 to 7e9 |
  | `pr` | number | none | Prandtl number | finite > 0 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0, or when `ra` is 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.GLOBE_DROPKIN_HORIZONTAL_ENCLOSURE_NUSSELT(1000000,0.7)
  ```

  Result in the cell:

  ```text
  6.72026417657
  ```

- **Method:** Multiplies 0.069, the cube root of the Rayleigh number and the Prandtl number to the power 0.074.

### `CATTON_VERTICAL_ENCLOSURE_NUSSELT`

- **In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

- **Call:** `=HTCONV.CATTON_VERTICAL_ENCLOSURE_NUSSELT(ra, pr, h_over_l)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | number | none | gap Rayleigh number | finite >= 0; <= 1e10; g = pr*ra/(0.2+pr) >= 1e3 |
  | `pr` | number | none | Prandtl number | finite > 0; 1e-3 to 1e5 |
  | `h_over_l` | number | none | height/gap ratio | finite > 0; 1 to 10 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.CATTON_VERTICAL_ENCLOSURE_NUSSELT(100000,0.7,5)
  ```

  Result in the cell:

  ```text
  3.44444875822
  ```

- **Method:** Uses the Catton formula, which joins a low-flow and a high-flow form.

### `MACGREGOR_EMERY_VERTICAL_ENCLOSURE_NUSSELT`

- **In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

- **Call:** `=HTCONV.MACGREGOR_EMERY_VERTICAL_ENCLOSURE_NUSSELT(ra, pr, h_over_l)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | number | none | gap Rayleigh number | finite >= 0; 1e4 to 1e7 |
  | `pr` | number | none | Prandtl number | finite > 0; 1 to 2e4 |
  | `h_over_l` | number | none | height/gap ratio | finite > 0; 10 to 40 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.MACGREGOR_EMERY_VERTICAL_ENCLOSURE_NUSSELT(100000,5,20)
  ```

  Result in the cell:

  ```text
  3.09975901515
  ```

- **Method:** Multiplies a constant, a power of the Rayleigh number, a power of the Prandtl number and a power of the height over gap.

### `FLAT_PLATE_LAMINAR_LOCAL_NUSSELT`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

- **Call:** `=HTCONV.FLAT_PLATE_LAMINAR_LOCAL_NUSSELT(re, pr)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | Reynolds number on distance from leading edge | finite > 0; <= 5e5 |
  | `pr` | number | none | film-temperature Prandtl number | finite > 0; >= 0.6 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The local Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.FLAT_PLATE_LAMINAR_LOCAL_NUSSELT(100000,0.7)
  ```

  Result in the cell:

  ```text
  93.2189264376
  ```

- **Method:** Multiplies 0.332, the square root of the Reynolds number and the cube root of the Prandtl number.

### `FLAT_PLATE_LAMINAR_AVERAGE_NUSSELT`

- **In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

- **Call:** `=HTCONV.FLAT_PLATE_LAMINAR_AVERAGE_NUSSELT(re, pr)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | Reynolds number on plate length | finite > 0; <= 5e5 |
  | `pr` | number | none | film-temperature Prandtl number | finite > 0; >= 0.6 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The mean Nusselt number of the plate. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.FLAT_PLATE_LAMINAR_AVERAGE_NUSSELT(100000,0.7)
  ```

  Result in the cell:

  ```text
  186.437852875
  ```

- **Method:** Multiplies 0.664, the square root of the Reynolds number and the cube root of the Prandtl number.

### `FLAT_PLATE_TURBULENT_LOCAL_NUSSELT`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

- **Call:** `=HTCONV.FLAT_PLATE_TURBULENT_LOCAL_NUSSELT(re, pr)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | Reynolds number on distance from leading edge | finite > 0; 5e5 to 1e8 |
  | `pr` | number | none | film-temperature Prandtl number | finite > 0; 0.6 to 60 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The local Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.FLAT_PLATE_TURBULENT_LOCAL_NUSSELT(1000000,0.7)
  ```

  Result in the cell:

  ```text
  1658.27947123
  ```

- **Method:** Multiplies 0.0296, the Reynolds number to the power 0.8 and the cube root of the Prandtl number.

### `FLAT_PLATE_MIXED_AVERAGE_NUSSELT`

- **In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

- **Call:** `=HTCONV.FLAT_PLATE_MIXED_AVERAGE_NUSSELT(re, pr, re_c)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | Reynolds number on plate length | finite > 0; re_c to 1e8 |
  | `pr` | number | none | film-temperature Prandtl number | finite > 0; 0.6 to 60 |
  | `re_c` | number | none | transition Reynolds number | finite > 0; 1e5 to 3e6 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The mean Nusselt number of the plate. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `re`, `pr` or `re_c` is not finite or is not greater than 0, or when the computed mean Nusselt number is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.FLAT_PLATE_MIXED_AVERAGE_NUSSELT(1000000,0.7,500000)
  ```

  Result in the cell:

  ```text
  1299.19773869
  ```

- **Method:** Joins the smooth part and the rough part of the plate with one formula for the mean.

### `CHURCHILL_OZOE_FLAT_PLATE_LOCAL_NUSSELT`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

- **Call:** `=HTCONV.CHURCHILL_OZOE_FLAT_PLATE_LOCAL_NUSSELT(re, pr)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | Reynolds number on distance from leading edge | finite > 0; <= 5e5; re*pr >= 100 |
  | `pr` | number | none | film-temperature Prandtl number | finite > 0; re*pr >= 100 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.CHURCHILL_OZOE_FLAT_PLATE_LOCAL_NUSSELT(100000,0.7)
  ```

  Result in the cell:

  ```text
  91.5430039130
  ```

- **Method:** Uses the Churchill and Ozoe formula, which fits all Prandtl numbers with one curve.

### `FLAT_PLATE_LAMINAR_HEAT_FLUX_LOCAL_NUSSELT`

- **In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

- **Call:** `=HTCONV.FLAT_PLATE_LAMINAR_HEAT_FLUX_LOCAL_NUSSELT(re, pr)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | Reynolds number on distance from leading edge | finite > 0; < 5e5 |
  | `pr` | number | none | film-temperature Prandtl number | finite > 0; >= 0.6 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number (no unit). It describes the spot, not the mean over the plate. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.FLAT_PLATE_LAMINAR_HEAT_FLUX_LOCAL_NUSSELT(100000,0.7)
  ```

  Result in the cell:

  ```text
  127.193294206
  ```

- **Method:** Multiplies 0.453 by the square root of Re and the cube root of Pr.

### `FLAT_PLATE_TURBULENT_HEAT_FLUX_LOCAL_NUSSELT`

- **In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

- **Call:** `=HTCONV.FLAT_PLATE_TURBULENT_HEAT_FLUX_LOCAL_NUSSELT(re, pr)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | Reynolds number on distance from leading edge | finite > 0; 5e5 to 1e8 |
  | `pr` | number | none | film-temperature Prandtl number | finite > 0; 0.6 to 60 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number (no unit). It describes the spot, not the mean over the plate. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.FLAT_PLATE_TURBULENT_HEAT_FLUX_LOCAL_NUSSELT(1000000,0.7)
  ```

  Result in the cell:

  ```text
  1725.50701737
  ```

- **Method:** Multiplies 0.0308 by Re to the power 0.8 and the cube root of Pr.

### `CHURCHILL_OZOE_HEAT_FLUX_LOCAL_NUSSELT`

- **In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

- **Call:** `=HTCONV.CHURCHILL_OZOE_HEAT_FLUX_LOCAL_NUSSELT(re, pr)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | Reynolds number on distance from leading edge | finite > 0; <= 5e5; re*pr >= 100 |
  | `pr` | number | none | film-temperature Prandtl number | finite > 0; re*pr >= 100 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number (no unit). It describes the spot, not the mean over the plate. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.CHURCHILL_OZOE_HEAT_FLUX_LOCAL_NUSSELT(100000,0.7)
  ```

  Result in the cell:

  ```text
  127.412613073
  ```

- **Method:** Uses the Churchill-Ozoe formula for a fixed heat flux.

### `UNHEATED_START_LAMINAR_FACTOR`

- **In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

- **Call:** `=HTCONV.UNHEATED_START_LAMINAR_FACTOR(xi_over_x)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xi_over_x` | number | none | unheated length/distance from leading edge | finite >= 0 and < 1 |

- **Result:** one number. Unit: none (dimensionless). Meaning: A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.UNHEATED_START_LAMINAR_FACTOR(0.5)
  ```

  Result in the cell:

  ```text
  1.35115971716
  ```

- **Method:** Uses the laminar unheated-start power correction.

### `UNHEATED_START_TURBULENT_FACTOR`

- **In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

- **Call:** `=HTCONV.UNHEATED_START_TURBULENT_FACTOR(xi_over_x)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xi_over_x` | number | none | unheated length/distance from leading edge | finite >= 0 and < 1 |

- **Result:** one number. Unit: none (dimensionless). Meaning: A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.UNHEATED_START_TURBULENT_FACTOR(0.5)
  ```

  Result in the cell:

  ```text
  1.08903485429
  ```

- **Method:** Uses the turbulent unheated-start power correction.

### `HORIZONTAL_PLATE_UPPER_HOT_NUSSELT`

- **In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

- **Call:** `=HTCONV.HORIZONTAL_PLATE_UPPER_HOT_NUSSELT(ra)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | number | none | Rayleigh number on area/perimeter | finite >= 0; 1e4 to 1e11 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The mean Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.HORIZONTAL_PLATE_UPPER_HOT_NUSSELT(1000000)
  ```

  Result in the cell:

  ```text
  17.0762993649
  ```

- **Method:** Uses power laws of the Rayleigh number, one for the smooth range and one for the rough range.

### `HORIZONTAL_PLATE_LOWER_HOT_NUSSELT`

- **In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

- **Call:** `=HTCONV.HORIZONTAL_PLATE_LOWER_HOT_NUSSELT(ra)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | number | none | Rayleigh number on area/perimeter | finite >= 0; 1e5 to 1e10 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The mean Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.HORIZONTAL_PLATE_LOWER_HOT_NUSSELT(1000000)
  ```

  Result in the cell:

  ```text
  8.53814968245
  ```

- **Method:** Multiplies 0.27 and the fourth root of the Rayleigh number.

### `SIEDER_TATE_TURBULENT_NUSSELT`

- **In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

- **Call:** `=HTCONV.SIEDER_TATE_TURBULENT_NUSSELT(re, pr, viscosity_ratio)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | inner-diameter Reynolds number | finite > 0; >= 1e4 |
  | `pr` | number | none | bulk Prandtl number | finite > 0; 0.7 to 16700 |
  | `viscosity_ratio` | number | none | bulk/wall viscosity ratio | finite > 0 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.SIEDER_TATE_TURBULENT_NUSSELT(20000,7,1.1)
  ```

  Result in the cell:

  ```text
  144.438205224
  ```

- **Method:** Multiplies 0.027, the Reynolds number to the power 0.8, the Prandtl number to the power one third and the viscosity ratio to the power 0.14.

### `COLBURN_NUSSELT`

- **In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

- **Call:** `=HTCONV.COLBURN_NUSSELT(re, pr)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | inner-diameter Reynolds number | finite > 0; >= 1e4 |
  | `pr` | number | none | bulk Prandtl number | finite > 0; 0.7 to 160 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.COLBURN_NUSSELT(20000,0.7)
  ```

  Result in the cell:

  ```text
  56.3531044358
  ```

- **Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power one third.

### `PETUKHOV_NUSSELT`

- **In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

- **Call:** `=HTCONV.PETUKHOV_NUSSELT(re, pr, fd)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | inner-diameter Reynolds number | finite > 0; 1e4 to 5e6 |
  | `pr` | number | none | bulk Prandtl number | finite > 0; 0.5 to 2000 |
  | `fd` | number | none | Darcy friction factor | finite > 0 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `re`, `pr` or `fd` is not finite or is not greater than 0, or the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.PETUKHOV_NUSSELT(20000,7,0.026)
  ```

  Result in the cell:

  ```text
  151.901220547
  ```

- **Method:** Uses the Petukhov formula, which is built from the friction factor, the Reynolds number and the Prandtl number.

### `SEBAN_SHIMAZAKI_NUSSELT`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `=HTCONV.SEBAN_SHIMAZAKI_NUSSELT(pe)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pe` | number | none | bulk Peclet number | finite >= 0; 100 to 1e4 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number (no unit). Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.SEBAN_SHIMAZAKI_NUSSELT(1000)
  ```

  Result in the cell:

  ```text
  11.2797160788
  ```

- **Method:** Uses the Seban-Shimazaki formula, 5 plus 0.025 times Pe to the power 0.8.

### `SKUPINSKI_NUSSELT`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `=HTCONV.SKUPINSKI_NUSSELT(pe)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pe` | number | none | bulk Peclet number | finite >= 0; 100 to 1e4 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number (no unit). Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.SKUPINSKI_NUSSELT(1000)
  ```

  Result in the cell:

  ```text
  10.4197898420
  ```

- **Method:** Uses the Skupinski formula, 4.82 plus 0.0185 times Pe to the power 0.827.

### `LYON_NUSSELT`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `=HTCONV.LYON_NUSSELT(pe)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pe` | number | none | bulk Peclet number | finite >= 0; 100 to 1e4 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number (no unit). Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.LYON_NUSSELT(1000)
  ```

  Result in the cell:

  ```text
  13.2797160788
  ```

- **Method:** Uses the Lyon formula, 7 plus 0.025 times Pe to the power 0.8.

### `HAUSEN_NUSSELT`

- **In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

- **Call:** `=HTCONV.HAUSEN_NUSSELT(re, pr, d_over_l)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | diameter Reynolds number | finite > 0; <= 2300 |
  | `pr` | number | none | Prandtl number | finite > 0 |
  | `d_over_l` | number | none | inner diameter/length | finite >= 0 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The mean Nusselt number over the tube length. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `re` or `pr` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.HAUSEN_NUSSELT(1000,7,0.01)
  ```

  Result in the cell:

  ```text
  6.44432823199
  ```

- **Method:** Adds an entry-length term to the long-tube value 3.66, as in the Hausen formula.

### `SIEDER_TATE_LAMINAR_NUSSELT`

- **In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

- **Call:** `=HTCONV.SIEDER_TATE_LAMINAR_NUSSELT(re, pr, d_over_l, viscosity_ratio)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | diameter Reynolds number | finite > 0; <= 2300 |
  | `pr` | number | none | Prandtl number | finite > 0; 0.48 to 16700 |
  | `d_over_l` | number | none | D/L | finite >= 0; cbrt(Gz)*viscosity_ratio^0.14 >= 2 |
  | `viscosity_ratio` | number | none | bulk/wall viscosity | finite > 0; 0.0044 to 9.75 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0, or when `d_over_l` is 0 (the formula gives no positive value). It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.SIEDER_TATE_LAMINAR_NUSSELT(1000,7,0.02,1.1)
  ```

  Result in the cell:

  ```text
  9.78777397994
  ```

- **Method:** Multiplies 1.86, the cube root of the product of Reynolds number, Prandtl number and `d_over_l`, and the viscosity ratio to the power 0.14.

### `VDI_LAMINAR_MEAN_NUSSELT_T`

- **In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

- **Call:** `=HTCONV.VDI_LAMINAR_MEAN_NUSSELT_T(re, pr, d_over_l)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | diameter Reynolds number | finite > 0; <= 2300 |
  | `pr` | number | none | Prandtl number | finite > 0; 0.1 to 1000 |
  | `d_over_l` | number | none | inner diameter/length | finite >= 0 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.VDI_LAMINAR_MEAN_NUSSELT_T(1000,7,0.01)
  ```

  Result in the cell:

  ```text
  6.89059259906
  ```

- **Method:** Uses the VDI entry formula for a wall at a fixed temperature.

### `SHAH_ENTRY_MEAN_NUSSELT_T`

- **In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

- **Call:** `=HTCONV.SHAH_ENTRY_MEAN_NUSSELT_T(re, pr, d_over_l)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | diameter Reynolds number | finite > 0; <= 2300 |
  | `pr` | number | none | Prandtl number | finite > 0 |
  | `d_over_l` | number | none | inner diameter/length | finite >= 0 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.SHAH_ENTRY_MEAN_NUSSELT_T(1000,7,0.01)
  ```

  Result in the cell:

  ```text
  6.45587575919
  ```

- **Method:** Uses the three Shah entry formulas, selected by the inverse of the Graetz number.

### `SHAH_LONDON_RECTANGULAR_NUSSELT_T`

- **In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

- **Call:** `=HTCONV.SHAH_LONDON_RECTANGULAR_NUSSELT_T(aspect)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aspect` | number | none | short/long side ratio | finite 0 to 1 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number (no unit). It uses the hydraulic diameter and has no range flag. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.SHAH_LONDON_RECTANGULAR_NUSSELT_T(0.5)
  ```

  Result in the cell:

  ```text
  3.38873687500
  ```

- **Method:** Uses the Shah-London polynomial for this wall condition.

### `SHAH_LONDON_RECTANGULAR_NUSSELT_H1`

- **In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

- **Call:** `=HTCONV.SHAH_LONDON_RECTANGULAR_NUSSELT_H1(aspect)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aspect` | number | none | short/long side ratio | finite 0 to 1 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number (no unit). It uses the hydraulic diameter and has no range flag. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.SHAH_LONDON_RECTANGULAR_NUSSELT_H1(0.5)
  ```

  Result in the cell:

  ```text
  4.12581220312
  ```

- **Method:** Uses the Shah-London polynomial for this wall condition.

### `RECTANGULAR_HYDRAULIC_DIAMETER`

- **In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

- **Call:** `=HTCONV.RECTANGULAR_HYDRAULIC_DIAMETER(width, height)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | number | length (same unit for all lengths) | Length in the same unit as height | finite > 0 |
  | `height` | number | length (same unit for all lengths) | Length in the same unit as width | finite > 0 |

- **Result:** one number. Unit: same length unit as the inputs. Meaning: The hydraulic diameter in the same unit as the inputs, without an Estimate wrapper. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.RECTANGULAR_HYDRAULIC_DIAMETER(0.3,0.1)
  ```

  Result in the cell:

  ```text
  0.150000000000
  ```

- **Method:** Divides twice the width times the height by their sum.

### `DITTUS_BOELTER_NUSSELT`

- **In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

- **Call:** `=HTCONV.DITTUS_BOELTER_NUSSELT(re, pr, heat_flow)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | diameter Reynolds number | finite > 0; >= 1e4; L/D >= 10 |
  | `pr` | number | none | bulk Prandtl number | finite > 0; 0.6 to 160 |
  | `heat_flow` | whole number | none | enum: 0 TO_FLUID, 1 FROM_FLUID | whole and finite |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number, based on the inner diameter. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `re` or `pr` is not finite or is not greater than 0, or when the result is not a finite positive number. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments, or a whole-number input is not whole. Correct the call.

- **Example:**

  ```excel
  =HTCONV.DITTUS_BOELTER_NUSSELT(100000,0.7,0)
  ```

  Result in the cell:

  ```text
  199.419237808
  ```

- **Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power 0.4 (heating) or 0.3 (cooling).

### `GNIELINSKI_NUSSELT`

- **In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

- **Call:** `=HTCONV.GNIELINSKI_NUSSELT(re, pr, fd)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | diameter Reynolds number | finite > 0; 3000 to 5e6 |
  | `pr` | number | none | Prandtl number | finite > 0; 0.5 to 2000 |
  | `fd` | number | none | Darcy friction factor | finite > 0 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `re`, `pr` or `fd` is not finite or is not greater than 0, when `re` is 1 000 or less, or when the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.GNIELINSKI_NUSSELT(20000,7,0.026)
  ```

  Result in the cell:

  ```text
  147.759206255
  ```

- **Method:** Uses the Gnielinski formula, which is built from the friction factor, the Reynolds number minus 1 000, and the Prandtl number.

### `PETUKHOV_FRICTION_FACTOR`

- **In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

- **Call:** `=HTCONV.PETUKHOV_FRICTION_FACTOR(re)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | diameter Reynolds number | finite > 0; 3000 to 5e6 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Darcy friction factor (dimensionless). Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `re` is not finite or is not greater than 0, or when 0.790 times the natural logarithm of `re`, minus 1.64, is not greater than zero. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.PETUKHOV_FRICTION_FACTOR(20000)
  ```

  Result in the cell:

  ```text
  0.0261514291459
  ```

- **Method:** Uses the Petukhov formula, one over the square of (0.790 times the natural logarithm of `re`, minus 1.64).

### `HAALAND_FRICTION_FACTOR`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `=HTCONV.HAALAND_FRICTION_FACTOR(re, rel_roughness)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | Reynolds number | finite > 0; 4000 to 1e8 |
  | `rel_roughness` | number | none | roughness/diameter | finite >= 0; 0 to 0.05 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Darcy friction factor (no unit). Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.HAALAND_FRICTION_FACTOR(100000,0.001)
  ```

  Result in the cell:

  ```text
  0.0219662140141
  ```

- **Method:** Uses the explicit Haaland formula.

### `SWAMEE_JAIN_FRICTION_FACTOR`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `=HTCONV.SWAMEE_JAIN_FRICTION_FACTOR(re, rel_roughness)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | Reynolds number | finite > 0; 5000 to 1e8 |
  | `rel_roughness` | number | none | roughness/diameter | finite >= 0; 1e-6 to 0.05 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Darcy friction factor (no unit). Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.SWAMEE_JAIN_FRICTION_FACTOR(100000,0.001)
  ```

  Result in the cell:

  ```text
  0.0223424121640
  ```

- **Method:** Uses the explicit Swamee-Jain formula.

### `COLEBROOK_FRICTION_FACTOR`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `=HTCONV.COLEBROOK_FRICTION_FACTOR(re, rel_roughness)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | Reynolds number | finite > 0; 4000 to 1e8 |
  | `rel_roughness` | number | none | roughness/diameter | finite >= 0; 0 to 0.05 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Darcy friction factor (no unit). Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the solver does not converge within 50 steps. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.COLEBROOK_FRICTION_FACTOR(100000,0.001)
  ```

  Result in the cell:

  ```text
  0.0221745359445
  ```

- **Method:** Solves the Colebrook equation by Newton steps, starting from the Haaland estimate.

### `CHURCHILL_CHU_VERTICAL_PLATE_NUSSELT`

- **In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

- **Call:** `=HTCONV.CHURCHILL_CHU_VERTICAL_PLATE_NUSSELT(ra, pr)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | number | none | Rayleigh number | finite >= 0; <= 1e12 |
  | `pr` | number | none | film Prandtl number | finite > 0 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The mean Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.CHURCHILL_CHU_VERTICAL_PLATE_NUSSELT(1000000000,0.7)
  ```

  Result in the cell:

  ```text
  122.615057663
  ```

- **Method:** Uses the Churchill and Chu formula, one curve for the whole range of Rayleigh numbers.

### `CHURCHILL_CHU_VERTICAL_PLATE_LAMINAR_NUSSELT`

- **In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

- **Call:** `=HTCONV.CHURCHILL_CHU_VERTICAL_PLATE_LAMINAR_NUSSELT(ra, pr)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | number | none | Rayleigh number | finite >= 0; <= 1e9 |
  | `pr` | number | none | film Prandtl number | finite > 0 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The mean Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.CHURCHILL_CHU_VERTICAL_PLATE_LAMINAR_NUSSELT(10000000,0.7)
  ```

  Result in the cell:

  ```text
  29.5520574244
  ```

- **Method:** Uses the laminar form of the Churchill and Chu formula.

### `CHURCHILL_CHU_HORIZONTAL_CYLINDER_NUSSELT`

- **In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

- **Call:** `=HTCONV.CHURCHILL_CHU_HORIZONTAL_CYLINDER_NUSSELT(ra, pr)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | number | none | Rayleigh number | finite >= 0; <= 1e12 |
  | `pr` | number | none | film Prandtl number | finite > 0 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The mean Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.CHURCHILL_CHU_HORIZONTAL_CYLINDER_NUSSELT(10000000,0.7)
  ```

  Result in the cell:

  ```text
  28.2013814161
  ```

- **Method:** Uses the Churchill and Chu formula for a horizontal cylinder.

### `CHURCHILL_SPHERE_NATURAL_NUSSELT`

- **In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

- **Call:** `=HTCONV.CHURCHILL_SPHERE_NATURAL_NUSSELT(ra, pr)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | number | none | Rayleigh number | finite >= 0; <= 1e11 |
  | `pr` | number | none | film Prandtl number | finite > 0. Range >= 0.7 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The mean Nusselt number. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.CHURCHILL_SPHERE_NATURAL_NUSSELT(10000000,0.7)
  ```

  Result in the cell:

  ```text
  27.5177891016
  ```

- **Method:** Uses the Churchill formula for a sphere: 2 plus a term in the Rayleigh number and the Prandtl number.

### `MIXED_CONVECTION_NUSSELT`

- **In plain words:** Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.

- **Call:** `=HTCONV.MIXED_CONVECTION_NUSSELT(nu_forced, nu_natural, exponent, assisting)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu_forced` | number | none | forced Nusselt number | finite >= 0 |
  | `nu_natural` | number | none | natural Nusselt number | finite >= 0; same length scale |
  | `exponent` | number | none | mixing exponent | finite > 0; 3 to 4 |
  | `assisting` | whole number | none | flag: 0 opposing, 1 assisting | whole and finite |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number (no unit). If `nu_forced` is zero, it returns the natural value for either direction. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: A number is not finite, either Nusselt number is negative, or the exponent is not greater than zero. With positive forced flow and opposing flow, it fails when the natural term is at least the forced term. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments, or a whole-number input is not whole. Correct the call.

- **Example:**

  ```excel
  =HTCONV.MIXED_CONVECTION_NUSSELT(50,20,3,1)
  ```

  Result in the cell:

  ```text
  51.0446872200
  ```

- **Method:** Combines the Nusselt numbers with a power sum for assisting flow or a power difference for opposing flow.

### `RICHARDSON_NUMBER`

- **In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

- **Call:** `=HTCONV.RICHARDSON_NUMBER(gr, re)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gr` | number | none | Grashof number | finite >= 0; Ri = Gr/Re^2: 0.1 to 10 |
  | `re` | number | none | Reynolds number | finite > 0; same length scale as Gr |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Richardson number (no unit). The validity range for the result is 0.1 to 10. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: An input is not finite, `gr` is negative, or `re` is not greater than zero. A zero `gr` gives NoValue. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.RICHARDSON_NUMBER(1000000,1000)
  ```

  Result in the cell:

  ```text
  1.00000000000
  ```

- **Method:** Divides the Grashof number by the square of the Reynolds number.

### `POPIEL_CHURCHILL_VERTICAL_CYLINDER_NUSSELT`

- **In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

- **Call:** `=HTCONV.POPIEL_CHURCHILL_VERTICAL_CYLINDER_NUSSELT(ra, pr, l_over_d)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | number | none | height Rayleigh number | finite > 0; <= 1e12 |
  | `pr` | number | none | film Prandtl number | finite > 0; 0.01 to 100 |
  | `l_over_d` | number | none | height/diameter ratio | finite > 0 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number (no unit). It uses cylinder height as its length. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.POPIEL_CHURCHILL_VERTICAL_CYLINDER_NUSSELT(100000000,0.7,10)
  ```

  Result in the cell:

  ```text
  70.7896089242
  ```

- **Method:** Multiplies the Churchill-Chu vertical plate value by the Popiel-Churchill curvature correction.

### `KUEHN_GOLDSTEIN_HORIZONTAL_CYLINDER_NUSSELT`

- **In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

- **Call:** `=HTCONV.KUEHN_GOLDSTEIN_HORIZONTAL_CYLINDER_NUSSELT(ra, pr)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | number | none | diameter Rayleigh number | finite > 0 |
  | `pr` | number | none | film Prandtl number | finite > 0 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The Nusselt number (no unit). It uses diameter as its length and has no range flag. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.KUEHN_GOLDSTEIN_HORIZONTAL_CYLINDER_NUSSELT(1000000,0.7)
  ```

  Result in the cell:

  ```text
  13.6106534367
  ```

- **Method:** Uses the Kuehn-Goldstein formula with a scaled power sum to avoid overflow.

### `ZUKAUSKAS_TUBE_BANK_NUSSELT`

- **In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

- **Call:** `=HTCONV.ZUKAUSKAS_TUBE_BANK_NUSSELT(layout, re, pr, pr_wall, st_over_sl)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layout` | whole number | none | enum: 0 ALIGNED, 1 STAGGERED | whole and finite |
  | `re` | number | none | diameter Reynolds number at maximum velocity | finite > 0; 10 to 2e6 |
  | `pr` | number | none | bulk Prandtl number | finite > 0; 0.7 to 500 |
  | `pr_wall` | number | none | wall Prandtl number | finite > 0 |
  | `st_over_sl` | number | none | transverse/longitudinal pitch | finite > 0; aligned >= 0.7 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The mean Nusselt number for a bank of 20 rows or more. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `re`, `pr`, `pr_wall` or `st_over_sl` is not finite or is not greater than 0, or when the result is not a finite positive number. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments, or a whole-number input is not whole. Correct the call.

- **Example:**

  ```excel
  =HTCONV.ZUKAUSKAS_TUBE_BANK_NUSSELT(0,10000,0.7,0.72,1.5)
  ```

  Result in the cell:

  ```text
  78.0801150273
  ```

- **Method:** Multiplies a constant and a power of the Reynolds number, taken from a table for the layout, by a power of the Prandtl number and a factor for `pr` over `pr_wall`.

### `ZUKAUSKAS_ROW_CORRECTION`

- **In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

- **Call:** `=HTCONV.ZUKAUSKAS_ROW_CORRECTION(layout, rows)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layout` | whole number | none | enum: 0 ALIGNED, 1 STAGGERED | whole and finite |
  | `rows` | whole number | none | row count | finite integer 1 to 4294967295; factor 1 at >= 20 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The factor (dimensionless, 1 or less). It has no range flag. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `rows` is 0. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments, or a whole-number input is not whole. Correct the call.

- **Example:**

  ```excel
  =HTCONV.ZUKAUSKAS_ROW_CORRECTION(0,5)
  ```

  Result in the cell:

  ```text
  0.920000000000
  ```

- **Method:** Reads the factor from a table of row counts and interpolates in a straight line between the table points.

### `TUBE_BANK_MAX_VELOCITY_RATIO`

- **In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

- **Call:** `=HTCONV.TUBE_BANK_MAX_VELOCITY_RATIO(layout, st_over_d, longitudinal_pitch)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layout` | whole number | none | enum: 0 ALIGNED, 1 STAGGERED | whole and finite |
  | `st_over_d` | number | none | transverse pitch/diameter | finite > 1 |
  | `longitudinal_pitch` | number | none | longitudinal pitch/diameter | finite > 0; staggered diagonal/D > 1 |

- **Result:** one number. Unit: none (dimensionless). Meaning: The ratio of the largest speed to the approach speed (dimensionless). It has no range flag. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: `st_over_d` is not finite or is 1 or less, when `sl_over_d` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. It also fails if the computed result is not finite and greater than zero. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments, or a whole-number input is not whole. Correct the call.

- **Example:**

  ```excel
  =HTCONV.TUBE_BANK_MAX_VELOCITY_RATIO(0,2,2)
  ```

  Result in the cell:

  ```text
  2.00000000000
  ```

- **Method:** Divides the pitch across the flow by the free gap, and for a staggered bank uses the smaller diagonal gap if it is the narrowest one.

### `STRAIGHT_FIN_EFFICIENCY_ADIABATIC_TIP`

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Call:** `=HTCONV.STRAIGHT_FIN_EFFICIENCY_ADIABATIC_TIP(1)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

  ```excel
  =HTCONV.STRAIGHT_FIN_EFFICIENCY_ADIABATIC_TIP(1)
  ```

  Result in the cell:

  ```text
  0.761594155956
  ```

### `STRAIGHT_FIN_EFFICIENCY_CONVECTIVE_TIP`

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Call:** `=HTCONV.STRAIGHT_FIN_EFFICIENCY_CONVECTIVE_TIP(1, 0.125)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

  ```excel
  =HTCONV.STRAIGHT_FIN_EFFICIENCY_CONVECTIVE_TIP(1, 0.125)
  ```

  Result in the cell:

  ```text
  0.719580186121
  ```

### `PIN_FIN_EFFICIENCY_ADIABATIC_TIP`

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Call:** `=HTCONV.PIN_FIN_EFFICIENCY_ADIABATIC_TIP(1)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

  ```excel
  =HTCONV.PIN_FIN_EFFICIENCY_ADIABATIC_TIP(1)
  ```

  Result in the cell:

  ```text
  0.761594155956
  ```

### `PIN_FIN_EFFICIENCY_CONVECTIVE_TIP`

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Call:** `=HTCONV.PIN_FIN_EFFICIENCY_CONVECTIVE_TIP(1, 0.125)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

  ```excel
  =HTCONV.PIN_FIN_EFFICIENCY_CONVECTIVE_TIP(1, 0.125)
  ```

  Result in the cell:

  ```text
  0.719580186121
  ```

### `CORRECTED_FIN_LENGTH`

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Call:** `=HTCONV.CORRECTED_FIN_LENGTH(0.02, 0.001)`

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m).

**Result:** Corrected length in the input length unit, including zero.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** Add tip area divided by perimeter to the physical length. For a thin plate the correction is thickness/2; for a pin it is diameter/4.

**Example:**

  ```excel
  =HTCONV.CORRECTED_FIN_LENGTH(0.02, 0.001)
  ```

  Result in the cell:

  ```text
  0.0210000000000
  ```

### `OVERALL_SURFACE_EFFICIENCY`

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Call:** `=HTCONV.OVERALL_SURFACE_EFFICIENCY(0.8, 0.75, 1)`

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient.

**Result:** Dimensionless surface efficiency in [0,1].

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** Add the heat rates of the exposed base and all fins: 1 - (fin_area/total_area)(1 - fin_efficiency).

**Example:**

  ```excel
  =HTCONV.OVERALL_SURFACE_EFFICIENCY(0.8, 0.75, 1)
  ```

  Result in the cell:

  ```text
  0.850000000000
  ```

### `ANNULAR_FIN_EFFICIENCY_ADIABATIC_TIP`

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Call:** `=HTCONV.ANNULAR_FIN_EFFICIENCY_ADIABATIC_TIP(1, 2)`

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The radial fin equation with modified Bessel functions.

**Example:**

  ```excel
  =HTCONV.ANNULAR_FIN_EFFICIENCY_ADIABATIC_TIP(1, 2)
  ```

  Result in the cell:

  ```text
  0.691539772136
  ```

### `ANNULAR_FIN_EFFICIENCY_CONVECTIVE_TIP`

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Call:** `=HTCONV.ANNULAR_FIN_EFFICIENCY_CONVECTIVE_TIP(1, 2, 0.125)`

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The radial fin equation with modified Bessel functions.

**Example:**

  ```excel
  =HTCONV.ANNULAR_FIN_EFFICIENCY_CONVECTIVE_TIP(1, 2, 0.125)
  ```

  Result in the cell:

  ```text
  0.637204776010
  ```

### `ROHSENOW_HEAT_FLUX`

- **In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

- **Call:** `=HTCONV.ROHSENOW_HEAT_FLUX(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, delta_t)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Meaning and limits |
  |---|---|---|
  | `rl` | number | Liquid density in kg/m3, finite and > 0, above the vapour density |
  | `rv` | number | Vapour density in kg/m3, finite and > 0 |
  | `ml` | number | Liquid viscosity in Pa s, finite and > 0 |
  | `kl` | number | Liquid conductivity in W/(m K), finite and > 0 |
  | `cpl` | number | Liquid heat capacity in J/(kg K), finite and > 0 |
  | `hfg` | number | Latent heat in J/kg, finite and > 0 |
  | `st` | number | Surface tension in N/m, finite and > 0 |
  | `g` | number | Gravity in m/s2, finite and > 0 |
  | `csf` | number | Surface-liquid constant Csf, finite and > 0 |
  | `n` | number | Prandtl exponent n, finite and > 0 (1.0 for water) |
  | `delta_t` | number | Excess temperature in K, finite and > 0 |

- **Result:** one number. Heat flux in W/m2. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: an input is not finite or not above its limit, or the density of the liquid is not above the density of the vapour. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.ROHSENOW_HEAT_FLUX(960,0.5,0.000244140625,0.625,4224,2257000,0.0625,9.81,0.013,1,10)
  ```

  Result in the cell:

  ```text
  142031.200358
  ```

- **Method:** Calls the same function of the wasm module as the JavaScript package, which calls the C library.

### `ROHSENOW_EXCESS_TEMPERATURE`

- **In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

- **Call:** `=HTCONV.ROHSENOW_EXCESS_TEMPERATURE(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heat_flux)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Meaning and limits |
  |---|---|---|
  | `rl` | number | Liquid density in kg/m3, finite and > 0, above the vapour density |
  | `rv` | number | Vapour density in kg/m3, finite and > 0 |
  | `ml` | number | Liquid viscosity in Pa s, finite and > 0 |
  | `kl` | number | Liquid conductivity in W/(m K), finite and > 0 |
  | `cpl` | number | Liquid heat capacity in J/(kg K), finite and > 0 |
  | `hfg` | number | Latent heat in J/kg, finite and > 0 |
  | `st` | number | Surface tension in N/m, finite and > 0 |
  | `g` | number | Gravity in m/s2, finite and > 0 |
  | `csf` | number | Surface-liquid constant Csf, finite and > 0 |
  | `n` | number | Prandtl exponent n, finite and > 0 (1.0 for water) |
  | `heat_flux` | number | Heat flux in W/m2, finite and > 0 |

- **Result:** one number. Excess temperature in K. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: an input is not finite or not above its limit, or the density of the liquid is not above the density of the vapour. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.ROHSENOW_EXCESS_TEMPERATURE(960,0.5,0.000244140625,0.625,4224,2257000,0.0625,9.81,0.013,1,500000)
  ```

  Result in the cell:

  ```text
  15.2123187095
  ```

- **Method:** Calls the same function of the wasm module as the JavaScript package, which calls the C library.

### `ZUBER_CRITICAL_HEAT_FLUX`

- **In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

- **Call:** `=HTCONV.ZUBER_CRITICAL_HEAT_FLUX(rl, rv, ml, kl, cpl, hfg, st, g, constant)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Meaning and limits |
  |---|---|---|
  | `rl` | number | Liquid density in kg/m3, finite and > 0, above the vapour density |
  | `rv` | number | Vapour density in kg/m3, finite and > 0 |
  | `ml` | number | Liquid viscosity in Pa s, finite and > 0 |
  | `kl` | number | Liquid conductivity in W/(m K), finite and > 0 |
  | `cpl` | number | Liquid heat capacity in J/(kg K), finite and > 0 |
  | `hfg` | number | Latent heat in J/kg, finite and > 0 |
  | `st` | number | Surface tension in N/m, finite and > 0 |
  | `g` | number | Gravity in m/s2, finite and > 0 |
  | `constant` | number | Zuber constant, finite and > 0 (0.1309 for a large flat plate) |

- **Result:** one number. Critical heat flux in W/m2. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: an input is not finite or not above its limit, or the density of the liquid is not above the density of the vapour. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.ZUBER_CRITICAL_HEAT_FLUX(960,0.5,0.000244140625,0.625,4224,2257000,0.0625,9.81,0.1309)
  ```

  Result in the cell:

  ```text
  1028856.27040
  ```

- **Method:** Calls the same function of the wasm module as the JavaScript package, which calls the C library.

### `NUSSELT_FILM_THICKNESS`

- **In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

- **Call:** `=HTCONV.NUSSELT_FILM_THICKNESS(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Meaning and limits |
  |---|---|---|
  | `rl` | number | Liquid density in kg/m3, finite and > 0, above the vapour density |
  | `rv` | number | Vapour density in kg/m3, finite and > 0 |
  | `ml` | number | Liquid viscosity in Pa s, finite and > 0 |
  | `kl` | number | Liquid conductivity in W/(m K), finite and > 0 |
  | `cpl` | number | Liquid heat capacity in J/(kg K), finite and > 0 |
  | `hfg` | number | Latent heat in J/kg, finite and > 0 |
  | `st` | number | Surface tension in N/m, finite and > 0 |
  | `g` | number | Gravity in m/s2, finite and > 0 |
  | `x` | number | Distance from the top in m, finite and > 0 |
  | `delta_t` | number | Temperature difference in K, finite and > 0 |

- **Result:** one number. Film thickness in m. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: an input is not finite or not above its limit, or the density of the liquid is not above the density of the vapour. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.NUSSELT_FILM_THICKNESS(960,0.5,0.000244140625,0.625,4224,2257000,0.0625,9.81,0.5,10)
  ```

  Result in the cell:

  ```text
  0.000110600813571
  ```

- **Method:** Calls the same function of the wasm module as the JavaScript package, which calls the C library.

### `NUSSELT_FILM_LOCAL_COEFFICIENT`

- **In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

- **Call:** `=HTCONV.NUSSELT_FILM_LOCAL_COEFFICIENT(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Meaning and limits |
  |---|---|---|
  | `rl` | number | Liquid density in kg/m3, finite and > 0, above the vapour density |
  | `rv` | number | Vapour density in kg/m3, finite and > 0 |
  | `ml` | number | Liquid viscosity in Pa s, finite and > 0 |
  | `kl` | number | Liquid conductivity in W/(m K), finite and > 0 |
  | `cpl` | number | Liquid heat capacity in J/(kg K), finite and > 0 |
  | `hfg` | number | Latent heat in J/kg, finite and > 0 |
  | `st` | number | Surface tension in N/m, finite and > 0 |
  | `g` | number | Gravity in m/s2, finite and > 0 |
  | `x` | number | Distance from the top in m, finite and > 0 |
  | `delta_t` | number | Temperature difference in K, finite and > 0 |

- **Result:** one number. Local coefficient in W/(m2 K). Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: an input is not finite or not above its limit, or the density of the liquid is not above the density of the vapour. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.NUSSELT_FILM_LOCAL_COEFFICIENT(960,0.5,0.000244140625,0.625,4224,2257000,0.0625,9.81,0.5,10)
  ```

  Result in the cell:

  ```text
  5650.95300676
  ```

- **Method:** Calls the same function of the wasm module as the JavaScript package, which calls the C library.

### `NUSSELT_FILM_CONDENSATION_PLATE`

- **In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

- **Call:** `=HTCONV.NUSSELT_FILM_CONDENSATION_PLATE(rl, rv, ml, kl, cpl, hfg, st, g, length, delta_t)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Meaning and limits |
  |---|---|---|
  | `rl` | number | Liquid density in kg/m3, finite and > 0, above the vapour density |
  | `rv` | number | Vapour density in kg/m3, finite and > 0 |
  | `ml` | number | Liquid viscosity in Pa s, finite and > 0 |
  | `kl` | number | Liquid conductivity in W/(m K), finite and > 0 |
  | `cpl` | number | Liquid heat capacity in J/(kg K), finite and > 0 |
  | `hfg` | number | Latent heat in J/kg, finite and > 0 |
  | `st` | number | Surface tension in N/m, finite and > 0 |
  | `g` | number | Gravity in m/s2, finite and > 0 |
  | `length` | number | Plate height in m, finite and > 0 |
  | `delta_t` | number | Temperature difference in K, finite and > 0 |

- **Result:** one number. Mean coefficient in W/(m2 K). Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: an input is not finite or not above its limit, or the density of the liquid is not above the density of the vapour. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.NUSSELT_FILM_CONDENSATION_PLATE(960,0.5,0.000244140625,0.625,4224,2257000,0.0625,9.81,0.2,5)
  ```

  Result in the cell:

  ```text
  11266.8609219
  ```

- **Method:** Calls the same function of the wasm module as the JavaScript package, which calls the C library.

### `CONDENSATE_FLOW_PER_WIDTH`

- **In plain words:** Tells how much liquid runs off one metre of plate width.

- **Call:** `=HTCONV.CONDENSATE_FLOW_PER_WIDTH(mean_coefficient, delta_t, length, latent_heat)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Meaning and limits |
  |---|---|---|
  | `mean_coefficient` | number | Mean coefficient in W/(m2 K), finite and > 0 |
  | `delta_t` | number | Temperature difference in K, finite and > 0 |
  | `length` | number | Plate height in m, finite and > 0 |
  | `latent_heat` | number | Latent heat in J/kg, finite and > 0 |

- **Result:** one number. Flow per width in kg/(m s). Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: an input is not finite or not above its limit, or the density of the liquid is not above the density of the vapour. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.CONDENSATE_FLOW_PER_WIDTH(2000,5,0.2,2257000)
  ```

  Result in the cell:

  ```text
  0.000886132033673
  ```

- **Method:** Calls the same function of the wasm module as the JavaScript package, which calls the C library.

### `FILM_REYNOLDS_NUMBER`

- **In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

- **Call:** `=HTCONV.FILM_REYNOLDS_NUMBER(flow, liquid_viscosity)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Meaning and limits |
  |---|---|---|
  | `flow` | number | Flow per width in kg/(m s), finite and > 0 |
  | `liquid_viscosity` | number | Liquid viscosity in Pa s, finite and > 0 |

- **Result:** one number. Dimensionless film Reynolds number, 4 flow / viscosity. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: an input is not finite or not above its limit, or the density of the liquid is not above the density of the vapour. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.FILM_REYNOLDS_NUMBER(0.02,0.000244140625)
  ```

  Result in the cell:

  ```text
  327.680000000
  ```

- **Method:** Calls the same function of the wasm module as the JavaScript package, which calls the C library.

### `INCLINED_PLATE_GRAVITY`

- **In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

- **Call:** `=HTCONV.INCLINED_PLATE_GRAVITY(g, angle)`
- **Inputs:** each input is a number or a cell that holds a number. A range of cells is not accepted.

  | Name | Type | Meaning and limits |
  |---|---|---|
  | `g` | number | Gravity in m/s2, finite and > 0 |
  | `angle` | number | Angle from the vertical in rad, finite, from 0 up to but not including pi/2 |

- **Result:** one number. Effective gravity in m/s2. Excel shows only the value and not the range warning.
- **Errors:**
  - `#NUM!`: an input is not finite or not above its limit, or the density of the liquid is not above the density of the vapour. Correct the input value.
  - `#VALUE!`: the call has the wrong number of arguments. Correct the call.

- **Example:**

  ```excel
  =HTCONV.INCLINED_PLATE_GRAVITY(9.81,0.5)
  ```

  Result in the cell:

  ```text
  8.60908493214
  ```

- **Method:** Calls the same function of the wasm module as the JavaScript package, which calls the C library.

## Errors

| Cause | Cell code | Hover message |
|---|---|---|
| `HtconvError` kind `INVALID_INPUT` or `NO_VALUE` | `#NUM!` | Original wrapper message, including the input and reason when present |
| Any other `HtconvError`, including a noninteger enum or bad argument count (`BAD_CALL`) | `#VALUE!` | Original wrapper message |
| A valid result outside the correlation range | Numeric value | No range warning; the range flag is discarded |

The wrapper message has the form `kindName (status N): input reason` when input and reason are available. The shared runtime creates a `CustomFunctions.Error` with that message; Excel shows the code in the cell and the explanation on hover. The Node example prints both on one line. An invalid Reynolds number gives `#NUM!`; a noninteger enum value of 0.5 gives `#VALUE!` (an unsupported whole enum value such as 9 gives `#NUM!`). The engine also supports a `#N/A` error factory code, but the current correlation dispatcher does not emit it. Errors that are not `HtconvError` pass through; module initialization failures and WebAssembly traps do not use this mapping.

Each function section lists its own errors.

## Number types

- Every input is a double-precision number (`f64`). A cell that holds text gives an Excel conversion error.
- Every result is one double-precision number. There is no single-precision (`f32`) function in Excel.
- Enum inputs (`heat_flow`, `layout`, `assisting`) are the whole numbers 0 and 1. `rows` is a whole number from 1 to 4294967295. A value such as 0.5 gives `#VALUE!`. A whole number that is not allowed, such as 9, gives `#NUM!`.
- The Rust name of each function is in the table in [Functions](#functions).

## Accuracy

The Excel functions call the same Rust code as the Rust library, through WebAssembly. A replay test runs the test cases through the Excel code and compares the bits of each result with the native Rust result. The largest difference is zero: the results are identical.

The Rust library itself is checked against a 70-digit reference calculation (mpmath). The report is in [validation-report.json](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/validation-report.json). It has the replay counts of each function that has reference rows, for `f64` and for `f32`. The field `worst` is the largest error of a row in units of the machine epsilon times the scale of that row. The replay fails when a row is outside its own bound. A function with no reference rows is not in the report; the list `NOT_IN_REPORT` in `tests/validation_report_coverage.rs` names each such function and gives the reason.

## Uncertainty

Read this section only if your inputs are measured numbers that each have a standard deviation (the usual size of the error of the number). Existing formulas do not change: every function above gives the same result in the same cell as before.

A cell holds one number, so a function with the same name cannot also return a standard deviation. Each function in the table below therefore has a twin with `_U` at the end of its name. The plain call and the `_U` call, side by side:

<!-- expected output of the _U example of excel/tests/uncertain.test.ts -->
```text
=HTCONV.COLBURN_NUSSELT(20000,1)  ->  63.4675644272
=HTCONV.COLBURN_NUSSELT_U(20000,1,200,0.02)  ->  63.4675644272 | 0.660930032664 | (empty)
```

- The arguments are the inputs in the same order as the plain function, then one standard deviation for each input in the same order. The standard deviation has the unit of its input. For a temperature it is a difference.
- The result is a row of three cells: the value, the standard deviation of the value, and a note. The value has the same bits as the plain result.
- An empty standard deviation cell counts as 0 (the input is exact). If all are 0, the standard deviation of the result is 0.
- The note is empty. If the input, moved by two standard deviations, leaves its range, the note is `near_limit: <input name>`. The result is still given. A value outside the range is an error, as in the plain call.
- A standard deviation that is negative, infinite or not a number gives `#NUM!`. The hover message names `std_dev` and gives the reason.
- If a result has no valid standard deviation, the first two cells show `#N/A` and the note cell has the reason. Every function of this add-in has one output, so this case gives an error cell instead.
- Not in scope: `ZUKAUSKAS_ROW_CORRECTION`. Its only number input is a whole row count, so it has no `_U` twin.

<!-- BEGIN generated by tools/excel/gen_excel_u.mjs -->

| Excel name | Arguments, units and ranges | Rust function name | Section |
|---|---|---|---|
| `HTCONV.CONCENTRIC_CYLINDERS_CONDUCTIVITY_RATIO_U` | `ra`: Dimensionless gap Rayleigh number, finite and >= 0; effective Ra_c: 1e2 to 1e7.; `pr`: Dimensionless Prandtl number, finite and > 0.; `diameter_ratio`: Dimensionless outer/inner diameter ratio, finite and > 1.; `ra_std_dev`, `pr_std_dev`, `diameter_ratio_std_dev`: standard deviation of each input | `concentric_cylinders_conductivity_ratio` | [Uncertainty](#uncertainty) |
| `HTCONV.CONCENTRIC_SPHERES_CONDUCTIVITY_RATIO_U` | `ra`: Dimensionless gap Rayleigh number, finite and >= 0; effective Ra_s: 1e2 to 1e4.; `pr`: Dimensionless Prandtl number, finite and > 0.; `diameter_ratio`: Dimensionless outer/inner diameter ratio, finite and > 1.; `ra_std_dev`, `pr_std_dev`, `diameter_ratio_std_dev`: standard deviation of each input | `concentric_spheres_conductivity_ratio` | [Uncertainty](#uncertainty) |
| `HTCONV.CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT_U` | `re`: Dimensionless Reynolds number on the diameter, finite and > 0; re*pr >= 0.2.; `pr`: Dimensionless Prandtl number, finite and > 0; re*pr >= 0.2.; `re_std_dev`, `pr_std_dev`: standard deviation of each input | `churchill_bernstein_cylinder_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.ZUKAUSKAS_CYLINDER_NUSSELT_U` | `re`: Dimensionless Reynolds number on the diameter, finite and > 0; range 1 to 1e6.; `pr`: Dimensionless Prandtl number, finite and > 0; range 0.7 to 500.; `pr_wall`: Dimensionless Prandtl number at the wall temperature, finite and > 0.; `re_std_dev`, `pr_std_dev`, `pr_wall_std_dev`: standard deviation of each input | `zukauskas_cylinder_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.WHITAKER_SPHERE_NUSSELT_U` | `re`: Dimensionless diameter Reynolds number; finite > 0; 3.5 to 7.6e4.; `pr`: Dimensionless Prandtl number; finite > 0; 0.71 to 380.; `viscosity_ratio`: Dimensionless free-stream/wall viscosity ratio; finite > 0; 1 to 3.2.; `re_std_dev`, `pr_std_dev`, `viscosity_ratio_std_dev`: standard deviation of each input | `whitaker_sphere_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.FAND_CYLINDER_NUSSELT_U` | `re`: Dimensionless diameter Reynolds number; finite > 0; 0.1 to 1e5.; `pr`: Dimensionless Prandtl number; finite > 0.; `re_std_dev`, `pr_std_dev`: standard deviation of each input | `fand_cylinder_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.PERKINS_LEPPERT_CYLINDER_NUSSELT_U` | `re`: Dimensionless diameter Reynolds number; finite > 0; 2e3 to 1.2e5.; `pr`: Dimensionless Prandtl number; finite > 0; 1 to 7.; `viscosity_ratio`: Dimensionless free-stream/wall viscosity ratio; finite > 0.; `re_std_dev`, `pr_std_dev`, `viscosity_ratio_std_dev`: standard deviation of each input | `perkins_leppert_cylinder_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.SANITJAI_GOLDSTEIN_CYLINDER_NUSSELT_U` | `re`: Dimensionless diameter Reynolds number; finite > 0; 2e3 to 9e4.; `pr`: Dimensionless Prandtl number; finite > 0; 0.7 to 176.; `re_std_dev`, `pr_std_dev`: standard deviation of each input | `sanitjai_goldstein_cylinder_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.HOLLANDS_HORIZONTAL_ENCLOSURE_NUSSELT_U` | `ra`: Dimensionless gap Rayleigh number; finite >= 0; <= 1e5.; `ra_std_dev`: standard deviation of each input | `hollands_horizontal_enclosure_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.GLOBE_DROPKIN_HORIZONTAL_ENCLOSURE_NUSSELT_U` | `ra`: Dimensionless gap Rayleigh number; finite >= 0; 3e5 to 7e9.; `pr`: Dimensionless Prandtl number; finite > 0.; `ra_std_dev`, `pr_std_dev`: standard deviation of each input | `globe_dropkin_horizontal_enclosure_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.CATTON_VERTICAL_ENCLOSURE_NUSSELT_U` | `ra`: Dimensionless gap Rayleigh number; finite >= 0; <= 1e10; g = pr*ra/(0.2+pr) >= 1e3.; `pr`: Dimensionless Prandtl number; finite > 0; 1e-3 to 1e5.; `h_over_l`: Dimensionless height/gap ratio; finite > 0; 1 to 10.; `ra_std_dev`, `pr_std_dev`, `h_over_l_std_dev`: standard deviation of each input | `catton_vertical_enclosure_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.MACGREGOR_EMERY_VERTICAL_ENCLOSURE_NUSSELT_U` | `ra`: Dimensionless gap Rayleigh number; finite >= 0; 1e4 to 1e7.; `pr`: Dimensionless Prandtl number; finite > 0; 1 to 2e4.; `h_over_l`: Dimensionless height/gap ratio; finite > 0; 10 to 40.; `ra_std_dev`, `pr_std_dev`, `h_over_l_std_dev`: standard deviation of each input | `macgregor_emery_vertical_enclosure_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.FLAT_PLATE_LAMINAR_LOCAL_NUSSELT_U` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; <= 5e5.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6.; `re_std_dev`, `pr_std_dev`: standard deviation of each input | `flat_plate_laminar_local_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.FLAT_PLATE_LAMINAR_AVERAGE_NUSSELT_U` | `re`: Dimensionless Reynolds number on plate length; finite > 0; <= 5e5.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6.; `re_std_dev`, `pr_std_dev`: standard deviation of each input | `flat_plate_laminar_average_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.FLAT_PLATE_TURBULENT_LOCAL_NUSSELT_U` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; 5e5 to 1e8.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60.; `re_std_dev`, `pr_std_dev`: standard deviation of each input | `flat_plate_turbulent_local_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.FLAT_PLATE_MIXED_AVERAGE_NUSSELT_U` | `re`: Dimensionless Reynolds number on plate length; finite > 0; re_c to 1e8.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60.; `re_c`: Dimensionless transition Reynolds number; finite > 0; 1e5 to 3e6.; `re_std_dev`, `pr_std_dev`, `re_c_std_dev`: standard deviation of each input | `flat_plate_mixed_average_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.CHURCHILL_OZOE_FLAT_PLATE_LOCAL_NUSSELT_U` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; <= 5e5; re*pr >= 100.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; re*pr >= 100.; `re_std_dev`, `pr_std_dev`: standard deviation of each input | `churchill_ozoe_flat_plate_local_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.FLAT_PLATE_LAMINAR_HEAT_FLUX_LOCAL_NUSSELT_U` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; < 5e5.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6.; `re_std_dev`, `pr_std_dev`: standard deviation of each input | `flat_plate_laminar_heat_flux_local_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.FLAT_PLATE_TURBULENT_HEAT_FLUX_LOCAL_NUSSELT_U` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; 5e5 to 1e8.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60.; `re_std_dev`, `pr_std_dev`: standard deviation of each input | `flat_plate_turbulent_heat_flux_local_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.CHURCHILL_OZOE_HEAT_FLUX_LOCAL_NUSSELT_U` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; <= 5e5; re*pr >= 100.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; re*pr >= 100.; `re_std_dev`, `pr_std_dev`: standard deviation of each input | `churchill_ozoe_heat_flux_local_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.UNHEATED_START_LAMINAR_FACTOR_U` | `xi_over_x`: Dimensionless unheated length/distance from leading edge; finite >= 0 and < 1.; `xi_over_x_std_dev`: standard deviation of each input | `unheated_start_laminar_factor` | [Uncertainty](#uncertainty) |
| `HTCONV.UNHEATED_START_TURBULENT_FACTOR_U` | `xi_over_x`: Dimensionless unheated length/distance from leading edge; finite >= 0 and < 1.; `xi_over_x_std_dev`: standard deviation of each input | `unheated_start_turbulent_factor` | [Uncertainty](#uncertainty) |
| `HTCONV.HORIZONTAL_PLATE_UPPER_HOT_NUSSELT_U` | `ra`: Dimensionless Rayleigh number on area/perimeter; finite >= 0; 1e4 to 1e11.; `ra_std_dev`: standard deviation of each input | `horizontal_plate_upper_hot_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.HORIZONTAL_PLATE_LOWER_HOT_NUSSELT_U` | `ra`: Dimensionless Rayleigh number on area/perimeter; finite >= 0; 1e5 to 1e10.; `ra_std_dev`: standard deviation of each input | `horizontal_plate_lower_hot_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.SIEDER_TATE_TURBULENT_NUSSELT_U` | `re`: Dimensionless inner-diameter Reynolds number; finite > 0; >= 1e4.; `pr`: Dimensionless bulk Prandtl number; finite > 0; 0.7 to 16700.; `viscosity_ratio`: Dimensionless bulk/wall viscosity ratio; finite > 0.; `re_std_dev`, `pr_std_dev`, `viscosity_ratio_std_dev`: standard deviation of each input | `sieder_tate_turbulent_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.COLBURN_NUSSELT_U` | `re`: Dimensionless inner-diameter Reynolds number; finite > 0; >= 1e4.; `pr`: Dimensionless bulk Prandtl number; finite > 0; 0.7 to 160.; `re_std_dev`, `pr_std_dev`: standard deviation of each input | `colburn_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.PETUKHOV_NUSSELT_U` | `re`: Dimensionless inner-diameter Reynolds number; finite > 0; 1e4 to 5e6.; `pr`: Dimensionless bulk Prandtl number; finite > 0; 0.5 to 2000.; `fd`: Dimensionless Darcy friction factor; finite > 0.; `re_std_dev`, `pr_std_dev`, `fd_std_dev`: standard deviation of each input | `petukhov_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.SEBAN_SHIMAZAKI_NUSSELT_U` | `pe`: Dimensionless bulk Peclet number; finite >= 0; 100 to 1e4.; `pe_std_dev`: standard deviation of each input | `seban_shimazaki_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.SKUPINSKI_NUSSELT_U` | `pe`: Dimensionless bulk Peclet number; finite >= 0; 100 to 1e4.; `pe_std_dev`: standard deviation of each input | `skupinski_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.LYON_NUSSELT_U` | `pe`: Dimensionless bulk Peclet number; finite >= 0; 100 to 1e4.; `pe_std_dev`: standard deviation of each input | `lyon_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.HAUSEN_NUSSELT_U` | `re`: Dimensionless diameter Reynolds number; finite > 0; <= 2300.; `pr`: Dimensionless Prandtl number; finite > 0.; `d_over_l`: Dimensionless inner diameter/length; finite >= 0.; `re_std_dev`, `pr_std_dev`, `d_over_l_std_dev`: standard deviation of each input | `hausen_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.SIEDER_TATE_LAMINAR_NUSSELT_U` | `re`: Dimensionless diameter Reynolds number; finite > 0; <= 2300.; `pr`: Dimensionless Prandtl number; finite > 0; 0.48 to 16700.; `d_over_l`: Dimensionless D/L; finite >= 0; cbrt(Gz)*viscosity_ratio^0.14 >= 2.; `viscosity_ratio`: Dimensionless bulk/wall viscosity; finite > 0; 0.0044 to 9.75.; `re_std_dev`, `pr_std_dev`, `d_over_l_std_dev`, `viscosity_ratio_std_dev`: standard deviation of each input | `sieder_tate_laminar_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.VDI_LAMINAR_MEAN_NUSSELT_T_U` | `re`: Dimensionless diameter Reynolds number; finite > 0; <= 2300.; `pr`: Dimensionless Prandtl number; finite > 0; 0.1 to 1000.; `d_over_l`: Dimensionless inner diameter/length; finite >= 0.; `re_std_dev`, `pr_std_dev`, `d_over_l_std_dev`: standard deviation of each input | `vdi_laminar_mean_nusselt_t` | [Uncertainty](#uncertainty) |
| `HTCONV.SHAH_ENTRY_MEAN_NUSSELT_T_U` | `re`: Dimensionless diameter Reynolds number; finite > 0; <= 2300.; `pr`: Dimensionless Prandtl number; finite > 0.; `d_over_l`: Dimensionless inner diameter/length; finite >= 0.; `re_std_dev`, `pr_std_dev`, `d_over_l_std_dev`: standard deviation of each input | `shah_entry_mean_nusselt_t` | [Uncertainty](#uncertainty) |
| `HTCONV.SHAH_LONDON_RECTANGULAR_NUSSELT_T_U` | `aspect`: Dimensionless short/long side ratio; finite 0 to 1.; `aspect_std_dev`: standard deviation of each input | `shah_london_rectangular_nusselt_t` | [Uncertainty](#uncertainty) |
| `HTCONV.SHAH_LONDON_RECTANGULAR_NUSSELT_H1_U` | `aspect`: Dimensionless short/long side ratio; finite 0 to 1.; `aspect_std_dev`: standard deviation of each input | `shah_london_rectangular_nusselt_h1` | [Uncertainty](#uncertainty) |
| `HTCONV.RECTANGULAR_HYDRAULIC_DIAMETER_U` | `width`: Length in the same unit as height; finite > 0.; `height`: Length in the same unit as width; finite > 0.; `width_std_dev`, `height_std_dev`: standard deviation of each input | `rectangular_hydraulic_diameter` | [Uncertainty](#uncertainty) |
| `HTCONV.DITTUS_BOELTER_NUSSELT_U` | `re`: Dimensionless diameter Reynolds number; finite > 0; >= 1e4; L/D >= 10.; `pr`: Dimensionless bulk Prandtl number; finite > 0; 0.6 to 160.; `heat_flow`: Dimensionless enum: 0 TO_FLUID, 1 FROM_FLUID; whole and finite.; `re_std_dev`, `pr_std_dev`: standard deviation of each input | `dittus_boelter_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.GNIELINSKI_NUSSELT_U` | `re`: Dimensionless diameter Reynolds number; finite > 0; 3000 to 5e6.; `pr`: Dimensionless Prandtl number; finite > 0; 0.5 to 2000.; `fd`: Dimensionless Darcy friction factor; finite > 0.; `re_std_dev`, `pr_std_dev`, `fd_std_dev`: standard deviation of each input | `gnielinski_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.PETUKHOV_FRICTION_FACTOR_U` | `re`: Dimensionless diameter Reynolds number; finite > 0; 3000 to 5e6.; `re_std_dev`: standard deviation of each input | `petukhov_friction_factor` | [Uncertainty](#uncertainty) |
| `HTCONV.HAALAND_FRICTION_FACTOR_U` | `re`: Dimensionless Reynolds number; finite > 0; 4000 to 1e8.; `rel_roughness`: Dimensionless roughness/diameter; finite >= 0; 0 to 0.05.; `re_std_dev`, `rel_roughness_std_dev`: standard deviation of each input | `haaland_friction_factor` | [Uncertainty](#uncertainty) |
| `HTCONV.SWAMEE_JAIN_FRICTION_FACTOR_U` | `re`: Dimensionless Reynolds number; finite > 0; 5000 to 1e8.; `rel_roughness`: Dimensionless roughness/diameter; finite >= 0; 1e-6 to 0.05.; `re_std_dev`, `rel_roughness_std_dev`: standard deviation of each input | `swamee_jain_friction_factor` | [Uncertainty](#uncertainty) |
| `HTCONV.COLEBROOK_FRICTION_FACTOR_U` | `re`: Dimensionless Reynolds number; finite > 0; 4000 to 1e8.; `rel_roughness`: Dimensionless roughness/diameter; finite >= 0; 0 to 0.05.; `re_std_dev`, `rel_roughness_std_dev`: standard deviation of each input | `colebrook_friction_factor` | [Uncertainty](#uncertainty) |
| `HTCONV.CHURCHILL_CHU_VERTICAL_PLATE_NUSSELT_U` | `ra`: Dimensionless Rayleigh number; finite >= 0; <= 1e12.; `pr`: Dimensionless film Prandtl number; finite > 0.; `ra_std_dev`, `pr_std_dev`: standard deviation of each input | `churchill_chu_vertical_plate_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.CHURCHILL_CHU_VERTICAL_PLATE_LAMINAR_NUSSELT_U` | `ra`: Dimensionless Rayleigh number; finite >= 0; <= 1e9.; `pr`: Dimensionless film Prandtl number; finite > 0.; `ra_std_dev`, `pr_std_dev`: standard deviation of each input | `churchill_chu_vertical_plate_laminar_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.CHURCHILL_CHU_HORIZONTAL_CYLINDER_NUSSELT_U` | `ra`: Dimensionless Rayleigh number; finite >= 0; <= 1e12.; `pr`: Dimensionless film Prandtl number; finite > 0.; `ra_std_dev`, `pr_std_dev`: standard deviation of each input | `churchill_chu_horizontal_cylinder_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.CHURCHILL_SPHERE_NATURAL_NUSSELT_U` | `ra`: Dimensionless Rayleigh number; finite >= 0; <= 1e11.; `pr`: Dimensionless film Prandtl number; finite > 0. Range >= 0.7.; `ra_std_dev`, `pr_std_dev`: standard deviation of each input | `churchill_sphere_natural_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.MIXED_CONVECTION_NUSSELT_U` | `nu_forced`: Dimensionless forced Nusselt number; finite >= 0.; `nu_natural`: Dimensionless natural Nusselt number; finite >= 0; same length scale.; `exponent`: Dimensionless mixing exponent; finite > 0; 3 to 4.; `assisting`: Dimensionless flag: 0 opposing, 1 assisting; whole and finite.; `nu_forced_std_dev`, `nu_natural_std_dev`, `exponent_std_dev`: standard deviation of each input | `mixed_convection_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.RICHARDSON_NUMBER_U` | `gr`: Dimensionless Grashof number; finite >= 0; Ri = Gr/Re^2: 0.1 to 10.; `re`: Dimensionless Reynolds number; finite > 0; same length scale as Gr.; `gr_std_dev`, `re_std_dev`: standard deviation of each input | `richardson_number` | [Uncertainty](#uncertainty) |
| `HTCONV.POPIEL_CHURCHILL_VERTICAL_CYLINDER_NUSSELT_U` | `ra`: Dimensionless height Rayleigh number; finite > 0; <= 1e12.; `pr`: Dimensionless film Prandtl number; finite > 0; 0.01 to 100.; `l_over_d`: Dimensionless height/diameter ratio; finite > 0.; `ra_std_dev`, `pr_std_dev`, `l_over_d_std_dev`: standard deviation of each input | `popiel_churchill_vertical_cylinder_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.KUEHN_GOLDSTEIN_HORIZONTAL_CYLINDER_NUSSELT_U` | `ra`: Dimensionless diameter Rayleigh number; finite > 0.; `pr`: Dimensionless film Prandtl number; finite > 0.; `ra_std_dev`, `pr_std_dev`: standard deviation of each input | `kuehn_goldstein_horizontal_cylinder_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.ZUKAUSKAS_TUBE_BANK_NUSSELT_U` | `layout`: Dimensionless enum: 0 ALIGNED, 1 STAGGERED; whole and finite.; `re`: Dimensionless diameter Reynolds number at maximum velocity; finite > 0; 10 to 2e6.; `pr`: Dimensionless bulk Prandtl number; finite > 0; 0.7 to 500.; `pr_wall`: Dimensionless wall Prandtl number; finite > 0.; `st_over_sl`: Dimensionless transverse/longitudinal pitch; finite > 0; aligned >= 0.7.; `re_std_dev`, `pr_std_dev`, `pr_wall_std_dev`, `st_over_sl_std_dev`: standard deviation of each input | `zukauskas_tube_bank_nusselt` | [Uncertainty](#uncertainty) |
| `HTCONV.TUBE_BANK_MAX_VELOCITY_RATIO_U` | `layout`: Dimensionless enum: 0 ALIGNED, 1 STAGGERED; whole and finite.; `st_over_d`: Dimensionless transverse pitch/diameter; finite > 1.; `longitudinal_pitch`: Dimensionless longitudinal pitch/diameter; finite > 0; staggered diagonal/D > 1.; `st_over_d_std_dev`, `longitudinal_pitch_std_dev`: standard deviation of each input | `tube_bank_max_velocity_ratio` | [Uncertainty](#uncertainty) |
| `HTCONV.STRAIGHT_FIN_EFFICIENCY_ADIABATIC_TIP_U` | `ml`: Dimensionless m*L, finite and nonnegative; zero gives efficiency 1.; `ml_std_dev`: standard deviation of each input | `straight_fin_efficiency_adiabatic_tip` | [Uncertainty](#uncertainty) |
| `HTCONV.STRAIGHT_FIN_EFFICIENCY_CONVECTIVE_TIP_U` | `ml`: Dimensionless m*L, finite and nonnegative; zero gives efficiency 1.; `tip_parameter`: Dimensionless h_tip/(m*k), finite and nonnegative.; `ml_std_dev`, `tip_parameter_std_dev`: standard deviation of each input | `straight_fin_efficiency_convective_tip` | [Uncertainty](#uncertainty) |
| `HTCONV.PIN_FIN_EFFICIENCY_ADIABATIC_TIP_U` | `ml`: Dimensionless m*L, finite and nonnegative; zero gives efficiency 1.; `ml_std_dev`: standard deviation of each input | `pin_fin_efficiency_adiabatic_tip` | [Uncertainty](#uncertainty) |
| `HTCONV.PIN_FIN_EFFICIENCY_CONVECTIVE_TIP_U` | `ml`: Dimensionless m*L, finite and nonnegative; zero gives efficiency 1.; `tip_parameter`: Dimensionless h_tip/(m*k), finite and nonnegative.; `ml_std_dev`, `tip_parameter_std_dev`: standard deviation of each input | `pin_fin_efficiency_convective_tip` | [Uncertainty](#uncertainty) |
| `HTCONV.CORRECTED_FIN_LENGTH_U` | `length`: Fin length in a common length unit, finite and nonnegative.; `area_over_perimeter`: Tip area divided by perimeter, in the common length unit; finite and nonnegative.; `length_std_dev`, `area_over_perimeter_std_dev`: standard deviation of each input | `corrected_fin_length` | [Uncertainty](#uncertainty) |
| `HTCONV.OVERALL_SURFACE_EFFICIENCY_U` | `fin_efficiency`: Dimensionless fin efficiency, finite and between zero and one.; `fin_area`: Total fin area in a common area unit, finite and between zero and total_area.; `total_area`: Total exposed area in the same area unit, finite and greater than zero.; `fin_efficiency_std_dev`, `fin_area_std_dev`, `total_area_std_dev`: standard deviation of each input | `overall_surface_efficiency` | [Uncertainty](#uncertainty) |
| `HTCONV.ANNULAR_FIN_EFFICIENCY_ADIABATIC_TIP_U` | `inner_mr`: Dimensionless m*r_inner, finite and greater than zero.; `outer_mr`: Dimensionless m*r_outer, finite and at least inner_mr.; `inner_mr_std_dev`, `outer_mr_std_dev`: standard deviation of each input | `annular_fin_efficiency_adiabatic_tip` | [Uncertainty](#uncertainty) |
| `HTCONV.ANNULAR_FIN_EFFICIENCY_CONVECTIVE_TIP_U` | `inner_mr`: Dimensionless m*r_inner, finite and greater than zero.; `outer_mr`: Dimensionless m*r_outer, finite and at least inner_mr.; `tip_parameter`: Dimensionless h_tip/(m*k), finite and nonnegative.; `inner_mr_std_dev`, `outer_mr_std_dev`, `tip_parameter_std_dev`: standard deviation of each input | `annular_fin_efficiency_convective_tip` | [Uncertainty](#uncertainty) |

<!-- END generated -->

## Release notes

Newest first. This list holds only what an Excel user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-ht-conv/blob/main/CHANGELOG.md).

- **0.1.1 (2026-12-08):** The Excel functions are in this repository: the Office add-in (54 functions) and the XLL. They are not in a package registry. Build them from a checkout.
- **0.1.0 (2026-12-08):** The first release was the Rust crate only. It had no Excel functions.

## Help

Ask a question or report a problem on [the issues page](https://github.com/ricemath/ricemath-ht-conv/issues).

## Technical notes

This part is for maintainers.

### How it works

The manifest names `HTCONV`, the metadata URL and the long-lived shared runtime page, `excel/src/functions.html`. That page loads Office.js and `register.js`. After `Office.onReady`, registration fetches `ricemath_ht_conv_wasm.wasm` relative to the page, loads it with the JavaScript wrapper, calls `setEngine`, installs the Excel error factory and associates every ID with its function.

`excel/tools/addin.mjs` generates `excel/generated/functions.json` from the `@customfunction` JSDoc and typed signatures in `excel/src/`. The build compiles erasable TypeScript into JavaScript and copies the page, manifest, metadata, wrapper and available wasm module into the output tree. There is no runtime npm dependency. Office.js is supplied by the Excel host page.

The wrapper calls the plain WebAssembly ABI from `wasm/`, which calls `capi/` and the Rust core. The core uses `libm` for transcendental math. The gate compares native Rust and wasm result bits; see [wasm.md](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/wasm.md) for the ABI and wrapper details.

### Lint and tests

Run the declared gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

A successful run exits zero and ends with `GATE GREEN`. The gate installs no npm packages. The host tool prefix is `~/.local/share/ricemath-js-tools`; `RICEMATH_JS_TOOLS` can select another prefix. Install tools with the `npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node` owner command above.

The Excel steps check generated metadata against JSDoc, run `tsc --strict --noEmit` on sources and tests, check lint exceptions, run strict `typescript-eslint` on `excel/src` and `excel/tests`, and run Prettier over `excel/`. They then check the manifest, run every `excel/tests/*.test.ts` under Node with the built wasm module, and build the add-in. Unavailable tools or the wasm target produce explicit `SKIPPED:` lines; inspect these when assessing coverage.

Use only `// eslint-disable-next-line <rule> -- <reason>` for a lint exception, with a specific rule and reason. Keep TypeScript erasable and Prettier clean. The example is imported by no host runtime; its behavior is checked by the documentation test and its formatting by Prettier.

The Node suites check dispatch and errors, fixture replay against native Rust bits, generated metadata, manifest validation and this document. `excel/tests/docs.test.ts` runs the example, compares each output line with this guide, checks the copied TypeScript source, checks all function IDs and arguments, and tests that output changes report the document line number. No Excel installation is needed.

After the gate has built its artifacts, run the focused documentation tests with:

```sh
RICEMATH_HT_CONV_WASM="$PWD/target/wasm/ricemath_ht_conv_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

### Example source

Run [excel/examples/example.ts](https://github.com/ricemath/ricemath-ht-conv/blob/main/excel/examples/example.ts) from the repository root with Node 22 supporting type stripping:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_ht_conv_wasm.wasm
```

The five successful formulas cover turbulent tube flow, laminar entry, cylinder cross flow, natural convection and tube-bank correction. Values use 12 significant digits. Formulas use English names and comma separators; Excel locales can use a different argument separator. The two final cells demonstrate the error code and hover message.

The complete source is checked against this block:

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/htconv.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import { customFunctions } from "../src/register.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("usage: example.ts <wasm module>");
setEngine(await load(await readFile(modulePath)));
// Model the cell code and hover message without an Excel host.
setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));

const formulas: readonly [string, readonly number[]][] = [
  ["DITTUS_BOELTER_NUSSELT", [100000, 0.7, 0]],
  ["HAUSEN_NUSSELT", [1000, 7, 0.01]],
  ["CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT", [10000, 0.7]],
  ["HORIZONTAL_PLATE_UPPER_HOT_NUSSELT", [1000000]],
  ["ZUKAUSKAS_ROW_CORRECTION", [0, 5]],
  ["CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT", [-1, 0.7]],
  ["DITTUS_BOELTER_NUSSELT", [100000, 0.7, 0.5]],
];

console.log("Formula | Cell value / hover message");
for (const [id, args] of formulas) {
  const fn = customFunctions[id];
  if (!fn) throw new Error(`unknown custom function ${id}`);
  const formula = `=HTCONV.${id}(${args.join(",")})`;
  let cell: string;
  try {
    cell = fn(...args).toPrecision(12);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!):/.test(error.message)) throw error;
    cell = error.message;
  }
  console.log(`${formula} | ${cell}`);
}
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
