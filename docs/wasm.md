# WebAssembly module and JavaScript wrapper

The module calls the C library for all 31 functions in f64 and f32, without host imports. The JavaScript wrapper supplies named calls and hand-written TypeScript declarations; the gate checks every fixture row against native Rust results.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports for the 31 functions of the C library | done |
| 2 | JavaScript wrapper wasm/js/ with types | done |
| 3 | Gate step: build, types check, fixture replay under Node with equal bits | done |
| 4 | Document, Node example, README | done |

## Install from npm

```sh
npm install @ricemath/ht-conv
```

Use Node 22 or later.
The npm page is https://www.npmjs.com/package/@ricemath/ht-conv.
The source is at https://github.com/ricemath/ricemath-ht-conv.

## Build from source

The owner installs the Rust target once; the gate does not install it:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown -p ricemath-ht-conv-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_ht_conv_wasm.wasm`.
No wasm-bindgen, wasm-pack or npm is needed.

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

## JavaScript wrapper

`wasm/js/htconv.js` is an ES module for Node 22 and browsers. Its exports are
`KIND`, `HEAT_FLOW`, `TUBE_LAYOUT`, `HtconvError`, and `load`. The constants are
frozen objects: `KIND` has `OK: 0`, `INVALID_INPUT: 1`, `NO_VALUE: 2`,
`OUT_OF_RANGE: 3`, `NULL_POINTER: 4`, `PANIC: 5`, `UNKNOWN_ERROR: 6`, and
`BAD_CALL: 100`; `HEAT_FLOW` has `TO_FLUID: 0` and `FROM_FLUID: 1`;
`TUBE_LAYOUT` has `ALIGNED: 0` and `STAGGERED: 1`.

`await load(source)` accepts an `ArrayBuffer`, a typed array (including a Node
`Buffer`), or a compiled `WebAssembly.Module`. It instantiates with `{}` imports
and returns exactly `version`, `exports`, `functionNames`, `f64`, and `f32`.
`version` is the module's version string; `exports` includes its memory and ABI
functions. `functionNames` is a frozen array of the 31 snake_case names read
from the module. The wrapper resolves function numbers through this array.
The package holds the `htconv.wasm` file; `load()` with no argument reads it. The caller can also supply bytes.
`htconv.d.ts` declares the value exports and the types `Estimate`, `Functions`,
and `Htconv`.

Both `f64` and `f32` have the following 32 members. Each returns an `Estimate`,
`{ value: number, outOfRange: string | null }`. A null range means the inputs
are in range; otherwise the string names the first input outside its validity
range. The named arguments follow the C order. `call` takes a snake_case name
from `functionNames` and an array of numbers in that order.

| Member | Arguments | Result |
|---|---|---|
| `call` | name, args | Estimate for the named function |
| `dittusBoelterNusselt` | re, pr, heatFlow | Nusselt estimate |
| `gnielinskiNusselt` | re, pr, fd | Nusselt estimate |
| `petukhovFrictionFactor` | re | Darcy friction factor estimate |
| `siederTateTurbulentNusselt` | re, pr, viscosityRatio | Nusselt estimate |
| `colburnNusselt` | re, pr | Nusselt estimate |
| `petukhovNusselt` | re, pr, fd | Nusselt estimate |
| `hausenNusselt` | re, pr, dOverL | Nusselt estimate |
| `siederTateLaminarNusselt` | re, pr, dOverL, viscosityRatio | Nusselt estimate |
| `flatPlateLaminarLocalNusselt` | re, pr | Nusselt estimate |
| `flatPlateLaminarAverageNusselt` | re, pr | Nusselt estimate |
| `flatPlateTurbulentLocalNusselt` | re, pr | Nusselt estimate |
| `flatPlateMixedAverageNusselt` | re, pr, reC | Nusselt estimate |
| `churchillOzoeFlatPlateLocalNusselt` | re, pr | Nusselt estimate |
| `churchillBernsteinCylinderNusselt` | re, pr | Nusselt estimate |
| `zukauskasCylinderNusselt` | re, pr, prWall | Nusselt estimate |
| `whitakerSphereNusselt` | re, pr, viscosityRatio | Nusselt estimate |
| `churchillChuVerticalPlateNusselt` | ra, pr | Nusselt estimate |
| `churchillChuVerticalPlateLaminarNusselt` | ra, pr | Nusselt estimate |
| `churchillChuHorizontalCylinderNusselt` | ra, pr | Nusselt estimate |
| `churchillSphereNaturalNusselt` | ra, pr | Nusselt estimate |
| `horizontalPlateUpperHotNusselt` | ra | Nusselt estimate |
| `horizontalPlateLowerHotNusselt` | ra | Nusselt estimate |
| `hollandsHorizontalEnclosureNusselt` | ra | Nusselt estimate |
| `globeDropkinHorizontalEnclosureNusselt` | ra, pr | Nusselt estimate |
| `cattonVerticalEnclosureNusselt` | ra, pr, hOverL | Nusselt estimate |
| `macgregorEmeryVerticalEnclosureNusselt` | ra, pr, hOverL | Nusselt estimate |
| `concentricCylindersConductivityRatio` | ra, pr, diameterRatio | Conductivity ratio estimate |
| `concentricSpheresConductivityRatio` | ra, pr, diameterRatio | Conductivity ratio estimate |
| `zukauskasTubeBankNusselt` | layout, re, pr, prWall, stOverSl | Nusselt estimate |
| `zukauskasRowCorrection` | layout, rows | Row multiplier estimate |
| `tubeBankMaxVelocityRatio` | layout, stOverD, slOverD | Maximum / approach velocity estimate |

In `f32`, the module rounds each floating input to f32 before evaluation and
returns an f32 value represented exactly as a JavaScript number. Integer enum
and row arguments keep their integer rules in both interfaces. The wrapper
performs no correlation calculations. It refreshes memory views after export
calls so module memory growth does not leave stale views.

An unsuccessful call throws `HtconvError`, an `Error` with these fields:
`name` is `"HtconvError"`; `status` is the whole status; `kind` is `status & 255`;
`kindName` is the module's kind text; `position` is `(status >> 8) - 1`, or -1
when status is below 256; `input` is the detail's field text, or an empty string;
`reason` is its reason text. The message is `kindName (status N)`, followed by
`: ` and the nonempty input and reason texts separated by a space. An unknown
`call` name throws status 100 without dispatching a function. Wrong argument
counts also throw status 100. WebAssembly compilation errors and traps retain
their native JavaScript error types.

## Use from Node

Run this ES module from the repository root after the release build:

```js
import { load, HEAT_FLOW } from "./wasm/js/htconv.js";
import { readFileSync } from "node:fs";
const m = await load(readFileSync("target/wasm32-unknown-unknown/release/ricemath_ht_conv_wasm.wasm"));
const estimate = m.f64.dittusBoelterNusselt(1e5, 0.7, HEAT_FLOW.TO_FLUID);
console.log(estimate.value.toPrecision(15), estimate.outOfRange);
// 199.419237807658 null
```

## Measured inputs

Every function of the wrapper also accepts `{ value, stdDev }` records mixed with numbers. The wrapper
checks for records only after the numeric path finds an argument that is not a number, so a call with
numbers only is unchanged in signature, declarations, errors and result bits. A record call runs the
plain call on the values first, then the C library `_propagate` function through the numbered call
`rm_htconv_wasm_call_u`; the standard deviations go in the list of `rm_htconv_wasm_sds`, and the
result list holds the value, the deviation, the note and the gradient. `htconv.d.ts` lists the plain
overload first and the record overload after it.

Plain call and record call side by side:

```js
const plain = htconv.f64.whitakerSphereNusselt(5000, 0.9, 1.5);
const r = htconv.f64.whitakerSphereNusselt({ value: 5000, stdDev: 50 }, 0.9, 1.5);
// plain.value and r.value are the same number; r.stdDev is 0.2741
```

The records are independent of each other and the result `stdDev` is the square root of the sum of the
squares of the gradient-weighted deviations. For correlated inputs, take `r.gradient` and calculate
the variance as the sum of `gradient[i] * gradient[j] * rho[i][j] * s[i] * s[j]` over `i` and `j`.
A RiceMath `Uncertain` object is rejected because the call would lose its correlations. A
`near_limit` note appears in `warnings` and in `console.warn`; a jump of the formula throws with the
reason. `tools/wasm/gen_uncertain_table.py` writes `wasm/src/uncertain_table.inc`, the generated block
of `htconv.js` and the overloads of `htconv.d.ts`; `wasm/tests/uncertain.mjs` tests them.

## Rules

- One instance is for one thread. The module has no imports.
- The `f32` object rounds each floating input to f32 and returns f32 values
  represented as JavaScript numbers.
- A result outside a correlation's validity range is a value with `outOfRange`
  set, not an error.
- The module binds the 31 functions of the C library.
- A Rust panic is a `WebAssembly.RuntimeError`.
- `@ricemath/ht-conv` is the npm package of `wasm/js/`.
- A browser example page is not made yet.

## Tests and proof of equal bits

The WebAssembly gate step follows the C library checks in `tools/gate.sh`. With Node and
`wasm32-unknown-unknown` installed it builds the release module, checks declarations, and replays
all fixtures. Without either prerequisite it prints the corresponding `SKIPPED:` line.

`wasm/examples/fixture_results.rs` checks the native dispatcher against direct core calls and the
fixture error/range columns. It emits tab-separated records:
`R precision function file:line argument_bits status result_bits detail_field`.
Arguments and results are comma-separated 16-digit f64 hex bit patterns; errors use `-` for results,
and an absent detail field is `-`. The final line is `END 8052`.

`wasm/tests/check-types.mjs` compares JavaScript exports and object members with the declarations
and checks package metadata. `wasm/tests/replay.mjs` requires no module imports and compares every
native record with the wasm export layer, then checks named wrappers, errors and the core version.
Success prints `types check: 5 exports, 8 declarations, 37 members match` and
`wasm replay: 8052 fixture rows with equal bits (f64 4026, f32 4026), 18 wrapper checks`.
The core fixture tests separately check oracle values; this replay proves equal bits.

## Example

The complete Node program is [wasm/js/example.mjs](../wasm/js/example.mjs).
After the gate builds and copies the module to `target/wasm/`, run:

```sh
node wasm/js/example.mjs target/wasm/ricemath_ht_conv_wasm.wasm
```

The gate compares its output with this block and with the C example's expected output.

<!-- expected output of wasm/js/example.mjs -->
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

### `straightFinEfficiencyAdiabaticTip`

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Call:** `htconv.f64.straightFinEfficiencyAdiabaticTip(1)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

```js
const value = htconv.f64.straightFinEfficiencyAdiabaticTip(1);
console.log(value.value.toPrecision(12));
```

```text
0.761594155956
```

### `straightFinEfficiencyConvectiveTip`

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Call:** `htconv.f64.straightFinEfficiencyConvectiveTip(1, 0.125)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

```js
const value = htconv.f64.straightFinEfficiencyConvectiveTip(1, 0.125);
console.log(value.value.toPrecision(12));
```

```text
0.719580186121
```

### `pinFinEfficiencyAdiabaticTip`

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Call:** `htconv.f64.pinFinEfficiencyAdiabaticTip(1)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

```js
const value = htconv.f64.pinFinEfficiencyAdiabaticTip(1);
console.log(value.value.toPrecision(12));
```

```text
0.761594155956
```

### `pinFinEfficiencyConvectiveTip`

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Call:** `htconv.f64.pinFinEfficiencyConvectiveTip(1, 0.125)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

```js
const value = htconv.f64.pinFinEfficiencyConvectiveTip(1, 0.125);
console.log(value.value.toPrecision(12));
```

```text
0.719580186121
```

### `correctedFinLength`

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Call:** `htconv.f64.correctedFinLength(0.02, 0.001)`

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m).

**Result:** Corrected length in the input length unit, including zero.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** Add tip area divided by perimeter to the physical length. For a thin plate the correction is thickness/2; for a pin it is diameter/4.

**Example:**

```js
const value = htconv.f64.correctedFinLength(0.02, 0.001);
console.log(value.value.toPrecision(12));
```

```text
0.0210000000000
```

### `overallSurfaceEfficiency`

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Call:** `htconv.f64.overallSurfaceEfficiency(0.8, 0.75, 1)`

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient.

**Result:** Dimensionless surface efficiency in [0,1].

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** Add the heat rates of the exposed base and all fins: 1 - (fin_area/total_area)(1 - fin_efficiency).

**Example:**

```js
const value = htconv.f64.overallSurfaceEfficiency(0.8, 0.75, 1);
console.log(value.value.toPrecision(12));
```

```text
0.850000000000
```

### `annularFinEfficiencyAdiabaticTip`

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Call:** `htconv.f64.annularFinEfficiencyAdiabaticTip(1, 2)`

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The radial fin equation with modified Bessel functions.

**Example:**

```js
const value = htconv.f64.annularFinEfficiencyAdiabaticTip(1, 2);
console.log(value.value.toPrecision(12));
```

```text
0.691539772136
```

### `annularFinEfficiencyConvectiveTip`

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Call:** `htconv.f64.annularFinEfficiencyConvectiveTip(1, 2, 0.125)`

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The radial fin equation with modified Bessel functions.

**Example:**

```js
const value = htconv.f64.annularFinEfficiencyConvectiveTip(1, 2, 0.125);
console.log(value.value.toPrecision(12));
```

```text
0.637204776010
```

