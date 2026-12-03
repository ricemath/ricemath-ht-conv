# C library

`capi/` is a thin layer over the Rust crate: it has no formula of its own.
Every successful value has the bits of the Rust result for the same inputs and
float type, together with its validity-range report. Nothing is published.

## Build and link

Build the static and shared libraries from the repository root:

```sh
cargo build --release -p ricemath-ht-conv-capi
```

On Linux, compile a C99 program with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_ht_conv_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its runtime search path:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_ht_conv_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a no_std static library, install the Rust target beforehand, then build:

```sh
cargo rustc --release -p ricemath-ht-conv-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The C library supplies a panic handler on this bare-metal target. Link the archive
with the firmware's target toolchain and platform runtime. Hosted builds without
the default feature still use the platform panic runtime.

Include `ricemath_htconv.h` from `capi/include/`. The header is generated with
`python3 -I tools/gen_capi.py`; the gate checks it with `--check`.

## Names, types and ranges

The f64 name is `rm_htconv_<function>`; the f32 name appends `_f32`.
Inputs follow the Rust function's order, with enums as `int32_t`, then `out`,
then `detail`. Floating inputs are `double` or `float`, respectively; `rows`
is `uint32_t` in both versions. Every value function returns an `int32_t` status.
The three information functions described below have no `detail` argument.

`rm_htconv_estimate` contains `double value` and `int32_t out_of_range`.
Its size is 16 bytes, with offsets 0 and 8. `rm_htconv_estimate_f32` contains
`float value` and `int32_t out_of_range`: size 8, offsets 0 and 4.
The value is usually a Nusselt number; the function table identifies other results.
A successful extrapolation returns status 0 and the first applicable range code:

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

Enum values are fixed:

| Input | Macro | Code |
|---|---|---|
| `heat_flow` | `RM_HTCONV_HEAT_FLOW_TO_FLUID` | 0 |
| `heat_flow` | `RM_HTCONV_HEAT_FLOW_FROM_FLUID` | 1 |
| `layout` | `RM_HTCONV_TUBE_LAYOUT_ALIGNED` | 0 |
| `layout` | `RM_HTCONV_TUBE_LAYOUT_STAGGERED` | 1 |

## Functions

The 42 functions below each have f64 and f32 exports. Names omit `rm_htconv_`
and `_f32`; the arguments column omits the final `out` and `detail` pointers.
All groups and ratios are dimensionless. Floating inputs must be finite and
positive, except `ra`, `d_over_l` and `pe`, which allow zero.
`xi_over_x` must be finite, at least zero and below one. Diameter ratios must be
above 1; `st_over_d` must be above 1, and staggered diagonal pitches must not
overlap. `rows` must be at least 1. A finite positive result is required.
Ranges describe applicability; an extrapolation is flagged rather than rejected.
The core rustdoc and `spec/` give the full input definitions and methods.

| Module | Function | Arguments in C order | Validity range |
|---|---|---|---|
| internal_turbulent | `dittus_boelter_nusselt` | re, pr, heat_flow | Re at least 1e4; Pr from 0.6 to 160; tube length at least ten diameters (not an input) |
| internal_turbulent | `gnielinski_nusselt` | re, pr, fd | Re from 3000 to 5e6; Pr from 0.5 to 2000 |
| internal_turbulent | `petukhov_friction_factor` | re | Re from 3000 to 5e6; returns the Darcy friction factor |
| internal_classic | `sieder_tate_turbulent_nusselt` | re, pr, viscosity_ratio | Re at least 1e4; Pr from 0.7 to 16700 |
| internal_classic | `colburn_nusselt` | re, pr | Re at least 1e4; Pr from 0.7 to 160 |
| internal_classic | `petukhov_nusselt` | re, pr, fd | Re from 1e4 to 5e6; Pr from 0.5 to 2000 |
| internal_laminar | `hausen_nusselt` | re, pr, d_over_l | Re at most 2300 |
| internal_laminar | `sieder_tate_laminar_nusselt` | re, pr, d_over_l, viscosity_ratio | Re at most 2300; Pr from 0.48 to 16700; viscosity ratio from 0.0044 to 9.75; Gz^(1/3) viscosity_ratio^0.14 at least 2, with Gz = (D/L) Re Pr |
| flat_plate | `flat_plate_laminar_local_nusselt` | re, pr | Re at most 5e5; Pr at least 0.6 |
| flat_plate | `flat_plate_laminar_average_nusselt` | re, pr | Re at most 5e5; Pr at least 0.6 |
| flat_plate | `flat_plate_turbulent_local_nusselt` | re, pr | Re from 5e5 to 1e8; Pr from 0.6 to 60 |
| flat_plate | `flat_plate_mixed_average_nusselt` | re, pr, re_c | Re from Re_c to 1e8; Pr from 0.6 to 60; Re_c from 1e5 to 3e6 |
| flat_plate | `churchill_ozoe_flat_plate_local_nusselt` | re, pr | Re at most 5e5; Re Pr at least 100 |
| cylinder_sphere | `churchill_bernstein_cylinder_nusselt` | re, pr | Re Pr at least 0.2 |
| cylinder_sphere | `zukauskas_cylinder_nusselt` | re, pr, pr_wall | Re from 1 to 1e6; Pr from 0.7 to 500 |
| cylinder_sphere | `whitaker_sphere_nusselt` | re, pr, viscosity_ratio | Re from 3.5 to 7.6e4; Pr from 0.71 to 380; viscosity ratio from 1 to 3.2 |
| tube_bank | `zukauskas_tube_bank_nusselt` | layout, re, pr, pr_wall, st_over_sl | Re from 10 to 2e6; Pr from 0.7 to 500; aligned st_over_sl at least 0.7 |
| tube_bank | `zukauskas_row_correction` | layout, rows | No range flag; returns a multiplier, equal to 1 from 20 rows |
| tube_bank | `tube_bank_max_velocity_ratio` | layout, st_over_d, sl_over_d | No range flag; returns largest bank velocity / approach velocity |
| natural_external | `churchill_chu_vertical_plate_nusselt` | ra, pr | Ra at most 1e12 |
| natural_external | `churchill_chu_vertical_plate_laminar_nusselt` | ra, pr | Ra at most 1e9 |
| natural_external | `churchill_chu_horizontal_cylinder_nusselt` | ra, pr | Ra at most 1e12 |
| natural_external | `churchill_sphere_natural_nusselt` | ra, pr | Ra at most 1e11; Pr at least 0.7 |
| horizontal_plate | `horizontal_plate_upper_hot_nusselt` | ra | Ra from 1e4 to 1e11 |
| horizontal_plate | `horizontal_plate_lower_hot_nusselt` | ra | Ra from 1e5 to 1e10 |
| enclosure | `hollands_horizontal_enclosure_nusselt` | ra | Ra at most 1e5 |
| enclosure | `globe_dropkin_horizontal_enclosure_nusselt` | ra, pr | Ra from 3e5 to 7e9 |
| enclosure | `catton_vertical_enclosure_nusselt` | ra, pr, h_over_l | g = (Pr/(0.2 + Pr)) Ra at least 1e3; Ra at most 1e10; Pr from 1e-3 to 1e5; H/L from 1 to 10 |
| enclosure | `macgregor_emery_vertical_enclosure_nusselt` | ra, pr, h_over_l | Ra from 1e4 to 1e7; Pr from 1 to 2e4; H/L from 10 to 40 |
| annulus | `concentric_cylinders_conductivity_ratio` | ra, pr, diameter_ratio | Effective Ra_c from 1e2 to 1e7; returns k_eff / k |
| annulus | `concentric_spheres_conductivity_ratio` | ra, pr, diameter_ratio | Effective Ra_s from 1e2 to 1e4; returns k_eff / k |

| cylinder_sphere | `fand_cylinder_nusselt` | re, pr | Re from 0.1 to 1e5 |
| cylinder_sphere | `perkins_leppert_cylinder_nusselt` | re, pr, viscosity_ratio | Re from 2e3 to 1.2e5; Pr from 1 to 7 |
| cylinder_sphere | `sanitjai_goldstein_cylinder_nusselt` | re, pr | Re from 2e3 to 9e4; Pr from 0.7 to 176 |
| flat_plate | `flat_plate_laminar_heat_flux_local_nusselt` | re, pr | Re below 5e5; Pr at least 0.6 |
| flat_plate | `flat_plate_turbulent_heat_flux_local_nusselt` | re, pr | Re from 5e5 to 1e8; Pr from 0.6 to 60 |
| flat_plate | `churchill_ozoe_heat_flux_local_nusselt` | re, pr | Re below 5e5 |
| flat_plate | `unheated_start_laminar_factor` | xi_over_x | No range flag; returns a multiplier; 0 <= xi_over_x < 1 |
| flat_plate | `unheated_start_turbulent_factor` | xi_over_x | No range flag; returns a multiplier; 0 <= xi_over_x < 1 |
| internal_classic | `seban_shimazaki_nusselt` | pe | Pe from 100 to 1e4 |
| internal_classic | `skupinski_nusselt` | pe | Pe from 100 to 1e4 |
| internal_classic | `lyon_nusselt` | pe | Pe from 100 to 1e4 |
| internal_laminar | `vdi_laminar_mean_nusselt_t` | re, pr, d_over_l | Constant wall temperature; range as the core docs |
| internal_laminar | `shah_entry_mean_nusselt_t` | re, pr, d_over_l | Constant wall temperature; range as the core docs |
| internal_laminar | `shah_london_rectangular_nusselt_t` | aspect | Rectangular duct; range as the core docs |
| internal_laminar | `shah_london_rectangular_nusselt_h1` | aspect | Rectangular duct; range as the core docs |
| internal_laminar | `rectangular_hydraulic_diameter` | width, height | No range flag; returns 2 w h / (w + h) |
| internal_turbulent | `haaland_friction_factor` | re, rel_roughness | Range as the core docs |
| internal_turbulent | `swamee_jain_friction_factor` | re, rel_roughness | Range as the core docs |
| internal_turbulent | `colebrook_friction_factor` | re, rel_roughness | Range as the core docs |
| natural_external | `mixed_convection_nusselt` | nu_forced, nu_natural, exponent, assisting | `assisting` is int32: 0 opposing, 1 assisting; any other value is invalid input at position 3 |
| natural_external | `richardson_number` | gr, re | Range as the core docs |
| natural_external | `popiel_churchill_vertical_cylinder_nusselt` | ra, pr, l_over_d | Range as the core docs |
| natural_external | `kuehn_goldstein_horizontal_cylinder_nusselt` | ra, pr | Range as the core docs |

`fd` is the Darcy friction factor; viscosity ratios are bulk / wall.
`pr_wall` is Pr at the wall. Bank Re uses tube diameter and largest bank velocity.
Annulus Ra uses the gap and `diameter_ratio` is outer / inner diameter; the
validity bounds apply to the effective Rayleigh groups defined in the core docs.

## Status codes and error details

Status 0 is `RM_HTCONV_OK`. Otherwise the code is `kind + 256 * (k + 1)`,
where k is the zero-based C argument position of the failing named argument,
including `out`. Without a matching argument name the code is just `kind`.
For example, invalid Colburn `re` gives 257; null Colburn `out` gives 772.

| Kind | Macro suffix after `RM_HTCONV_` | Name returned by the API |
|---|---|---|
| 0 | OK | ok |
| 1 | INVALID_INPUT | invalid_input |
| 2 | NO_VALUE | no_value |
| 3 | OUT_OF_RANGE | out_of_range |
| 4 | NULL_POINTER | null_pointer |
| 5 | PANIC | panic |
| 6 | UNKNOWN_ERROR | unknown_error |

`INVALID_INPUT` reports domain violations. `NO_VALUE` means the formula has no
finite positive result. `OUT_OF_RANGE` is reserved for a core error; current
functions report extrapolations in the estimate. `UNKNOWN_ERROR` covers a core
error variant unknown to this interface.

`rm_htconv_error_kind(code)` returns `code & 255`.
`rm_htconv_error_kind_name(code)` returns a static, zero-terminated string from
the table, or `unknown` for an unrecognized kind. `rm_htconv_version()` returns
the core version as a static, zero-terminated string. Do not free these strings.
Codes, range codes, enum codes and struct layouts are stable for the bindings
of .NET, Java, Perl and Ada.

`rm_htconv_error_detail` is caller-owned and shared by both float interfaces.
Its size is 208 bytes on every target:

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

`code` equals the return code. The `set` bits declare valid numeric members:
`RM_HTCONV_DETAIL_EXPECTED` = 1, `FOUND` = 2, `INDEX` = 4,
`EXPECTED_VALUE` = 8, `FOUND_VALUE` = 16 (each has the `RM_HTCONV_DETAIL_`
prefix). No error in this version sets a bit; numeric members remain zero.
`field` holds the core input name, which can be a range group such as `pe`;
the status code identifies the C argument when one matches. `reason` holds
core reason text, empty when the core has none. Both strings are zero-terminated
UTF-8, at most 31 and 127 bytes respectively, padded with zeros; truncation
preserves character boundaries.

## Output, pointers, panics and threads

A value function checks null pointers, converts enums, calls the core, writes
`out` on success, writes `detail`, and returns the status. `out` is written
once on success and is untouched on error. Null `out` returns `NULL_POINTER`.
A non-null `out` must be aligned and writable for one estimate.

Null `detail` is allowed. Otherwise it must be aligned and writable for one
whole detail struct and must not overlap another argument. It is written for
every outcome, after panic handling, and is all zero on success. Use one struct
for each call in progress. Pointer validity and overlap are the caller's duty.

With `std`, a caught core panic returns `PANIC`; without `std`, panics follow
the linked panic runtime (the bare-metal handler loops). The core functions
normally return errors rather than panic. There is no state: no error record,
no thread-local error, and no allocation. Concurrent calls use independent
outputs and details; no shared mutable state is kept by the library.

## Example

The C99 program is [capi/examples/example.c](../capi/examples/example.c).
The gate compiles it with both static and shared libraries and compares both
outputs with this block. It also lints the example under C lint v1.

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
