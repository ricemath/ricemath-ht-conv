# WebAssembly module and JavaScript wrapper

The module calls the C library for all 31 functions in f64 and f32, without host imports. The JavaScript wrapper and its validation are planned in the parts below.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports for the 31 functions of the C library | done |
| 2 | JavaScript wrapper wasm/js/ with types | planned |
| 3 | Gate step: build, types check, fixture replay under Node with equal bits | planned |
| 4 | Document, Node example, README | planned |

## Module ABI

All exports use the plain C ABI; addresses and counts are unsigned 32-bit integers. One module instance serves one thread; a Rust panic traps. The module allocates its lists.

| Export (prefix `rm_htconv_wasm_`) | Arguments | Result |
|---|---|---|
| args | count: u32 | Address of count zeroed f64 arguments |
| call | function: u32 | i32 status; evaluate in f64 |
| call_f32 | function: u32 | i32 status; round floating inputs to f32 and evaluate in f32 |
| result_ptr | none | Address of f64 results |
| result_len | none | 2 on success; 0 on error |
| detail_ptr | none | Address of last call's error detail |
| function_count | none | 31 |
| function_name | function: u32 | Address of NUL-terminated name; 0 if unknown |
| kind_name | code: i32 | Address of NUL-terminated kind name |
| range_name | code: i32 | Address of NUL-terminated range name; 0 if unknown |
| version | none | Address of NUL-terminated core version |

Call `args(count)`, refresh views of exported `memory`, and write the arguments as little-endian f64 values in C order. Call `call(number)` or `call_f32(number)`, refresh memory views, then read `result_len()` f64 entries at `result_ptr()`: `value, range code`. An f32 result is widened exactly to f64. On error the result list is empty; read the detail at `detail_ptr()`. Obtain fresh pointers after each call: resizing lists can move them, and allocations can grow memory. Static name strings remain valid. Do not free module-owned memory or use argument pointers after the next `args` call. Native addresses that do not fit u32 return zero.

The detail is the C API's 208-byte struct, zeroed on success, with this layout: `code: i32 @0`, `set: u32 @4`, `expected: u64 @8`, `found: u64 @16`, `index: u64 @24`, `expected_value: f64 @32`, `found_value: f64 @40`, `field: char[32] @48`, `reason: char[128] @80`. Text is zero-terminated UTF-8. Numeric fields are zero unless their `set` bit is set (expected=1, found=2, index=4, expected_value=8, found_value=16); currently no bits are set. See [C error details](c-api.md#status-codes-and-error-details).

Status is zero on success; C errors use `kind + 256 * (k + 1)` for the zero-based failing C argument position, or just kind without a named argument. Kinds are 0 `ok`, 1 `invalid_input`, 2 `no_value`, 3 `out_of_range`, 4 `null_pointer`, 5 `panic`, 6 `unknown_error`; unknown kinds give `unknown`. Kind 100 is `bad_call`: unknown function, wrong count, fractional or out-of-range integer. It clears the detail, sets code 100 and a reason, and does not call C. Whole enum codes other than 0 or 1 reach C and report `invalid_input` with the field `heat_flow` or `layout`. Integers must fit i32 (enums) or u32 (`rows`). Range names are 0 `in`, 1 `re`, 2 `pr`, 3 `ra`, 4 `re_c`, 5 `viscosity_ratio`, 6 `h_over_l`, 7 `st_over_sl`, 8 `pe`, 9 `gz`, 255 `other`.

| Number | Function | Arguments in C order |
|---|---|---|
| 0 | `dittus_boelter_nusselt` | re, pr, heat_flow |
| 1 | `gnielinski_nusselt` | re, pr, fd |
| 2 | `petukhov_friction_factor` | re |
| 3 | `sieder_tate_turbulent_nusselt` | re, pr, viscosity_ratio |
| 4 | `colburn_nusselt` | re, pr |
| 5 | `petukhov_nusselt` | re, pr, fd |
| 6 | `hausen_nusselt` | re, pr, d_over_l |
| 7 | `sieder_tate_laminar_nusselt` | re, pr, d_over_l, viscosity_ratio |
| 8 | `flat_plate_laminar_local_nusselt` | re, pr |
| 9 | `flat_plate_laminar_average_nusselt` | re, pr |
| 10 | `flat_plate_turbulent_local_nusselt` | re, pr |
| 11 | `flat_plate_mixed_average_nusselt` | re, pr, re_c |
| 12 | `churchill_ozoe_flat_plate_local_nusselt` | re, pr |
| 13 | `churchill_bernstein_cylinder_nusselt` | re, pr |
| 14 | `zukauskas_cylinder_nusselt` | re, pr, pr_wall |
| 15 | `whitaker_sphere_nusselt` | re, pr, viscosity_ratio |
| 16 | `churchill_chu_vertical_plate_nusselt` | ra, pr |
| 17 | `churchill_chu_vertical_plate_laminar_nusselt` | ra, pr |
| 18 | `churchill_chu_horizontal_cylinder_nusselt` | ra, pr |
| 19 | `churchill_sphere_natural_nusselt` | ra, pr |
| 20 | `horizontal_plate_upper_hot_nusselt` | ra |
| 21 | `horizontal_plate_lower_hot_nusselt` | ra |
| 22 | `hollands_horizontal_enclosure_nusselt` | ra |
| 23 | `globe_dropkin_horizontal_enclosure_nusselt` | ra, pr |
| 24 | `catton_vertical_enclosure_nusselt` | ra, pr, h_over_l |
| 25 | `macgregor_emery_vertical_enclosure_nusselt` | ra, pr, h_over_l |
| 26 | `concentric_cylinders_conductivity_ratio` | ra, pr, diameter_ratio |
| 27 | `concentric_spheres_conductivity_ratio` | ra, pr, diameter_ratio |
| 28 | `zukauskas_tube_bank_nusselt` | layout, re, pr, pr_wall, st_over_sl |
| 29 | `zukauskas_row_correction` | layout, rows |
| 30 | `tube_bank_max_velocity_ratio` | layout, st_over_d, sl_over_d |
