# ricemath-ht-conv, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-conv/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-conv/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-conv/blob/main/cobol/README.md)

This library helps you estimate how well heat moves between a surface and a fluid.
A fluid is a gas or a liquid, such as air or water.
Heat moves by convection when the fluid flows past the surface.
Engineers use these estimates to choose the size of pipes, heaters, and coolers.
For example, you can estimate how well hot water gives heat to a pipe wall.
You supply numbers that describe the flow, the fluid, and the shape.
The library returns a value and warns you when an input is outside the range of its formula.

The C library is a thin layer over the Rust crate `ricemath-ht-conv`. It has no formula of its own.
Every successful value has the bits of the Rust result for the same inputs and float type, together with its validity-range report.
Each function exists in double precision (`double`) and in single precision (`float`, name ends in `_f32`).
The header `ricemath_htconv.h` also works in C++. It wraps its declarations in `extern "C"`.

## Install

The library is in this repository. It is in no package registry, so you build it from a checkout.

1. Get the source: `git clone https://github.com/ricemath/ricemath-ht-conv.git`
2. Install a Rust toolchain, version 1.85 or later, and a C compiler. The C99 standard is enough.
3. Build the static library and the shared library from the root of the checkout:

```sh
cargo build --release -p ricemath-ht-conv-capi
```

The build gives these files in `target/release/`:

- `libricemath_ht_conv_capi.a`, the static library.
- `libricemath_ht_conv_capi.so` on Linux, the shared library.

A program finds the shared library by its short name: on Linux the library is named `libricemath_ht_conv_capi.so` and on macOS `@rpath/libricemath_ht_conv_capi.dylib`, so link it with an rpath or install it in a standard folder.

Supported: Linux with the system C compiler (`cc`) is the platform that the project tests. The library has no dependency outside the Rust crate and `libm`.
A static library for a bare-metal target without the standard library is also possible; see "Technical notes".

The import line is:

```c
#include "ricemath_htconv.h"
```

The header is `capi/include/ricemath_htconv.h`. Compile with `-I capi/include`.
Link the static library like this:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_ht_conv_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its search path at run time:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_ht_conv_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

## Prebuilt archives

Get versioned archives from [GitHub Releases](https://github.com/ricemath/ricemath-ht-conv/releases).
The archive name is `ricemath-ht-conv-capi-<version>-<target>.tar.gz`.
Windows archives use `ricemath-ht-conv-capi-<version>-<target>.zip`.

| Archive | Target | Level | Use |
|---|---|---|---|
| Normal, recommended | `<target>` for the six targets below | baseline | Runs on every processor of its target. |
| Fixed level | `x86_64-unknown-linux-gnu-x86-64-v3`, `x86_64-pc-windows-msvc-x86-64-v3` | x86-64-v3 | Needs AVX2, BMI2, FMA and the related features. |
| Fixed level | `x86_64-unknown-linux-gnu-x86-64-v4`, `x86_64-pc-windows-msvc-x86-64-v4` | x86-64-v4 | Needs the AVX-512 features F, BW, CD, DQ and VL. |

The six normal targets are:

| System | Target |
|---|---|
| Linux, x86-64 | `x86_64-unknown-linux-gnu` |
| Linux, ARM64 | `aarch64-unknown-linux-gnu` |
| macOS, x86-64 | `x86_64-apple-darwin` |
| macOS, ARM64 | `aarch64-apple-darwin` |
| Windows, x86-64 MSVC | `x86_64-pc-windows-msvc` |
| Windows, ARM64 MSVC | `aarch64-pc-windows-msvc` |

The fixed-level archives are named `ricemath-ht-conv-capi-<version>-<target>-<level>`.
They are built with fused multiply-add off, so each result has the bits of the normal archive.
To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`.
It lists `x86-64-v3 (supported, searched)` and `x86-64-v4 (supported, searched)` for the levels that the processor has.
A program from a fixed-level archive stops on a processor below that level.
If the release builder had no processor with v4, the release text says `<target> x86-64-v4: built and not run`.

The `include/` folder has the C99 header `ricemath_htconv.h`.
The `lib/` folder has the shared and static libraries on Linux and macOS.
On Windows, it has the DLL and its `.dll.lib` import library.
It also has the static `.lib` library when the build produces it.
The archive includes `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.
Linux builds use Ubuntu 24.04 and require a compatible system C library.

Download `SHA256SUMS.txt` and all ten archives to the same folder.
Check all files before you extract them:

```sh
sha256sum -c SHA256SUMS.txt
```

Each file must show `OK`.
Only a push of a `v<version>` or `c-v<version>` tag attaches files to a release.

## Quick start

The first program gets a result. It finds the friction factor of a smooth tube, then the Nusselt number (a number for heat transfer) for air in that tube.

```c
#include <stdio.h>
#include "ricemath_htconv.h"

int main(void)
{
    rm_htconv_estimate fd;
    rm_htconv_estimate nu;
    if (rm_htconv_petukhov_friction_factor(1e4, &fd, NULL) != RM_HTCONV_OK) {
        return 1;
    }
    if (rm_htconv_gnielinski_nusselt(1e4, 0.7, fd.value, &nu, NULL) != RM_HTCONV_OK) {
        return 1;
    }
    printf("fd = %.6f\n", fd.value);
    printf("Nu = %.4f, out_of_range = %d\n", nu.value, (int)nu.out_of_range);
    return 0;
}
```

```text
fd = 0.031480
Nu = 29.8174, out_of_range = 0
```

The second program shows an error. A Reynolds number below zero is not valid, so the call gives a status code that is not zero. The `detail` struct says which input failed.

```c
#include <stdio.h>
#include "ricemath_htconv.h"

int main(void)
{
    rm_htconv_estimate out = {0.0, 0};
    rm_htconv_error_detail detail;
    int32_t code = rm_htconv_colburn_nusselt(-1.0, 0.7, &out, &detail);
    if (code != RM_HTCONV_OK) {
        printf("code = %d\n", (int)code);
        printf("kind = %s\n", rm_htconv_error_kind_name(code));
        printf("field = %s\n", detail.field);
        return 0;
    }
    printf("Nu = %.4f\n", out.value);
    return 0;
}
```

```text
code = 257
kind = invalid_input
field = re
```

The program `capi/examples/example.c` shows more calls: both float types, a range flag and an error.
Compile it with the static and the shared library. Both outputs match this block.

<!-- expected output of capi/examples/example.c -->
```text
dittus_boelter_to_fluid 199.419237807658 0
dittus_boelter_from_fluid 206.660391611847 0
gnielinski 79.4926450941091 0
churchill_bernstein 53.32778867021 0
zukauskas_tube_bank 77.3220462644556 0
colburn_extrapolation 5.12972223325868 1 re
dittus_boelter_f32 199.419 0
colburn_error 257 1 invalid_input re
```

## Functions

The library has 54 functions. Each one has a section below. The names here omit the prefix `rm_htconv_` and the suffix `_f32`.
The index lists the arguments before `out` and `detail`, and the validity range of each function.
All groups and ratios are dimensionless. A floating input must be finite and greater than zero, except `ra`, `d_over_l` and `pe`, which may be zero.
`xi_over_x` must be finite, at least zero and below one. A diameter ratio must be above 1. `st_over_d` must be above 1. Staggered diagonal pitches must not overlap. `rows` must be at least 1.
A result must be finite and greater than zero. A range is a statement about where the formula applies: an input outside it gives a flag in the result, not an error.

Not in this language: exp, exp_m1, ln, ln_1p, sqrt, cbrt, powf, abs, checked, from_f64, in_range, is_finite, is_nan, to_f64, batch_kernel, flat_plate_laminar_local_nusselt_batch, richardson_number_batch, petukhov_nusselt_batch, new, exact, value, std_dev, dittus_boelter_nusselt_u, dittus_boelter_nusselt_propagate

The batch functions are in the Rust library only.

| Function | Arguments before `out` | Validity range |
|---|---|---|
| [`dittus_boelter_nusselt`](#dittus_boelter_nusselt) | internal_turbulent | re, pr, heat_flow |
| [`gnielinski_nusselt`](#gnielinski_nusselt) | internal_turbulent | re, pr, fd |
| [`petukhov_friction_factor`](#petukhov_friction_factor) | internal_turbulent | re |
| [`sieder_tate_turbulent_nusselt`](#sieder_tate_turbulent_nusselt) | internal_classic | re, pr, viscosity_ratio |
| [`colburn_nusselt`](#colburn_nusselt) | internal_classic | re, pr |
| [`petukhov_nusselt`](#petukhov_nusselt) | internal_classic | re, pr, fd |
| [`hausen_nusselt`](#hausen_nusselt) | internal_laminar | re, pr, d_over_l |
| [`sieder_tate_laminar_nusselt`](#sieder_tate_laminar_nusselt) | internal_laminar | re, pr, d_over_l, viscosity_ratio |
| [`flat_plate_laminar_local_nusselt`](#flat_plate_laminar_local_nusselt) | flat_plate | re, pr |
| [`flat_plate_laminar_average_nusselt`](#flat_plate_laminar_average_nusselt) | flat_plate | re, pr |
| [`flat_plate_turbulent_local_nusselt`](#flat_plate_turbulent_local_nusselt) | flat_plate | re, pr |
| [`flat_plate_mixed_average_nusselt`](#flat_plate_mixed_average_nusselt) | flat_plate | re, pr, re_c |
| [`churchill_ozoe_flat_plate_local_nusselt`](#churchill_ozoe_flat_plate_local_nusselt) | flat_plate | re, pr |
| [`churchill_bernstein_cylinder_nusselt`](#churchill_bernstein_cylinder_nusselt) | cylinder_sphere | re, pr |
| [`zukauskas_cylinder_nusselt`](#zukauskas_cylinder_nusselt) | cylinder_sphere | re, pr, pr_wall |
| [`whitaker_sphere_nusselt`](#whitaker_sphere_nusselt) | cylinder_sphere | re, pr, viscosity_ratio |
| [`zukauskas_tube_bank_nusselt`](#zukauskas_tube_bank_nusselt) | tube_bank | layout, re, pr, pr_wall, st_over_sl |
| [`zukauskas_row_correction`](#zukauskas_row_correction) | tube_bank | layout, rows |
| [`tube_bank_max_velocity_ratio`](#tube_bank_max_velocity_ratio) | tube_bank | layout, st_over_d, sl_over_d |
| [`churchill_chu_vertical_plate_nusselt`](#churchill_chu_vertical_plate_nusselt) | natural_external | ra, pr |
| [`churchill_chu_vertical_plate_laminar_nusselt`](#churchill_chu_vertical_plate_laminar_nusselt) | natural_external | ra, pr |
| [`churchill_chu_horizontal_cylinder_nusselt`](#churchill_chu_horizontal_cylinder_nusselt) | natural_external | ra, pr |
| [`churchill_sphere_natural_nusselt`](#churchill_sphere_natural_nusselt) | natural_external | ra, pr |
| [`horizontal_plate_upper_hot_nusselt`](#horizontal_plate_upper_hot_nusselt) | horizontal_plate | ra |
| [`horizontal_plate_lower_hot_nusselt`](#horizontal_plate_lower_hot_nusselt) | horizontal_plate | ra |
| [`hollands_horizontal_enclosure_nusselt`](#hollands_horizontal_enclosure_nusselt) | enclosure | ra |
| [`globe_dropkin_horizontal_enclosure_nusselt`](#globe_dropkin_horizontal_enclosure_nusselt) | enclosure | ra, pr |
| [`catton_vertical_enclosure_nusselt`](#catton_vertical_enclosure_nusselt) | enclosure | ra, pr, h_over_l |
| [`macgregor_emery_vertical_enclosure_nusselt`](#macgregor_emery_vertical_enclosure_nusselt) | enclosure | ra, pr, h_over_l |
| [`concentric_cylinders_conductivity_ratio`](#concentric_cylinders_conductivity_ratio) | annulus | ra, pr, diameter_ratio |
| [`concentric_spheres_conductivity_ratio`](#concentric_spheres_conductivity_ratio) | annulus | ra, pr, diameter_ratio |
| [`fand_cylinder_nusselt`](#fand_cylinder_nusselt) | cylinder_sphere | re, pr |
| [`perkins_leppert_cylinder_nusselt`](#perkins_leppert_cylinder_nusselt) | cylinder_sphere | re, pr, viscosity_ratio |
| [`sanitjai_goldstein_cylinder_nusselt`](#sanitjai_goldstein_cylinder_nusselt) | cylinder_sphere | re, pr |
| [`flat_plate_laminar_heat_flux_local_nusselt`](#flat_plate_laminar_heat_flux_local_nusselt) | flat_plate | re, pr |
| [`flat_plate_turbulent_heat_flux_local_nusselt`](#flat_plate_turbulent_heat_flux_local_nusselt) | flat_plate | re, pr |
| [`churchill_ozoe_heat_flux_local_nusselt`](#churchill_ozoe_heat_flux_local_nusselt) | flat_plate | re, pr |
| [`unheated_start_laminar_factor`](#unheated_start_laminar_factor) | flat_plate | xi_over_x |
| [`unheated_start_turbulent_factor`](#unheated_start_turbulent_factor) | flat_plate | xi_over_x |
| [`seban_shimazaki_nusselt`](#seban_shimazaki_nusselt) | internal_classic | pe |
| [`skupinski_nusselt`](#skupinski_nusselt) | internal_classic | pe |
| [`lyon_nusselt`](#lyon_nusselt) | internal_classic | pe |
| [`vdi_laminar_mean_nusselt_t`](#vdi_laminar_mean_nusselt_t) | internal_laminar | re, pr, d_over_l |
| [`shah_entry_mean_nusselt_t`](#shah_entry_mean_nusselt_t) | internal_laminar | re, pr, d_over_l |
| [`shah_london_rectangular_nusselt_t`](#shah_london_rectangular_nusselt_t) | internal_laminar | aspect |
| [`shah_london_rectangular_nusselt_h1`](#shah_london_rectangular_nusselt_h1) | internal_laminar | aspect |
| [`rectangular_hydraulic_diameter`](#rectangular_hydraulic_diameter) | internal_laminar | width, height |
| [`haaland_friction_factor`](#haaland_friction_factor) | internal_turbulent | re, rel_roughness |
| [`swamee_jain_friction_factor`](#swamee_jain_friction_factor) | internal_turbulent | re, rel_roughness |
| [`colebrook_friction_factor`](#colebrook_friction_factor) | internal_turbulent | re, rel_roughness |
| [`mixed_convection_nusselt`](#mixed_convection_nusselt) | natural_external | nu_forced, nu_natural, exponent, assisting |
| [`richardson_number`](#richardson_number) | natural_external | gr, re |
| [`popiel_churchill_vertical_cylinder_nusselt`](#popiel_churchill_vertical_cylinder_nusselt) | natural_external | ra, pr, l_over_d |
| [`kuehn_goldstein_horizontal_cylinder_nusselt`](#kuehn_goldstein_horizontal_cylinder_nusselt) | natural_external | ra, pr |

`fd` is the Darcy friction factor. A viscosity ratio is bulk / wall. `pr_wall` is Pr at the wall. Tube bank Re uses the tube diameter and the largest bank velocity. The annulus Ra uses the gap, and `diameter_ratio` is outer / inner diameter. The validity bounds of an annulus apply to the effective Rayleigh groups.

### `dittus_boelter_nusselt`

- **In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_dittus_boelter_nusselt(double re, double pr, int32_t heat_flow, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_dittus_boelter_nusselt_f32(float re, float pr, int32_t heat_flow, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number of the flow, based on the inner diameter | Must be finite and greater than 0. Good range: 10 000 or more. |
| `pr` | `double` | none (dimensionless) | Prandtl number of the fluid | Must be finite and greater than 0. Good range: 0.6 to 160. |
| `heat_flow` | `int32_t` | none (code) | `RM_HTCONV_HEAT_FLOW_TO_FLUID` (0) if the wall heats the fluid, or `RM_HTCONV_HEAT_FLOW_FROM_FLUID` (1) if the fluid gives heat to the wall | none beyond the validity range |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number, based on the inner diameter. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re at least 1e4; Pr from 0.6 to 160; tube length at least ten diameters (not an input).
- **Errors:** Cause: `re` or `pr` is not finite or is not greater than 0, or when the result is not a finite positive number. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_dittus_boelter_nusselt(1e5, 0.7, RM_HTCONV_HEAT_FLOW_TO_FLUID, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 199.419237807658 0
```

- **Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power 0.4 (heating) or 0.3 (cooling).

### `gnielinski_nusselt`

- **In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_gnielinski_nusselt(double re, double pr, double fd, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_gnielinski_nusselt_f32(float re, float pr, float fd, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 3 000 to 5 000 000. |
| `pr` | `double` | none (dimensionless) | Prandtl number | Must be finite and greater than 0. Good range: 0.5 to 2 000. |
| `fd` | `double` | none (dimensionless) | Darcy friction factor of the tube (not the Fanning factor) | Must be finite and greater than 0. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re from 3000 to 5e6; Pr from 0.5 to 2000.
- **Errors:** Cause: `re`, `pr` or `fd` is not finite or is not greater than 0, when `re` is 1 000 or less, or when the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_gnielinski_nusselt(1e5, 0.7, 0.018, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 178.707884574546 0
```

- **Method:** Uses the Gnielinski formula, which is built from the friction factor, the Reynolds number minus 1 000, and the Prandtl number.

### `petukhov_friction_factor`

- **In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_petukhov_friction_factor(double re, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_petukhov_friction_factor_f32(float re, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 3 000 to 5 000 000. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Darcy friction factor (dimensionless). The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re from 3000 to 5e6; returns the Darcy friction factor.
- **Errors:** Cause: `re` is not finite or is not greater than 0, or when 0.790 times the natural logarithm of `re`, minus 1.64, is not greater than zero. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_petukhov_friction_factor(1e5, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 0.0179920275442123 0
```

- **Method:** Uses the Petukhov formula, one over the square of (0.790 times the natural logarithm of `re`, minus 1.64).

### `sieder_tate_turbulent_nusselt`

- **In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_sieder_tate_turbulent_nusselt(double re, double pr, double viscosity_ratio, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_sieder_tate_turbulent_nusselt_f32(float re, float pr, float viscosity_ratio, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 10 000 or more. |
| `pr` | `double` | none (dimensionless) | Prandtl number of the bulk fluid | Must be finite and greater than 0. Good range: 0.7 to 16 700. |
| `viscosity_ratio` | `double` | none (dimensionless) | viscosity of the bulk fluid divided by the viscosity at the wall | Must be finite and greater than 0. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re at least 1e4; Pr from 0.7 to 16700.
- **Errors:** Cause: `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_sieder_tate_turbulent_nusselt(5e4, 7.0, 1.2, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 304.315791130225 0
```

- **Method:** Multiplies 0.027, the Reynolds number to the power 0.8, the Prandtl number to the power one third and the viscosity ratio to the power 0.14.

### `colburn_nusselt`

- **In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_colburn_nusselt(double re, double pr, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_colburn_nusselt_f32(float re, float pr, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 10 000 or more. |
| `pr` | `double` | none (dimensionless) | Prandtl number | Must be finite and greater than 0. Good range: 0.7 to 160. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re at least 1e4; Pr from 0.7 to 160.
- **Errors:** Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_colburn_nusselt(5e4, 0.7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 117.292394612656 0
```

- **Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power one third.

### `petukhov_nusselt`

- **In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_petukhov_nusselt(double re, double pr, double fd, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_petukhov_nusselt_f32(float re, float pr, float fd, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 10 000 to 5 000 000. |
| `pr` | `double` | none (dimensionless) | Prandtl number | Must be finite and greater than 0. Good range: 0.5 to 2 000. |
| `fd` | `double` | none (dimensionless) | Darcy friction factor (not the Fanning factor) | Must be finite and greater than 0. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re from 1e4 to 5e6; Pr from 0.5 to 2000.
- **Errors:** Cause: `re`, `pr` or `fd` is not finite or is not greater than 0, or the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_petukhov_nusselt(1e5, 0.7, 0.018, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 167.106401267497 0
```

- **Method:** Uses the Petukhov formula, which is built from the friction factor, the Reynolds number and the Prandtl number.

### `hausen_nusselt`

- **In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_hausen_nusselt(double re, double pr, double d_over_l, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_hausen_nusselt_f32(float re, float pr, float d_over_l, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 2 300 or less. |
| `pr` | `double` | none (dimensionless) | Prandtl number | Must be finite and greater than 0. |
| `d_over_l` | `double` | none (dimensionless) | inner diameter divided by tube length (both in the same unit) | Must be finite and 0 or more. With 0 you get the long-tube value 3.66. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the mean Nusselt number over the tube length. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re at most 2300.
- **Errors:** Cause: `re` or `pr` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_hausen_nusselt(1000, 5.0, 0.05, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 10.114353099724 0
```

- **Method:** Adds an entry-length term to the long-tube value 3.66, as in the Hausen formula.

### `sieder_tate_laminar_nusselt`

- **In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_sieder_tate_laminar_nusselt(double re, double pr, double d_over_l, double viscosity_ratio, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_sieder_tate_laminar_nusselt_f32(float re, float pr, float d_over_l, float viscosity_ratio, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 2 300 or less. |
| `pr` | `double` | none (dimensionless) | Prandtl number | Must be finite and greater than 0. Good range: 0.48 to 16 700. |
| `d_over_l` | `double` | none (dimensionless) | inner diameter divided by tube length | Must be finite and 0 or more. |
| `viscosity_ratio` | `double` | none (dimensionless) | bulk viscosity divided by wall viscosity | Must be finite and greater than 0. Good range: 0.0044 to 9.75. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re at most 2300; Pr from 0.48 to 16700; viscosity ratio from 0.0044 to 9.75; Gz^(1/3) viscosity_ratio^0.14 at least 2, with Gz = (D/L) Re Pr.
- **Errors:** Cause: `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0, or when `d_over_l` is 0 (the formula gives no positive value). It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_sieder_tate_laminar_nusselt(1000, 5.0, 0.05, 1.1, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 11.874661990034 0
```

- **Method:** Multiplies 1.86, the cube root of the product of Reynolds number, Prandtl number and `d_over_l`, and the viscosity ratio to the power 0.14.

### `flat_plate_laminar_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_flat_plate_laminar_local_nusselt(double re, double pr, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_flat_plate_laminar_local_nusselt_f32(float re, float pr, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number at the spot, based on the distance from the front edge of the plate | Must be finite and greater than 0. Good range: 500 000 or less. |
| `pr` | `double` | none (dimensionless) | Prandtl number at the film temperature | Must be finite and greater than 0. Good range: 0.6 or more. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the local Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re at most 5e5; Pr at least 0.6.
- **Errors:** Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_flat_plate_laminar_local_nusselt(2e5, 0.7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 131.831470037932 0
```

- **Method:** Multiplies 0.332, the square root of the Reynolds number and the cube root of the Prandtl number.

### `flat_plate_laminar_average_nusselt`

- **In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_flat_plate_laminar_average_nusselt(double re, double pr, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_flat_plate_laminar_average_nusselt_f32(float re, float pr, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number based on the plate length | Must be finite and greater than 0. Good range: 500 000 or less. |
| `pr` | `double` | none (dimensionless) | Prandtl number at the film temperature | Must be finite and greater than 0. Good range: 0.6 or more. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the mean Nusselt number of the plate. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re at most 5e5; Pr at least 0.6.
- **Errors:** Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_flat_plate_laminar_average_nusselt(2e5, 0.7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 263.662940075865 0
```

- **Method:** Multiplies 0.664, the square root of the Reynolds number and the cube root of the Prandtl number.

### `flat_plate_turbulent_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_flat_plate_turbulent_local_nusselt(double re, double pr, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_flat_plate_turbulent_local_nusselt_f32(float re, float pr, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number at the spot, based on the distance from the front edge | Must be finite and greater than 0. Good range: 500 000 to 100 000 000. |
| `pr` | `double` | none (dimensionless) | Prandtl number at the film temperature | Must be finite and greater than 0. Good range: 0.6 to 60. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the local Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re from 5e5 to 1e8; Pr from 0.6 to 60.
- **Errors:** Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_flat_plate_turbulent_local_nusselt(2e6, 0.7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 2887.23225557176 0
```

- **Method:** Multiplies 0.0296, the Reynolds number to the power 0.8 and the cube root of the Prandtl number.

### `flat_plate_mixed_average_nusselt`

- **In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_flat_plate_mixed_average_nusselt(double re, double pr, double re_c, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_flat_plate_mixed_average_nusselt_f32(float re, float pr, float re_c, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number based on the plate length | Must be finite and greater than 0. Good range: from `re_c` up to 100 000 000. |
| `pr` | `double` | none (dimensionless) | Prandtl number at the film temperature | Must be finite and greater than 0. Good range: 0.6 to 60. |
| `re_c` | `double` | none (dimensionless) | Reynolds number where the flow turns rough | Must be finite and greater than 0. Often 500 000. Good range: 100 000 to 3 000 000. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the mean Nusselt number of the plate. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re from Re_c to 1e8; Pr from 0.6 to 60; Re_c from 1e5 to 3e6.
- **Errors:** Cause: `re`, `pr` or `re_c` is not finite or is not greater than 0, or when the computed mean Nusselt number is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_flat_plate_mixed_average_nusselt(2e6, 0.7, 5e5, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 2835.38871911481 0
```

- **Method:** Joins the smooth part and the rough part of the plate with one formula for the mean.

### `churchill_ozoe_flat_plate_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_churchill_ozoe_flat_plate_local_nusselt(double re, double pr, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32(float re, float pr, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number at the spot, based on the distance from the front edge | Must be finite and greater than 0. Good range: 500 000 or less. |
| `pr` | `double` | none (dimensionless) | Prandtl number at the film temperature | Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re at most 5e5; Re Pr at least 100.
- **Errors:** Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_churchill_ozoe_flat_plate_local_nusselt(2e5, 0.7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 129.461357674077 0
```

- **Method:** Uses the Churchill and Ozoe formula, which fits all Prandtl numbers with one curve.

### `churchill_bernstein_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_churchill_bernstein_cylinder_nusselt(double re, double pr, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_churchill_bernstein_cylinder_nusselt_f32(float re, float pr, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number, based on the cylinder diameter | Must be finite and greater than 0. |
| `pr` | `double` | none (dimensionless) | Prandtl number | Must be finite and greater than 0. Good range: `re` times `pr` must be 0.2 or more. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re Pr at least 0.2.
- **Errors:** Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_churchill_bernstein_cylinder_nusselt(1e4, 0.7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 53.32778867021 0
```

- **Method:** Uses the Churchill and Bernstein formula, which fits all flow speeds with one curve.

### `zukauskas_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_zukauskas_cylinder_nusselt(double re, double pr, double pr_wall, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_zukauskas_cylinder_nusselt_f32(float re, float pr, float pr_wall, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number, based on the cylinder diameter | Must be finite and greater than 0. Good range: 1 to 1 000 000. |
| `pr` | `double` | none (dimensionless) | Prandtl number of the stream | Must be finite and greater than 0. Good range: 0.7 to 500. |
| `pr_wall` | `double` | none (dimensionless) | Prandtl number at the wall temperature | Must be finite and greater than 0. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the mean Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re from 1 to 1e6; Pr from 0.7 to 500.
- **Errors:** Cause: `re`, `pr` or `pr_wall` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_zukauskas_cylinder_nusselt(1e4, 0.7, 0.72, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 56.8330559114504 0
```

- **Method:** Multiplies a constant, a power of the Reynolds number and a power of the Prandtl number, taken from a table for the flow range, and a factor for `pr` over `pr_wall`.

### `whitaker_sphere_nusselt`

- **In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_whitaker_sphere_nusselt(double re, double pr, double viscosity_ratio, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_whitaker_sphere_nusselt_f32(float re, float pr, float viscosity_ratio, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number, based on the sphere diameter | Must be finite and greater than 0. Good range: 3.5 to 76 000. |
| `pr` | `double` | none (dimensionless) | Prandtl number | Must be finite and greater than 0. Good range: 0.71 to 380. |
| `viscosity_ratio` | `double` | none (dimensionless) | viscosity of the stream divided by viscosity at the wall | Must be finite and greater than 0. Good range: 1 to 3.2. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the mean Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re from 3.5 to 7.6e4; Pr from 0.71 to 380; viscosity ratio from 1 to 3.2.
- **Errors:** Cause: `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_whitaker_sphere_nusselt(1e4, 0.7, 1.1, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 62.246836865067 2
```

- **Method:** Uses the Whitaker formula: 2 plus a sum of two powers of the Reynolds number, times a power of the Prandtl number and a power of the viscosity ratio.

### `zukauskas_tube_bank_nusselt`

- **In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_zukauskas_tube_bank_nusselt(int32_t layout, double re, double pr, double pr_wall, double st_over_sl, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_zukauskas_tube_bank_nusselt_f32(int32_t layout, float re, float pr, float pr_wall, float st_over_sl, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layout` | `int32_t` | none (code) | `RM_HTCONV_TUBE_LAYOUT_ALIGNED` (0) (tubes in straight lines) or `RM_HTCONV_TUBE_LAYOUT_STAGGERED` (1) (tubes in a zigzag) | none beyond the validity range |
| `re` | `double` | none (dimensionless) | Reynolds number, based on the tube diameter and the largest velocity in the bank | Must be finite and greater than 0. Good range: 10 to 2 000 000. |
| `pr` | `double` | none (dimensionless) | Prandtl number of the bulk fluid | Must be finite and greater than 0. Good range: 0.7 to 500. |
| `pr_wall` | `double` | none (dimensionless) | Prandtl number at the wall | Must be finite and greater than 0. |
| `st_over_sl` | `double` | none (dimensionless) | the pitch across the flow divided by the pitch along the flow | Must be finite and greater than 0. For aligned tubes, 0.7 or more. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the mean Nusselt number for a bank of 20 rows or more. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re from 10 to 2e6; Pr from 0.7 to 500; aligned st_over_sl at least 0.7.
- **Errors:** Cause: `re`, `pr`, `pr_wall` or `st_over_sl` is not finite or is not greater than 0, or when the result is not a finite positive number. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_zukauskas_tube_bank_nusselt(RM_HTCONV_TUBE_LAYOUT_ALIGNED, 1e4, 0.7, 0.7, 1.0, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 78.6319522923257 0
```

- **Method:** Multiplies a constant and a power of the Reynolds number, taken from a table for the layout, by a power of the Prandtl number and a factor for `pr` over `pr_wall`.

### `zukauskas_row_correction`

- **In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_zukauskas_row_correction(int32_t layout, uint32_t rows, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_zukauskas_row_correction_f32(int32_t layout, uint32_t rows, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layout` | `int32_t` | none (code) | `RM_HTCONV_TUBE_LAYOUT_ALIGNED` (0) or `RM_HTCONV_TUBE_LAYOUT_STAGGERED` (1) | none beyond the validity range |
| `rows` | `uint32_t` | none (count) | the number of tube rows along the flow. A whole number from 1 to 4 294 967 295 (the largest `uint32_t` value) | no unit. With 20 or more, the factor is 1. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the factor (dimensionless, 1 or less). It has no range flag. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: No range flag; returns a multiplier, equal to 1 from 20 rows.
- **Errors:** Cause: `rows` is 0. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_zukauskas_row_correction(RM_HTCONV_TUBE_LAYOUT_STAGGERED, 5, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 0.92 0
```

- **Method:** Reads the factor from a table of row counts and interpolates in a straight line between the table points.

### `tube_bank_max_velocity_ratio`

- **In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_tube_bank_max_velocity_ratio(int32_t layout, double st_over_d, double sl_over_d, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_tube_bank_max_velocity_ratio_f32(int32_t layout, float st_over_d, float sl_over_d, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layout` | `int32_t` | none (code) | `RM_HTCONV_TUBE_LAYOUT_ALIGNED` (0) or `RM_HTCONV_TUBE_LAYOUT_STAGGERED` (1) | none beyond the validity range |
| `st_over_d` | `double` | none (dimensionless) | the pitch across the flow divided by the tube diameter | Must be finite and greater than 1. |
| `sl_over_d` | `double` | none (dimensionless) | the pitch along the flow divided by the tube diameter | Must be finite and greater than 0. For a staggered bank, the diagonal pitch must also be greater than 1 tube diameter. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the ratio of the largest speed to the approach speed (dimensionless). It has no range flag. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: No range flag; returns largest bank velocity / approach velocity.
- **Errors:** Cause: `st_over_d` is not finite or is 1 or less, when `sl_over_d` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_tube_bank_max_velocity_ratio(RM_HTCONV_TUBE_LAYOUT_ALIGNED, 1.5, 1.5, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 3 0
```

- **Method:** Divides the pitch across the flow by the free gap, and for a staggered bank uses the smaller diagonal gap if it is the narrowest one.

### `churchill_chu_vertical_plate_nusselt`

- **In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_churchill_chu_vertical_plate_nusselt(double ra, double pr, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_churchill_chu_vertical_plate_nusselt_f32(float ra, float pr, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `double` | none (dimensionless) | Rayleigh number, based on the plate height and the film temperature | Must be finite and 0 or more. Good range: 1 000 000 000 000 (10^12) or less. |
| `pr` | `double` | none (dimensionless) | Prandtl number | Must be finite and greater than 0. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the mean Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Ra at most 1e12.
- **Errors:** Cause: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_churchill_chu_vertical_plate_nusselt(1e8, 0.7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 60.9491838923583 0
```

- **Method:** Uses the Churchill and Chu formula, one curve for the whole range of Rayleigh numbers.

### `churchill_chu_vertical_plate_laminar_nusselt`

- **In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_churchill_chu_vertical_plate_laminar_nusselt(double ra, double pr, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32(float ra, float pr, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `double` | none (dimensionless) | Rayleigh number, based on the plate height and the film temperature | Must be finite and 0 or more. Good range: 1 000 000 000 (10^9) or less. |
| `pr` | `double` | none (dimensionless) | Prandtl number | Must be finite and greater than 0. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the mean Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Ra at most 1e9.
- **Errors:** Cause: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_churchill_chu_vertical_plate_laminar_nusselt(1e7, 0.7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 29.5520574244076 0
```

- **Method:** Uses the laminar form of the Churchill and Chu formula.

### `churchill_chu_horizontal_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_churchill_chu_horizontal_cylinder_nusselt(double ra, double pr, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32(float ra, float pr, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `double` | none (dimensionless) | Rayleigh number, based on the cylinder diameter and the film temperature | Must be finite and 0 or more. Good range: 10^12 or less. |
| `pr` | `double` | none (dimensionless) | Prandtl number | Must be finite and greater than 0. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the mean Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Ra at most 1e12.
- **Errors:** Cause: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_churchill_chu_horizontal_cylinder_nusselt(1e7, 0.7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 28.2013814161235 0
```

- **Method:** Uses the Churchill and Chu formula for a horizontal cylinder.

### `churchill_sphere_natural_nusselt`

- **In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_churchill_sphere_natural_nusselt(double ra, double pr, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_churchill_sphere_natural_nusselt_f32(float ra, float pr, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `double` | none (dimensionless) | Rayleigh number, based on the sphere diameter and the film temperature | Must be finite and 0 or more. Good range: 10^11 or less. |
| `pr` | `double` | none (dimensionless) | Prandtl number | Must be finite and greater than 0. Good range: 0.7 or more. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the mean Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Ra at most 1e11; Pr at least 0.7.
- **Errors:** Cause: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_churchill_sphere_natural_nusselt(1e7, 0.7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 27.5177891015852 0
```

- **Method:** Uses the Churchill formula for a sphere: 2 plus a term in the Rayleigh number and the Prandtl number.

### `horizontal_plate_upper_hot_nusselt`

- **In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_horizontal_plate_upper_hot_nusselt(double ra, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_horizontal_plate_upper_hot_nusselt_f32(float ra, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `double` | none (dimensionless) | Rayleigh number, based on the plate area divided by the plate perimeter | Must be finite and 0 or more. Good range: 10 000 to 10^11. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the mean Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Ra from 1e4 to 1e11.
- **Errors:** Cause: `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_horizontal_plate_upper_hot_nusselt(1e7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 30.3664315602789 0
```

- **Method:** Uses power laws of the Rayleigh number, one for the smooth range and one for the rough range.

### `horizontal_plate_lower_hot_nusselt`

- **In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_horizontal_plate_lower_hot_nusselt(double ra, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_horizontal_plate_lower_hot_nusselt_f32(float ra, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `double` | none (dimensionless) | Rayleigh number, based on the plate area divided by the plate perimeter | Must be finite and 0 or more. Good range: 100 000 to 10^10. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the mean Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Ra from 1e5 to 1e10.
- **Errors:** Cause: `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_horizontal_plate_lower_hot_nusselt(1e7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 15.1832157801394 0
```

- **Method:** Multiplies 0.27 and the fourth root of the Rayleigh number.

### `hollands_horizontal_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_hollands_horizontal_enclosure_nusselt(double ra, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_hollands_horizontal_enclosure_nusselt_f32(float ra, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `double` | none (dimensionless) | Rayleigh number, based on the gap between the plates | Must be finite and 0 or more. Good range: 100 000 or less. Below about 1 708 the result is 1 (heat moves only by conduction). |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Ra at most 1e5.
- **Errors:** Cause: `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_hollands_horizontal_enclosure_nusselt(1e4, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 2.39109301319509 0
```

- **Method:** Uses the Hollands formula, a sum of terms in the Rayleigh number.

### `globe_dropkin_horizontal_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_globe_dropkin_horizontal_enclosure_nusselt(double ra, double pr, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32(float ra, float pr, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `double` | none (dimensionless) | Rayleigh number, based on the gap between the plates | Must be finite and 0 or more. Good range: 300 000 to 7 000 000 000. |
| `pr` | `double` | none (dimensionless) | Prandtl number | Must be finite and greater than 0. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Ra from 3e5 to 7e9.
- **Errors:** Cause: `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0, or when `ra` is 0. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_globe_dropkin_horizontal_enclosure_nusselt(1e6, 0.7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 6.72026417656867 0
```

- **Method:** Multiplies 0.069, the cube root of the Rayleigh number and the Prandtl number to the power 0.074.

### `catton_vertical_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_catton_vertical_enclosure_nusselt(double ra, double pr, double h_over_l, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_catton_vertical_enclosure_nusselt_f32(float ra, float pr, float h_over_l, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `double` | none (dimensionless) | Rayleigh number, based on the gap between the plates | Must be finite and 0 or more. Good range: `ra` at most 10^10 and `ra * pr / (0.2 + pr)` at least 1 000. |
| `pr` | `double` | none (dimensionless) | Prandtl number | Must be finite and greater than 0. Good range: 0.001 to 100 000. |
| `h_over_l` | `double` | none (dimensionless) | height of the layer divided by the gap | Must be finite and greater than 0. Good range: 1 to 10. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: g = (Pr/(0.2 + Pr)) Ra at least 1e3; Ra at most 1e10; Pr from 1e-3 to 1e5; H/L from 1 to 10.
- **Errors:** Cause: `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_catton_vertical_enclosure_nusselt(1e6, 0.7, 5.0, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 6.56326180382626 0
```

- **Method:** Uses the Catton formula, which joins a low-flow and a high-flow form.

### `macgregor_emery_vertical_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_macgregor_emery_vertical_enclosure_nusselt(double ra, double pr, double h_over_l, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32(float ra, float pr, float h_over_l, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `double` | none (dimensionless) | Rayleigh number, based on the gap between the plates | Must be finite and 0 or more. Good range: 10 000 to 10 000 000. |
| `pr` | `double` | none (dimensionless) | Prandtl number | Must be finite and greater than 0. Good range: 1 to 20 000. |
| `h_over_l` | `double` | none (dimensionless) | height of the layer divided by the gap | Must be finite and greater than 0. Good range: 10 to 40. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Ra from 1e4 to 1e7; Pr from 1 to 2e4; H/L from 10 to 40.
- **Errors:** Cause: `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_macgregor_emery_vertical_enclosure_nusselt(1e5, 10.0, 20.0, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 3.12564961250757 0
```

- **Method:** Multiplies a constant, a power of the Rayleigh number, a power of the Prandtl number and a power of the height over gap.

### `concentric_cylinders_conductivity_ratio`

- **In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_concentric_cylinders_conductivity_ratio(double ra, double pr, double diameter_ratio, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_concentric_cylinders_conductivity_ratio_f32(float ra, float pr, float diameter_ratio, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `double` | none (dimensionless) | Rayleigh number, based on the gap width | Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_c`, not this input directly; see below. |
| `pr` | `double` | none (dimensionless) | Prandtl number | Must be finite and greater than 0. |
| `diameter_ratio` | `double` | none (dimensionless) | outer diameter divided by inner diameter | Must be finite and greater than 1. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Effective Ra_c from 1e2 to 1e7; returns k_eff / k.
- **Errors:** Cause: `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_concentric_cylinders_conductivity_ratio(1e5, 0.7, 2.0, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 3.47579701837974 0
```

- **Method:** Uses the Raithby-Hollands cylinder formula with an effective Rayleigh number.

### `concentric_spheres_conductivity_ratio`

- **In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_concentric_spheres_conductivity_ratio(double ra, double pr, double diameter_ratio, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_concentric_spheres_conductivity_ratio_f32(float ra, float pr, float diameter_ratio, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `double` | none (dimensionless) | Rayleigh number, based on the gap width | Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_s`, not this input directly; see below. |
| `pr` | `double` | none (dimensionless) | Prandtl number | Must be finite and greater than 0. |
| `diameter_ratio` | `double` | none (dimensionless) | outer diameter divided by inner diameter | Must be finite and greater than 1. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Effective Ra_s from 1e2 to 1e4; returns k_eff / k.
- **Errors:** Cause: `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_concentric_spheres_conductivity_ratio(1e3, 0.7, 2.0, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 0.958165593969569 3
```

- **Method:** Uses the Raithby-Hollands sphere formula with an effective Rayleigh number.

### `fand_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_fand_cylinder_nusselt(double re, double pr, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_fand_cylinder_nusselt_f32(float re, float pr, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number on the cylinder diameter; finite and greater than zero | Validity range: 0.1 to 100 000. |
| `pr` | `double` | none (dimensionless) | Prandtl number | finite and greater than zero. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number (no unit). It is the mean around the cylinder. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re from 0.1 to 1e5.
- **Errors:** Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_fand_cylinder_nusselt(1e3, 0.7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 17.3818076295558 0
```

- **Method:** Uses the Fand cylinder formula.

### `perkins_leppert_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_perkins_leppert_cylinder_nusselt(double re, double pr, double viscosity_ratio, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_perkins_leppert_cylinder_nusselt_f32(float re, float pr, float viscosity_ratio, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number on the cylinder diameter; finite and greater than zero | Validity range: 2 000 to 120 000. |
| `pr` | `double` | none (dimensionless) | Prandtl number; finite and greater than zero | Validity range: 1 to 7. |
| `viscosity_ratio` | `double` | none (dimensionless) | viscosity in the main flow divided by viscosity at the wall | finite and greater than zero. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number (no unit). It is the mean around the cylinder. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re from 2e3 to 1.2e5; Pr from 1 to 7.
- **Errors:** Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_perkins_leppert_cylinder_nusselt(1e4, 3.0, 1.1, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 132.941029279628 0
```

- **Method:** Uses the Perkins-Leppert formula with the free-stream to wall viscosity ratio.

### `sanitjai_goldstein_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_sanitjai_goldstein_cylinder_nusselt(double re, double pr, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_sanitjai_goldstein_cylinder_nusselt_f32(float re, float pr, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number on the cylinder diameter; finite and greater than zero | Validity range: 2 000 to 90 000. |
| `pr` | `double` | none (dimensionless) | Prandtl number; finite and greater than zero | Validity range: 0.7 to 176. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number (no unit). It is the mean around the cylinder. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re from 2e3 to 9e4; Pr from 0.7 to 176.
- **Errors:** Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_sanitjai_goldstein_cylinder_nusselt(1e4, 0.7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 58.5817330258179 0
```

- **Method:** Uses the Sanitjai-Goldstein formula with a stable exponential term.

### `flat_plate_laminar_heat_flux_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_flat_plate_laminar_heat_flux_local_nusselt(double re, double pr, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_flat_plate_laminar_heat_flux_local_nusselt_f32(float re, float pr, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number on the distance from the front edge to the spot | finite and greater than zero. |
| `pr` | `double` | none (dimensionless) | Prandtl number at the film temperature | finite and greater than zero. |

Validity limits: For `re`, less than 500 000; for `pr`, at least 0.6.

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number (no unit). It describes the spot, not the mean over the plate. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re below 5e5; Pr at least 0.6.
- **Errors:** Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_flat_plate_laminar_heat_flux_local_nusselt(2e5, 0.7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 179.878481708384 0
```

- **Method:** Multiplies 0.453 by the square root of Re and the cube root of Pr.

### `flat_plate_turbulent_heat_flux_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt(double re, double pr, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt_f32(float re, float pr, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number on the distance from the front edge to the spot | finite and greater than zero. |
| `pr` | `double` | none (dimensionless) | Prandtl number at the film temperature | finite and greater than zero. |

Validity limits: For `re`, 500 000 to 10^8; for `pr`, 0.6 to 60.

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number (no unit). It describes the spot, not the mean over the plate. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re from 5e5 to 1e8; Pr from 0.6 to 60.
- **Errors:** Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt(2e6, 0.7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 3004.28221187873 0
```

- **Method:** Multiplies 0.0308 by Re to the power 0.8 and the cube root of Pr.

### `churchill_ozoe_heat_flux_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_churchill_ozoe_heat_flux_local_nusselt(double re, double pr, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_churchill_ozoe_heat_flux_local_nusselt_f32(float re, float pr, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number on the distance from the front edge to the spot | finite and greater than zero. |
| `pr` | `double` | none (dimensionless) | Prandtl number at the film temperature | finite and greater than zero. |

Validity limits: For `re`, at most 500 000; the product `re * pr` must be at least 100.

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number (no unit). It describes the spot, not the mean over the plate. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Re below 5e5.
- **Errors:** Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_churchill_ozoe_heat_flux_local_nusselt(2e5, 0.7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 180.188645425513 0
```

- **Method:** Uses the Churchill-Ozoe formula for a fixed heat flux.

### `unheated_start_laminar_factor`

- **In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_unheated_start_laminar_factor(double xi_over_x, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_unheated_start_laminar_factor_f32(float xi_over_x, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xi_over_x` | `double` | none (dimensionless) | unheated length divided by distance from the front edge to the spot | finite, at least zero, and less than 1. Both lengths use the same unit. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds a factor with no unit. Zero unheated length gives 1. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: No range flag; returns a multiplier; 0 <= xi_over_x < 1.
- **Errors:** Cause: `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_unheated_start_laminar_factor(0.25, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 1.15652700851093 0
```

- **Method:** Uses the laminar unheated-start power correction.

### `unheated_start_turbulent_factor`

- **In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_unheated_start_turbulent_factor(double xi_over_x, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_unheated_start_turbulent_factor_f32(float xi_over_x, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xi_over_x` | `double` | none (dimensionless) | unheated length divided by distance from the front edge to the spot | finite, at least zero, and less than 1. Both lengths use the same unit. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds a factor with no unit. Zero unheated length gives 1. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: No range flag; returns a multiplier; 0 <= xi_over_x < 1.
- **Errors:** Cause: `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_unheated_start_turbulent_factor(0.25, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 1.0383295239741 0
```

- **Method:** Uses the turbulent unheated-start power correction.

### `seban_shimazaki_nusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_seban_shimazaki_nusselt(double pe, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_seban_shimazaki_nusselt_f32(float pe, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pe` | `double` | none (dimensionless) | Péclet number on the inner diameter; finite and at least zero | Validity range: 100 to 10 000. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number (no unit). The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Pe from 100 to 1e4.
- **Errors:** Cause: `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_seban_shimazaki_nusselt(1000.0, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 11.279716078774 0
```

- **Method:** Uses the Seban-Shimazaki formula, 5 plus 0.025 times Pe to the power 0.8.

### `skupinski_nusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_skupinski_nusselt(double pe, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_skupinski_nusselt_f32(float pe, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pe` | `double` | none (dimensionless) | Péclet number on the inner diameter; finite and at least zero | Validity range: 100 to 10 000. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number (no unit). The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Pe from 100 to 1e4.
- **Errors:** Cause: `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_skupinski_nusselt(1000.0, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 10.4197898419874 0
```

- **Method:** Uses the Skupinski formula, 4.82 plus 0.0185 times Pe to the power 0.827.

### `lyon_nusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_lyon_nusselt(double pe, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_lyon_nusselt_f32(float pe, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pe` | `double` | none (dimensionless) | Péclet number on the inner diameter; finite and at least zero | Validity range: 100 to 10 000. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number (no unit). The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Pe from 100 to 1e4.
- **Errors:** Cause: `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_lyon_nusselt(1000.0, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 13.279716078774 0
```

- **Method:** Uses the Lyon formula, 7 plus 0.025 times Pe to the power 0.8.

### `vdi_laminar_mean_nusselt_t`

- **In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_vdi_laminar_mean_nusselt_t(double re, double pr, double d_over_l, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_vdi_laminar_mean_nusselt_t_f32(float re, float pr, float d_over_l, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number on the inner diameter; finite and greater than zero | Validity limit: at most 2 300. |
| `pr` | `double` | none (dimensionless) | Prandtl number; finite and greater than zero | Validity range: 0.1 to 1 000. |
| `d_over_l` | `double` | none (dimensionless) | inner diameter divided by tube length | finite and at least zero. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Constant wall temperature; range as the core docs.
- **Errors:** Cause: An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_vdi_laminar_mean_nusselt_t(1000, 5.0, 0.05, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 11.2669776627519 0
```

- **Method:** Uses the VDI entry formula for a wall at a fixed temperature.

### `shah_entry_mean_nusselt_t`

- **In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_shah_entry_mean_nusselt_t(double re, double pr, double d_over_l, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_shah_entry_mean_nusselt_t_f32(float re, float pr, float d_over_l, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number on the inner diameter; finite and greater than zero | Validity limit: at most 2 300. |
| `pr` | `double` | none (dimensionless) | Prandtl number | finite and greater than zero. |
| `d_over_l` | `double` | none (dimensionless) | inner diameter divided by tube length | finite and at least zero. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Constant wall temperature; range as the core docs.
- **Errors:** Cause: An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_shah_entry_mean_nusselt_t(1000, 5.0, 0.05, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 9.4738624779011 0
```

- **Method:** Uses the three Shah entry formulas, selected by the inverse of the Graetz number.

### `shah_london_rectangular_nusselt_t`

- **In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_shah_london_rectangular_nusselt_t(double aspect, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_shah_london_rectangular_nusselt_t_f32(float aspect, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aspect` | `double` | none (dimensionless) | shorter side divided by longer side | finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Rectangular duct; range as the core docs.
- **Errors:** Cause: The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_shah_london_rectangular_nusselt_t(0.5, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 3.388736875 0
```

- **Method:** Uses the Shah-London polynomial for this wall condition.

### `shah_london_rectangular_nusselt_h1`

- **In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_shah_london_rectangular_nusselt_h1(double aspect, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_shah_london_rectangular_nusselt_h1_f32(float aspect, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aspect` | `double` | none (dimensionless) | shorter side divided by longer side | finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Rectangular duct; range as the core docs.
- **Errors:** Cause: The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_shah_london_rectangular_nusselt_h1(0.5, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 4.125812203125 0
```

- **Method:** Uses the Shah-London polynomial for this wall condition.

### `rectangular_hydraulic_diameter`

- **In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_rectangular_hydraulic_diameter(double width, double height, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_rectangular_hydraulic_diameter_f32(float width, float height, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `double` | length, same unit as `height` | duct width | finite and greater than zero. |
| `height` | `double` | length, same unit as `width` | duct height | finite and greater than zero. |

Use the same length unit for both inputs, such as metres.

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the hydraulic diameter in the same length unit as the inputs. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: No range flag; returns 2 w h / (w + h).
- **Errors:** Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_rectangular_hydraulic_diameter(0.04, 0.02, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 0.0266666666666667 0
```

- **Method:** Divides twice the width times the height by their sum.

### `haaland_friction_factor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_haaland_friction_factor(double re, double rel_roughness, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_haaland_friction_factor_f32(float re, float rel_roughness, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number on the inner diameter; finite and greater than zero | Validity range: 4 000 to 10^8. |
| `rel_roughness` | `double` | none (dimensionless) | wall roughness height divided by inner diameter; finite and at least zero | Validity range: 0 to 0.05. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Darcy friction factor (no unit). The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Range as the core docs.
- **Errors:** Cause: An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_haaland_friction_factor(1e5, 0.001, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 0.0219662140140766 0
```

- **Method:** Uses the explicit Haaland formula.

### `swamee_jain_friction_factor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_swamee_jain_friction_factor(double re, double rel_roughness, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_swamee_jain_friction_factor_f32(float re, float rel_roughness, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number on the inner diameter; finite and greater than zero | Validity range: 5 000 to 10^8. |
| `rel_roughness` | `double` | none (dimensionless) | wall roughness height divided by inner diameter; finite and at least zero | Validity range: 0.000001 to 0.05. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Darcy friction factor (no unit). The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Range as the core docs.
- **Errors:** Cause: An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_swamee_jain_friction_factor(1e5, 0.001, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 0.0223424121639518 0
```

- **Method:** Uses the explicit Swamee-Jain formula.

### `colebrook_friction_factor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_colebrook_friction_factor(double re, double rel_roughness, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_colebrook_friction_factor_f32(float re, float rel_roughness, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none (dimensionless) | Reynolds number on the inner diameter; finite and greater than zero | Validity range: 4 000 to 10^8. |
| `rel_roughness` | `double` | none (dimensionless) | wall roughness height divided by inner diameter; finite and at least zero | Validity range: 0 to 0.05. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Darcy friction factor (no unit). The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Range as the core docs.
- **Errors:** Cause: An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the solver does not converge within 50 steps. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_colebrook_friction_factor(1e5, 0.001, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 0.0221745359445151 0
```

- **Method:** Solves the Colebrook equation by Newton steps, starting from the Haaland estimate.

### `mixed_convection_nusselt`

- **In plain words:** Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_mixed_convection_nusselt(double nu_forced, double nu_natural, double exponent, int32_t assisting, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_mixed_convection_nusselt_f32(float nu_forced, float nu_natural, float exponent, int32_t assisting, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nu_forced` | `double` | none (dimensionless) | Nusselt number from forced flow | finite and at least zero. |
| `nu_natural` | `double` | none (dimensionless) | Nusselt number from natural flow | finite and at least zero. Use the same surface and length scale for both numbers. |
| `exponent` | `double` | none (dimensionless) | combination power; finite and greater than zero | Validity range: 3 to 4. |
| `assisting` | `int32_t` | none (code) | true if natural flow helps forced flow, false if it opposes it | no unit. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number (no unit). If `nu_forced` is zero, it returns the natural value for either direction. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: `assisting` is int32: 0 opposing, 1 assisting; any other value is invalid input at position 3.
- **Errors:** Cause: A number is not finite, either Nusselt number is negative, or the exponent is not greater than zero. With positive forced flow and opposing flow, it fails when the natural term is at least the forced term. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_mixed_convection_nusselt(80.0, 40.0, 3.0, 1, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 83.2033529220762 0
```

- **Method:** Combines the Nusselt numbers with a power sum for assisting flow or a power difference for opposing flow.

### `richardson_number`

- **In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_richardson_number(double gr, double re, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_richardson_number_f32(float gr, float re, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gr` | `double` | none (dimensionless) | Grashof number | finite and at least zero. |
| `re` | `double` | none (dimensionless) | Reynolds number | finite and greater than zero. Use the same length scale and fluid properties for both. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Richardson number (no unit). The validity range for the result is 0.1 to 10. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Range as the core docs.
- **Errors:** Cause: An input is not finite, `gr` is negative, or `re` is not greater than zero. A zero `gr` gives NoValue. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_richardson_number(1e8, 1e4, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 1 0
```

- **Method:** Divides the Grashof number by the square of the Reynolds number.

### `popiel_churchill_vertical_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_popiel_churchill_vertical_cylinder_nusselt(double ra, double pr, double l_over_d, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_popiel_churchill_vertical_cylinder_nusselt_f32(float ra, float pr, float l_over_d, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `double` | none (dimensionless) | Rayleigh number on the cylinder height; finite and greater than zero | Validity limit: at most 10^12. |
| `pr` | `double` | none (dimensionless) | Prandtl number at the film temperature; finite and greater than zero | Validity range: 0.01 to 100. |
| `l_over_d` | `double` | none (dimensionless) | cylinder height divided by diameter | finite and greater than zero. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number (no unit). It uses cylinder height as its length. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Range as the core docs.
- **Errors:** Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_popiel_churchill_vertical_cylinder_nusselt(1e8, 0.7, 0.05, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 61.028938820091 0
```

- **Method:** Multiplies the Churchill-Chu vertical plate value by the Popiel-Churchill curvature correction.

### `kuehn_goldstein_horizontal_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

- **Call:** the double-precision declaration is first. The single-precision one (`float` inputs, `rm_htconv_estimate_f32` result) is second. Both have the same arguments, `out` and `detail` come last.

```c
int32_t rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt(double ra, double pr, rm_htconv_estimate *out, rm_htconv_error_detail *detail);
int32_t rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt_f32(float ra, float pr, rm_htconv_estimate_f32 *out, rm_htconv_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `double` | none (dimensionless) | Rayleigh number on the cylinder diameter | finite and greater than zero. |
| `pr` | `double` | none (dimensionless) | Prandtl number at the film temperature | finite and greater than zero. |

  `out` must not be null. It must be aligned and writable. `detail` may be null. The caller owns both and the library keeps no pointer after the call.
- **Result:** the function returns an `int32_t` status. With status 0 it writes `*out`. The `value` member holds the Nusselt number (no unit). It uses diameter as its length and has no range flag. The `out_of_range` member is 0 when every input is inside its validity range. Otherwise it holds the range code of the first input outside it (see "Number types"). Validity range: Range as the core docs.
- **Errors:** Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. In C this gives the status `RM_HTCONV_INVALID_INPUT` (1) or `RM_HTCONV_NO_VALUE` (2), with the argument position added (see "Errors"). Correct the named argument. A null `out` gives `RM_HTCONV_NULL_POINTER` (4). After any error, `out` is not changed.
- **Example:**

```c
rm_htconv_estimate out;
int32_t code = rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt(1e7, 0.7, &out, NULL);
printf("%d %.15g %d\n", (int)code, out.value, (int)out.out_of_range);
```

```text
0 24.0731915044112 0
```

- **Method:** Uses the Kuehn-Goldstein formula with a scaled power sum to avoid overflow.

## Errors

Status 0 is `RM_HTCONV_OK`. Any other status is `kind + 256 * (k + 1)`, where k is the zero-based position of the failing argument in the C call (`out` counts). If no argument matches, the status is just `kind`.
For example, an invalid `re` in `rm_htconv_colburn_nusselt` gives 257. A null `out` in the same call gives 772.

| Kind | Macro suffix after `RM_HTCONV_` | Name returned by the API |
|---|---|---|
| 0 | OK | ok |
| 1 | INVALID_INPUT | invalid_input |
| 2 | NO_VALUE | no_value |
| 3 | OUT_OF_RANGE | out_of_range |
| 4 | NULL_POINTER | null_pointer |
| 5 | PANIC | panic |
| 6 | UNKNOWN_ERROR | unknown_error |

`INVALID_INPUT` means an input breaks a rule of its domain. `NO_VALUE` means the formula has no finite positive result. `OUT_OF_RANGE` is kept for a later core version; today a range problem shows in the estimate, not as an error. `UNKNOWN_ERROR` means a core error that this interface does not know.

Three helper functions have no `detail` argument:

- `int32_t rm_htconv_error_kind(int32_t code)` returns `code & 255`.
- `const char *rm_htconv_error_kind_name(int32_t code)` returns the name from the table, or `unknown`.
- `const char *rm_htconv_version(void)` returns the version of the core library.

The two strings are static and end with a zero byte. The caller must not free them.

### Error detail

Every value function has a last argument `detail`. It may be null. If it is not null, it must be aligned, writable and not overlap another argument. The caller owns it. Use one struct for each call in progress.
The library writes `detail` after every call. On success, it is all zero.
The struct `rm_htconv_error_detail` has 208 bytes on every target:

| Member | C type | Offset (bytes) |
|---|---|---|
| code | int32_t | 0 |
| set | uint32_t | 4 |
| expected | uint64_t | 8 |
| found | uint64_t | 16 |
| index | uint64_t | 24 |
| expected_value | double | 32 |
| found_value | double | 40 |
| field | char[32] | 48 |
| reason | char[128] | 80 |

`code` equals the returned status. The bits in `set` say which numeric members are valid: `RM_HTCONV_DETAIL_EXPECTED` = 1, `RM_HTCONV_DETAIL_FOUND` = 2, `RM_HTCONV_DETAIL_INDEX` = 4, `RM_HTCONV_DETAIL_EXPECTED_VALUE` = 8 and `RM_HTCONV_DETAIL_FOUND_VALUE` = 16.
No error in this version sets a bit, so the numeric members stay zero.
`field` holds the name of the input that failed. It can be a range group such as `pe`. The status code names the C argument when one matches.
`reason` holds the text of the core library, or is empty. Both strings are UTF-8 with a zero end byte. They hold at most 31 and 127 bytes. A cut never splits a character.

## Number types


The `_f32` ending takes `float` inputs and writes a `float` value. The `_i64` ending
takes `int64_t` for each real input. Use `_i64` to keep an integer from silently changing
when C converts it to `double`: above 2^53, some integers cannot be represented. Such an
integer, including 2^53 + 1, gives an input error. An `int32_t` fits into `int64_t` without loss.

The `_ratio` ending takes `rm_ratio { int64_t num; int64_t den; }` for each real input.
These correlations round each ratio once to `double` and write `rm_htconv_estimate`, just
like the plain call. A zero denominator gives an input error. The integer and ratio forms
use the same status, range flag and optional error detail as the plain function.

This example calls all three forms with Reynolds number 10000:

```c
#include "ricemath_htconv.h"
#include <stdio.h>

int main(void)
{
    rm_htconv_estimate out;
    rm_htconv_estimate_f32 single;
    rm_ratio re = {10000, 1};
    if (rm_htconv_petukhov_friction_factor_f32(10000.0f, &single, NULL) != 0) { return 1; }
    printf("f32: %.6g\n", (double)single.value);
    if (rm_htconv_petukhov_friction_factor_i64(10000, &out, NULL) != 0) { return 1; }
    printf("i64: %.6g\n", out.value);
    if (rm_htconv_petukhov_friction_factor_ratio(re, &out, NULL) != 0) { return 1; }
    printf("ratio: %.6g\n", out.value);
    return 0;
}
```

```text
f32: 0.0314798
i64: 0.0314798
ratio: 0.0314798
```

The generator reads `docs/number-forms.tsv`; a `-` means that form is unavailable.
The following exports retain their plain and `_f32` calls but have no `_i64` or `_ratio`
call in this C binding. The generator currently supports separate real scalar arguments;
grouped properties, selector arguments and adapted core signatures need another binding shape.

| Function | Reason |
| --- | --- |
| `rm_htconv_dittus_boelter_nusselt` | it takes a heat flow code besides the real numbers |
| `rm_htconv_zukauskas_tube_bank_nusselt` | it takes a layout code or a row count besides the real numbers |
| `rm_htconv_zukauskas_row_correction` | it takes a layout code or a row count besides the real numbers |
| `rm_htconv_tube_bank_max_velocity_ratio` | it takes a layout code or a row count besides the real numbers |
| `rm_htconv_unheated_start_laminar_factor` | its C function wraps a core function of another shape |
| `rm_htconv_unheated_start_turbulent_factor` | its C function wraps a core function of another shape |
| `rm_htconv_rectangular_hydraulic_diameter` | its C function wraps a core function of another shape |
| `rm_htconv_mixed_convection_nusselt` | it takes a flow direction code besides the real numbers |
| `rm_htconv_rohsenow_heat_flux` | it takes the properties of a saturated fluid as a group of real numbers |
| `rm_htconv_rohsenow_excess_temperature` | it takes the properties of a saturated fluid as a group of real numbers |
| `rm_htconv_zuber_critical_heat_flux` | it takes the properties of a saturated fluid as a group of real numbers |
| `rm_htconv_nusselt_film_thickness` | it takes the properties of a saturated fluid as a group of real numbers |
| `rm_htconv_nusselt_film_local_coefficient` | it takes the properties of a saturated fluid as a group of real numbers |
| `rm_htconv_nusselt_film_condensation_plate` | it takes the properties of a saturated fluid as a group of real numbers |

Every value function writes one of two structs. Both are small and plain.

- `rm_htconv_estimate` has `double value` and `int32_t out_of_range`. It has 16 bytes. `value` is at offset 0, `out_of_range` at offset 8.
- `rm_htconv_estimate_f32` has `float value` and `int32_t out_of_range`. It has 8 bytes. `value` is at offset 0, `out_of_range` at offset 4.

`value` is usually a Nusselt number. The function sections name each other result (a friction factor, a ratio or a factor).
Floating inputs are `double` for the double-precision functions and `float` for the `_f32` functions. `rows` is `uint32_t` in both. Enums are `int32_t`.
A successful call with an input outside the validity range still gives status 0. Then `out_of_range` holds the code of the first input that is outside:

| Code | Macro suffix after `RM_HTCONV_RANGE_` | Meaning |
|---|---|---|
| 0 | IN | Within the stated input ranges |
| 1 | RE | `re` |
| 2 | PR | `pr` |
| 3 | RA | `ra`, including effective annulus Rayleigh numbers |
| 4 | RE_C | `re_c` |
| 5 | VISCOSITY_RATIO | `viscosity_ratio` |
| 6 | H_OVER_L | `h_over_l` |
| 7 | ST_OVER_SL | `st_over_sl` |
| 8 | PE | Peclet number `pe = re pr` |
| 9 | GZ | Graetz-related group `gz` |
| 255 | OTHER | A range name not in this version's table |

These codes are fixed. Use the macros `RM_HTCONV_RANGE_` plus the suffix.

The enum inputs have fixed values:

| Input | Macro | Code |
|---|---|---|
| `heat_flow` | `RM_HTCONV_HEAT_FLOW_TO_FLUID` | 0 |
| `heat_flow` | `RM_HTCONV_HEAT_FLOW_FROM_FLUID` | 1 |
| `layout` | `RM_HTCONV_TUBE_LAYOUT_ALIGNED` | 0 |
| `layout` | `RM_HTCONV_TUBE_LAYOUT_STAGGERED` | 1 |

For `mixed_convection_nusselt`, `assisting` is an `int32_t`: 0 means opposing flow and 1 means assisting flow. Any other value gives invalid input at argument position 3.

## Accuracy

The C library gives the same bits as the Rust crate for the same inputs. A replay test compares the two for every function and both float types.
The accuracy of the Rust crate was checked as follows. The report `docs/validation-report.json` has one line for each function and float type. It covers 31 functions, with 4026 test rows each in `f64` and in `f32`.

- An mpmath oracle at 70 digits checks each row.
- 1547 rows also have a comparison with the Python package `ht` in float64.
- 2305 monotonicity steps check that the value rises with `Re` or `Ra`.
- `worst` is the largest error in units of the bound for the row. At 1 or less, the function is inside the bound.
- 11 functions in `f64` and 9 in `f32` are inside the bound.
- The largest value is 6.160 (`f64`, `dittus_boelter_nusselt`) and 3.887 (`f32`). The report does not claim that the bound holds above 1.

### rohsenow_heat_flux

**In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `rm_htconv_rohsenow_heat_flux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 10, &out, &detail)` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 10` gives about 81 550 W/m².

### rohsenow_excess_temperature

**In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `rm_htconv_rohsenow_excess_temperature(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 100000, &out, &detail)` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 100000` gives about 10.70 K.

### zuber_critical_heat_flux

**In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `rm_htconv_zuber_critical_heat_flux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.131, &out, &detail)` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.131` gives about 1.028e6 W/m².

### nusselt_film_thickness

**In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `rm_htconv_nusselt_film_thickness(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10, &out, &detail)` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10` gives about 1.108e-4 m.

### nusselt_film_local_coefficient

**In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `rm_htconv_nusselt_film_local_coefficient(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10, &out, &detail)` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10` gives about 5642 W/(m² K).

### nusselt_film_condensation_plate

**In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `rm_htconv_nusselt_film_condensation_plate(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 1, 10, &out, &detail)` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 1, 10` gives about 6326 W/(m² K), with the wave flag set.

### condensate_flow_per_width

**In plain words:** Tells how much liquid runs off one metre of plate width.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `rm_htconv_condensate_flow_per_width(5000, 10, 1, 2257000, &out, &detail)` with `5000, 10, 1, 2257000` gives about 0.02215 kg/(m s).

### film_reynolds_number

**In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `rm_htconv_film_reynolds_number(0.02, 0.000244140625, &out, &detail)` with `0.02, 0.000244140625` gives 327.68, with the wave flag set.

### inclined_plate_gravity

**In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `rm_htconv_inclined_plate_gravity(9.75, 0.5, &out, &detail)` with `9.75, 0.5` gives about 8.556 m/s².

### zuber_large_plate_constant

**In plain words:** Gives the number pi/24, about 0.1309, of the critical heat flux theory for a large flat plate.

**Inputs:** None.  
**Result:** The constant, dimensionless. It cannot fail.  
**Example:** `rm_htconv_zuber_large_plate_constant()` with `` gives about 0.1309.

## Release notes

Newest first. This list shows what a C user can see. For all changes, see the full [CHANGELOG.md](https://github.com/ricemath/ricemath-ht-conv/blob/main/CHANGELOG.md).

### 0.1.1 (2026-12-08)

- The C library is in this repository: a static library, a shared library and a C header. Every function exists in `f64` and in `f32`. It is in no package registry; build it from a checkout.
- Status codes, range codes, enum codes and struct layouts are stable.

### 0.1.0 (2026-12-08)

- First release of the Rust crate `ricemath-ht-conv` with 31 functions for the Nusselt number and related numbers. The C library follows this crate.

## Help

If you find a fault or have a question, open an issue: [https://github.com/ricemath/ricemath-ht-conv/issues](https://github.com/ricemath/ricemath-ht-conv/issues).

## Fin efficiencies

Lengths use one common length unit. Areas use its square. Other inputs and efficiencies have no unit.
Inputs outside the stated limits report InvalidInput; an unrepresentable result reports NoValue.
The result holds a value and a range flag. Straight and pin fins use the constant-section fin equation; annular fins use its radial form.

### straight_fin_efficiency_adiabatic_tip

`rm_htconv_straight_fin_efficiency_adiabatic_tip(0, &out, &detail);` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

Inputs in order: `ml`. Status 0 writes `out.value` and clears the detail. The `_f32` export takes float inputs and `rm_htconv_estimate_f32`.

### straight_fin_efficiency_convective_tip

`rm_htconv_straight_fin_efficiency_convective_tip(0, 0, &out, &detail);` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

Inputs in order: `ml, tip_parameter`. Status 0 writes `out.value` and clears the detail. The `_f32` export takes float inputs and `rm_htconv_estimate_f32`.

### pin_fin_efficiency_adiabatic_tip

`rm_htconv_pin_fin_efficiency_adiabatic_tip(0, &out, &detail);` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

Inputs in order: `ml`. Status 0 writes `out.value` and clears the detail. The `_f32` export takes float inputs and `rm_htconv_estimate_f32`.

### pin_fin_efficiency_convective_tip

`rm_htconv_pin_fin_efficiency_convective_tip(0, 0, &out, &detail);` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

Inputs in order: `ml, tip_parameter`. Status 0 writes `out.value` and clears the detail. The `_f32` export takes float inputs and `rm_htconv_estimate_f32`.

### corrected_fin_length

`rm_htconv_corrected_fin_length(1, 1, &out, &detail);` gives `2`.

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m). **Result:** Length plus area/perimeter, in the input length unit, including zero. The correction is thickness/2 for a thin plate and diameter/4 for a pin.

Inputs in order: `length, area_over_perimeter`. Status 0 writes `out.value` and clears the detail. The `_f32` export takes float inputs and `rm_htconv_estimate_f32`.

### overall_surface_efficiency

`rm_htconv_overall_surface_efficiency(0.5, 1, 2, &out, &detail);` gives `0.75`.

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient. **Result:** Dimensionless surface efficiency: 1 - (fin_area/total_area)(1 - fin_efficiency), in [0,1].

Inputs in order: `fin_efficiency, fin_area, total_area`. Status 0 writes `out.value` and clears the detail. The `_f32` export takes float inputs and `rm_htconv_estimate_f32`.

### annular_fin_efficiency_adiabatic_tip

`rm_htconv_annular_fin_efficiency_adiabatic_tip(1, 1, &out, &detail);` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

Inputs in order: `inner_mr, outer_mr`. Status 0 writes `out.value` and clears the detail. The `_f32` export takes float inputs and `rm_htconv_estimate_f32`.

### annular_fin_efficiency_convective_tip

`rm_htconv_annular_fin_efficiency_convective_tip(1, 1, 1, &out, &detail);` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

Inputs in order: `inner_mr, outer_mr, tip_parameter`. Status 0 writes `out.value` and clears the detail. The `_f32` export takes float inputs and `rm_htconv_estimate_f32`.

## Numbers with an uncertainty

The plain calls above are unchanged. The optional headers `ricemath_ht_conv_uncertain.h` and `ricemath_ht_conv_uncertain_calls.h` are in the `include/` folder of the release archive. They add, for each function, a call that takes measured inputs (a value and a standard deviation) and returns a value with its standard deviation. Include `ricemath_htconv.h` first or let the calls header include it.

| Plain call | Measured call |
| --- | --- |
| `rm_htconv_dittus_boelter_nusselt(re, pr, flow, &out, &detail)` | `rm_ht_conv_dittus_boelter_nusselt_u(&re, &pr, flow, &out, &detail)` |
| `double` inputs, `rm_htconv_estimate` output | `rm_measured` inputs, `rm_measured_out` output |
| `_f32` form | `_f32_u` form with `rm_measured_f32` and `rm_measured_out_f32` |

`rm_measured` holds `value` and `std_dev`. `rm_measured_out` also holds `note`. A note is not an error: when the status is 0 the result is valid, and `note` tells you to take care. Note 0 means nothing to report. The note kind `near_limit` means an input, or a corner of the range, is within 2 standard deviations of a limit. The kind `unavailable` means one output has no valid uncertainty: its value and `std_dev` are NaN, and the other outputs stay valid. Call `rm_ht_conv_note_text(note)` for the text. A non-zero status (bad `std_dev`, a nominal value outside the range, or a jump of the only output) leaves the output memory unchanged.

Always check `note` after status 0. This example uses an input near its limit; the call succeeds, the result is kept, and the warning is shown:

```c
#include "ricemath_htconv.h"
#include "ricemath_ht_conv_uncertain_calls.h"
#include <stdio.h>

int main(void)
{
    rm_measured re = {1.05e4, 400.0};
    rm_measured pr = {0.7, 0.02};
    rm_measured_out out = {0.0, 0.0, 0};
    rm_htconv_error_detail detail;
    int32_t status = rm_ht_conv_dittus_boelter_nusselt_u(&re, &pr, RM_HTCONV_HEAT_FLOW_TO_FLUID, &out, &detail);
    if (status != 0) { return 1; }
    printf("measured %.6g +- %.3g\n", out.value, out.std_dev);
    if (out.note != 0) { printf("warning: %s\n", rm_ht_conv_note_text(out.note)); }
    return 0;
}
```

The file `capi/examples/uncertain_example.c` holds this example with a plain call beside it. It prints `warning: near_limit: input 0` after the result.

### Lower-level array form

Each function also has a `_propagate` export (and `_f32_propagate`). It takes arrays: `value`, `std_dev`, and an optional row-major correlation matrix `corr` (NULL for independent inputs). It writes `out_value`, `out_std_dev`, `out_note` and, if `out_grad` is not NULL, the gradient with one entry per input. Status 8 means the correlation matrix is not valid.

## Technical notes

These notes are for maintainers.

- The header is generated with `python3 -I tools/gen_capi.py`. The gate checks it with `--check`.
- For a no_std static library, install the Rust target, then build: `cargo rustc --release -p ricemath-ht-conv-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf`. The C library supplies a panic handler on this target. Link the archive with the toolchain and the runtime of the firmware. A hosted build without the default feature still uses the platform panic runtime.
- A value function checks null pointers, converts enums, calls the core, writes `out` on success, writes `detail` and returns the status. `out` is written once on success and is not touched on error. A null `out` returns `NULL_POINTER`. A non-null `out` must be aligned and writable for one estimate.
- With `std`, a caught core panic returns `PANIC`. Without `std`, panics follow the linked panic runtime (the bare-metal handler loops). The core functions normally return errors and do not panic.
- The library keeps no state: no error record, no thread-local error and no allocation. Concurrent calls with separate outputs and details are safe.
- Codes, range codes, enum codes and struct layouts are stable for the bindings of .NET, Java, Perl and Ada.
- The gate compiles `capi/tests/smoke.c` and `capi/examples/example.c`. It also runs the Rust tests in `capi/tests/`. The test `capi/tests/doc_examples.rs` compiles each example of this page, runs it and compares its output with the block that follows.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
