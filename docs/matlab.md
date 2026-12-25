# ricemath.htconv, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-conv/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-ht-conv/blob/main/cobol/README.md)

This library helps you estimate how well heat moves between a surface and a fluid.
A fluid is a gas or a liquid, such as air or water.
Heat moves by convection when the fluid flows past the surface.
Engineers use these estimates to choose the size of pipes, heaters, and coolers.
For example, you can estimate how well hot water gives heat to a pipe wall.
You supply numbers that describe the flow, the fluid, and the shape.
The library returns a value and warns you when an input is outside the range of its formula.

## Install

The package is in this repository only. It is not on File Exchange or in any package registry. You build it from a checkout.

- **Supported versions:** Octave 8 or newer, and MATLAB R2017b or newer.
- **Supported platform for the commands below:** Linux. On other platforms, adapt the system libraries in the build command.
- **You need:** a Rust toolchain, a C compiler, and (for Octave) its development headers and `mkoctfile`.

Build the C library first. The MEX file is the compiled gateway between MATLAB or Octave and the library. At the repository root, in a shell:

```sh
cargo build --release -p ricemath-ht-conv-capi
mkdir -p target/matlab
```

For Octave, in a shell at the repository root:

```sh
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_ht_conv_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_htconv_mex.mex
```

For MATLAB, in MATLAB at the repository root:

```octave
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'CFLAGS=$CFLAGS -std=c99', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_ht_conv_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_htconv_mex');
```

The import line, in MATLAB or Octave, at the repository root:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Octave can also install the package. `build_pkg` makes the archive `ricemath-htconv-0.1.2.tar.gz`:

```octave
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd, 'target', 'matlab', 'ricemath_htconv_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-htconv');
```

In a new Octave session, use `pkg load ricemath-htconv`. To remove the package, use `pkg uninstall ricemath-htconv`.

## Quick start

This program gets results and then shows an error. The file is [example.m](https://github.com/ricemath/ricemath-ht-conv/blob/main/matlab/examples/example.m). The block after the program is its printed output.

```matlab
% EXAMPLE Typical dimensionless convection calls and the two-output error form.
%   Copyright (c) 2026 Kevin J. Rice
r = ricemath.htconv.colburn_nusselt(5e4, 3);
fprintf('colburn %.12g range %.12g\n', r.value, r.out_of_range);
r = ricemath.htconv.churchill_bernstein_cylinder_nusselt(1e4, 0.7);
fprintf('cylinder %.12g range %.12g\n', r.value, r.out_of_range);
r = ricemath.htconv.churchill_chu_vertical_plate_nusselt(1e8, 0.7);
fprintf('vertical_plate %.12g range %.12g\n', r.value, r.out_of_range);
r = ricemath.htconv.zukauskas_row_correction(1, 5);
fprintf('row_factor %.12g range %.12g\n', r.value, r.out_of_range);
r = ricemath.htconv.hausen_nusselt(single(1000), single(7), single(0.01));
fprintf('hausen_single %.12g range %.12g\n', r.value, r.out_of_range);
[r, err] = ricemath_htconv_call('colburn_nusselt', -1, 3);
fprintf('error %s empty %.12g\n', err.kind_name, isempty(r));
```

<!-- expected output of matlab/examples/example.m -->
```text
colburn 190.521616524 range 0
cylinder 53.3277886702 range 0
vertical_plate 60.9491838924 range 0
row_factor 0.92 range 0
hausen_single 6.44432830811 range 0
error invalid_input empty 1
```

The first five calls give a result. Each result is a struct with two fields: `value` and `out_of_range`. The last call uses the two-output form. It gives an empty `r` and an error struct `err`. The field `err.kind_name` holds the error kind `invalid_input`.

To catch an error with `try` and `catch`, read the error identifier:

```matlab
try
  r = ricemath.htconv.colburn_nusselt(-1, 3);
catch err
  disp(err.identifier);
end
```

<!-- expected output of the catch example -->
```text
ricemath:htconv:invalid_input
```

## Measured inputs

Plain calls do not change. A call with numbers only keeps its signature, its errors, its result
type and its result bits, and it never looks at a struct. Only when an argument is not a number does
the function look for a scalar struct with the two fields `value` and `std_dev`. Structs and numbers
may be mixed in the original argument order. A fixed choice such as `heat_flow` stays a plain number.
A struct array is an error. A measured call takes scalars.

Plain call and measured call side by side:

```matlab
plain = ricemath.htconv.whitaker_sphere_nusselt(5000, 0.9, 1.5);
r = ricemath.htconv.whitaker_sphere_nusselt(struct('value', 5000, 'std_dev', 50), 0.9, 1.5);
% plain.value and r.value are the same number
% r.std_dev is the deviation and r.gradient lists d value / d input
```

The structs are independent of each other. The result `std_dev` is the square root of the sum of
the squares of the gradient-weighted deviations; an input given as a plain number adds zero. For
inputs that are correlated, take `r.gradient` and calculate the variance as `g' * C * g`, where `C`
holds the covariances `rho(i, j) * s(i) * s(j)`.

The result also has `out_of_range`, `warnings` and `unavailable`. A `near_limit` note is a MATLAB
warning with the identifier `ricemath:htconv:near_limit`, and the name of the input is in the text
and in `warnings`. A jump of the formula with no usable output raises an error with the reason. A
negative, infinite or NaN `std_dev` raises `ricemath:htconv:bad_std_dev` and the message names the
input and `std_dev`. A RiceMath `Uncertain` handle that was stored in a plain `double` cannot be
recognized: the number looks like any other number and the correlations are lost without a message.
Pass structs or numbers, and use the gradient for correlated inputs.

## Functions

All functions use one call form: `r = ricemath.htconv.<name>(arguments)`. Each call returns a scalar struct with two fields:

- `value`: the result, as a double or single array.
- `out_of_range`: an array of range codes with the same size as `value`. Code 0 means all inputs are inside the validity range of the formula. A nonzero code means that the call used the formula outside its range, so the result is an extrapolation. The codes are: 1 `re`; 2 `pr`; 3 `ra`; 4 `re_c`; 5 `viscosity_ratio`; 6 `h_over_l`; 7 `st_over_sl`; 8 `pe`; 9 `gz`; 255 other.

`ricemath.htconv.version()` returns the version text of the core library. `ricemath_htconv_mex('functions')` returns the names of all bound functions.

**Input rules for all functions:**

- Class: `double`, `single`, integer or `logical` arrays. If one input is `single`, the call uses single precision and the result is `single`. Otherwise the result is `double`.
- Size: scalars expand to the size of the array inputs. Non-scalar inputs must all have the same size. The result has that size.
- Enum and count inputs (`heat_flow`, `layout`, `assisting`, `rows`) must be exact integers. `heat_flow`: 0 heat goes to the fluid, 1 heat comes from the fluid. `layout`: 0 aligned tubes, 1 staggered tubes. `assisting`: 0 natural flow opposes the forced flow, 1 it helps. `rows` is a whole number of tube rows (uint32).
- An input has no unit unless its table says so. `fd` is the Darcy friction factor. A viscosity ratio is the bulk fluid viscosity divided by the wall viscosity. `pr_wall` is the Prandtl number at the wall. A diameter ratio is the outer diameter divided by the inner diameter.

**Index.** Each name links to its section.

| Function | C export | Arguments in order |
|---|---|---|
| [`catton_vertical_enclosure_nusselt`](#catton_vertical_enclosure_nusselt) | `rm_htconv_catton_vertical_enclosure_nusselt` | `ra, pr, h_over_l` |
| [`churchill_bernstein_cylinder_nusselt`](#churchill_bernstein_cylinder_nusselt) | `rm_htconv_churchill_bernstein_cylinder_nusselt` | `re, pr` |
| [`churchill_chu_horizontal_cylinder_nusselt`](#churchill_chu_horizontal_cylinder_nusselt) | `rm_htconv_churchill_chu_horizontal_cylinder_nusselt` | `ra, pr` |
| [`churchill_chu_vertical_plate_laminar_nusselt`](#churchill_chu_vertical_plate_laminar_nusselt) | `rm_htconv_churchill_chu_vertical_plate_laminar_nusselt` | `ra, pr` |
| [`churchill_chu_vertical_plate_nusselt`](#churchill_chu_vertical_plate_nusselt) | `rm_htconv_churchill_chu_vertical_plate_nusselt` | `ra, pr` |
| [`churchill_ozoe_flat_plate_local_nusselt`](#churchill_ozoe_flat_plate_local_nusselt) | `rm_htconv_churchill_ozoe_flat_plate_local_nusselt` | `re, pr` |
| [`churchill_ozoe_heat_flux_local_nusselt`](#churchill_ozoe_heat_flux_local_nusselt) | `rm_htconv_churchill_ozoe_heat_flux_local_nusselt` | `re, pr` |
| [`churchill_sphere_natural_nusselt`](#churchill_sphere_natural_nusselt) | `rm_htconv_churchill_sphere_natural_nusselt` | `ra, pr` |
| [`colburn_nusselt`](#colburn_nusselt) | `rm_htconv_colburn_nusselt` | `re, pr` |
| [`colebrook_friction_factor`](#colebrook_friction_factor) | `rm_htconv_colebrook_friction_factor` | `re, rel_roughness` |
| [`concentric_cylinders_conductivity_ratio`](#concentric_cylinders_conductivity_ratio) | `rm_htconv_concentric_cylinders_conductivity_ratio` | `ra, pr, diameter_ratio` |
| [`concentric_spheres_conductivity_ratio`](#concentric_spheres_conductivity_ratio) | `rm_htconv_concentric_spheres_conductivity_ratio` | `ra, pr, diameter_ratio` |
| [`condensate_flow_per_width`](#condensate_flow_per_width) | `rm_htconv_condensate_flow_per_width` | `mean_coefficient, delta_t, length, latent_heat` |
| [`dittus_boelter_nusselt`](#dittus_boelter_nusselt) | `rm_htconv_dittus_boelter_nusselt` | `re, pr, heat_flow` |
| [`fand_cylinder_nusselt`](#fand_cylinder_nusselt) | `rm_htconv_fand_cylinder_nusselt` | `re, pr` |
| [`film_reynolds_number`](#film_reynolds_number) | `rm_htconv_film_reynolds_number` | `flow, liquid_viscosity` |
| [`flat_plate_laminar_average_nusselt`](#flat_plate_laminar_average_nusselt) | `rm_htconv_flat_plate_laminar_average_nusselt` | `re, pr` |
| [`flat_plate_laminar_heat_flux_local_nusselt`](#flat_plate_laminar_heat_flux_local_nusselt) | `rm_htconv_flat_plate_laminar_heat_flux_local_nusselt` | `re, pr` |
| [`flat_plate_laminar_local_nusselt`](#flat_plate_laminar_local_nusselt) | `rm_htconv_flat_plate_laminar_local_nusselt` | `re, pr` |
| [`flat_plate_mixed_average_nusselt`](#flat_plate_mixed_average_nusselt) | `rm_htconv_flat_plate_mixed_average_nusselt` | `re, pr, re_c` |
| [`flat_plate_turbulent_heat_flux_local_nusselt`](#flat_plate_turbulent_heat_flux_local_nusselt) | `rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt` | `re, pr` |
| [`flat_plate_turbulent_local_nusselt`](#flat_plate_turbulent_local_nusselt) | `rm_htconv_flat_plate_turbulent_local_nusselt` | `re, pr` |
| [`globe_dropkin_horizontal_enclosure_nusselt`](#globe_dropkin_horizontal_enclosure_nusselt) | `rm_htconv_globe_dropkin_horizontal_enclosure_nusselt` | `ra, pr` |
| [`gnielinski_nusselt`](#gnielinski_nusselt) | `rm_htconv_gnielinski_nusselt` | `re, pr, fd` |
| [`haaland_friction_factor`](#haaland_friction_factor) | `rm_htconv_haaland_friction_factor` | `re, rel_roughness` |
| [`hausen_nusselt`](#hausen_nusselt) | `rm_htconv_hausen_nusselt` | `re, pr, d_over_l` |
| [`hollands_horizontal_enclosure_nusselt`](#hollands_horizontal_enclosure_nusselt) | `rm_htconv_hollands_horizontal_enclosure_nusselt` | `ra` |
| [`horizontal_plate_lower_hot_nusselt`](#horizontal_plate_lower_hot_nusselt) | `rm_htconv_horizontal_plate_lower_hot_nusselt` | `ra` |
| [`horizontal_plate_upper_hot_nusselt`](#horizontal_plate_upper_hot_nusselt) | `rm_htconv_horizontal_plate_upper_hot_nusselt` | `ra` |
| [`inclined_plate_gravity`](#inclined_plate_gravity) | `rm_htconv_inclined_plate_gravity` | `g, angle` |
| [`kuehn_goldstein_horizontal_cylinder_nusselt`](#kuehn_goldstein_horizontal_cylinder_nusselt) | `rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt` | `ra, pr` |
| [`lyon_nusselt`](#lyon_nusselt) | `rm_htconv_lyon_nusselt` | `pe` |
| [`macgregor_emery_vertical_enclosure_nusselt`](#macgregor_emery_vertical_enclosure_nusselt) | `rm_htconv_macgregor_emery_vertical_enclosure_nusselt` | `ra, pr, h_over_l` |
| [`mixed_convection_nusselt`](#mixed_convection_nusselt) | `rm_htconv_mixed_convection_nusselt` | `nu_forced, nu_natural, exponent, assisting` |
| [`nusselt_film_condensation_plate`](#nusselt_film_condensation_plate) | `rm_htconv_nusselt_film_condensation_plate` | `rl, rv, ml, kl, cpl, hfg, st, g, length, delta_t` |
| [`nusselt_film_local_coefficient`](#nusselt_film_local_coefficient) | `rm_htconv_nusselt_film_local_coefficient` | `rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t` |
| [`nusselt_film_thickness`](#nusselt_film_thickness) | `rm_htconv_nusselt_film_thickness` | `rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t` |
| [`perkins_leppert_cylinder_nusselt`](#perkins_leppert_cylinder_nusselt) | `rm_htconv_perkins_leppert_cylinder_nusselt` | `re, pr, viscosity_ratio` |
| [`petukhov_friction_factor`](#petukhov_friction_factor) | `rm_htconv_petukhov_friction_factor` | `re` |
| [`petukhov_nusselt`](#petukhov_nusselt) | `rm_htconv_petukhov_nusselt` | `re, pr, fd` |
| [`popiel_churchill_vertical_cylinder_nusselt`](#popiel_churchill_vertical_cylinder_nusselt) | `rm_htconv_popiel_churchill_vertical_cylinder_nusselt` | `ra, pr, l_over_d` |
| [`rectangular_hydraulic_diameter`](#rectangular_hydraulic_diameter) | `rm_htconv_rectangular_hydraulic_diameter` | `width, height` |
| [`richardson_number`](#richardson_number) | `rm_htconv_richardson_number` | `gr, re` |
| [`rohsenow_excess_temperature`](#rohsenow_excess_temperature) | `rm_htconv_rohsenow_excess_temperature` | `rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heat_flux` |
| [`rohsenow_heat_flux`](#rohsenow_heat_flux) | `rm_htconv_rohsenow_heat_flux` | `rl, rv, ml, kl, cpl, hfg, st, g, csf, n, delta_t` |
| [`sanitjai_goldstein_cylinder_nusselt`](#sanitjai_goldstein_cylinder_nusselt) | `rm_htconv_sanitjai_goldstein_cylinder_nusselt` | `re, pr` |
| [`seban_shimazaki_nusselt`](#seban_shimazaki_nusselt) | `rm_htconv_seban_shimazaki_nusselt` | `pe` |
| [`shah_entry_mean_nusselt_t`](#shah_entry_mean_nusselt_t) | `rm_htconv_shah_entry_mean_nusselt_t` | `re, pr, d_over_l` |
| [`shah_london_rectangular_nusselt_h1`](#shah_london_rectangular_nusselt_h1) | `rm_htconv_shah_london_rectangular_nusselt_h1` | `aspect` |
| [`shah_london_rectangular_nusselt_t`](#shah_london_rectangular_nusselt_t) | `rm_htconv_shah_london_rectangular_nusselt_t` | `aspect` |
| [`sieder_tate_laminar_nusselt`](#sieder_tate_laminar_nusselt) | `rm_htconv_sieder_tate_laminar_nusselt` | `re, pr, d_over_l, viscosity_ratio` |
| [`sieder_tate_turbulent_nusselt`](#sieder_tate_turbulent_nusselt) | `rm_htconv_sieder_tate_turbulent_nusselt` | `re, pr, viscosity_ratio` |
| [`skupinski_nusselt`](#skupinski_nusselt) | `rm_htconv_skupinski_nusselt` | `pe` |
| [`swamee_jain_friction_factor`](#swamee_jain_friction_factor) | `rm_htconv_swamee_jain_friction_factor` | `re, rel_roughness` |
| [`tube_bank_max_velocity_ratio`](#tube_bank_max_velocity_ratio) | `rm_htconv_tube_bank_max_velocity_ratio` | `layout, st_over_d, sl_over_d` |
| [`unheated_start_laminar_factor`](#unheated_start_laminar_factor) | `rm_htconv_unheated_start_laminar_factor` | `xi_over_x` |
| [`unheated_start_turbulent_factor`](#unheated_start_turbulent_factor) | `rm_htconv_unheated_start_turbulent_factor` | `xi_over_x` |
| [`vdi_laminar_mean_nusselt_t`](#vdi_laminar_mean_nusselt_t) | `rm_htconv_vdi_laminar_mean_nusselt_t` | `re, pr, d_over_l` |
| [`whitaker_sphere_nusselt`](#whitaker_sphere_nusselt) | `rm_htconv_whitaker_sphere_nusselt` | `re, pr, viscosity_ratio` |
| [`zuber_critical_heat_flux`](#zuber_critical_heat_flux) | `rm_htconv_zuber_critical_heat_flux` | `rl, rv, ml, kl, cpl, hfg, st, g, constant` |
| [`zuber_large_plate_constant`](#zuber_large_plate_constant) | `rm_htconv_zuber_large_plate_constant` | none |
| [`zukauskas_cylinder_nusselt`](#zukauskas_cylinder_nusselt) | `rm_htconv_zukauskas_cylinder_nusselt` | `re, pr, pr_wall` |
| [`zukauskas_row_correction`](#zukauskas_row_correction) | `rm_htconv_zukauskas_row_correction` | `layout, rows` |
| [`zukauskas_tube_bank_nusselt`](#zukauskas_tube_bank_nusselt) | `rm_htconv_zukauskas_tube_bank_nusselt` | `layout, re, pr, pr_wall, st_over_sl` |

### `dittus_boelter_nusselt`

- **In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

- **Call:** `ricemath.htconv.dittus_boelter_nusselt(re, pr, heat_flow)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number of the flow, based on the inner diameter | Must be finite and greater than 0. Good range: 10 000 or more. |
  | `pr` | double or single | none | Prandtl number of the fluid | Must be finite and greater than 0. Good range: 0.6 to 160. |
  | `heat_flow` | integer value | none | `0` if the wall heats the fluid, or `1` if the fluid gives heat to the wall | - |

- **Result:** A struct. `value` is the Nusselt number, based on the inner diameter. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `re` or `pr` is not finite or is not greater than 0, or when the result is not a finite positive number. Correct the input. Or use `[r, err] = ricemath_htconv_call('dittus_boelter_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.dittus_boelter_nusselt(50000, 3, 0);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  204.999282666 range 0
  ```
- **Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power 0.4 (heating) or 0.3 (cooling).

### `gnielinski_nusselt`

- **In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

- **Call:** `ricemath.htconv.gnielinski_nusselt(re, pr, fd)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 3 000 to 5 000 000. |
  | `pr` | double or single | none | Prandtl number | Must be finite and greater than 0. Good range: 0.5 to 2 000. |
  | `fd` | double or single | none | Darcy friction factor of the tube (not the Fanning factor) | Must be finite and greater than 0. |

- **Result:** A struct. `value` is the Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `re`, `pr` or `fd` is not finite or is not greater than 0, when `re` is 1 000 or less, or when the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('gnielinski_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.gnielinski_nusselt(50000, 3, 0.02);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  217.990507107 range 0
  ```
- **Method:** Uses the Gnielinski formula, which is built from the friction factor, the Reynolds number minus 1 000, and the Prandtl number.

### `petukhov_friction_factor`

- **In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

- **Call:** `ricemath.htconv.petukhov_friction_factor(re)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 3 000 to 5 000 000. |

- **Result:** A struct. `value` is the Darcy friction factor (dimensionless). `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `re` is not finite or is not greater than 0, or when 0.790 times the natural logarithm of `re`, minus 1.64, is not greater than zero. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('petukhov_friction_factor', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.petukhov_friction_factor(50000);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  0.0209576466731 range 0
  ```
- **Method:** Uses the Petukhov formula, one over the square of (0.790 times the natural logarithm of `re`, minus 1.64).

### `sieder_tate_turbulent_nusselt`

- **In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

- **Call:** `ricemath.htconv.sieder_tate_turbulent_nusselt(re, pr, viscosity_ratio)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 10 000 or more. |
  | `pr` | double or single | none | Prandtl number of the bulk fluid | Must be finite and greater than 0. Good range: 0.7 to 16 700. |
  | `viscosity_ratio` | double or single | none | viscosity of the bulk fluid divided by the viscosity at the wall | Must be finite and greater than 0. |

- **Result:** A struct. `value` is the Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('sieder_tate_turbulent_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.sieder_tate_turbulent_nusselt(50000, 3, 1.1);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  226.660144754 range 0
  ```
- **Method:** Multiplies 0.027, the Reynolds number to the power 0.8, the Prandtl number to the power one third and the viscosity ratio to the power 0.14.

### `colburn_nusselt`

- **In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

- **Call:** `ricemath.htconv.colburn_nusselt(re, pr)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 10 000 or more. |
  | `pr` | double or single | none | Prandtl number | Must be finite and greater than 0. Good range: 0.7 to 160. |

- **Result:** A struct. `value` is the Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('colburn_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.colburn_nusselt(50000, 3);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  190.521616524 range 0
  ```
- **Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power one third.

### `petukhov_nusselt`

- **In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

- **Call:** `ricemath.htconv.petukhov_nusselt(re, pr, fd)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 10 000 to 5 000 000. |
  | `pr` | double or single | none | Prandtl number | Must be finite and greater than 0. Good range: 0.5 to 2 000. |
  | `fd` | double or single | none | Darcy friction factor (not the Fanning factor) | Must be finite and greater than 0. |

- **Result:** A struct. `value` is the Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `re`, `pr` or `fd` is not finite or is not greater than 0, or the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('petukhov_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.petukhov_nusselt(50000, 3, 0.02);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  213.571381763 range 0
  ```
- **Method:** Uses the Petukhov formula, which is built from the friction factor, the Reynolds number and the Prandtl number.

### `hausen_nusselt`

- **In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

- **Call:** `ricemath.htconv.hausen_nusselt(re, pr, d_over_l)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 2 300 or less. |
  | `pr` | double or single | none | Prandtl number | Must be finite and greater than 0. |
  | `d_over_l` | double or single | none | inner diameter divided by tube length (both in the same unit) | Must be finite and 0 or more. With 0 you get the long-tube value 3.66. |

- **Result:** A struct. `value` is the mean Nusselt number over the tube length. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `re` or `pr` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('hausen_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.hausen_nusselt(50000, 3, 0.01);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  19.7138774834 range 1
  ```
- **Method:** Adds an entry-length term to the long-tube value 3.66, as in the Hausen formula.

### `sieder_tate_laminar_nusselt`

- **In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

- **Call:** `ricemath.htconv.sieder_tate_laminar_nusselt(re, pr, d_over_l, viscosity_ratio)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 2 300 or less. |
  | `pr` | double or single | none | Prandtl number | Must be finite and greater than 0. Good range: 0.48 to 16 700. |
  | `d_over_l` | double or single | none | inner diameter divided by tube length | Must be finite and 0 or more. |
  | `viscosity_ratio` | double or single | none | bulk viscosity divided by wall viscosity | Must be finite and greater than 0. Good range: 0.0044 to 9.75. |

- **Result:** A struct. `value` is the mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0, or when `d_over_l` is 0 (the formula gives no positive value). It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('sieder_tate_laminar_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.sieder_tate_laminar_nusselt(50000, 3, 0.01, 1.1);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  21.577692835 range 1
  ```
- **Method:** Multiplies 1.86, the cube root of the product of Reynolds number, Prandtl number and `d_over_l`, and the viscosity ratio to the power 0.14.

### `flat_plate_laminar_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

- **Call:** `ricemath.htconv.flat_plate_laminar_local_nusselt(re, pr)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number at the spot, based on the distance from the front edge of the plate | Must be finite and greater than 0. Good range: 500 000 or less. |
  | `pr` | double or single | none | Prandtl number at the film temperature | Must be finite and greater than 0. Good range: 0.6 or more. |

- **Result:** A struct. `value` is the local Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('flat_plate_laminar_local_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.flat_plate_laminar_local_nusselt(50000, 3);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  107.068940247 range 0
  ```
- **Method:** Multiplies 0.332, the square root of the Reynolds number and the cube root of the Prandtl number.

### `flat_plate_laminar_average_nusselt`

- **In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

- **Call:** `ricemath.htconv.flat_plate_laminar_average_nusselt(re, pr)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number based on the plate length | Must be finite and greater than 0. Good range: 500 000 or less. |
  | `pr` | double or single | none | Prandtl number at the film temperature | Must be finite and greater than 0. Good range: 0.6 or more. |

- **Result:** A struct. `value` is the mean Nusselt number of the plate. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('flat_plate_laminar_average_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.flat_plate_laminar_average_nusselt(50000, 3);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  214.137880494 range 0
  ```
- **Method:** Multiplies 0.664, the square root of the Reynolds number and the cube root of the Prandtl number.

### `flat_plate_turbulent_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

- **Call:** `ricemath.htconv.flat_plate_turbulent_local_nusselt(re, pr)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number at the spot, based on the distance from the front edge | Must be finite and greater than 0. Good range: 500 000 to 100 000 000. |
  | `pr` | double or single | none | Prandtl number at the film temperature | Must be finite and greater than 0. Good range: 0.6 to 60. |

- **Result:** A struct. `value` is the local Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('flat_plate_turbulent_local_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.flat_plate_turbulent_local_nusselt(50000, 3);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  245.193036918 range 1
  ```
- **Method:** Multiplies 0.0296, the Reynolds number to the power 0.8 and the cube root of the Prandtl number.

### `flat_plate_mixed_average_nusselt`

- **In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

- **Call:** `ricemath.htconv.flat_plate_mixed_average_nusselt(re, pr, re_c)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number based on the plate length | Must be finite and greater than 0. Good range: from `re_c` up to 100 000 000. |
  | `pr` | double or single | none | Prandtl number at the film temperature | Must be finite and greater than 0. Good range: 0.6 to 60. |
  | `re_c` | double or single | none | Reynolds number where the flow turns rough | Must be finite and greater than 0. Often 500 000. Good range: 100 000 to 3 000 000. |

- **Result:** A struct. `value` is the mean Nusselt number of the plate. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `re`, `pr` or `re_c` is not finite or is not greater than 0, or when the computed mean Nusselt number is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('flat_plate_mixed_average_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.flat_plate_mixed_average_nusselt(1e+06, 3, 500000);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  2110.32654059 range 0
  ```
- **Method:** Joins the smooth part and the rough part of the plate with one formula for the mean.

### `churchill_ozoe_flat_plate_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

- **Call:** `ricemath.htconv.churchill_ozoe_flat_plate_local_nusselt(re, pr)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number at the spot, based on the distance from the front edge | Must be finite and greater than 0. Good range: 500 000 or less. |
  | `pr` | double or single | none | Prandtl number at the film temperature | Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more. |

- **Result:** A struct. `value` is the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('churchill_ozoe_flat_plate_local_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.churchill_ozoe_flat_plate_local_nusselt(50000, 3);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  107.58833755 range 0
  ```
- **Method:** Uses the Churchill and Ozoe formula, which fits all Prandtl numbers with one curve.

### `churchill_bernstein_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

- **Call:** `ricemath.htconv.churchill_bernstein_cylinder_nusselt(re, pr)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number, based on the cylinder diameter | Must be finite and greater than 0. |
  | `pr` | double or single | none | Prandtl number | Must be finite and greater than 0. Good range: `re` times `pr` must be 0.2 or more. |

- **Result:** A struct. `value` is the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('churchill_bernstein_cylinder_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.churchill_bernstein_cylinder_nusselt(50000, 3);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  238.649573937 range 0
  ```
- **Method:** Uses the Churchill and Bernstein formula, which fits all flow speeds with one curve.

### `zukauskas_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

- **Call:** `ricemath.htconv.zukauskas_cylinder_nusselt(re, pr, pr_wall)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number, based on the cylinder diameter | Must be finite and greater than 0. Good range: 1 to 1 000 000. |
  | `pr` | double or single | none | Prandtl number of the stream | Must be finite and greater than 0. Good range: 0.7 to 500. |
  | `pr_wall` | double or single | none | Prandtl number at the wall temperature | Must be finite and greater than 0. |

- **Result:** A struct. `value` is the mean Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `re`, `pr` or `pr_wall` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('zukauskas_cylinder_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.zukauskas_cylinder_nusselt(50000, 3, 2.5);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  269.578669997 range 0
  ```
- **Method:** Multiplies a constant, a power of the Reynolds number and a power of the Prandtl number, taken from a table for the flow range, and a factor for `pr` over `pr_wall`.

### `whitaker_sphere_nusselt`

- **In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

- **Call:** `ricemath.htconv.whitaker_sphere_nusselt(re, pr, viscosity_ratio)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number, based on the sphere diameter | Must be finite and greater than 0. Good range: 3.5 to 76 000. |
  | `pr` | double or single | none | Prandtl number | Must be finite and greater than 0. Good range: 0.71 to 380. |
  | `viscosity_ratio` | double or single | none | viscosity of the stream divided by viscosity at the wall | Must be finite and greater than 0. Good range: 1 to 3.2. |

- **Result:** A struct. `value` is the mean Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('whitaker_sphere_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.whitaker_sphere_nusselt(50000, 3, 1.1);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  273.566271758 range 0
  ```
- **Method:** Uses the Whitaker formula: 2 plus a sum of two powers of the Reynolds number, times a power of the Prandtl number and a power of the viscosity ratio.

### `zukauskas_tube_bank_nusselt`

- **In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

- **Call:** `ricemath.htconv.zukauskas_tube_bank_nusselt(layout, re, pr, pr_wall, st_over_sl)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layout` | integer value | none | `0` (tubes in straight lines) or `1` (tubes in a zigzag) | - |
  | `re` | double or single | none | Reynolds number, based on the tube diameter and the largest velocity in the bank | Must be finite and greater than 0. Good range: 10 to 2 000 000. |
  | `pr` | double or single | none | Prandtl number of the bulk fluid | Must be finite and greater than 0. Good range: 0.7 to 500. |
  | `pr_wall` | double or single | none | Prandtl number at the wall | Must be finite and greater than 0. |
  | `st_over_sl` | double or single | none | the pitch across the flow divided by the pitch along the flow | Must be finite and greater than 0. For aligned tubes, 0.7 or more. |

- **Result:** A struct. `value` is the mean Nusselt number for a bank of 20 rows or more. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `re`, `pr`, `pr_wall` or `st_over_sl` is not finite or is not greater than 0, or when the result is not a finite positive number. Correct the input. Or use `[r, err] = ricemath_htconv_call('zukauskas_tube_bank_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.zukauskas_tube_bank_nusselt(1, 50000, 3, 2.5, 1.2);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  372.259045435 range 0
  ```
- **Method:** Multiplies a constant and a power of the Reynolds number, taken from a table for the layout, by a power of the Prandtl number and a factor for `pr` over `pr_wall`.

### `zukauskas_row_correction`

- **In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

- **Call:** `ricemath.htconv.zukauskas_row_correction(layout, rows)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layout` | integer value | none | `0` or `1` | - |
  | `rows` | integer value | none | the number of tube rows along the flow. A whole number from 1 to 4 294 967 295 (the `u32` limit) | no unit. With 20 or more, the factor is 1. |

- **Result:** A struct. `value` is the factor (dimensionless, 1 or less). It has no range flag. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `rows` is 0. Correct the input. Or use `[r, err] = ricemath_htconv_call('zukauskas_row_correction', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.zukauskas_row_correction(1, 5);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  0.92 range 0
  ```
- **Method:** Reads the factor from a table of row counts and interpolates in a straight line between the table points.

### `tube_bank_max_velocity_ratio`

- **In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

- **Call:** `ricemath.htconv.tube_bank_max_velocity_ratio(layout, st_over_d, sl_over_d)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layout` | integer value | none | `0` or `1` | - |
  | `st_over_d` | double or single | none | the pitch across the flow divided by the tube diameter | Must be finite and greater than 1. |
  | `sl_over_d` | double or single | none | the pitch along the flow divided by the tube diameter | Must be finite and greater than 0. For a staggered bank, the diagonal pitch must also be greater than 1 tube diameter. |

- **Result:** A struct. `value` is the ratio of the largest speed to the approach speed (dimensionless). It has no range flag. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `st_over_d` is not finite or is 1 or less, when `sl_over_d` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('tube_bank_max_velocity_ratio', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.tube_bank_max_velocity_ratio(1, 1.5, 1.25);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  3 range 0
  ```
- **Method:** Divides the pitch across the flow by the free gap, and for a staggered bank uses the smaller diagonal gap if it is the narrowest one.

### `churchill_chu_vertical_plate_nusselt`

- **In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

- **Call:** `ricemath.htconv.churchill_chu_vertical_plate_nusselt(ra, pr)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | double or single | none | Rayleigh number, based on the plate height and the film temperature | Must be finite and 0 or more. Good range: 1 000 000 000 000 (10^12) or less. |
  | `pr` | double or single | none | Prandtl number | Must be finite and greater than 0. |

- **Result:** A struct. `value` is the mean Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('churchill_chu_vertical_plate_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.churchill_chu_vertical_plate_nusselt(1e+08, 3);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  71.1290431398 range 0
  ```
- **Method:** Uses the Churchill and Chu formula, one curve for the whole range of Rayleigh numbers.

### `churchill_chu_vertical_plate_laminar_nusselt`

- **In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

- **Call:** `ricemath.htconv.churchill_chu_vertical_plate_laminar_nusselt(ra, pr)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | double or single | none | Rayleigh number, based on the plate height and the film temperature | Must be finite and 0 or more. Good range: 1 000 000 000 (10^9) or less. |
  | `pr` | double or single | none | Prandtl number | Must be finite and greater than 0. |

- **Result:** A struct. `value` is the mean Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('churchill_chu_vertical_plate_laminar_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.churchill_chu_vertical_plate_laminar_nusselt(1e+08, 3);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  59.0894230281 range 0
  ```
- **Method:** Uses the laminar form of the Churchill and Chu formula.

### `churchill_chu_horizontal_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

- **Call:** `ricemath.htconv.churchill_chu_horizontal_cylinder_nusselt(ra, pr)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | double or single | none | Rayleigh number, based on the cylinder diameter and the film temperature | Must be finite and 0 or more. Good range: 10^12 or less. |
  | `pr` | double or single | none | Prandtl number | Must be finite and greater than 0. |

- **Result:** A struct. `value` is the mean Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('churchill_chu_horizontal_cylinder_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.churchill_chu_horizontal_cylinder_nusselt(1e+08, 3);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  66.6636199357 range 0
  ```
- **Method:** Uses the Churchill and Chu formula for a horizontal cylinder.

### `churchill_sphere_natural_nusselt`

- **In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

- **Call:** `ricemath.htconv.churchill_sphere_natural_nusselt(ra, pr)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | double or single | none | Rayleigh number, based on the sphere diameter and the film temperature | Must be finite and 0 or more. Good range: 10^11 or less. |
  | `pr` | double or single | none | Prandtl number | Must be finite and greater than 0. Good range: 0.7 or more. |

- **Result:** A struct. `value` is the mean Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('churchill_sphere_natural_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.churchill_sphere_natural_nusselt(1e+08, 3);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  53.5098808621 range 0
  ```
- **Method:** Uses the Churchill formula for a sphere: 2 plus a term in the Rayleigh number and the Prandtl number.

### `horizontal_plate_upper_hot_nusselt`

- **In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

- **Call:** `ricemath.htconv.horizontal_plate_upper_hot_nusselt(ra)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | double or single | none | Rayleigh number, based on the plate area divided by the plate perimeter | Must be finite and 0 or more. Good range: 10 000 to 10^11. |

- **Result:** A struct. `value` is the mean Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('horizontal_plate_upper_hot_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.horizontal_plate_upper_hot_nusselt(1e+08);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  69.6238325042 range 0
  ```
- **Method:** Uses power laws of the Rayleigh number, one for the smooth range and one for the rough range.

### `horizontal_plate_lower_hot_nusselt`

- **In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

- **Call:** `ricemath.htconv.horizontal_plate_lower_hot_nusselt(ra)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | double or single | none | Rayleigh number, based on the plate area divided by the plate perimeter | Must be finite and 0 or more. Good range: 100 000 to 10^10. |

- **Result:** A struct. `value` is the mean Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('horizontal_plate_lower_hot_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.horizontal_plate_lower_hot_nusselt(1e+08);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  27 range 0
  ```
- **Method:** Multiplies 0.27 and the fourth root of the Rayleigh number.

### `hollands_horizontal_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

- **Call:** `ricemath.htconv.hollands_horizontal_enclosure_nusselt(ra)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | double or single | none | Rayleigh number, based on the gap between the plates | Must be finite and 0 or more. Good range: 100 000 or less. Below about 1 708 the result is 1 (heat moves only by conduction). |

- **Result:** A struct. `value` is the Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('hollands_horizontal_enclosure_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.hollands_horizontal_enclosure_nusselt(1e+08);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  27.2295284244 range 3
  ```
- **Method:** Uses the Hollands formula, a sum of terms in the Rayleigh number.

### `globe_dropkin_horizontal_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

- **Call:** `ricemath.htconv.globe_dropkin_horizontal_enclosure_nusselt(ra, pr)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | double or single | none | Rayleigh number, based on the gap between the plates | Must be finite and 0 or more. Good range: 300 000 to 7 000 000 000. |
  | `pr` | double or single | none | Prandtl number | Must be finite and greater than 0. |

- **Result:** A struct. `value` is the Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0, or when `ra` is 0. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('globe_dropkin_horizontal_enclosure_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.globe_dropkin_horizontal_enclosure_nusselt(1e+08, 3);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  34.739433354 range 0
  ```
- **Method:** Multiplies 0.069, the cube root of the Rayleigh number and the Prandtl number to the power 0.074.

### `catton_vertical_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

- **Call:** `ricemath.htconv.catton_vertical_enclosure_nusselt(ra, pr, h_over_l)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | double or single | none | Rayleigh number, based on the gap between the plates | Must be finite and 0 or more. Good range: `ra` at most 10^10 and `ra * pr / (0.2 + pr)` at least 1 000. |
  | `pr` | double or single | none | Prandtl number | Must be finite and greater than 0. Good range: 0.001 to 100 000. |
  | `h_over_l` | double or single | none | height of the layer divided by the gap | Must be finite and greater than 0. Good range: 1 to 10. |

- **Result:** A struct. `value` is the Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('catton_vertical_enclosure_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.catton_vertical_enclosure_nusselt(1e+08, 3, 10);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  21.1142003505 range 0
  ```
- **Method:** Uses the Catton formula, which joins a low-flow and a high-flow form.

### `macgregor_emery_vertical_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

- **Call:** `ricemath.htconv.macgregor_emery_vertical_enclosure_nusselt(ra, pr, h_over_l)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | double or single | none | Rayleigh number, based on the gap between the plates | Must be finite and 0 or more. Good range: 10 000 to 10 000 000. |
  | `pr` | double or single | none | Prandtl number | Must be finite and greater than 0. Good range: 1 to 20 000. |
  | `h_over_l` | double or single | none | height of the layer divided by the gap | Must be finite and greater than 0. Good range: 10 to 40. |

- **Result:** A struct. `value` is the Nusselt number. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('macgregor_emery_vertical_enclosure_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.macgregor_emery_vertical_enclosure_nusselt(1e+08, 3, 10);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  21.3292087861 range 3
  ```
- **Method:** Multiplies a constant, a power of the Rayleigh number, a power of the Prandtl number and a power of the height over gap.

### `concentric_cylinders_conductivity_ratio`

- **In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

- **Call:** `ricemath.htconv.concentric_cylinders_conductivity_ratio(ra, pr, diameter_ratio)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | double or single | none | Rayleigh number, based on the gap width | Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_c`, not this input directly; see below. |
  | `pr` | double or single | none | Prandtl number | Must be finite and greater than 0. |
  | `diameter_ratio` | double or single | none | outer diameter divided by inner diameter | Must be finite and greater than 1. |

- **Result:** A struct. `value` is the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('concentric_cylinders_conductivity_ratio', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.concentric_cylinders_conductivity_ratio(1e+08, 3, 2);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  22.4251824627 range 3
  ```
- **Method:** Uses the Raithby-Hollands cylinder formula with an effective Rayleigh number.

### `concentric_spheres_conductivity_ratio`

- **In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

- **Call:** `ricemath.htconv.concentric_spheres_conductivity_ratio(ra, pr, diameter_ratio)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | double or single | none | Rayleigh number, based on the gap width | Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_s`, not this input directly; see below. |
  | `pr` | double or single | none | Prandtl number | Must be finite and greater than 0. |
  | `diameter_ratio` | double or single | none | outer diameter divided by inner diameter | Must be finite and greater than 1. |

- **Result:** A struct. `value` is the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('concentric_spheres_conductivity_ratio', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.concentric_spheres_conductivity_ratio(1e+08, 3, 2);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  19.5488921702 range 3
  ```
- **Method:** Uses the Raithby-Hollands sphere formula with an effective Rayleigh number.

### `haaland_friction_factor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `ricemath.htconv.haaland_friction_factor(re, rel_roughness)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number on the inner diameter | finite and greater than zero. Validity range: 4 000 to 10^8. |
  | `rel_roughness` | double or single | none | wall roughness height divided by inner diameter | finite and at least zero. Validity range: 0 to 0.05. |

- **Result:** A struct. `value` is the Darcy friction factor (no unit). `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('haaland_friction_factor', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.haaland_friction_factor(50000, 0.001);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  0.0237295035777 range 0
  ```
- **Method:** Uses the explicit Haaland formula.

### `swamee_jain_friction_factor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `ricemath.htconv.swamee_jain_friction_factor(re, rel_roughness)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number on the inner diameter | finite and greater than zero. Validity range: 5 000 to 10^8. |
  | `rel_roughness` | double or single | none | wall roughness height divided by inner diameter | finite and at least zero. Validity range: 0.000001 to 0.05. |

- **Result:** A struct. `value` is the Darcy friction factor (no unit). `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('swamee_jain_friction_factor', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.swamee_jain_friction_factor(50000, 0.001);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  0.0241809020299 range 0
  ```
- **Method:** Uses the explicit Swamee-Jain formula.

### `colebrook_friction_factor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `ricemath.htconv.colebrook_friction_factor(re, rel_roughness)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number on the inner diameter | finite and greater than zero. Validity range: 4 000 to 10^8. |
  | `rel_roughness` | double or single | none | wall roughness height divided by inner diameter | finite and at least zero. Validity range: 0 to 0.05. |

- **Result:** A struct. `value` is the Darcy friction factor (no unit). `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the solver does not converge within 50 steps. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('colebrook_friction_factor', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.colebrook_friction_factor(50000, 0.001);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  0.0240207839754 range 0
  ```
- **Method:** Solves the Colebrook equation by Newton steps, starting from the Haaland estimate.

### `vdi_laminar_mean_nusselt_t`

- **In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

- **Call:** `ricemath.htconv.vdi_laminar_mean_nusselt_t(re, pr, d_over_l)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number on the inner diameter | finite and greater than zero. Validity limit: at most 2 300. |
  | `pr` | double or single | none | Prandtl number | finite and greater than zero. Validity range: 0.1 to 1 000. |
  | `d_over_l` | double or single | none | inner diameter divided by tube length | finite and at least zero. |

- **Result:** A struct. `value` is the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('vdi_laminar_mean_nusselt_t', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.vdi_laminar_mean_nusselt_t(50000, 3, 0.01);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  25.0474551356 range 1
  ```
- **Method:** Uses the VDI entry formula for a wall at a fixed temperature.

### `shah_entry_mean_nusselt_t`

- **In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

- **Call:** `ricemath.htconv.shah_entry_mean_nusselt_t(re, pr, d_over_l)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number on the inner diameter | finite and greater than zero. Validity limit: at most 2 300. |
  | `pr` | double or single | none | Prandtl number | finite and greater than zero. |
  | `d_over_l` | double or single | none | inner diameter divided by tube length | finite and at least zero. |

- **Result:** A struct. `value` is the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('shah_entry_mean_nusselt_t', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.shah_entry_mean_nusselt_t(50000, 3, 0.01);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  17.7871350172 range 1
  ```
- **Method:** Uses the three Shah entry formulas, selected by the inverse of the Graetz number.

### `shah_london_rectangular_nusselt_t`

- **In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

- **Call:** `ricemath.htconv.shah_london_rectangular_nusselt_t(aspect)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aspect` | double or single | none | shorter side divided by longer side | finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates. |

- **Result:** A struct. `value` is the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('shah_london_rectangular_nusselt_t', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.shah_london_rectangular_nusselt_t(0.5);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  3.388736875 range 0
  ```
- **Method:** Uses the Shah-London polynomial for this wall condition.

### `shah_london_rectangular_nusselt_h1`

- **In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

- **Call:** `ricemath.htconv.shah_london_rectangular_nusselt_h1(aspect)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aspect` | double or single | none | shorter side divided by longer side | finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates. |

- **Result:** A struct. `value` is the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('shah_london_rectangular_nusselt_h1', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.shah_london_rectangular_nusselt_h1(0.5);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  4.12581220312 range 0
  ```
- **Method:** Uses the Shah-London polynomial for this wall condition.

### `rectangular_hydraulic_diameter`

- **In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

- **Call:** `ricemath.htconv.rectangular_hydraulic_diameter(width, height)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | double or single | length, any unit; same unit for both | duct width | finite and greater than zero. |
  | `height` | double or single | length, any unit; same unit for both | duct height | finite and greater than zero. |

- **Result:** A struct. `value` is the hydraulic diameter in the same unit as the inputs, without an struct wrapper. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('rectangular_hydraulic_diameter', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.rectangular_hydraulic_diameter(0.2, 0.1);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  0.133333333333 range 0
  ```
- **Method:** Divides twice the width times the height by their sum.

### `seban_shimazaki_nusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `ricemath.htconv.seban_shimazaki_nusselt(pe)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pe` | double or single | none | Péclet number on the inner diameter | finite and at least zero. Validity range: 100 to 10 000. |

- **Result:** A struct. `value` is the Nusselt number (no unit). `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('seban_shimazaki_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.seban_shimazaki_nusselt(500);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  8.60674976477 range 0
  ```
- **Method:** Uses the Seban-Shimazaki formula, 5 plus 0.025 times Pe to the power 0.8.

### `skupinski_nusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `ricemath.htconv.skupinski_nusselt(pe)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pe` | double or single | none | Péclet number on the inner diameter | finite and at least zero. Validity range: 100 to 10 000. |

- **Result:** A struct. `value` is the Nusselt number (no unit). `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('skupinski_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.skupinski_nusselt(500);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  7.97660268789 range 0
  ```
- **Method:** Uses the Skupinski formula, 4.82 plus 0.0185 times Pe to the power 0.827.

### `lyon_nusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `ricemath.htconv.lyon_nusselt(pe)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pe` | double or single | none | Péclet number on the inner diameter | finite and at least zero. Validity range: 100 to 10 000. |

- **Result:** A struct. `value` is the Nusselt number (no unit). `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('lyon_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.lyon_nusselt(500);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  10.6067497648 range 0
  ```
- **Method:** Uses the Lyon formula, 7 plus 0.025 times Pe to the power 0.8.

### `flat_plate_laminar_heat_flux_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

- **Call:** `ricemath.htconv.flat_plate_laminar_heat_flux_local_nusselt(re, pr)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number on the distance from the front edge to the spot | finite and greater than zero. |
  | `pr` | double or single | none | Prandtl number at the film temperature | finite and greater than zero. |

- **Result:** A struct. `value` is the Nusselt number (no unit). It describes the spot, not the mean over the plate. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('flat_plate_laminar_heat_flux_local_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.flat_plate_laminar_heat_flux_local_nusselt(50000, 3);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  146.091054012 range 0
  ```
- **Method:** Multiplies 0.453 by the square root of Re and the cube root of Pr.

### `flat_plate_turbulent_heat_flux_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

- **Call:** `ricemath.htconv.flat_plate_turbulent_heat_flux_local_nusselt(re, pr)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number on the distance from the front edge to the spot | finite and greater than zero. |
  | `pr` | double or single | none | Prandtl number at the film temperature | finite and greater than zero. |

- **Result:** A struct. `value` is the Nusselt number (no unit). It describes the spot, not the mean over the plate. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('flat_plate_turbulent_heat_flux_local_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.flat_plate_turbulent_heat_flux_local_nusselt(50000, 3);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  255.133295172 range 1
  ```
- **Method:** Multiplies 0.0308 by Re to the power 0.8 and the cube root of Pr.

### `churchill_ozoe_heat_flux_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

- **Call:** `ricemath.htconv.churchill_ozoe_heat_flux_local_nusselt(re, pr)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number on the distance from the front edge to the spot | finite and greater than zero. |
  | `pr` | double or single | none | Prandtl number at the film temperature | finite and greater than zero. |

- **Result:** A struct. `value` is the Nusselt number (no unit). It describes the spot, not the mean over the plate. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('churchill_ozoe_heat_flux_local_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.churchill_ozoe_heat_flux_local_nusselt(50000, 3);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  148.395952476 range 0
  ```
- **Method:** Uses the Churchill-Ozoe formula for a fixed heat flux.

### `unheated_start_laminar_factor`

- **In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

- **Call:** `ricemath.htconv.unheated_start_laminar_factor(xi_over_x)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xi_over_x` | double or single | none | unheated length divided by distance from the front edge to the spot | finite, at least zero, and less than 1. Both lengths use the same unit. |

- **Result:** A struct. `value` is a factor with no unit, without an struct wrapper. Zero unheated length gives 1. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('unheated_start_laminar_factor', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.unheated_start_laminar_factor(0.5);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  1.35115971716 range 0
  ```
- **Method:** Uses the laminar unheated-start power correction.

### `unheated_start_turbulent_factor`

- **In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

- **Call:** `ricemath.htconv.unheated_start_turbulent_factor(xi_over_x)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xi_over_x` | double or single | none | unheated length divided by distance from the front edge to the spot | finite, at least zero, and less than 1. Both lengths use the same unit. |

- **Result:** A struct. `value` is a factor with no unit, without an struct wrapper. Zero unheated length gives 1. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('unheated_start_turbulent_factor', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.unheated_start_turbulent_factor(0.5);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  1.08903485429 range 0
  ```
- **Method:** Uses the turbulent unheated-start power correction.

### `fand_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

- **Call:** `ricemath.htconv.fand_cylinder_nusselt(re, pr)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number on the cylinder diameter | finite and greater than zero. Validity range: 0.1 to 100 000. |
  | `pr` | double or single | none | Prandtl number | finite and greater than zero. |

- **Result:** A struct. `value` is the Nusselt number (no unit). It is the mean around the cylinder. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('fand_cylinder_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.fand_cylinder_nusselt(50000, 3);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  217.01588164 range 0
  ```
- **Method:** Uses the Fand cylinder formula.

### `perkins_leppert_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

- **Call:** `ricemath.htconv.perkins_leppert_cylinder_nusselt(re, pr, viscosity_ratio)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number on the cylinder diameter | finite and greater than zero. Validity range: 2 000 to 120 000. |
  | `pr` | double or single | none | Prandtl number | finite and greater than zero. Validity range: 1 to 7. |
  | `viscosity_ratio` | double or single | none | viscosity in the main flow divided by viscosity at the wall | finite and greater than zero. |

- **Result:** A struct. `value` is the Nusselt number (no unit). It is the mean around the cylinder. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('perkins_leppert_cylinder_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.perkins_leppert_cylinder_nusselt(50000, 3, 1.1);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  356.144628063 range 0
  ```
- **Method:** Uses the Perkins-Leppert formula with the free-stream to wall viscosity ratio.

### `sanitjai_goldstein_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

- **Call:** `ricemath.htconv.sanitjai_goldstein_cylinder_nusselt(re, pr)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | double or single | none | Reynolds number on the cylinder diameter | finite and greater than zero. Validity range: 2 000 to 90 000. |
  | `pr` | double or single | none | Prandtl number | finite and greater than zero. Validity range: 0.7 to 176. |

- **Result:** A struct. `value` is the Nusselt number (no unit). It is the mean around the cylinder. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('sanitjai_goldstein_cylinder_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.sanitjai_goldstein_cylinder_nusselt(50000, 3);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  295.620609 range 0
  ```
- **Method:** Uses the Sanitjai-Goldstein formula with a stable exponential term.

### `popiel_churchill_vertical_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

- **Call:** `ricemath.htconv.popiel_churchill_vertical_cylinder_nusselt(ra, pr, l_over_d)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | double or single | none | Rayleigh number on the cylinder height | finite and greater than zero. Validity limit: at most 10^12. |
  | `pr` | double or single | none | Prandtl number at the film temperature | finite and greater than zero. Validity range: 0.01 to 100. |
  | `l_over_d` | double or single | none | cylinder height divided by diameter | finite and greater than zero. |

- **Result:** A struct. `value` is the Nusselt number (no unit). It uses cylinder height as its length. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('popiel_churchill_vertical_cylinder_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.popiel_churchill_vertical_cylinder_nusselt(1e+08, 3, 2);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  73.3786233066 range 0
  ```
- **Method:** Multiplies the Churchill-Chu vertical plate value by the Popiel-Churchill curvature correction.

### `kuehn_goldstein_horizontal_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

- **Call:** `ricemath.htconv.kuehn_goldstein_horizontal_cylinder_nusselt(ra, pr)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | double or single | none | Rayleigh number on the cylinder diameter | finite and greater than zero. |
  | `pr` | double or single | none | Prandtl number at the film temperature | finite and greater than zero. |

- **Result:** A struct. `value` is the Nusselt number (no unit). It uses diameter as its length and has no range flag. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('kuehn_goldstein_horizontal_cylinder_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.kuehn_goldstein_horizontal_cylinder_nusselt(1e+08, 3);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  49.1592803371 range 0
  ```
- **Method:** Uses the Kuehn-Goldstein formula with a scaled power sum to avoid overflow.

### `mixed_convection_nusselt`

- **In plain words:** Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.

- **Call:** `ricemath.htconv.mixed_convection_nusselt(nu_forced, nu_natural, exponent, assisting)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu_forced` | double or single | none | Nusselt number from forced flow | finite and at least zero. |
  | `nu_natural` | double or single | none | Nusselt number from natural flow | finite and at least zero. Use the same surface and length scale for both numbers. |
  | `exponent` | double or single | none | combination power | finite and greater than zero. Validity range: 3 to 4. |
  | `assisting` | integer value | none | true if natural flow helps forced flow, false if it opposes it | no unit. |

- **Result:** A struct. `value` is the Nusselt number (no unit). If `nu_forced` is zero, it returns the natural value for either direction. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: A number is not finite, either Nusselt number is negative, or the exponent is not greater than zero. With positive forced flow and opposing flow, it fails when the natural term is at least the forced term. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('mixed_convection_nusselt', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.mixed_convection_nusselt(100, 40, 3, 1);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  102.08937444 range 0
  ```
- **Method:** Combines the Nusselt numbers with a power sum for assisting flow or a power difference for opposing flow.

### `richardson_number`

- **In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

- **Call:** `ricemath.htconv.richardson_number(gr, re)` gives the struct `r`. Use `single` inputs to get a `single` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gr` | double or single | none | Grashof number | finite and at least zero. |
  | `re` | double or single | none | Reynolds number | finite and greater than zero. Use the same length scale and fluid properties for both. |

- **Result:** A struct. `value` is the Richardson number (no unit). The validity range for the result is 0.1 to 10. `out_of_range` is the range code (0 means inside the validity range).
- **Errors:** The call throws `ricemath:htconv:invalid_input` when an input breaks its limits. It throws `ricemath:htconv:no_value` when the result is not usable. Cause: An input is not finite, `gr` is negative, or `re` is not greater than zero. A zero `gr` gives `no_value`. It also fails if the result is not finite and greater than zero. Correct the input. Or use `[r, err] = ricemath_htconv_call('richardson_number', ...)` to read `err` without a throw.
- **Example:**

  ```matlab
  r = ricemath.htconv.richardson_number(1e+06, 500);
  fprintf('%.12g range %.12g\n', r.value, r.out_of_range);
  ```

  ```text
  4 range 0
  ```
- **Method:** Divides the Grashof number by the square of the Reynolds number.

Not in this language: in_range, checked, from_f64, to_f64, abs, sqrt, cbrt, powf, exp, exp_m1, ln, ln_1p, is_nan, is_finite, batch_kernel, flat_plate_laminar_local_nusselt_batch, richardson_number_batch, petukhov_nusselt_batch, new, exact, value, std_dev, dittus_boelter_nusselt_u, dittus_boelter_nusselt_propagate

The batch functions are in the Rust library only.

These names are Rust helpers for numbers and for the checks of a result. MATLAB and Octave have their own functions for them. The `out_of_range` field replaces `in_range` and `checked`.

## Errors

A call throws an error when it cannot give a result. The error identifier is `ricemath:htconv:<kind>`. The kind is one of these:

- `invalid_input`: an input is wrong (for example not finite, or not greater than 0). The wrapper checks also use this kind (wrong class, wrong size, a count that is not an integer).
- `no_value`: the formula gives no usable number for these inputs.
- `out_of_range`, `null_pointer`, `panic`, `unknown_error`: faults of the library layer. You should not see them in normal use.
- `unknown`: the kind is not recognised.

To catch an error, use `try` and `catch` and read `err.identifier`. To avoid a throw, use the two-output form:

```matlab
[r, err] = ricemath_htconv_call('colburn_nusselt', -1, 3);
```

On success, `err` is `[]`. On error, `r` is `[]` and `err` has the fields `status`, `kind_name`, `message`, `field` and `reason`. `status` is the error kind plus 256 times the position (counting from 1) of the input that failed. An array call stops at the first error and gives no partial result.

**Difference between MATLAB and Octave:** Octave 11.1 adds a prefix to the error text of the gateway. For a wrong `re`, the helper can report `err.field` as `ricemath_htconv_mex` and `status` as 1, not 257. The error kind is still correct. On that Octave release, use the kind and the identifier, not `field` or the position in `status`. The `pkg install` route is an Octave feature. MATLAB uses the `addpath` line.

## Number types

- `double` inputs give `double` results (binary64, about 16 decimal digits).
- If any input is `single`, the call gives `single` results (binary32, about 7 decimal digits).
- Integer and `logical` inputs are accepted. They give `double` results unless another input is `single`.
- A result has the same bits as the Rust library. Range codes are exact whole numbers stored as `double`.

## Accuracy

The project tests compare each result with a value from a high-precision calculation (70 digits). They cover each of the 31 functions of release 0.1 in double and in single precision, with 4026 test rows for each type. The tests also check that results rise with `re` or `ra` when they must.

- 11 functions in double and 9 in single are inside the allowed error bound.
- The largest error is 6.160 times the allowed bound (double, `dittus_boelter_nusselt`) and 3.887 times (single). The project does not claim that the bound holds above 1.
- The MATLAB and Octave tests replay the same test rows through this binding. They check each result bit, range code and error in double and in single.

### rohsenow_heat_flux

**In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `ricemath.htconv.rohsenow_heat_flux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 10)` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 10` gives about 81 550 W/m².

### rohsenow_excess_temperature

**In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `ricemath.htconv.rohsenow_excess_temperature(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 100000)` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 100000` gives about 10.70 K.

### zuber_critical_heat_flux

**In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `ricemath.htconv.zuber_critical_heat_flux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.131)` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.131` gives about 1.028e6 W/m².

### nusselt_film_thickness

**In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `ricemath.htconv.nusselt_film_thickness(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10)` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10` gives about 1.108e-4 m.

### nusselt_film_local_coefficient

**In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `ricemath.htconv.nusselt_film_local_coefficient(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10)` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10` gives about 5642 W/(m² K).

### nusselt_film_condensation_plate

**In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `ricemath.htconv.nusselt_film_condensation_plate(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 1, 10)` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 1, 10` gives about 6326 W/(m² K), with the wave flag set.

### condensate_flow_per_width

**In plain words:** Tells how much liquid runs off one metre of plate width.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `ricemath.htconv.condensate_flow_per_width(5000, 10, 1, 2257000)` with `5000, 10, 1, 2257000` gives about 0.02215 kg/(m s).

### film_reynolds_number

**In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `ricemath.htconv.film_reynolds_number(0.02, 0.000244140625)` with `0.02, 0.000244140625` gives 327.68, with the wave flag set.

### inclined_plate_gravity

**In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `ricemath.htconv.inclined_plate_gravity(9.75, 0.5)` with `9.75, 0.5` gives about 8.556 m/s².

### zuber_large_plate_constant

**In plain words:** Gives the number pi/24, about 0.1309, of the critical heat flux theory for a large flat plate.

**Inputs:** None.  
**Result:** The constant, dimensionless. It cannot fail.  
**Example:** `ricemath.htconv.zuber_large_plate_constant()` with `` gives about 0.1309.

## Release notes

Newest first. Only changes that a MATLAB or Octave user can see are listed. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-ht-conv/blob/main/CHANGELOG.md).

- **0.1.1 (2026-12-08):** The MATLAB and Octave functions are in this repository, with no package registry. Build them from a checkout (see Install). The Octave package version is 0.1.1.
- **0.1.0 (2026-12-08):** First release of the Rust library. It has the 31 functions that this package also binds.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-ht-conv/issues).

## Fin efficiencies

Lengths use one common length unit. Areas use its square. Other inputs and efficiencies have no unit.
Inputs outside the stated limits report InvalidInput; an unrepresentable result reports NoValue.
The result holds a value and a range flag. Straight and pin fins use the constant-section fin equation; annular fins use its radial form.

### straight_fin_efficiency_adiabatic_tip

`ricemath.htconv.straight_fin_efficiency_adiabatic_tip(0)` gives `1`.

C export: `rm_htconv_straight_fin_efficiency_adiabatic_tip`.

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### straight_fin_efficiency_convective_tip

`ricemath.htconv.straight_fin_efficiency_convective_tip(0, 0)` gives `1`.

C export: `rm_htconv_straight_fin_efficiency_convective_tip`.

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### pin_fin_efficiency_adiabatic_tip

`ricemath.htconv.pin_fin_efficiency_adiabatic_tip(0)` gives `1`.

C export: `rm_htconv_pin_fin_efficiency_adiabatic_tip`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### pin_fin_efficiency_convective_tip

`ricemath.htconv.pin_fin_efficiency_convective_tip(0, 0)` gives `1`.

C export: `rm_htconv_pin_fin_efficiency_convective_tip`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### corrected_fin_length

`ricemath.htconv.corrected_fin_length(1, 1)` gives `2`.

C export: `rm_htconv_corrected_fin_length`.

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m). **Result:** Length plus area/perimeter, in the input length unit, including zero. The correction is thickness/2 for a thin plate and diameter/4 for a pin.

### overall_surface_efficiency

`ricemath.htconv.overall_surface_efficiency(0.5, 1, 2)` gives `0.75`.

C export: `rm_htconv_overall_surface_efficiency`.

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient. **Result:** Dimensionless surface efficiency: 1 - (fin_area/total_area)(1 - fin_efficiency), in [0,1].

### annular_fin_efficiency_adiabatic_tip

`ricemath.htconv.annular_fin_efficiency_adiabatic_tip(1, 1)` gives `1`.

C export: `rm_htconv_annular_fin_efficiency_adiabatic_tip`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### annular_fin_efficiency_convective_tip

`ricemath.htconv.annular_fin_efficiency_convective_tip(1, 1, 1)` gives `1`.

C export: `rm_htconv_annular_fin_efficiency_convective_tip`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

## Technical notes

### Bits

The gateway preserves Rust binary64 bits for double and binary32 bits for single results. Range codes are exact integers. Core
transcendental math uses `libm`.

### Lint and tests

The gate checks generated files (`python3 -I tools/matlab/gen_mex.py --check`), runs miss_hit (`mh_style .`, `mh_lint .`, `mh_metric --ci .`
in `matlab/`) when installed, and lints gateway C with GCC warnings as errors, plus clang-tidy/cppcheck when available. Never edit generated
files manually. Exceptions need reasons: `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

After building the MEX and Rust fixture result stream, the gate runs:

```sh
RICEMATH_HT_CONV_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`run_tests.m` runs every `test_*.m`. Replay checks bits, range codes, error statuses and details in both precisions. `test_docs.m` checks
API coverage, script equality and output, naming changed lines. `test_pkg.m` builds, installs, loads, calls and uninstalls with an isolated
temporary prefix/registry and `onCleanup` removal. Each new test runs within one minute.

The gate does not run MATLAB, because no MATLAB licence is available. MATLAB `checkcode` is an owner step. See [the C API](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) and the `spec/` folder for domains, validity ranges and methods.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
