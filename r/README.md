# ricemath.htconv

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-conv/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-conv/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-conv/blob/main/cobol/README.md)

This library helps you estimate how well heat moves between a surface and a fluid.
A fluid is a gas or a liquid, such as air or water.
Heat moves by convection when the fluid flows past the surface.
Engineers use these estimates to choose the size of pipes, heaters, and coolers.
You supply numbers that describe the flow, the fluid, and the shape.
The library returns a value and warns you when an input is outside the range of its formula.

Use this package from R. All inputs and results are dimensionless: they have no unit, unless a function says otherwise.
Each function also has an `_f32` form. That form rounds the inputs and the result to binary32, a number type with about 7 decimal digits.

## Install

The package is in this repository. It is not on CRAN.
You need R and a C toolchain. Build the C library first, then install the package from the repository root.

```sh
cargo build --release -p ricemath-ht-conv-capi
export RICEMATH_HT_CONV_ROOT="$PWD"
R CMD INSTALL r
```

In R:

```r
library(ricemath.htconv)
```

The source folder is [r](https://github.com/ricemath/ricemath-ht-conv/tree/main/r).

## Quick start

This program gets a friction factor and a Nusselt number for air in a smooth tube.

```r
library(ricemath.htconv)

fd <- petukhov_friction_factor(1e4)
nu <- gnielinski_nusselt(1e4, 0.7, fd$value)
low <- colburn_nusselt(1e3, 0.7)
cat(sprintf("fd = %.6f\n", fd$value))
cat(sprintf("Nu = %.4f, out_of_range = %s\n", nu$value, ifelse(is.null(nu$out_of_range), "NULL", nu$out_of_range)))
cat(sprintf("Nu = %.4f, out_of_range = %s\n", low$value, ifelse(is.null(low$out_of_range), "NULL", low$out_of_range)))
```

Output:

```text
fd = 0.031480
Nu = 29.8174, out_of_range = NULL
Nu = 5.1297, out_of_range = re
```

## How to read an error

A bad input does not stop the R process. The call stops, and R returns a condition you can catch.
The message names the status code, the input that failed, and the reason.

- **status:** the C status. The low 8 bits are the kind. A known input position is `kind + 256 * (position + 1)`.
- **name:** the input that failed, such as `re`.
- **reason:** the sentence that says what is wrong.
- **kind:** `invalid_input` (class `htconv_invalid_input`) when an input is outside the formula domain. `no_value` (class `htconv_no_value`) when the formula has no positive finite value. `out_of_range` is reserved. An input outside the validity range is not an error: `out_of_range` on the result names that input.

```r
library(ricemath.htconv)

err <- tryCatch(colburn_nusselt(-1, 0.7), error = function(e) e)
cat(conditionMessage(err), "\n", sep = "")
cat(sprintf("class = %s, status = %d, name = %s\n", class(err)[1], err$status, err$name))
ok <- colburn_nusselt(1e4, 0.7)
cat(sprintf("later value = %.4f\n", ok$value))
```

Output:

```text
Invalid input: status 257, name re. must be finite and greater than 0
class = htconv_invalid_input, status = 257, name = re
later value = 32.3664
```

The last line shows that a later call still runs.

## Functions

Each function returns an `htconv_estimate`: a number and a range flag.
A range flag names the first input outside the range for which the formula is intended.
`NULL` means every input is inside that range.
The flag names are `re`, `pr`, `ra`, `re_c`, `viscosity_ratio`, `h_over_l`, `st_over_sl`, `pe`, `gz`, and `other`.

### zuber_large_plate_constant

**In plain words:** Gives the number pi/24, about 0.1309, of the critical heat flux theory for a large flat plate.

**Call:** `zuber_large_plate_constant()`. Takes no arguments and returns a single
double-precision number from the C library: the large flat plate Zuber constant.
Give this result as the constant of `zuber_critical_heat_flux`.

## Forced convection in a tube, turbulent flow

### dittus_boelter_nusselt

**In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

**Call:** `dittus_boelter_nusselt(re, pr, heat_flow)`. `heat_flow` is `"to_fluid"` or `"from_fluid"`. `dittus_boelter_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number of the flow, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number of the fluid. Must be finite and greater than 0. Good range: 0.6 to 160.
- `heat_flow`: `HeatFlow::ToFluid` if the wall heats the fluid, or `HeatFlow::FromFluid` if the fluid gives heat to the wall.

**Result:** An Estimate with the Nusselt number, based on the inner diameter.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when the result is not a finite positive number.

**Uncertain form:** `dittus_boelter_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` of 1e4 or more; `pr` from 0.6 to 160.0. No corner and no jump.

### gnielinski_nusselt

**In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

**Call:** `gnielinski_nusselt(re, pr, fd)`. `gnielinski_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd`: Darcy friction factor of the tube (not the Fanning factor). Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, when `re` is 1 000 or less, or when the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `gnielinski_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 3000.0 to 5e6; `pr` from 0.5 to 2000.0. No corner and no jump.

### petukhov_friction_factor

**In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

**Call:** `petukhov_friction_factor(re)`. `petukhov_friction_factor_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.

**Result:** An Estimate with the Darcy friction factor (dimensionless).

**It fails when:** `re` is not finite or is not greater than 0, or when 0.790 times the natural logarithm of `re`, minus 1.64, is not greater than zero. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `petukhov_friction_factor_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 3000.0 to 5e6. No corner and no jump.

### sieder_tate_turbulent_nusselt

**In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

**Call:** `sieder_tate_turbulent_nusselt(re, pr, viscosity_ratio)`. `sieder_tate_turbulent_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 16 700.
- `viscosity_ratio`: viscosity of the bulk fluid divided by the viscosity at the wall. Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `sieder_tate_turbulent_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` of 1e4 or more; `pr` from 0.7 to 16700.0. No corner and no jump.

### colburn_nusselt

**In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

**Call:** `colburn_nusselt(re, pr)`. `colburn_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.7 to 160.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `colburn_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` of 1e4 or more; `pr` from 0.7 to 160.0. No corner and no jump.

### petukhov_nusselt

**In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

**Call:** `petukhov_nusselt(re, pr, fd)`. `petukhov_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 to 5 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd`: Darcy friction factor (not the Fanning factor). Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, or the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `petukhov_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 1e4 to 5e6; `pr` from 0.5 to 2000.0. No corner and no jump.

## Forced convection in a tube, smooth laminar flow

### hausen_nusselt

**In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

**Call:** `hausen_nusselt(re, pr, d_over_l)`. `hausen_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `d_over_l`: inner diameter divided by tube length (both in the same unit). Must be finite and 0 or more. With 0 you get the long-tube value 3.66.

**Result:** An Estimate with the mean Nusselt number over the tube length.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `hausen_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

### sieder_tate_laminar_nusselt

**In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

**Call:** `sieder_tate_laminar_nusselt(re, pr, d_over_l, viscosity_ratio)`. `sieder_tate_laminar_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.48 to 16 700.
- `d_over_l`: inner diameter divided by tube length. Must be finite and 0 or more.
- `viscosity_ratio`: bulk viscosity divided by wall viscosity. Must be finite and greater than 0. Good range: 0.0044 to 9.75.

**Result:** An Estimate with the mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0, or when `d_over_l` is 0 (the formula gives no positive value). It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `sieder_tate_laminar_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pr` from 0.48 to 16700.0; `viscosity_ratio` from 0.0044 to 9.75; `gz` of 2.0 or more. No corner and no jump.

## Forced convection over a flat plate

### flat_plate_laminar_local_nusselt

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

**Call:** `flat_plate_laminar_local_nusselt(re, pr)`. `flat_plate_laminar_local_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number at the spot, based on the distance from the front edge of the plate. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `flat_plate_laminar_local_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pr` of 0.6 or more. No corner and no jump.

### flat_plate_laminar_average_nusselt

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

**Call:** `flat_plate_laminar_average_nusselt(re, pr)`. `flat_plate_laminar_average_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number based on the plate length. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `flat_plate_laminar_average_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pr` of 0.6 or more. No corner and no jump.

### flat_plate_turbulent_local_nusselt

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

**Call:** `flat_plate_turbulent_local_nusselt(re, pr)`. `flat_plate_turbulent_local_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 to 100 000 000.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `flat_plate_turbulent_local_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 5e5 to 1e8; `pr` from 0.6 to 60.0. No corner and no jump.

### flat_plate_mixed_average_nusselt

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

**Call:** `flat_plate_mixed_average_nusselt(re, pr, re_c)`. `flat_plate_mixed_average_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number based on the plate length. Must be finite and greater than 0. Good range: from `re_c` up to 100 000 000.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.
- `re_c`: Reynolds number where the flow turns rough. Must be finite and greater than 0. Often 500 000. Good range: 100 000 to 3 000 000.

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `re`, `pr` or `re_c` is not finite or is not greater than 0, or when the computed mean Nusselt number is not finite and greater than zero.

**Uncertain form:** `flat_plate_mixed_average_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pr` from 0.6 to 60.0; `re_c` from 1e5 to 3e6. No corner and no jump.

### churchill_ozoe_flat_plate_local_nusselt

**In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

**Call:** `churchill_ozoe_flat_plate_local_nusselt(re, pr)`. `churchill_ozoe_flat_plate_local_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more.

**Result:** An Estimate with the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `churchill_ozoe_flat_plate_local_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pe` of 100.0 or more. No corner and no jump.

## Forced convection over a cylinder or a sphere

### churchill_bernstein_cylinder_nusselt

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

**Call:** `churchill_bernstein_cylinder_nusselt(re, pr)`. `churchill_bernstein_cylinder_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number, based on the cylinder diameter. Must be finite and greater than 0.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: `re` times `pr` must be 0.2 or more.

**Result:** An Estimate with the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `churchill_bernstein_cylinder_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pe` of 0.2 or more. No corner and no jump.

### zukauskas_cylinder_nusselt

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

**Call:** `zukauskas_cylinder_nusselt(re, pr, pr_wall)`. `zukauskas_cylinder_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number, based on the cylinder diameter. Must be finite and greater than 0. Good range: 1 to 1 000 000.
- `pr`: Prandtl number of the stream. Must be finite and greater than 0. Good range: 0.7 to 500.
- `pr_wall`: Prandtl number at the wall temperature. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `re`, `pr` or `pr_wall` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `zukauskas_cylinder_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 1.0 to 1e6; `pr` from 0.7 to 500.0. Jumps (the output is unavailable, with the reason): `re` near 40.0; `re` near 1000.0; `re` near 200000.0; `pr` near 10.0.

### whitaker_sphere_nusselt

**In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

**Call:** `whitaker_sphere_nusselt(re, pr, viscosity_ratio)`. `whitaker_sphere_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number, based on the sphere diameter. Must be finite and greater than 0. Good range: 3.5 to 76 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.71 to 380.
- `viscosity_ratio`: viscosity of the stream divided by viscosity at the wall. Must be finite and greater than 0. Good range: 1 to 3.2.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `whitaker_sphere_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 3.5 to 7.6e4; `pr` from 0.71 to 380.0; `viscosity_ratio` from 1.0 to 3.2. No corner and no jump.

## Forced convection over a bank of tubes

### zukauskas_tube_bank_nusselt

**In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

**Call:** `zukauskas_tube_bank_nusselt(layout, re, pr, pr_wall, st_over_sl)`. `layout` is `"aligned"` or `"staggered"`. `zukauskas_tube_bank_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `layout`: `TubeLayout::Aligned` (tubes in straight lines) or `TubeLayout::Staggered` (tubes in a zigzag).
- `re`: Reynolds number, based on the tube diameter and the largest velocity in the bank. Must be finite and greater than 0. Good range: 10 to 2 000 000.
- `pr`: Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 500.
- `pr_wall`: Prandtl number at the wall. Must be finite and greater than 0.
- `st_over_sl`: the pitch across the flow divided by the pitch along the flow. Must be finite and greater than 0. For aligned tubes, 0.7 or more.

**Result:** An Estimate with the mean Nusselt number for a bank of 20 rows or more.

**It fails when:** `re`, `pr`, `pr_wall` or `st_over_sl` is not finite or is not greater than 0, or when the result is not a finite positive number.

**Uncertain form:** `zukauskas_tube_bank_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 10.0 to 2e6; `pr` from 0.7 to 500.0; `st_over_sl` of 0.7 or more. Jumps (the output is unavailable, with the reason): `re` near 100.0; `re` near 1000.0; `re` near 200000.0; `re` near 100.0; `re` near 1000.0; `re` near 200000.0; `st_over_sl` near 2.0.

### zukauskas_row_correction

**In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

**Call:** `zukauskas_row_correction(layout, rows)`. `layout` is `"aligned"` or `"staggered"` `rows` is a whole number. `zukauskas_row_correction_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `layout`: `TubeLayout::Aligned` or `TubeLayout::Staggered`.
- `rows`: the number of tube rows along the flow. A whole number from 1 to 4 294 967 295 (the `u32` limit); no unit. With 20 or more, the factor is 1.

**Result:** An Estimate with the factor (dimensionless, 1 or less). It has no range flag.

**It fails when:** `rows` is 0.

**Uncertain form:** None. This function takes plain numbers only.

### tube_bank_max_velocity_ratio

**In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

**Call:** `tube_bank_max_velocity_ratio(layout, st_over_d, sl_over_d)`. `layout` is `"aligned"` or `"staggered"`. `tube_bank_max_velocity_ratio_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `layout`: `TubeLayout::Aligned` or `TubeLayout::Staggered`.
- `st_over_d`: the pitch across the flow divided by the tube diameter. Must be finite and greater than 1.
- `sl_over_d`: the pitch along the flow divided by the tube diameter. Must be finite and greater than 0. For a staggered bank, the diagonal pitch must also be greater than 1 tube diameter.

**Result:** An Estimate with the ratio of the largest speed to the approach speed (dimensionless). It has no range flag.

**It fails when:** `st_over_d` is not finite or is 1 or less, when `sl_over_d` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `tube_bank_max_velocity_ratio_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. Corners (the result comes with a warning and the larger spread): `longitudinal_pitch` near 1.224744871.

## Natural convection on plates, cylinders and spheres

### churchill_chu_vertical_plate_nusselt

**In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

**Call:** `churchill_chu_vertical_plate_nusselt(ra, pr)`. `churchill_chu_vertical_plate_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `ra`: Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 000 (10^12) or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `churchill_chu_vertical_plate_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

### churchill_chu_vertical_plate_laminar_nusselt

**In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

**Call:** `churchill_chu_vertical_plate_laminar_nusselt(ra, pr)`. `churchill_chu_vertical_plate_laminar_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `ra`: Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 (10^9) or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `churchill_chu_vertical_plate_laminar_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

### churchill_chu_horizontal_cylinder_nusselt

**In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

**Call:** `churchill_chu_horizontal_cylinder_nusselt(ra, pr)`. `churchill_chu_horizontal_cylinder_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `ra`: Rayleigh number, based on the cylinder diameter and the film temperature. Must be finite and 0 or more. Good range: 10^12 or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `churchill_chu_horizontal_cylinder_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

### churchill_sphere_natural_nusselt

**In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

**Call:** `churchill_sphere_natural_nusselt(ra, pr)`. `churchill_sphere_natural_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `ra`: Rayleigh number, based on the sphere diameter and the film temperature. Must be finite and 0 or more. Good range: 10^11 or less.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.7 or more.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `churchill_sphere_natural_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pr` of 0.7 or more. No corner and no jump.

## Natural convection on a horizontal plate

### horizontal_plate_upper_hot_nusselt

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

**Call:** `horizontal_plate_upper_hot_nusselt(ra)`. `horizontal_plate_upper_hot_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `ra`: Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 10 000 to 10^11.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `horizontal_plate_upper_hot_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `ra` from 1e4 to 1e11. Jumps (the output is unavailable, with the reason): `ra` near 10000000.0.

### horizontal_plate_lower_hot_nusselt

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

**Call:** `horizontal_plate_lower_hot_nusselt(ra)`. `horizontal_plate_lower_hot_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `ra`: Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 100 000 to 10^10.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `horizontal_plate_lower_hot_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `ra` from 1e5 to 1e10. No corner and no jump.

## Natural convection in a closed box

### hollands_horizontal_enclosure_nusselt

**In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

**Call:** `hollands_horizontal_enclosure_nusselt(ra)`. `hollands_horizontal_enclosure_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 100 000 or less. Below about 1 708 the result is 1 (heat moves only by conduction).

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `hollands_horizontal_enclosure_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. Corners (the result comes with a warning and the larger spread): `ra` near 1708.0; `ra` near 5830.0.

### globe_dropkin_horizontal_enclosure_nusselt

**In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

**Call:** `globe_dropkin_horizontal_enclosure_nusselt(ra, pr)`. `globe_dropkin_horizontal_enclosure_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 300 000 to 7 000 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0, or when `ra` is 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `globe_dropkin_horizontal_enclosure_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `ra` from 3e5 to 7e9. No corner and no jump.

### catton_vertical_enclosure_nusselt

**In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

**Call:** `catton_vertical_enclosure_nusselt(ra, pr, h_over_l)`. `catton_vertical_enclosure_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: `ra` at most 10^10 and `ra * pr / (0.2 + pr)` at least 1 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.001 to 100 000.
- `h_over_l`: height of the layer divided by the gap. Must be finite and greater than 0. Good range: 1 to 10.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `catton_vertical_enclosure_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `ra` of 1e3 or more; `pr` from 1e-3 to 1e5; `h_over_l` from 1.0 to 10.0. Jumps (the output is unavailable, with the reason): `h_over_l` near 2.0.

### macgregor_emery_vertical_enclosure_nusselt

**In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

**Call:** `macgregor_emery_vertical_enclosure_nusselt(ra, pr, h_over_l)`. `macgregor_emery_vertical_enclosure_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 10 000 to 10 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 1 to 20 000.
- `h_over_l`: height of the layer divided by the gap. Must be finite and greater than 0. Good range: 10 to 40.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `macgregor_emery_vertical_enclosure_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `ra` from 1e4 to 1e7; `pr` from 1.0 to 2e4; `h_over_l` from 10.0 to 40.0. No corner and no jump.

## Natural convection between round shells

### concentric_cylinders_conductivity_ratio

**In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

**Call:** `concentric_cylinders_conductivity_ratio(ra, pr, diameter_ratio)`. `concentric_cylinders_conductivity_ratio_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `ra`: Rayleigh number, based on the gap width. Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_c`, not this input directly; see below.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `diameter_ratio`: outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).

**It fails when:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `concentric_cylinders_conductivity_ratio_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `ra` from 1e2 to 1e7. No corner and no jump.

### concentric_spheres_conductivity_ratio

**In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

**Call:** `concentric_spheres_conductivity_ratio(ra, pr, diameter_ratio)`. `concentric_spheres_conductivity_ratio_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `ra`: Rayleigh number, based on the gap width. Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_s`, not this input directly; see below.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `diameter_ratio`: outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).

**It fails when:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `concentric_spheres_conductivity_ratio_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `ra` from 1e2 to 1e4. No corner and no jump.

## More tube flow functions

### haaland_friction_factor

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Call:** `haaland_friction_factor(re, rel_roughness)`. `haaland_friction_factor_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `haaland_friction_factor_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 4000.0 to 1e8; `rel_roughness` from 0.0 to 0.05. No corner and no jump.

### swamee_jain_friction_factor

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Call:** `swamee_jain_friction_factor(re, rel_roughness)`. `swamee_jain_friction_factor_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 5 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0.000001 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `swamee_jain_friction_factor_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 5000.0 to 1e8; `rel_roughness` from 1e-6 to 0.05. No corner and no jump.

### colebrook_friction_factor

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Call:** `colebrook_friction_factor(re, rel_roughness)`. `colebrook_friction_factor_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the solver does not converge within 50 steps. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `colebrook_friction_factor_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 4000.0 to 1e8; `rel_roughness` from 0.0 to 0.05. No corner and no jump.

### vdi_laminar_mean_nusselt_t

**In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

**Call:** `vdi_laminar_mean_nusselt_t(re, pr, d_over_l)`. `vdi_laminar_mean_nusselt_t_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 0.1 to 1 000.
- `d_over_l`: inner diameter divided by tube length; finite and at least zero.

**Result:** An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `vdi_laminar_mean_nusselt_t_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pr` from 0.1 to 1000.0. No corner and no jump.

### shah_entry_mean_nusselt_t

**In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

**Call:** `shah_entry_mean_nusselt_t(re, pr, d_over_l)`. `shah_entry_mean_nusselt_t_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `pr`: Prandtl number; finite and greater than zero.
- `d_over_l`: inner diameter divided by tube length; finite and at least zero.

**Result:** An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `shah_entry_mean_nusselt_t_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. Jumps (the output is unavailable, with the reason): `gz` near 200.0; `gz` near 33.33333333.

### shah_london_rectangular_nusselt_t

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

**Call:** `shah_london_rectangular_nusselt_t(aspect)`. `shah_london_rectangular_nusselt_t_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `aspect`: shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `shah_london_rectangular_nusselt_t_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

### shah_london_rectangular_nusselt_h1

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

**Call:** `shah_london_rectangular_nusselt_h1(aspect)`. `shah_london_rectangular_nusselt_h1_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `aspect`: shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `shah_london_rectangular_nusselt_h1_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

### rectangular_hydraulic_diameter

**In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

**Call:** `rectangular_hydraulic_diameter(width, height)`. `rectangular_hydraulic_diameter_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `width`: duct width; finite and greater than zero.
- `height`: duct height; finite and greater than zero.
- Use the same length unit for both inputs, such as metres.

**Result:** The hydraulic diameter in the same unit as the inputs, without an Estimate wrapper.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `rectangular_hydraulic_diameter_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

## Heat transfer in liquid metals

### seban_shimazaki_nusselt

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

**Call:** `seban_shimazaki_nusselt(pe)`. `seban_shimazaki_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `seban_shimazaki_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pe` from 100.0 to 1e4. No corner and no jump.

### skupinski_nusselt

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Call:** `skupinski_nusselt(pe)`. `skupinski_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `skupinski_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pe` from 100.0 to 1e4. No corner and no jump.

### lyon_nusselt

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Call:** `lyon_nusselt(pe)`. `lyon_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `lyon_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pe` from 100.0 to 1e4. No corner and no jump.

## More flat plate functions

### flat_plate_laminar_heat_flux_local_nusselt

**In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

**Call:** `flat_plate_laminar_heat_flux_local_nusselt(re, pr)`. `flat_plate_laminar_heat_flux_local_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, less than 500 000; for `pr`, at least 0.6.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `flat_plate_laminar_heat_flux_local_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pr` of 0.6 or more. No corner and no jump.

### flat_plate_turbulent_heat_flux_local_nusselt

**In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

**Call:** `flat_plate_turbulent_heat_flux_local_nusselt(re, pr)`. `flat_plate_turbulent_heat_flux_local_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, 500 000 to 10^8; for `pr`, 0.6 to 60.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `flat_plate_turbulent_heat_flux_local_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 5e5 to 1e8; `pr` from 0.6 to 60.0. No corner and no jump.

### churchill_ozoe_heat_flux_local_nusselt

**In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

**Call:** `churchill_ozoe_heat_flux_local_nusselt(re, pr)`. `churchill_ozoe_heat_flux_local_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, at most 500 000; the product `re * pr` must be at least 100.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `churchill_ozoe_heat_flux_local_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pe` of 100.0 or more. No corner and no jump.

### unheated_start_laminar_factor

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Call:** `unheated_start_laminar_factor(xi_over_x)`. `unheated_start_laminar_factor_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `xi_over_x`: unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `unheated_start_laminar_factor_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

### unheated_start_turbulent_factor

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Call:** `unheated_start_turbulent_factor(xi_over_x)`. `unheated_start_turbulent_factor_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `xi_over_x`: unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `unheated_start_turbulent_factor_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

## More cylinder functions

### fand_cylinder_nusselt

**In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

**Call:** `fand_cylinder_nusselt(re, pr)`. `fand_cylinder_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 0.1 to 100 000.
- `pr`: Prandtl number; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `fand_cylinder_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 0.1 to 1e5. No corner and no jump.

### perkins_leppert_cylinder_nusselt

**In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

**Call:** `perkins_leppert_cylinder_nusselt(re, pr, viscosity_ratio)`. `perkins_leppert_cylinder_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 120 000.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 1 to 7.
- `viscosity_ratio`: viscosity in the main flow divided by viscosity at the wall; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `perkins_leppert_cylinder_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 2e3 to 1.2e5; `pr` from 1.0 to 7.0. No corner and no jump.

### sanitjai_goldstein_cylinder_nusselt

**In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

**Call:** `sanitjai_goldstein_cylinder_nusselt(re, pr)`. `sanitjai_goldstein_cylinder_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 90 000.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 0.7 to 176.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `sanitjai_goldstein_cylinder_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 2e3 to 9e4; `pr` from 0.7 to 176.0. No corner and no jump.

### popiel_churchill_vertical_cylinder_nusselt

**In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

**Call:** `popiel_churchill_vertical_cylinder_nusselt(ra, pr, l_over_d)`. `popiel_churchill_vertical_cylinder_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `ra`: Rayleigh number on the cylinder height; finite and greater than zero. Validity limit: at most 10^12.
- `pr`: Prandtl number at the film temperature; finite and greater than zero. Validity range: 0.01 to 100.
- `l_over_d`: cylinder height divided by diameter; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It uses cylinder height as its length.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `popiel_churchill_vertical_cylinder_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pr` from 0.01 to 100.0. No corner and no jump.

### kuehn_goldstein_horizontal_cylinder_nusselt

**In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

**Call:** `kuehn_goldstein_horizontal_cylinder_nusselt(ra, pr)`. `kuehn_goldstein_horizontal_cylinder_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `ra`: Rayleigh number on the cylinder diameter; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It uses diameter as its length and has no range flag.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `kuehn_goldstein_horizontal_cylinder_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

## Combined natural and forced flow

### mixed_convection_nusselt

**In plain words:** Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.

**Call:** `mixed_convection_nusselt(nu_forced, nu_natural, exponent, assisting)`. `assisting` is `"assisting"` or `"opposing"`. `mixed_convection_nusselt_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `nu_forced`: Nusselt number from forced flow; finite and at least zero.
- `nu_natural`: Nusselt number from natural flow; finite and at least zero. Use the same surface and length scale for both numbers.
- `exponent`: combination power; finite and greater than zero. Validity range: 3 to 4.
- `assisting`: true if natural flow helps forced flow, false if it opposes it; no unit.

**Result:** An Estimate with the Nusselt number (no unit). If `nu_forced` is zero, it returns the natural value for either direction.

**It fails when:** A number is not finite, either Nusselt number is negative, or the exponent is not greater than zero. With positive forced flow and opposing flow, it fails when the natural term is at least the forced term. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `mixed_convection_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `exponent` from 3.0 to 4.0; `exponent` from 3.0 to 4.0. Corners (the result comes with a warning and the larger spread): `nu_forced` near 1.0e-30.

### richardson_number

**In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

**Call:** `richardson_number(gr, re)`. `richardson_number_f32` takes the same arguments and calculates in binary32.

**Inputs:**

- `gr`: Grashof number; finite and at least zero.
- `re`: Reynolds number; finite and greater than zero. Use the same length scale and fluid properties for both.

**Result:** An Estimate with the Richardson number (no unit). The validity range for the result is 0.1 to 10.

**It fails when:** An input is not finite, `gr` is negative, or `re` is not greater than zero. A zero `gr` gives NoValue. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `richardson_number_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

## Fin efficiencies

### straight_fin_efficiency_adiabatic_tip

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Call:** `straight_fin_efficiency_adiabatic_tip(ml)`. `straight_fin_efficiency_adiabatic_tip_f32` takes the same arguments and calculates in binary32.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Uncertain form:** `straight_fin_efficiency_adiabatic_tip_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

### straight_fin_efficiency_convective_tip

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Call:** `straight_fin_efficiency_convective_tip(ml, tip_parameter)`. `straight_fin_efficiency_convective_tip_f32` takes the same arguments and calculates in binary32.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Uncertain form:** `straight_fin_efficiency_convective_tip_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. Corners (the result comes with a warning and the larger spread): `tip_parameter` near 1.2; `ml` near 1.0e-30.

### pin_fin_efficiency_adiabatic_tip

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Call:** `pin_fin_efficiency_adiabatic_tip(ml)`. `pin_fin_efficiency_adiabatic_tip_f32` takes the same arguments and calculates in binary32.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Uncertain form:** `pin_fin_efficiency_adiabatic_tip_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

### pin_fin_efficiency_convective_tip

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Call:** `pin_fin_efficiency_convective_tip(ml, tip_parameter)`. `pin_fin_efficiency_convective_tip_f32` takes the same arguments and calculates in binary32.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Uncertain form:** `pin_fin_efficiency_convective_tip_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

### corrected_fin_length

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Call:** `corrected_fin_length(length, area_over_perimeter)`. `corrected_fin_length_f32` takes the same arguments and calculates in binary32.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m).

**Result:** Corrected length in the input length unit, including zero.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Uncertain form:** `corrected_fin_length_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

### overall_surface_efficiency

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Call:** `overall_surface_efficiency(fin_efficiency, fin_area, total_area)`. `overall_surface_efficiency_f32` takes the same arguments and calculates in binary32.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient.

**Result:** Dimensionless surface efficiency in [0,1].

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Uncertain form:** `overall_surface_efficiency_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

### annular_fin_efficiency_adiabatic_tip

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Call:** `annular_fin_efficiency_adiabatic_tip(inner_mr, outer_mr)`. `annular_fin_efficiency_adiabatic_tip_f32` takes the same arguments and calculates in binary32.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Uncertain form:** `annular_fin_efficiency_adiabatic_tip_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

### annular_fin_efficiency_convective_tip

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Call:** `annular_fin_efficiency_convective_tip(inner_mr, outer_mr, tip_parameter)`. `annular_fin_efficiency_convective_tip_f32` takes the same arguments and calculates in binary32.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Uncertain form:** `annular_fin_efficiency_convective_tip_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

## Boiling and film condensation

### rohsenow_heat_flux

**In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

**Call:** `rohsenow_heat_flux(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, delta_t)`. `rohsenow_heat_flux_f32` takes the same arguments and calculates in binary32.

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the constant Csf (dimensionless, for water on copper 0.013, on nickel 0.006, on polished stainless steel 0.0132); the exponent n (1.0 for water, 1.7 for other fluids as a rule); and the excess temperature |Tw - Tsat| [K].

**Result:** Heat flux [W/m²]; it is 8 times larger when the excess temperature doubles.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

### rohsenow_excess_temperature

**In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

**Call:** `rohsenow_excess_temperature(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heat_flux)`. `rohsenow_excess_temperature_f32` takes the same arguments and calculates in binary32.

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; Csf; n; and the heat flux q [W/m²].

**Result:** Excess temperature [K].

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

### zuber_critical_heat_flux

**In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

**Call:** `zuber_critical_heat_flux(rl, rv, ml, kl, cpl, hfg, st, g, constant)`. `zuber_critical_heat_flux_f32` takes the same arguments and calculates in binary32.

**Inputs:** The `Saturation` value (rl, rv, hfg and st are used), gravity g [m/s²] and the constant C (dimensionless, above 0).

**Result:** Critical heat flux [W/m²].

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

### inclined_plate_gravity

**In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

**Call:** `inclined_plate_gravity(g, angle)`. `inclined_plate_gravity_f32` takes the same arguments and calculates in binary32.

**Inputs:** Gravity g [m/s²] above 0 and the angle from the vertical in radians, from 0 up to but not including pi/2.

**Result:** Effective gravity [m/s²].

**It fails when:** The angle is outside its range or g is not above 0.

### nusselt_film_thickness

**In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

**Call:** `nusselt_film_thickness(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t)`. `nusselt_film_thickness_f32` takes the same arguments and calculates in binary32.

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the distance x [m]; and the excess temperature [K].

**Result:** Film thickness [m].

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

### nusselt_film_local_coefficient

**In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

**Call:** `nusselt_film_local_coefficient(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t)`. `nusselt_film_local_coefficient_f32` takes the same arguments and calculates in binary32.

**Inputs:** The same arguments as the film thickness.

**Result:** Local coefficient [W/(m² K)].

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

### nusselt_film_condensation_plate

**In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

**Call:** `nusselt_film_condensation_plate(rl, rv, ml, kl, cpl, hfg, st, g, length, delta_t)`. `nusselt_film_condensation_plate_f32` takes the same arguments and calculates in binary32.

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; plate length L [m]; and the excess temperature [K].

**Result:** Mean coefficient [W/(m² K)], with a range flag above film Reynolds number 30.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

### condensate_flow_per_width

**In plain words:** Tells how much liquid runs off one metre of plate width.

**Call:** `condensate_flow_per_width(mean_coefficient, delta_t, length, latent_heat)`. `condensate_flow_per_width_f32` takes the same arguments and calculates in binary32.

**Inputs:** The mean coefficient [W/(m² K)], the excess temperature [K], the length [m] and the latent heat [J/kg], all above 0.

**Result:** Flow [kg/(s m)].

**It fails when:** An argument is not finite and above 0.

### film_reynolds_number

**In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

**Call:** `film_reynolds_number(flow, liquid_viscosity)`. `film_reynolds_number_f32` takes the same arguments and calculates in binary32.

**Inputs:** The flow per metre of width [kg/(s m)] and the liquid viscosity [Pa s], both above 0.

**Result:** Reynolds number, dimensionless, with a range flag above 30.

**It fails when:** An argument is not finite and above 0.

Not in this language: abs, batch_kernel, cbrt, checked, exp, exp_m1, flat_plate_laminar_local_nusselt_batch, from_f64, in_range, is_finite, is_nan, ln, ln_1p, petukhov_nusselt_batch, powf, richardson_number_batch, sqrt, to_f64

## Release notes

- **0.1.1:** the R package `ricemath.htconv` calls the C library from R.
- **0.1.0:** first release of the Rust core, which this package calls.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
