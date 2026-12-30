# Fortran binding of ricemath-ht-conv

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-conv/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-conv/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-conv/blob/main/cobol/README.md)


## Forced convection in a tube, turbulent flow

**Example for this group** (file `fortran/test/nusselt.f90`; the test script compares its output):

```fortran
! Example: the Nusselt number of turbulent pipe flow (Dittus-Boelter), then a bad input.
program nusselt
  use, intrinsic :: iso_c_binding
  use ricemath_htconv
  implicit none
  type(htconv_estimate) :: est
  type(htconv_error_detail) :: detail
  integer(c_int32_t) :: status

  call dittus_boelter_nusselt(50000.0_c_double, 7.0_c_double, 0_c_int32_t, est, status)
  write (*, '(a, f10.4)') 'Nusselt number: ', est%value
  write (*, '(a, i0)') 'Outside the validity range: ', est%out_of_range
  call dittus_boelter_nusselt(-5.0_c_double, 7.0_c_double, 0_c_int32_t, est, status, detail)
  write (*, '(a, i0, 2a)') 'Error, status ', status, ', input ', htconv_detail_field(detail)
end program nusselt
```

Output:

```text
Nusselt number:      287.7021
Outside the validity range: +0000000000
Error, status +0000000257, input re
```

### dittus_boelter_nusselt

`call dittus_boelter_nusselt(re, pr, heat_flow, result, status, detail)`. Use `dittus_boelter_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number of the flow, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr` (`real(c_double)`): Prandtl number of the fluid. Must be finite and greater than 0. Good range: 0.6 to 160.
- `heat_flow` (`integer(c_int32_t)`): `0` if the wall heats the fluid, or `1` if the fluid gives heat to the wall.

**Result:** An estimate with the Nusselt number, based on the inner diameter. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when the result is not a finite positive number. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### gnielinski_nusselt

`call gnielinski_nusselt(re, pr, fd, result, status, detail)`. Use `gnielinski_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.
- `pr` (`real(c_double)`): Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd` (`real(c_double)`): Darcy friction factor of the tube (not the Fanning factor). Must be finite and greater than 0.

**Result:** An estimate with the Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, when `re` is 1 000 or less, or when the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### petukhov_friction_factor

`call petukhov_friction_factor(re, result, status, detail)`. Use `petukhov_friction_factor_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.

**Result:** An estimate with the Darcy friction factor (dimensionless). In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `re` is not finite or is not greater than 0, or when 0.790 times the natural logarithm of `re`, minus 1.64, is not greater than zero. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### sieder_tate_turbulent_nusselt

`call sieder_tate_turbulent_nusselt(re, pr, viscosity_ratio, result, status, detail)`. Use `sieder_tate_turbulent_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr` (`real(c_double)`): Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 16 700.
- `viscosity_ratio` (`real(c_double)`): viscosity of the bulk fluid divided by the viscosity at the wall. Must be finite and greater than 0.

**Result:** An estimate with the Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### colburn_nusselt

`call colburn_nusselt(re, pr, result, status, detail)`. Use `colburn_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr` (`real(c_double)`): Prandtl number. Must be finite and greater than 0. Good range: 0.7 to 160.

**Result:** An estimate with the Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### petukhov_nusselt

`call petukhov_nusselt(re, pr, fd, result, status, detail)`. Use `petukhov_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 to 5 000 000.
- `pr` (`real(c_double)`): Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd` (`real(c_double)`): Darcy friction factor (not the Fanning factor). Must be finite and greater than 0.

**Result:** An estimate with the Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, or the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

## Forced convection in a tube, smooth laminar flow

### hausen_nusselt

`call hausen_nusselt(re, pr, d_over_l, result, status, detail)`. Use `hausen_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `pr` (`real(c_double)`): Prandtl number. Must be finite and greater than 0.
- `d_over_l` (`real(c_double)`): inner diameter divided by tube length (both in the same unit). Must be finite and 0 or more. With 0 you get the long-tube value 3.66.

**Result:** An estimate with the mean Nusselt number over the tube length. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### sieder_tate_laminar_nusselt

`call sieder_tate_laminar_nusselt(re, pr, d_over_l, viscosity_ratio, result, status, detail)`. Use `sieder_tate_laminar_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `pr` (`real(c_double)`): Prandtl number. Must be finite and greater than 0. Good range: 0.48 to 16 700.
- `d_over_l` (`real(c_double)`): inner diameter divided by tube length. Must be finite and 0 or more.
- `viscosity_ratio` (`real(c_double)`): bulk viscosity divided by wall viscosity. Must be finite and greater than 0. Good range: 0.0044 to 9.75.

**Result:** An estimate with the mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0, or when `d_over_l` is 0 (the formula gives no positive value). It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

## Forced convection over a flat plate

### flat_plate_laminar_local_nusselt

`call flat_plate_laminar_local_nusselt(re, pr, result, status, detail)`. Use `flat_plate_laminar_local_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number at the spot, based on the distance from the front edge of the plate. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr` (`real(c_double)`): Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An estimate with the local Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### flat_plate_laminar_average_nusselt

`call flat_plate_laminar_average_nusselt(re, pr, result, status, detail)`. Use `flat_plate_laminar_average_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number based on the plate length. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr` (`real(c_double)`): Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An estimate with the mean Nusselt number of the plate. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### flat_plate_turbulent_local_nusselt

`call flat_plate_turbulent_local_nusselt(re, pr, result, status, detail)`. Use `flat_plate_turbulent_local_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 to 100 000 000.
- `pr` (`real(c_double)`): Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.

**Result:** An estimate with the local Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### flat_plate_mixed_average_nusselt

`call flat_plate_mixed_average_nusselt(re, pr, re_c, result, status, detail)`. Use `flat_plate_mixed_average_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number based on the plate length. Must be finite and greater than 0. Good range: from `re_c` up to 100 000 000.
- `pr` (`real(c_double)`): Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.
- `re_c` (`real(c_double)`): Reynolds number where the flow turns rough. Must be finite and greater than 0. Often 500 000. Good range: 100 000 to 3 000 000.

**Result:** An estimate with the mean Nusselt number of the plate. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `re`, `pr` or `re_c` is not finite or is not greater than 0, or when the computed mean Nusselt number is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### churchill_ozoe_flat_plate_local_nusselt

`call churchill_ozoe_flat_plate_local_nusselt(re, pr, result, status, detail)`. Use `churchill_ozoe_flat_plate_local_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr` (`real(c_double)`): Prandtl number at the film temperature. Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more.

**Result:** An estimate with the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

## Forced convection over a cylinder or a sphere

### churchill_bernstein_cylinder_nusselt

`call churchill_bernstein_cylinder_nusselt(re, pr, result, status, detail)`. Use `churchill_bernstein_cylinder_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number, based on the cylinder diameter. Must be finite and greater than 0.
- `pr` (`real(c_double)`): Prandtl number. Must be finite and greater than 0. Good range: `re` times `pr` must be 0.2 or more.

**Result:** An estimate with the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### zukauskas_cylinder_nusselt

`call zukauskas_cylinder_nusselt(re, pr, pr_wall, result, status, detail)`. Use `zukauskas_cylinder_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number, based on the cylinder diameter. Must be finite and greater than 0. Good range: 1 to 1 000 000.
- `pr` (`real(c_double)`): Prandtl number of the stream. Must be finite and greater than 0. Good range: 0.7 to 500.
- `pr_wall` (`real(c_double)`): Prandtl number at the wall temperature. Must be finite and greater than 0.

**Result:** An estimate with the mean Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `re`, `pr` or `pr_wall` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### whitaker_sphere_nusselt

`call whitaker_sphere_nusselt(re, pr, viscosity_ratio, result, status, detail)`. Use `whitaker_sphere_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number, based on the sphere diameter. Must be finite and greater than 0. Good range: 3.5 to 76 000.
- `pr` (`real(c_double)`): Prandtl number. Must be finite and greater than 0. Good range: 0.71 to 380.
- `viscosity_ratio` (`real(c_double)`): viscosity of the stream divided by viscosity at the wall. Must be finite and greater than 0. Good range: 1 to 3.2.

**Result:** An estimate with the mean Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

## Forced convection over a bank of tubes

### zukauskas_tube_bank_nusselt

`call zukauskas_tube_bank_nusselt(layout, re, pr, pr_wall, st_over_sl, result, status, detail)`. Use `zukauskas_tube_bank_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

**Inputs:**

- `layout` (`integer(c_int32_t)`): `0` (tubes in straight lines) or `1` (tubes in a zigzag).
- `re` (`real(c_double)`): Reynolds number, based on the tube diameter and the largest velocity in the bank. Must be finite and greater than 0. Good range: 10 to 2 000 000.
- `pr` (`real(c_double)`): Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 500.
- `pr_wall` (`real(c_double)`): Prandtl number at the wall. Must be finite and greater than 0.
- `st_over_sl` (`real(c_double)`): the pitch across the flow divided by the pitch along the flow. Must be finite and greater than 0. For aligned tubes, 0.7 or more.

**Result:** An estimate with the mean Nusselt number for a bank of 20 rows or more. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `re`, `pr`, `pr_wall` or `st_over_sl` is not finite or is not greater than 0, or when the result is not a finite positive number. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### zukauskas_row_correction

`call zukauskas_row_correction(layout, rows, result, status, detail)`. Use `zukauskas_row_correction_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

**Inputs:**

- `layout` (`integer(c_int32_t)`): `0` or `1`.
- `rows` (`integer(c_int32_t)`): the number of tube rows along the flow. A whole number from 1 to 4 294 967 295 (the `u32` limit); no unit. With 20 or more, the factor is 1.

**Result:** An estimate with the factor (dimensionless, 1 or less). It has no range flag. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `rows` is 0. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### tube_bank_max_velocity_ratio

`call tube_bank_max_velocity_ratio(layout, st_over_d, sl_over_d, result, status, detail)`. Use `tube_bank_max_velocity_ratio_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

**Inputs:**

- `layout` (`integer(c_int32_t)`): `0` or `1`.
- `st_over_d` (`real(c_double)`): the pitch across the flow divided by the tube diameter. Must be finite and greater than 1.
- `sl_over_d` (`real(c_double)`): the pitch along the flow divided by the tube diameter. Must be finite and greater than 0. For a staggered bank, the diagonal pitch must also be greater than 1 tube diameter.

**Result:** An estimate with the ratio of the largest speed to the approach speed (dimensionless). It has no range flag. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `st_over_d` is not finite or is 1 or less, when `sl_over_d` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

## Natural convection on plates, cylinders and spheres

### churchill_chu_vertical_plate_nusselt

`call churchill_chu_vertical_plate_nusselt(ra, pr, result, status, detail)`. Use `churchill_chu_vertical_plate_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

**Inputs:**

- `ra` (`real(c_double)`): Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 000 (10^12) or less.
- `pr` (`real(c_double)`): Prandtl number. Must be finite and greater than 0.

**Result:** An estimate with the mean Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### churchill_chu_vertical_plate_laminar_nusselt

`call churchill_chu_vertical_plate_laminar_nusselt(ra, pr, result, status, detail)`. Use `churchill_chu_vertical_plate_laminar_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

**Inputs:**

- `ra` (`real(c_double)`): Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 (10^9) or less.
- `pr` (`real(c_double)`): Prandtl number. Must be finite and greater than 0.

**Result:** An estimate with the mean Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### churchill_chu_horizontal_cylinder_nusselt

`call churchill_chu_horizontal_cylinder_nusselt(ra, pr, result, status, detail)`. Use `churchill_chu_horizontal_cylinder_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

**Inputs:**

- `ra` (`real(c_double)`): Rayleigh number, based on the cylinder diameter and the film temperature. Must be finite and 0 or more. Good range: 10^12 or less.
- `pr` (`real(c_double)`): Prandtl number. Must be finite and greater than 0.

**Result:** An estimate with the mean Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### churchill_sphere_natural_nusselt

`call churchill_sphere_natural_nusselt(ra, pr, result, status, detail)`. Use `churchill_sphere_natural_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

**Inputs:**

- `ra` (`real(c_double)`): Rayleigh number, based on the sphere diameter and the film temperature. Must be finite and 0 or more. Good range: 10^11 or less.
- `pr` (`real(c_double)`): Prandtl number. Must be finite and greater than 0. Good range: 0.7 or more.

**Result:** An estimate with the mean Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

## Natural convection on a horizontal plate

### horizontal_plate_upper_hot_nusselt

`call horizontal_plate_upper_hot_nusselt(ra, result, status, detail)`. Use `horizontal_plate_upper_hot_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

**Inputs:**

- `ra` (`real(c_double)`): Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 10 000 to 10^11.

**Result:** An estimate with the mean Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### horizontal_plate_lower_hot_nusselt

`call horizontal_plate_lower_hot_nusselt(ra, result, status, detail)`. Use `horizontal_plate_lower_hot_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

**Inputs:**

- `ra` (`real(c_double)`): Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 100 000 to 10^10.

**Result:** An estimate with the mean Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

## Natural convection in a closed box

### hollands_horizontal_enclosure_nusselt

`call hollands_horizontal_enclosure_nusselt(ra, result, status, detail)`. Use `hollands_horizontal_enclosure_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

**Inputs:**

- `ra` (`real(c_double)`): Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 100 000 or less. Below about 1 708 the result is 1 (heat moves only by conduction).

**Result:** An estimate with the Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### globe_dropkin_horizontal_enclosure_nusselt

`call globe_dropkin_horizontal_enclosure_nusselt(ra, pr, result, status, detail)`. Use `globe_dropkin_horizontal_enclosure_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

**Inputs:**

- `ra` (`real(c_double)`): Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 300 000 to 7 000 000 000.
- `pr` (`real(c_double)`): Prandtl number. Must be finite and greater than 0.

**Result:** An estimate with the Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0, or when `ra` is 0. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### catton_vertical_enclosure_nusselt

`call catton_vertical_enclosure_nusselt(ra, pr, h_over_l, result, status, detail)`. Use `catton_vertical_enclosure_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

**Inputs:**

- `ra` (`real(c_double)`): Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: `ra` at most 10^10 and `ra * pr / (0.2 + pr)` at least 1 000.
- `pr` (`real(c_double)`): Prandtl number. Must be finite and greater than 0. Good range: 0.001 to 100 000.
- `h_over_l` (`real(c_double)`): height of the layer divided by the gap. Must be finite and greater than 0. Good range: 1 to 10.

**Result:** An estimate with the Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### macgregor_emery_vertical_enclosure_nusselt

`call macgregor_emery_vertical_enclosure_nusselt(ra, pr, h_over_l, result, status, detail)`. Use `macgregor_emery_vertical_enclosure_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

**Inputs:**

- `ra` (`real(c_double)`): Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 10 000 to 10 000 000.
- `pr` (`real(c_double)`): Prandtl number. Must be finite and greater than 0. Good range: 1 to 20 000.
- `h_over_l` (`real(c_double)`): height of the layer divided by the gap. Must be finite and greater than 0. Good range: 10 to 40.

**Result:** An estimate with the Nusselt number. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

## Natural convection between round shells

### concentric_cylinders_conductivity_ratio

`call concentric_cylinders_conductivity_ratio(ra, pr, diameter_ratio, result, status, detail)`. Use `concentric_cylinders_conductivity_ratio_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

**Inputs:**

- `ra` (`real(c_double)`): Rayleigh number, based on the gap width. Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_c`, not this input directly; see below.
- `pr` (`real(c_double)`): Prandtl number. Must be finite and greater than 0.
- `diameter_ratio` (`real(c_double)`): outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### concentric_spheres_conductivity_ratio

`call concentric_spheres_conductivity_ratio(ra, pr, diameter_ratio, result, status, detail)`. Use `concentric_spheres_conductivity_ratio_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

**Inputs:**

- `ra` (`real(c_double)`): Rayleigh number, based on the gap width. Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_s`, not this input directly; see below.
- `pr` (`real(c_double)`): Prandtl number. Must be finite and greater than 0.
- `diameter_ratio` (`real(c_double)`): outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

## More tube flow functions

### haaland_friction_factor

`call haaland_friction_factor(re, rel_roughness, result, status, detail)`. Use `haaland_friction_factor_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `rel_roughness` (`real(c_double)`): wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An estimate with the Darcy friction factor (no unit). In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### swamee_jain_friction_factor

`call swamee_jain_friction_factor(re, rel_roughness, result, status, detail)`. Use `swamee_jain_friction_factor_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number on the inner diameter; finite and greater than zero. Validity range: 5 000 to 10^8.
- `rel_roughness` (`real(c_double)`): wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0.000001 to 0.05.

**Result:** An estimate with the Darcy friction factor (no unit). In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### colebrook_friction_factor

`call colebrook_friction_factor(re, rel_roughness, result, status, detail)`. Use `colebrook_friction_factor_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `rel_roughness` (`real(c_double)`): wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An estimate with the Darcy friction factor (no unit). In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the solver does not converge within 50 steps. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### vdi_laminar_mean_nusselt_t

`call vdi_laminar_mean_nusselt_t(re, pr, d_over_l, result, status, detail)`. Use `vdi_laminar_mean_nusselt_t_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `pr` (`real(c_double)`): Prandtl number; finite and greater than zero. Validity range: 0.1 to 1 000.
- `d_over_l` (`real(c_double)`): inner diameter divided by tube length; finite and at least zero.

**Result:** An estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### shah_entry_mean_nusselt_t

`call shah_entry_mean_nusselt_t(re, pr, d_over_l, result, status, detail)`. Use `shah_entry_mean_nusselt_t_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `pr` (`real(c_double)`): Prandtl number; finite and greater than zero.
- `d_over_l` (`real(c_double)`): inner diameter divided by tube length; finite and at least zero.

**Result:** An estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### shah_london_rectangular_nusselt_t

`call shah_london_rectangular_nusselt_t(aspect, result, status, detail)`. Use `shah_london_rectangular_nusselt_t_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

**Inputs:**

- `aspect` (`real(c_double)`): shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### shah_london_rectangular_nusselt_h1

`call shah_london_rectangular_nusselt_h1(aspect, result, status, detail)`. Use `shah_london_rectangular_nusselt_h1_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

**Inputs:**

- `aspect` (`real(c_double)`): shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### rectangular_hydraulic_diameter

`call rectangular_hydraulic_diameter(width, height, result, status, detail)`. Use `rectangular_hydraulic_diameter_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

**Inputs:**

- `width` (`real(c_double)`): duct width; finite and greater than zero.
- `height` (`real(c_double)`): duct height; finite and greater than zero.
- Use the same length unit for both inputs, such as metres.

**Result:** The hydraulic diameter in the same unit as the inputs, without an Estimate wrapper. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

## Heat transfer in liquid metals

### seban_shimazaki_nusselt

`call seban_shimazaki_nusselt(pe, result, status, detail)`. Use `seban_shimazaki_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:**

- `pe` (`real(c_double)`): Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An estimate with the Nusselt number (no unit). In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### skupinski_nusselt

`call skupinski_nusselt(pe, result, status, detail)`. Use `skupinski_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:**

- `pe` (`real(c_double)`): Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An estimate with the Nusselt number (no unit). In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### lyon_nusselt

`call lyon_nusselt(pe, result, status, detail)`. Use `lyon_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:**

- `pe` (`real(c_double)`): Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An estimate with the Nusselt number (no unit). In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

## More flat plate functions

### flat_plate_laminar_heat_flux_local_nusselt

`call flat_plate_laminar_heat_flux_local_nusselt(re, pr, result, status, detail)`. Use `flat_plate_laminar_heat_flux_local_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr` (`real(c_double)`): Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, less than 500 000; for `pr`, at least 0.6.

**Result:** An estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### flat_plate_turbulent_heat_flux_local_nusselt

`call flat_plate_turbulent_heat_flux_local_nusselt(re, pr, result, status, detail)`. Use `flat_plate_turbulent_heat_flux_local_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr` (`real(c_double)`): Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, 500 000 to 10^8; for `pr`, 0.6 to 60.

**Result:** An estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### churchill_ozoe_heat_flux_local_nusselt

`call churchill_ozoe_heat_flux_local_nusselt(re, pr, result, status, detail)`. Use `churchill_ozoe_heat_flux_local_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr` (`real(c_double)`): Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, at most 500 000; the product `re * pr` must be at least 100.

**Result:** An estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### unheated_start_laminar_factor

`call unheated_start_laminar_factor(xi_over_x, result, status, detail)`. Use `unheated_start_laminar_factor_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Inputs:**

- `xi_over_x` (`real(c_double)`): unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### unheated_start_turbulent_factor

`call unheated_start_turbulent_factor(xi_over_x, result, status, detail)`. Use `unheated_start_turbulent_factor_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Inputs:**

- `xi_over_x` (`real(c_double)`): unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

## More cylinder functions

### fand_cylinder_nusselt

`call fand_cylinder_nusselt(re, pr, result, status, detail)`. Use `fand_cylinder_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 0.1 to 100 000.
- `pr` (`real(c_double)`): Prandtl number; finite and greater than zero.

**Result:** An estimate with the Nusselt number (no unit). It is the mean around the cylinder. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### perkins_leppert_cylinder_nusselt

`call perkins_leppert_cylinder_nusselt(re, pr, viscosity_ratio, result, status, detail)`. Use `perkins_leppert_cylinder_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 120 000.
- `pr` (`real(c_double)`): Prandtl number; finite and greater than zero. Validity range: 1 to 7.
- `viscosity_ratio` (`real(c_double)`): viscosity in the main flow divided by viscosity at the wall; finite and greater than zero.

**Result:** An estimate with the Nusselt number (no unit). It is the mean around the cylinder. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### sanitjai_goldstein_cylinder_nusselt

`call sanitjai_goldstein_cylinder_nusselt(re, pr, result, status, detail)`. Use `sanitjai_goldstein_cylinder_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

**Inputs:**

- `re` (`real(c_double)`): Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 90 000.
- `pr` (`real(c_double)`): Prandtl number; finite and greater than zero. Validity range: 0.7 to 176.

**Result:** An estimate with the Nusselt number (no unit). It is the mean around the cylinder. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### popiel_churchill_vertical_cylinder_nusselt

`call popiel_churchill_vertical_cylinder_nusselt(ra, pr, l_over_d, result, status, detail)`. Use `popiel_churchill_vertical_cylinder_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

**Inputs:**

- `ra` (`real(c_double)`): Rayleigh number on the cylinder height; finite and greater than zero. Validity limit: at most 10^12.
- `pr` (`real(c_double)`): Prandtl number at the film temperature; finite and greater than zero. Validity range: 0.01 to 100.
- `l_over_d` (`real(c_double)`): cylinder height divided by diameter; finite and greater than zero.

**Result:** An estimate with the Nusselt number (no unit). It uses cylinder height as its length. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### kuehn_goldstein_horizontal_cylinder_nusselt

`call kuehn_goldstein_horizontal_cylinder_nusselt(ra, pr, result, status, detail)`. Use `kuehn_goldstein_horizontal_cylinder_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

**Inputs:**

- `ra` (`real(c_double)`): Rayleigh number on the cylinder diameter; finite and greater than zero.
- `pr` (`real(c_double)`): Prandtl number at the film temperature; finite and greater than zero.

**Result:** An estimate with the Nusselt number (no unit). It uses diameter as its length and has no range flag. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

## Combined natural and forced flow

### mixed_convection_nusselt

`call mixed_convection_nusselt(nu_forced, nu_natural, exponent, assisting, result, status, detail)`. Use `mixed_convection_nusselt_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.

**Inputs:**

- `nu_forced` (`real(c_double)`): Nusselt number from forced flow; finite and at least zero.
- `nu_natural` (`real(c_double)`): Nusselt number from natural flow; finite and at least zero. Use the same surface and length scale for both numbers.
- `exponent` (`real(c_double)`): combination power; finite and greater than zero. Validity range: 3 to 4.
- `assisting` (`integer(c_int32_t)`): true if natural flow helps forced flow, false if it opposes it; no unit.

**Result:** An estimate with the Nusselt number (no unit). If `nu_forced` is zero, it returns the natural value for either direction. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** A number is not finite, either Nusselt number is negative, or the exponent is not greater than zero. With positive forced flow and opposing flow, it fails when the natural term is at least the forced term. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### richardson_number

`call richardson_number(gr, re, result, status, detail)`. Use `richardson_number_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

**Inputs:**

- `gr` (`real(c_double)`): Grashof number; finite and at least zero.
- `re` (`real(c_double)`): Reynolds number; finite and greater than zero. Use the same length scale and fluid properties for both.

**Result:** An estimate with the Richardson number (no unit). The validity range for the result is 0.1 to 10. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An input is not finite, `gr` is negative, or `re` is not greater than zero. A zero `gr` gives NoValue. It also fails if the result is not finite and greater than zero. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

## Fin efficiencies

Lengths use one common length unit. Areas use its square. Other inputs and efficiencies have no unit.
Inputs outside the stated limits report InvalidInput; an unrepresentable result reports NoValue.
The result holds a value and a range flag. Straight and pin fins use the constant-section fin equation; annular fins use its radial form.

### straight_fin_efficiency_adiabatic_tip

`call straight_fin_efficiency_adiabatic_tip(0.0_c_double, result, status, detail)` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### straight_fin_efficiency_convective_tip

`call straight_fin_efficiency_convective_tip(0.0_c_double, 0.0_c_double, result, status, detail)` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### pin_fin_efficiency_adiabatic_tip

`call pin_fin_efficiency_adiabatic_tip(0.0_c_double, result, status, detail)` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### pin_fin_efficiency_convective_tip

`call pin_fin_efficiency_convective_tip(0.0_c_double, 0.0_c_double, result, status, detail)` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### corrected_fin_length

`call corrected_fin_length(1.0_c_double, 1.0_c_double, result, status, detail)` gives `2`.

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m). **Result:** Length plus area/perimeter, in the input length unit, including zero. The correction is thickness/2 for a thin plate and diameter/4 for a pin.

### overall_surface_efficiency

`call overall_surface_efficiency(0.5_c_double, 1.0_c_double, 2.0_c_double, result, status, detail)` gives `0.75`.

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient. **Result:** Dimensionless surface efficiency: 1 - (fin_area/total_area)(1 - fin_efficiency), in [0,1].

### annular_fin_efficiency_adiabatic_tip

`call annular_fin_efficiency_adiabatic_tip(1.0_c_double, 1.0_c_double, result, status, detail)` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### annular_fin_efficiency_convective_tip

`call annular_fin_efficiency_convective_tip(1.0_c_double, 1.0_c_double, 1.0_c_double, result, status, detail)` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

## Boiling and film condensation

### rohsenow_heat_flux

`call rohsenow_heat_flux(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, delta_t, result, status, detail)`. Use `rohsenow_heat_flux_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

**Inputs:**

Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the constant Csf (dimensionless, for water on copper 0.013, on nickel 0.006, on polished stainless steel 0.0132); the exponent n (1.0 for water, 1.7 for other fluids as a rule); and the excess temperature |Tw - Tsat| [K].

**Result:** Heat flux [W/m²]; it is 8 times larger when the excess temperature doubles. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### rohsenow_excess_temperature

`call rohsenow_excess_temperature(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heat_flux, result, status, detail)`. Use `rohsenow_excess_temperature_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

**Inputs:**

Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; Csf; n; and the heat flux q [W/m²].

**Result:** Excess temperature [K]. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### zuber_large_plate_constant

`value = zuber_large_plate_constant()` is a function with no argument. It returns a `real(c_double)`. Use `zuber_large_plate_constant_f32` for a `real(c_float)`.

**In plain words:** Gives the number pi/24, about 0.1309, of the critical heat flux theory for a large flat plate.

**Inputs:** None.

**Result:** The constant, dimensionless. It is returned directly, with no status and no range flag.

**It fails when:** It does not fail.

### zuber_critical_heat_flux

`call zuber_critical_heat_flux(rl, rv, ml, kl, cpl, hfg, st, g, constant, result, status, detail)`. Use `zuber_critical_heat_flux_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

**Inputs:**

The `Saturation` value (rl, rv, hfg and st are used), gravity g [m/s²] and the constant C (dimensionless, above 0).

**Result:** Critical heat flux [W/m²]. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### inclined_plate_gravity

`call inclined_plate_gravity(g, angle, result, status, detail)`. Use `inclined_plate_gravity_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

**Inputs:**

Gravity g [m/s²] above 0 and the angle from the vertical in radians, from 0 up to but not including pi/2.

**Result:** Effective gravity [m/s²]. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** The angle is outside its range or g is not above 0. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### nusselt_film_thickness

`call nusselt_film_thickness(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t, result, status, detail)`. Use `nusselt_film_thickness_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

**Inputs:**

Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the distance x [m]; and the excess temperature [K].

**Result:** Film thickness [m]. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### nusselt_film_local_coefficient

`call nusselt_film_local_coefficient(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t, result, status, detail)`. Use `nusselt_film_local_coefficient_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

**Inputs:**

The same arguments as the film thickness.

**Result:** Local coefficient [W/(m² K)]. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### nusselt_film_condensation_plate

`call nusselt_film_condensation_plate(rl, rv, ml, kl, cpl, hfg, st, g, length, delta_t, result, status, detail)`. Use `nusselt_film_condensation_plate_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

**Inputs:**

Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; plate length L [m]; and the excess temperature [K].

**Result:** Mean coefficient [W/(m² K)], with a range flag above film Reynolds number 30. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### condensate_flow_per_width

`call condensate_flow_per_width(mean_coefficient, delta_t, length, latent_heat, result, status, detail)`. Use `condensate_flow_per_width_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells how much liquid runs off one metre of plate width.

**Inputs:**

The mean coefficient [W/(m² K)], the excess temperature [K], the length [m] and the latent heat [J/kg], all above 0.

**Result:** Flow [kg/(s m)]. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An argument is not finite and above 0. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

### film_reynolds_number

`call film_reynolds_number(flow, liquid_viscosity, result, status, detail)`. Use `film_reynolds_number_f32` for single precision (`real(c_float)` inputs).

**In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

**Inputs:**

The flow per metre of width [kg/(s m)] and the liquid viscosity [Pa s], both above 0.

**Result:** Reynolds number, dimensionless, with a range flag above 30. In Fortran, `result` is a `htconv_estimate` that holds the value and the range flag, and `status` is 0 on success.

**It fails when:** An argument is not finite and above 0. Then `status` is not 0, `result` is not changed, and the optional `detail` names the input.

Not in this language: batch_kernel, flat_plate_laminar_local_nusselt_batch, richardson_number_batch, petukhov_nusselt_batch, in_range, checked, from_f64, to_f64, abs, sqrt, cbrt, powf, exp, exp_m1, ln, ln_1p, is_nan, is_finite, new, exact, value, std_dev.

## Release notes

Version 0.1.2: first Fortran binding of the library. It calls the C library and has the same functions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
