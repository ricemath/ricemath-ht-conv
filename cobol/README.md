# COBOL binding of ricemath-ht-conv

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-conv/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-conv/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-conv/blob/main/cobol/README.md)

Use COMP-2 variables for the double precision inputs and COMP-1 for single precision.
Compile with the generated `copy/htconv_abi.h` prototypes as the test runner does.

## Forced convection in a tube, turbulent flow

**Example for this group** (file `cobol/examples/nusselt.cob`; the test script compares its output):

```cobol
      *> Example: the Nusselt number of turbulent pipe flow (Dittus-Boelter), then a bad input.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NUSSELT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY HTCONV.
       01  RE              COMP-2 VALUE 50000.0.
       01  PR              COMP-2 VALUE 7.0.
       01  BAD-RE          COMP-2 VALUE -5.0.
       01  FLOW            BINARY-LONG VALUE 0.
       01  WS-STATUS       BINARY-LONG.
       01  SHOWN           PIC -(7)9.9(4).
       01  WS-LEN          BINARY-LONG.
       PROCEDURE DIVISION.
       MAIN.
           CALL "rm_htconv_dittus_boelter_nusselt"
               USING BY VALUE RE BY VALUE PR BY VALUE FLOW
               BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
               RETURNING WS-STATUS
           IF WS-STATUS = HTCONV-OK
               MOVE EST-VALUE TO SHOWN
               DISPLAY "Nusselt number: " SHOWN
               DISPLAY "Outside the validity range: " EST-OUT-OF-RANGE
           ELSE
               DISPLAY "Error, status " WS-STATUS
           END-IF
           INITIALIZE HTCONV-ERROR-DETAIL
           CALL "rm_htconv_dittus_boelter_nusselt"
               USING BY VALUE BAD-RE BY VALUE PR BY VALUE FLOW
               BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
               RETURNING WS-STATUS
           IF WS-STATUS NOT = HTCONV-OK
               MOVE 0 TO WS-LEN
               INSPECT DET-FIELD TALLYING WS-LEN FOR CHARACTERS BEFORE INITIAL X"00"
               DISPLAY "Error, status " WS-STATUS ", input " DET-FIELD(1:WS-LEN)
           END-IF
           STOP RUN.
```

Output:

```text
Nusselt number:      287.7021
Outside the validity range: +0000000000
Error, status +0000000257, input re
```

### dittus_boelter_nusselt

`CALL STATIC "rm_htconv_dittus_boelter_nusselt" USING BY VALUE RE BY VALUE PR BY VALUE HEAT-FLOW BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_dittus_boelter_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

**Inputs:**

- `re` (`COMP-2`): Reynolds number of the flow, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr` (`COMP-2`): Prandtl number of the fluid. Must be finite and greater than 0. Good range: 0.6 to 160.
- `heat_flow` (`BINARY-LONG`): `0` if the wall heats the fluid, or `1` if the fluid gives heat to the wall.

**Result:** An estimate with the Nusselt number, based on the inner diameter. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when the result is not a finite positive number. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### gnielinski_nusselt

`CALL STATIC "rm_htconv_gnielinski_nusselt" USING BY VALUE RE BY VALUE PR BY VALUE FD BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_gnielinski_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

**Inputs:**

- `re` (`COMP-2`): Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.
- `pr` (`COMP-2`): Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd` (`COMP-2`): Darcy friction factor of the tube (not the Fanning factor). Must be finite and greater than 0.

**Result:** An estimate with the Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, when `re` is 1 000 or less, or when the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### petukhov_friction_factor

`CALL STATIC "rm_htconv_petukhov_friction_factor" USING BY VALUE RE BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_petukhov_friction_factor_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

**Inputs:**

- `re` (`COMP-2`): Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.

**Result:** An estimate with the Darcy friction factor (dimensionless). In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `re` is not finite or is not greater than 0, or when 0.790 times the natural logarithm of `re`, minus 1.64, is not greater than zero. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### sieder_tate_turbulent_nusselt

`CALL STATIC "rm_htconv_sieder_tate_turbulent_nusselt" USING BY VALUE RE BY VALUE PR BY VALUE VISCOSITY-RATIO BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_sieder_tate_turbulent_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

**Inputs:**

- `re` (`COMP-2`): Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr` (`COMP-2`): Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 16 700.
- `viscosity_ratio` (`COMP-2`): viscosity of the bulk fluid divided by the viscosity at the wall. Must be finite and greater than 0.

**Result:** An estimate with the Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### colburn_nusselt

`CALL STATIC "rm_htconv_colburn_nusselt" USING BY VALUE RE BY VALUE PR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_colburn_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

**Inputs:**

- `re` (`COMP-2`): Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr` (`COMP-2`): Prandtl number. Must be finite and greater than 0. Good range: 0.7 to 160.

**Result:** An estimate with the Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### petukhov_nusselt

`CALL STATIC "rm_htconv_petukhov_nusselt" USING BY VALUE RE BY VALUE PR BY VALUE FD BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_petukhov_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

**Inputs:**

- `re` (`COMP-2`): Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 to 5 000 000.
- `pr` (`COMP-2`): Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd` (`COMP-2`): Darcy friction factor (not the Fanning factor). Must be finite and greater than 0.

**Result:** An estimate with the Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, or the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

## Forced convection in a tube, smooth laminar flow

### hausen_nusselt

`CALL STATIC "rm_htconv_hausen_nusselt" USING BY VALUE RE BY VALUE PR BY VALUE D-OVER-L BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_hausen_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

**Inputs:**

- `re` (`COMP-2`): Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `pr` (`COMP-2`): Prandtl number. Must be finite and greater than 0.
- `d_over_l` (`COMP-2`): inner diameter divided by tube length (both in the same unit). Must be finite and 0 or more. With 0 you get the long-tube value 3.66.

**Result:** An estimate with the mean Nusselt number over the tube length. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### sieder_tate_laminar_nusselt

`CALL STATIC "rm_htconv_sieder_tate_laminar_nusselt" USING BY VALUE RE BY VALUE PR BY VALUE D-OVER-L BY VALUE VISCOSITY-RATIO BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_sieder_tate_laminar_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

**Inputs:**

- `re` (`COMP-2`): Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `pr` (`COMP-2`): Prandtl number. Must be finite and greater than 0. Good range: 0.48 to 16 700.
- `d_over_l` (`COMP-2`): inner diameter divided by tube length. Must be finite and 0 or more.
- `viscosity_ratio` (`COMP-2`): bulk viscosity divided by wall viscosity. Must be finite and greater than 0. Good range: 0.0044 to 9.75.

**Result:** An estimate with the mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0, or when `d_over_l` is 0 (the formula gives no positive value). It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

## Forced convection over a flat plate

### flat_plate_laminar_local_nusselt

`CALL STATIC "rm_htconv_flat_plate_laminar_local_nusselt" USING BY VALUE RE BY VALUE PR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_flat_plate_laminar_local_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

**Inputs:**

- `re` (`COMP-2`): Reynolds number at the spot, based on the distance from the front edge of the plate. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr` (`COMP-2`): Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An estimate with the local Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### flat_plate_laminar_average_nusselt

`CALL STATIC "rm_htconv_flat_plate_laminar_average_nusselt" USING BY VALUE RE BY VALUE PR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_flat_plate_laminar_average_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

**Inputs:**

- `re` (`COMP-2`): Reynolds number based on the plate length. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr` (`COMP-2`): Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An estimate with the mean Nusselt number of the plate. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### flat_plate_turbulent_local_nusselt

`CALL STATIC "rm_htconv_flat_plate_turbulent_local_nusselt" USING BY VALUE RE BY VALUE PR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_flat_plate_turbulent_local_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

**Inputs:**

- `re` (`COMP-2`): Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 to 100 000 000.
- `pr` (`COMP-2`): Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.

**Result:** An estimate with the local Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### flat_plate_mixed_average_nusselt

`CALL STATIC "rm_htconv_flat_plate_mixed_average_nusselt" USING BY VALUE RE BY VALUE PR BY VALUE RE-C BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_flat_plate_mixed_average_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

**Inputs:**

- `re` (`COMP-2`): Reynolds number based on the plate length. Must be finite and greater than 0. Good range: from `re_c` up to 100 000 000.
- `pr` (`COMP-2`): Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.
- `re_c` (`COMP-2`): Reynolds number where the flow turns rough. Must be finite and greater than 0. Often 500 000. Good range: 100 000 to 3 000 000.

**Result:** An estimate with the mean Nusselt number of the plate. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `re`, `pr` or `re_c` is not finite or is not greater than 0, or when the computed mean Nusselt number is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### churchill_ozoe_flat_plate_local_nusselt

`CALL STATIC "rm_htconv_churchill_ozoe_flat_plate_local_nusselt" USING BY VALUE RE BY VALUE PR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

**Inputs:**

- `re` (`COMP-2`): Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr` (`COMP-2`): Prandtl number at the film temperature. Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more.

**Result:** An estimate with the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

## Forced convection over a cylinder or a sphere

### churchill_bernstein_cylinder_nusselt

`CALL STATIC "rm_htconv_churchill_bernstein_cylinder_nusselt" USING BY VALUE RE BY VALUE PR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_churchill_bernstein_cylinder_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

**Inputs:**

- `re` (`COMP-2`): Reynolds number, based on the cylinder diameter. Must be finite and greater than 0.
- `pr` (`COMP-2`): Prandtl number. Must be finite and greater than 0. Good range: `re` times `pr` must be 0.2 or more.

**Result:** An estimate with the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### zukauskas_cylinder_nusselt

`CALL STATIC "rm_htconv_zukauskas_cylinder_nusselt" USING BY VALUE RE BY VALUE PR BY VALUE PR-WALL BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_zukauskas_cylinder_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

**Inputs:**

- `re` (`COMP-2`): Reynolds number, based on the cylinder diameter. Must be finite and greater than 0. Good range: 1 to 1 000 000.
- `pr` (`COMP-2`): Prandtl number of the stream. Must be finite and greater than 0. Good range: 0.7 to 500.
- `pr_wall` (`COMP-2`): Prandtl number at the wall temperature. Must be finite and greater than 0.

**Result:** An estimate with the mean Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `re`, `pr` or `pr_wall` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### whitaker_sphere_nusselt

`CALL STATIC "rm_htconv_whitaker_sphere_nusselt" USING BY VALUE RE BY VALUE PR BY VALUE VISCOSITY-RATIO BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_whitaker_sphere_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

**Inputs:**

- `re` (`COMP-2`): Reynolds number, based on the sphere diameter. Must be finite and greater than 0. Good range: 3.5 to 76 000.
- `pr` (`COMP-2`): Prandtl number. Must be finite and greater than 0. Good range: 0.71 to 380.
- `viscosity_ratio` (`COMP-2`): viscosity of the stream divided by viscosity at the wall. Must be finite and greater than 0. Good range: 1 to 3.2.

**Result:** An estimate with the mean Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

## Forced convection over a bank of tubes

### zukauskas_tube_bank_nusselt

`CALL STATIC "rm_htconv_zukauskas_tube_bank_nusselt" USING BY VALUE LAYOUT BY VALUE RE BY VALUE PR BY VALUE PR-WALL BY VALUE ST-OVER-SL BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_zukauskas_tube_bank_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

**Inputs:**

- `layout` (`BINARY-LONG`): `0` (tubes in straight lines) or `1` (tubes in a zigzag).
- `re` (`COMP-2`): Reynolds number, based on the tube diameter and the largest velocity in the bank. Must be finite and greater than 0. Good range: 10 to 2 000 000.
- `pr` (`COMP-2`): Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 500.
- `pr_wall` (`COMP-2`): Prandtl number at the wall. Must be finite and greater than 0.
- `st_over_sl` (`COMP-2`): the pitch across the flow divided by the pitch along the flow. Must be finite and greater than 0. For aligned tubes, 0.7 or more.

**Result:** An estimate with the mean Nusselt number for a bank of 20 rows or more. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `re`, `pr`, `pr_wall` or `st_over_sl` is not finite or is not greater than 0, or when the result is not a finite positive number. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### zukauskas_row_correction

`CALL STATIC "rm_htconv_zukauskas_row_correction" USING BY VALUE LAYOUT BY VALUE ROWS BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_zukauskas_row_correction_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

**Inputs:**

- `layout` (`BINARY-LONG`): `0` or `1`.
- `rows` (`BINARY-LONG UNSIGNED`): the number of tube rows along the flow. A whole number from 1 to 4 294 967 295 (the `u32` limit); no unit. With 20 or more, the factor is 1.

**Result:** An estimate with the factor (dimensionless, 1 or less). It has no range flag. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `rows` is 0. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### tube_bank_max_velocity_ratio

`CALL STATIC "rm_htconv_tube_bank_max_velocity_ratio" USING BY VALUE LAYOUT BY VALUE ST-OVER-D BY VALUE SL-OVER-D BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_tube_bank_max_velocity_ratio_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

**Inputs:**

- `layout` (`BINARY-LONG`): `0` or `1`.
- `st_over_d` (`COMP-2`): the pitch across the flow divided by the tube diameter. Must be finite and greater than 1.
- `sl_over_d` (`COMP-2`): the pitch along the flow divided by the tube diameter. Must be finite and greater than 0. For a staggered bank, the diagonal pitch must also be greater than 1 tube diameter.

**Result:** An estimate with the ratio of the largest speed to the approach speed (dimensionless). It has no range flag. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `st_over_d` is not finite or is 1 or less, when `sl_over_d` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

## Natural convection on plates, cylinders and spheres

### churchill_chu_vertical_plate_nusselt

`CALL STATIC "rm_htconv_churchill_chu_vertical_plate_nusselt" USING BY VALUE RA BY VALUE PR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_churchill_chu_vertical_plate_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

**Inputs:**

- `ra` (`COMP-2`): Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 000 (10^12) or less.
- `pr` (`COMP-2`): Prandtl number. Must be finite and greater than 0.

**Result:** An estimate with the mean Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### churchill_chu_vertical_plate_laminar_nusselt

`CALL STATIC "rm_htconv_churchill_chu_vertical_plate_laminar_nusselt" USING BY VALUE RA BY VALUE PR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

**Inputs:**

- `ra` (`COMP-2`): Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 (10^9) or less.
- `pr` (`COMP-2`): Prandtl number. Must be finite and greater than 0.

**Result:** An estimate with the mean Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### churchill_chu_horizontal_cylinder_nusselt

`CALL STATIC "rm_htconv_churchill_chu_horizontal_cylinder_nusselt" USING BY VALUE RA BY VALUE PR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

**Inputs:**

- `ra` (`COMP-2`): Rayleigh number, based on the cylinder diameter and the film temperature. Must be finite and 0 or more. Good range: 10^12 or less.
- `pr` (`COMP-2`): Prandtl number. Must be finite and greater than 0.

**Result:** An estimate with the mean Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### churchill_sphere_natural_nusselt

`CALL STATIC "rm_htconv_churchill_sphere_natural_nusselt" USING BY VALUE RA BY VALUE PR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_churchill_sphere_natural_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

**Inputs:**

- `ra` (`COMP-2`): Rayleigh number, based on the sphere diameter and the film temperature. Must be finite and 0 or more. Good range: 10^11 or less.
- `pr` (`COMP-2`): Prandtl number. Must be finite and greater than 0. Good range: 0.7 or more.

**Result:** An estimate with the mean Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

## Natural convection on a horizontal plate

### horizontal_plate_upper_hot_nusselt

`CALL STATIC "rm_htconv_horizontal_plate_upper_hot_nusselt" USING BY VALUE RA BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_horizontal_plate_upper_hot_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

**Inputs:**

- `ra` (`COMP-2`): Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 10 000 to 10^11.

**Result:** An estimate with the mean Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### horizontal_plate_lower_hot_nusselt

`CALL STATIC "rm_htconv_horizontal_plate_lower_hot_nusselt" USING BY VALUE RA BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_horizontal_plate_lower_hot_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

**Inputs:**

- `ra` (`COMP-2`): Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 100 000 to 10^10.

**Result:** An estimate with the mean Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

## Natural convection in a closed box

### hollands_horizontal_enclosure_nusselt

`CALL STATIC "rm_htconv_hollands_horizontal_enclosure_nusselt" USING BY VALUE RA BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_hollands_horizontal_enclosure_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

**Inputs:**

- `ra` (`COMP-2`): Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 100 000 or less. Below about 1 708 the result is 1 (heat moves only by conduction).

**Result:** An estimate with the Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### globe_dropkin_horizontal_enclosure_nusselt

`CALL STATIC "rm_htconv_globe_dropkin_horizontal_enclosure_nusselt" USING BY VALUE RA BY VALUE PR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

**Inputs:**

- `ra` (`COMP-2`): Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 300 000 to 7 000 000 000.
- `pr` (`COMP-2`): Prandtl number. Must be finite and greater than 0.

**Result:** An estimate with the Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0, or when `ra` is 0. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### catton_vertical_enclosure_nusselt

`CALL STATIC "rm_htconv_catton_vertical_enclosure_nusselt" USING BY VALUE RA BY VALUE PR BY VALUE H-OVER-L BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_catton_vertical_enclosure_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

**Inputs:**

- `ra` (`COMP-2`): Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: `ra` at most 10^10 and `ra * pr / (0.2 + pr)` at least 1 000.
- `pr` (`COMP-2`): Prandtl number. Must be finite and greater than 0. Good range: 0.001 to 100 000.
- `h_over_l` (`COMP-2`): height of the layer divided by the gap. Must be finite and greater than 0. Good range: 1 to 10.

**Result:** An estimate with the Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### macgregor_emery_vertical_enclosure_nusselt

`CALL STATIC "rm_htconv_macgregor_emery_vertical_enclosure_nusselt" USING BY VALUE RA BY VALUE PR BY VALUE H-OVER-L BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

**Inputs:**

- `ra` (`COMP-2`): Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 10 000 to 10 000 000.
- `pr` (`COMP-2`): Prandtl number. Must be finite and greater than 0. Good range: 1 to 20 000.
- `h_over_l` (`COMP-2`): height of the layer divided by the gap. Must be finite and greater than 0. Good range: 10 to 40.

**Result:** An estimate with the Nusselt number. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

## Natural convection between round shells

### concentric_cylinders_conductivity_ratio

`CALL STATIC "rm_htconv_concentric_cylinders_conductivity_ratio" USING BY VALUE RA BY VALUE PR BY VALUE DIAMETER-RATIO BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_concentric_cylinders_conductivity_ratio_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

**Inputs:**

- `ra` (`COMP-2`): Rayleigh number, based on the gap width. Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_c`, not this input directly; see below.
- `pr` (`COMP-2`): Prandtl number. Must be finite and greater than 0.
- `diameter_ratio` (`COMP-2`): outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### concentric_spheres_conductivity_ratio

`CALL STATIC "rm_htconv_concentric_spheres_conductivity_ratio" USING BY VALUE RA BY VALUE PR BY VALUE DIAMETER-RATIO BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_concentric_spheres_conductivity_ratio_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

**Inputs:**

- `ra` (`COMP-2`): Rayleigh number, based on the gap width. Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_s`, not this input directly; see below.
- `pr` (`COMP-2`): Prandtl number. Must be finite and greater than 0.
- `diameter_ratio` (`COMP-2`): outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

## More tube flow functions

### haaland_friction_factor

`CALL STATIC "rm_htconv_haaland_friction_factor" USING BY VALUE RE BY VALUE REL-ROUGHNESS BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_haaland_friction_factor_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:**

- `re` (`COMP-2`): Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `rel_roughness` (`COMP-2`): wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An estimate with the Darcy friction factor (no unit). In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### swamee_jain_friction_factor

`CALL STATIC "rm_htconv_swamee_jain_friction_factor" USING BY VALUE RE BY VALUE REL-ROUGHNESS BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_swamee_jain_friction_factor_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:**

- `re` (`COMP-2`): Reynolds number on the inner diameter; finite and greater than zero. Validity range: 5 000 to 10^8.
- `rel_roughness` (`COMP-2`): wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0.000001 to 0.05.

**Result:** An estimate with the Darcy friction factor (no unit). In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### colebrook_friction_factor

`CALL STATIC "rm_htconv_colebrook_friction_factor" USING BY VALUE RE BY VALUE REL-ROUGHNESS BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_colebrook_friction_factor_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:**

- `re` (`COMP-2`): Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `rel_roughness` (`COMP-2`): wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An estimate with the Darcy friction factor (no unit). In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the solver does not converge within 50 steps. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### vdi_laminar_mean_nusselt_t

`CALL STATIC "rm_htconv_vdi_laminar_mean_nusselt_t" USING BY VALUE RE BY VALUE PR BY VALUE D-OVER-L BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_vdi_laminar_mean_nusselt_t_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

**Inputs:**

- `re` (`COMP-2`): Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `pr` (`COMP-2`): Prandtl number; finite and greater than zero. Validity range: 0.1 to 1 000.
- `d_over_l` (`COMP-2`): inner diameter divided by tube length; finite and at least zero.

**Result:** An estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### shah_entry_mean_nusselt_t

`CALL STATIC "rm_htconv_shah_entry_mean_nusselt_t" USING BY VALUE RE BY VALUE PR BY VALUE D-OVER-L BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_shah_entry_mean_nusselt_t_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

**Inputs:**

- `re` (`COMP-2`): Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `pr` (`COMP-2`): Prandtl number; finite and greater than zero.
- `d_over_l` (`COMP-2`): inner diameter divided by tube length; finite and at least zero.

**Result:** An estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### shah_london_rectangular_nusselt_t

`CALL STATIC "rm_htconv_shah_london_rectangular_nusselt_t" USING BY VALUE ASPECT BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_shah_london_rectangular_nusselt_t_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

**Inputs:**

- `aspect` (`COMP-2`): shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### shah_london_rectangular_nusselt_h1

`CALL STATIC "rm_htconv_shah_london_rectangular_nusselt_h1" USING BY VALUE ASPECT BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_shah_london_rectangular_nusselt_h1_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

**Inputs:**

- `aspect` (`COMP-2`): shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### rectangular_hydraulic_diameter

`CALL STATIC "rm_htconv_rectangular_hydraulic_diameter" USING BY VALUE WIDTH BY VALUE HEIGHT BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_rectangular_hydraulic_diameter_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

**Inputs:**

- `width` (`COMP-2`): duct width; finite and greater than zero.
- `height` (`COMP-2`): duct height; finite and greater than zero.
- Use the same length unit for both inputs, such as metres.

**Result:** The hydraulic diameter in the same unit as the inputs, without an Estimate wrapper. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

## Heat transfer in liquid metals

### seban_shimazaki_nusselt

`CALL STATIC "rm_htconv_seban_shimazaki_nusselt" USING BY VALUE PE BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_seban_shimazaki_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:**

- `pe` (`COMP-2`): Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An estimate with the Nusselt number (no unit). In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### skupinski_nusselt

`CALL STATIC "rm_htconv_skupinski_nusselt" USING BY VALUE PE BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_skupinski_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:**

- `pe` (`COMP-2`): Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An estimate with the Nusselt number (no unit). In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### lyon_nusselt

`CALL STATIC "rm_htconv_lyon_nusselt" USING BY VALUE PE BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_lyon_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:**

- `pe` (`COMP-2`): Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An estimate with the Nusselt number (no unit). In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

## More flat plate functions

### flat_plate_laminar_heat_flux_local_nusselt

`CALL STATIC "rm_htconv_flat_plate_laminar_heat_flux_local_nusselt" USING BY VALUE RE BY VALUE PR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_flat_plate_laminar_heat_flux_local_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

**Inputs:**

- `re` (`COMP-2`): Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr` (`COMP-2`): Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, less than 500 000; for `pr`, at least 0.6.

**Result:** An estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### flat_plate_turbulent_heat_flux_local_nusselt

`CALL STATIC "rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt" USING BY VALUE RE BY VALUE PR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

**Inputs:**

- `re` (`COMP-2`): Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr` (`COMP-2`): Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, 500 000 to 10^8; for `pr`, 0.6 to 60.

**Result:** An estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### churchill_ozoe_heat_flux_local_nusselt

`CALL STATIC "rm_htconv_churchill_ozoe_heat_flux_local_nusselt" USING BY VALUE RE BY VALUE PR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_churchill_ozoe_heat_flux_local_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

**Inputs:**

- `re` (`COMP-2`): Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr` (`COMP-2`): Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, at most 500 000; the product `re * pr` must be at least 100.

**Result:** An estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### unheated_start_laminar_factor

`CALL STATIC "rm_htconv_unheated_start_laminar_factor" USING BY VALUE XI-OVER-X BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_unheated_start_laminar_factor_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Inputs:**

- `xi_over_x` (`COMP-2`): unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### unheated_start_turbulent_factor

`CALL STATIC "rm_htconv_unheated_start_turbulent_factor" USING BY VALUE XI-OVER-X BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_unheated_start_turbulent_factor_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Inputs:**

- `xi_over_x` (`COMP-2`): unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

## More cylinder functions

### fand_cylinder_nusselt

`CALL STATIC "rm_htconv_fand_cylinder_nusselt" USING BY VALUE RE BY VALUE PR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_fand_cylinder_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

**Inputs:**

- `re` (`COMP-2`): Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 0.1 to 100 000.
- `pr` (`COMP-2`): Prandtl number; finite and greater than zero.

**Result:** An estimate with the Nusselt number (no unit). It is the mean around the cylinder. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### perkins_leppert_cylinder_nusselt

`CALL STATIC "rm_htconv_perkins_leppert_cylinder_nusselt" USING BY VALUE RE BY VALUE PR BY VALUE VISCOSITY-RATIO BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_perkins_leppert_cylinder_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

**Inputs:**

- `re` (`COMP-2`): Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 120 000.
- `pr` (`COMP-2`): Prandtl number; finite and greater than zero. Validity range: 1 to 7.
- `viscosity_ratio` (`COMP-2`): viscosity in the main flow divided by viscosity at the wall; finite and greater than zero.

**Result:** An estimate with the Nusselt number (no unit). It is the mean around the cylinder. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### sanitjai_goldstein_cylinder_nusselt

`CALL STATIC "rm_htconv_sanitjai_goldstein_cylinder_nusselt" USING BY VALUE RE BY VALUE PR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_sanitjai_goldstein_cylinder_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

**Inputs:**

- `re` (`COMP-2`): Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 90 000.
- `pr` (`COMP-2`): Prandtl number; finite and greater than zero. Validity range: 0.7 to 176.

**Result:** An estimate with the Nusselt number (no unit). It is the mean around the cylinder. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### popiel_churchill_vertical_cylinder_nusselt

`CALL STATIC "rm_htconv_popiel_churchill_vertical_cylinder_nusselt" USING BY VALUE RA BY VALUE PR BY VALUE L-OVER-D BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_popiel_churchill_vertical_cylinder_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

**Inputs:**

- `ra` (`COMP-2`): Rayleigh number on the cylinder height; finite and greater than zero. Validity limit: at most 10^12.
- `pr` (`COMP-2`): Prandtl number at the film temperature; finite and greater than zero. Validity range: 0.01 to 100.
- `l_over_d` (`COMP-2`): cylinder height divided by diameter; finite and greater than zero.

**Result:** An estimate with the Nusselt number (no unit). It uses cylinder height as its length. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### kuehn_goldstein_horizontal_cylinder_nusselt

`CALL STATIC "rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt" USING BY VALUE RA BY VALUE PR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

**Inputs:**

- `ra` (`COMP-2`): Rayleigh number on the cylinder diameter; finite and greater than zero.
- `pr` (`COMP-2`): Prandtl number at the film temperature; finite and greater than zero.

**Result:** An estimate with the Nusselt number (no unit). It uses diameter as its length and has no range flag. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

## Combined natural and forced flow

### mixed_convection_nusselt

`CALL STATIC "rm_htconv_mixed_convection_nusselt" USING BY VALUE NU-FORCED BY VALUE NU-NATURAL BY VALUE EXPONENT BY VALUE ASSISTING BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_mixed_convection_nusselt_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.

**Inputs:**

- `nu_forced` (`COMP-2`): Nusselt number from forced flow; finite and at least zero.
- `nu_natural` (`COMP-2`): Nusselt number from natural flow; finite and at least zero. Use the same surface and length scale for both numbers.
- `exponent` (`COMP-2`): combination power; finite and greater than zero. Validity range: 3 to 4.
- `assisting` (`BINARY-LONG`): true if natural flow helps forced flow, false if it opposes it; no unit.

**Result:** An estimate with the Nusselt number (no unit). If `nu_forced` is zero, it returns the natural value for either direction. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** A number is not finite, either Nusselt number is negative, or the exponent is not greater than zero. With positive forced flow and opposing flow, it fails when the natural term is at least the forced term. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### richardson_number

`CALL STATIC "rm_htconv_richardson_number" USING BY VALUE GR BY VALUE RE BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_richardson_number_f32` with COMP-1 variables for single precision.

**In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

**Inputs:**

- `gr` (`COMP-2`): Grashof number; finite and at least zero.
- `re` (`COMP-2`): Reynolds number; finite and greater than zero. Use the same length scale and fluid properties for both.

**Result:** An estimate with the Richardson number (no unit). The validity range for the result is 0.1 to 10. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An input is not finite, `gr` is negative, or `re` is not greater than zero. A zero `gr` gives NoValue. It also fails if the result is not finite and greater than zero. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

## Fin efficiencies

Lengths use one common length unit. Areas use its square. Other inputs and efficiencies have no unit.
Inputs outside the stated limits report InvalidInput; an unrepresentable result reports NoValue.
The result holds a value and a range flag. Straight and pin fins use the constant-section fin equation; annular fins use its radial form.

### straight_fin_efficiency_adiabatic_tip

`CALL STATIC "rm_htconv_straight_fin_efficiency_adiabatic_tip" USING BY VALUE ML BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS` gives `1`.

Set ML to 0 for this example.

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### straight_fin_efficiency_convective_tip

`CALL STATIC "rm_htconv_straight_fin_efficiency_convective_tip" USING BY VALUE ML BY VALUE TIP-PARAMETER BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS` gives `1`.

Set ML to 0, TIP-PARAMETER to 0 for this example.

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### pin_fin_efficiency_adiabatic_tip

`CALL STATIC "rm_htconv_pin_fin_efficiency_adiabatic_tip" USING BY VALUE ML BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS` gives `1`.

Set ML to 0 for this example.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### pin_fin_efficiency_convective_tip

`CALL STATIC "rm_htconv_pin_fin_efficiency_convective_tip" USING BY VALUE ML BY VALUE TIP-PARAMETER BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS` gives `1`.

Set ML to 0, TIP-PARAMETER to 0 for this example.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### corrected_fin_length

`CALL STATIC "rm_htconv_corrected_fin_length" USING BY VALUE LENGTH BY VALUE AREA-OVER-PERIMETER BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS` gives `2`.

Set LENGTH to 1, AREA-OVER-PERIMETER to 1 for this example.

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m). **Result:** Length plus area/perimeter, in the input length unit, including zero. The correction is thickness/2 for a thin plate and diameter/4 for a pin.

### overall_surface_efficiency

`CALL STATIC "rm_htconv_overall_surface_efficiency" USING BY VALUE FIN-EFFICIENCY BY VALUE FIN-AREA BY VALUE TOTAL-AREA BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS` gives `0.75`.

Set FIN-EFFICIENCY to 0.5, FIN-AREA to 1, TOTAL-AREA to 2 for this example.

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient. **Result:** Dimensionless surface efficiency: 1 - (fin_area/total_area)(1 - fin_efficiency), in [0,1].

### annular_fin_efficiency_adiabatic_tip

`CALL STATIC "rm_htconv_annular_fin_efficiency_adiabatic_tip" USING BY VALUE INNER-MR BY VALUE OUTER-MR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS` gives `1`.

Set INNER-MR to 1, OUTER-MR to 1 for this example.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### annular_fin_efficiency_convective_tip

`CALL STATIC "rm_htconv_annular_fin_efficiency_convective_tip" USING BY VALUE INNER-MR BY VALUE OUTER-MR BY VALUE TIP-PARAMETER BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS` gives `1`.

Set INNER-MR to 1, OUTER-MR to 1, TIP-PARAMETER to 1 for this example.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

## Boiling and film condensation

### rohsenow_heat_flux

`CALL STATIC "rm_htconv_rohsenow_heat_flux" USING BY VALUE RL BY VALUE RV BY VALUE ML BY VALUE KL BY VALUE CPL BY VALUE HFG BY VALUE ST BY VALUE G BY VALUE CSF BY VALUE N BY VALUE DELTA-T BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_rohsenow_heat_flux_f32` with COMP-1 variables for single precision.

**In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

**Inputs:**

Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the constant Csf (dimensionless, for water on copper 0.013, on nickel 0.006, on polished stainless steel 0.0132); the exponent n (1.0 for water, 1.7 for other fluids as a rule); and the excess temperature |Tw - Tsat| [K].

**Result:** Heat flux [W/m²]; it is 8 times larger when the excess temperature doubles. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### rohsenow_excess_temperature

`CALL STATIC "rm_htconv_rohsenow_excess_temperature" USING BY VALUE RL BY VALUE RV BY VALUE ML BY VALUE KL BY VALUE CPL BY VALUE HFG BY VALUE ST BY VALUE G BY VALUE CSF BY VALUE N BY VALUE HEAT-FLUX BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_rohsenow_excess_temperature_f32` with COMP-1 variables for single precision.

**In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

**Inputs:**

Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; Csf; n; and the heat flux q [W/m²].

**Result:** Excess temperature [K]. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### zuber_large_plate_constant

`CALL STATIC "rm_htconv_zuber_large_plate_constant" RETURNING CONSTANT-VALUE`, where CONSTANT-VALUE is COMP-2. Use `rm_htconv_zuber_large_plate_constant_f32` with COMP-1 for single precision.

**In plain words:** Gives the number pi/24, about 0.1309, of the critical heat flux theory for a large flat plate.

**Inputs:** None.

**Result:** The constant, dimensionless. It is returned directly, with no status and no range flag.

**It fails when:** It does not fail.

### zuber_critical_heat_flux

`CALL STATIC "rm_htconv_zuber_critical_heat_flux" USING BY VALUE RL BY VALUE RV BY VALUE ML BY VALUE KL BY VALUE CPL BY VALUE HFG BY VALUE ST BY VALUE G BY VALUE CONSTANT BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_zuber_critical_heat_flux_f32` with COMP-1 variables for single precision.

**In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

**Inputs:**

The `Saturation` value (rl, rv, hfg and st are used), gravity g [m/s²] and the constant C (dimensionless, above 0).

**Result:** Critical heat flux [W/m²]. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### inclined_plate_gravity

`CALL STATIC "rm_htconv_inclined_plate_gravity" USING BY VALUE G BY VALUE ANGLE BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_inclined_plate_gravity_f32` with COMP-1 variables for single precision.

**In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

**Inputs:**

Gravity g [m/s²] above 0 and the angle from the vertical in radians, from 0 up to but not including pi/2.

**Result:** Effective gravity [m/s²]. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** The angle is outside its range or g is not above 0. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### nusselt_film_thickness

`CALL STATIC "rm_htconv_nusselt_film_thickness" USING BY VALUE RL BY VALUE RV BY VALUE ML BY VALUE KL BY VALUE CPL BY VALUE HFG BY VALUE ST BY VALUE G BY VALUE X BY VALUE DELTA-T BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_nusselt_film_thickness_f32` with COMP-1 variables for single precision.

**In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

**Inputs:**

Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the distance x [m]; and the excess temperature [K].

**Result:** Film thickness [m]. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### nusselt_film_local_coefficient

`CALL STATIC "rm_htconv_nusselt_film_local_coefficient" USING BY VALUE RL BY VALUE RV BY VALUE ML BY VALUE KL BY VALUE CPL BY VALUE HFG BY VALUE ST BY VALUE G BY VALUE X BY VALUE DELTA-T BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_nusselt_film_local_coefficient_f32` with COMP-1 variables for single precision.

**In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

**Inputs:**

The same arguments as the film thickness.

**Result:** Local coefficient [W/(m² K)]. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### nusselt_film_condensation_plate

`CALL STATIC "rm_htconv_nusselt_film_condensation_plate" USING BY VALUE RL BY VALUE RV BY VALUE ML BY VALUE KL BY VALUE CPL BY VALUE HFG BY VALUE ST BY VALUE G BY VALUE LENGTH BY VALUE DELTA-T BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_nusselt_film_condensation_plate_f32` with COMP-1 variables for single precision.

**In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

**Inputs:**

Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; plate length L [m]; and the excess temperature [K].

**Result:** Mean coefficient [W/(m² K)], with a range flag above film Reynolds number 30. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### condensate_flow_per_width

`CALL STATIC "rm_htconv_condensate_flow_per_width" USING BY VALUE MEAN-COEFFICIENT BY VALUE DELTA-T BY VALUE LENGTH BY VALUE LATENT-HEAT BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_condensate_flow_per_width_f32` with COMP-1 variables for single precision.

**In plain words:** Tells how much liquid runs off one metre of plate width.

**Inputs:**

The mean coefficient [W/(m² K)], the excess temperature [K], the length [m] and the latent heat [J/kg], all above 0.

**Result:** Flow [kg/(s m)]. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An argument is not finite and above 0. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

### film_reynolds_number

`CALL STATIC "rm_htconv_film_reynolds_number" USING BY VALUE FLOW BY VALUE LIQUID-VISCOSITY BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`. Use `rm_htconv_film_reynolds_number_f32` with COMP-1 variables for single precision.

**In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

**Inputs:**

The flow per metre of width [kg/(s m)] and the liquid viscosity [Pa s], both above 0.

**Result:** Reynolds number, dimensionless, with a range flag above 30. In COBOL, `HTCONV-ESTIMATE` holds the value and the range flag, and `STATUS` is 0 on success.

**It fails when:** An argument is not finite and above 0. Then `STATUS` is not 0, `HTCONV-ESTIMATE` is not changed, and `HTCONV-ERROR-DETAIL` names the input.

Not in this language: batch_kernel, flat_plate_laminar_local_nusselt_batch, richardson_number_batch, petukhov_nusselt_batch, in_range, checked, from_f64, to_f64, abs, sqrt, cbrt, powf, exp, exp_m1, ln, ln_1p, is_nan, is_finite, new, exact, value, std_dev.

## Numbers with an uncertainty (optional)

The plain calls above do not change. Their signatures, results, errors and speed stay the same, and they need no new argument.

To add a spread to a result, copy `HTCONV-U.cpy` into WORKING-STORAGE and `htconv_u_proc.cpy` into the PROCEDURE DIVISION. Each function has one paragraph with the ending `-U`, for example `DITTUS-BOELTER-NUSSELT-U`. Each paragraph calls the C `_propagate` function with arrays by reference.

Side by side for Dittus-Boelter:

- Plain: `CALL "rm_htconv_dittus_boelter_nusselt" USING BY VALUE RE BY VALUE PR BY VALUE FLOW BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`.
- Uncertain: set `U-VALUE(1)` to `U-VALUE(2)` in the plain order, `U-STD-DEV(1)` to `U-STD-DEV(2)`, and `U-FIXED` for a fixed choice; then `PERFORM DITTUS-BOELTER-NUSSELT-U`.

The result is in `U-OUT-VALUE`, `U-OUT-STD-DEV` and the gradient `U-GRAD(1)` to `U-GRAD(n)`. The status is `U-STATUS`; 0 is success. A bad std_dev gives status kind 7 and `DET-FIELD` names std_dev.

Correlations: set `U-USE-CORR` to 1 and fill the row-major matrix `U-CORR`. With `U-USE-CORR` at 0 the inputs are independent. An input with `U-STD-DEV` of 0 is exact.

Notes: `U-OUT-NOTE` is 0 when there is nothing to report. Else the note is kind + 256 * (position + 1): kind 1 is near_limit (the value plus or minus two spreads leaves the range, the result is still valid) and kind 2 is unavailable (value and std_dev are not numbers). `PERFORM NOTE-TEXT-U` writes the text, which names the input, in `U-NOTE-TEXT`; it ends at the first `X"00"`.

The example `examples/uncertain.cob` shows the status, a correlated call, a near-limit note and the note text. Compile it with `-include copy/htconv_u_abi.h` besides the plain header, as `tools/run_tests.sh` does. The copybooks are generated by `cobol/tools/gen_binding.py`; the `-U` paragraphs use double precision only.

## Release notes

Version 0.1.2: first COBOL binding of the library. It calls the C library and has the same functions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
