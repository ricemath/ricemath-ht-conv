# C library

See [the C API guide](../docs/c-api.md) for building, linking and error handling.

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
