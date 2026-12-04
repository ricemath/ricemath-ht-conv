# Excel Office.js add-in

Use the `HTCONV` namespace for convection correlations in worksheet cells. The add-in calls the Rust library through WebAssembly; it does not calculate correlations in TypeScript.

## Status

The Office.js source, generated metadata, manifest, shared runtime, build, Node tests and this guide are in the repository. Nothing published: no AppSource listing or npm release. The Excel XLL chain follows this Office.js chain; its native binding is documented in [excel-xll.md](excel-xll.md).

## Functions

There are 54 IDs in [functions.json](../excel/generated/functions.json). Each Excel name is `HTCONV.<ID>`. Arguments appear below in formula order. Excel uses double precision only (`f64`); there is no single-precision worksheet interface.

Inputs and results are dimensionless except `RECTANGULAR_HYDRAULIC_DIAMETER`: its two lengths must use the same unit, and its result uses that unit. Nusselt functions return a Nusselt number; friction functions return the Darcy friction factor; correction and velocity functions return ratios. Form dimensionless groups using consistent units before entering a formula.

The table includes input domains and correlation validity ranges from the function metadata. A finite value outside a validity range remains a number: the Excel functions return only `Estimate.value` and discard the Rust range flag. Check the ranges yourself; a numeric cell does not prove a correlation applies. Conditions such as `L/D` and effective Rayleigh limits describe applicability even when they are not direct arguments.

| Excel name | Arguments, units and ranges | Rust function at crate root |
|---|---|---|
| `HTCONV.CONCENTRIC_CYLINDERS_CONDUCTIVITY_RATIO` | `ra`: Dimensionless gap Rayleigh number, finite and >= 0; effective Ra_c: 1e2 to 1e7.; `pr`: Dimensionless Prandtl number, finite and > 0.; `diameter_ratio`: Dimensionless outer/inner diameter ratio, finite and > 1. | `concentric_cylinders_conductivity_ratio` |
| `HTCONV.CONCENTRIC_SPHERES_CONDUCTIVITY_RATIO` | `ra`: Dimensionless gap Rayleigh number, finite and >= 0; effective Ra_s: 1e2 to 1e4.; `pr`: Dimensionless Prandtl number, finite and > 0.; `diameter_ratio`: Dimensionless outer/inner diameter ratio, finite and > 1. | `concentric_spheres_conductivity_ratio` |
| `HTCONV.CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT` | `re`: Dimensionless Reynolds number on the diameter, finite and > 0; re*pr >= 0.2.; `pr`: Dimensionless Prandtl number, finite and > 0; re*pr >= 0.2. | `churchill_bernstein_cylinder_nusselt` |
| `HTCONV.ZUKAUSKAS_CYLINDER_NUSSELT` | `re`: Dimensionless Reynolds number on the diameter, finite and > 0; range 1 to 1e6.; `pr`: Dimensionless Prandtl number, finite and > 0; range 0.7 to 500.; `pr_wall`: Dimensionless Prandtl number at the wall temperature, finite and > 0. | `zukauskas_cylinder_nusselt` |
| `HTCONV.WHITAKER_SPHERE_NUSSELT` | `re`: Dimensionless diameter Reynolds number; finite > 0; 3.5 to 7.6e4.; `pr`: Dimensionless Prandtl number; finite > 0; 0.71 to 380.; `viscosity_ratio`: Dimensionless free-stream/wall viscosity ratio; finite > 0; 1 to 3.2. | `whitaker_sphere_nusselt` |
| `HTCONV.FAND_CYLINDER_NUSSELT` | `re`: Dimensionless diameter Reynolds number; finite > 0; 0.1 to 1e5.; `pr`: Dimensionless Prandtl number; finite > 0. | `fand_cylinder_nusselt` |
| `HTCONV.PERKINS_LEPPERT_CYLINDER_NUSSELT` | `re`: Dimensionless diameter Reynolds number; finite > 0; 2e3 to 1.2e5.; `pr`: Dimensionless Prandtl number; finite > 0; 1 to 7.; `viscosity_ratio`: Dimensionless free-stream/wall viscosity ratio; finite > 0. | `perkins_leppert_cylinder_nusselt` |
| `HTCONV.SANITJAI_GOLDSTEIN_CYLINDER_NUSSELT` | `re`: Dimensionless diameter Reynolds number; finite > 0; 2e3 to 9e4.; `pr`: Dimensionless Prandtl number; finite > 0; 0.7 to 176. | `sanitjai_goldstein_cylinder_nusselt` |
| `HTCONV.HOLLANDS_HORIZONTAL_ENCLOSURE_NUSSELT` | `ra`: Dimensionless gap Rayleigh number; finite >= 0; <= 1e5. | `hollands_horizontal_enclosure_nusselt` |
| `HTCONV.GLOBE_DROPKIN_HORIZONTAL_ENCLOSURE_NUSSELT` | `ra`: Dimensionless gap Rayleigh number; finite >= 0; 3e5 to 7e9.; `pr`: Dimensionless Prandtl number; finite > 0. | `globe_dropkin_horizontal_enclosure_nusselt` |
| `HTCONV.CATTON_VERTICAL_ENCLOSURE_NUSSELT` | `ra`: Dimensionless gap Rayleigh number; finite >= 0; <= 1e10; g = pr*ra/(0.2+pr) >= 1e3.; `pr`: Dimensionless Prandtl number; finite > 0; 1e-3 to 1e5.; `h_over_l`: Dimensionless height/gap ratio; finite > 0; 1 to 10. | `catton_vertical_enclosure_nusselt` |
| `HTCONV.MACGREGOR_EMERY_VERTICAL_ENCLOSURE_NUSSELT` | `ra`: Dimensionless gap Rayleigh number; finite >= 0; 1e4 to 1e7.; `pr`: Dimensionless Prandtl number; finite > 0; 1 to 2e4.; `h_over_l`: Dimensionless height/gap ratio; finite > 0; 10 to 40. | `macgregor_emery_vertical_enclosure_nusselt` |
| `HTCONV.FLAT_PLATE_LAMINAR_LOCAL_NUSSELT` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; <= 5e5.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6. | `flat_plate_laminar_local_nusselt` |
| `HTCONV.FLAT_PLATE_LAMINAR_AVERAGE_NUSSELT` | `re`: Dimensionless Reynolds number on plate length; finite > 0; <= 5e5.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6. | `flat_plate_laminar_average_nusselt` |
| `HTCONV.FLAT_PLATE_TURBULENT_LOCAL_NUSSELT` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; 5e5 to 1e8.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60. | `flat_plate_turbulent_local_nusselt` |
| `HTCONV.FLAT_PLATE_MIXED_AVERAGE_NUSSELT` | `re`: Dimensionless Reynolds number on plate length; finite > 0; re_c to 1e8.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60.; `re_c`: Dimensionless transition Reynolds number; finite > 0; 1e5 to 3e6. | `flat_plate_mixed_average_nusselt` |
| `HTCONV.CHURCHILL_OZOE_FLAT_PLATE_LOCAL_NUSSELT` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; <= 5e5; re*pr >= 100.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; re*pr >= 100. | `churchill_ozoe_flat_plate_local_nusselt` |
| `HTCONV.FLAT_PLATE_LAMINAR_HEAT_FLUX_LOCAL_NUSSELT` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; < 5e5.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6. | `flat_plate_laminar_heat_flux_local_nusselt` |
| `HTCONV.FLAT_PLATE_TURBULENT_HEAT_FLUX_LOCAL_NUSSELT` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; 5e5 to 1e8.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60. | `flat_plate_turbulent_heat_flux_local_nusselt` |
| `HTCONV.CHURCHILL_OZOE_HEAT_FLUX_LOCAL_NUSSELT` | `re`: Dimensionless Reynolds number on distance from leading edge; finite > 0; <= 5e5; re*pr >= 100.; `pr`: Dimensionless film-temperature Prandtl number; finite > 0; re*pr >= 100. | `churchill_ozoe_heat_flux_local_nusselt` |
| `HTCONV.UNHEATED_START_LAMINAR_FACTOR` | `xi_over_x`: Dimensionless unheated length/distance from leading edge; finite >= 0 and < 1. | `unheated_start_laminar_factor` |
| `HTCONV.UNHEATED_START_TURBULENT_FACTOR` | `xi_over_x`: Dimensionless unheated length/distance from leading edge; finite >= 0 and < 1. | `unheated_start_turbulent_factor` |
| `HTCONV.HORIZONTAL_PLATE_UPPER_HOT_NUSSELT` | `ra`: Dimensionless Rayleigh number on area/perimeter; finite >= 0; 1e4 to 1e11. | `horizontal_plate_upper_hot_nusselt` |
| `HTCONV.HORIZONTAL_PLATE_LOWER_HOT_NUSSELT` | `ra`: Dimensionless Rayleigh number on area/perimeter; finite >= 0; 1e5 to 1e10. | `horizontal_plate_lower_hot_nusselt` |
| `HTCONV.SIEDER_TATE_TURBULENT_NUSSELT` | `re`: Dimensionless inner-diameter Reynolds number; finite > 0; >= 1e4.; `pr`: Dimensionless bulk Prandtl number; finite > 0; 0.7 to 16700.; `viscosity_ratio`: Dimensionless bulk/wall viscosity ratio; finite > 0. | `sieder_tate_turbulent_nusselt` |
| `HTCONV.COLBURN_NUSSELT` | `re`: Dimensionless inner-diameter Reynolds number; finite > 0; >= 1e4.; `pr`: Dimensionless bulk Prandtl number; finite > 0; 0.7 to 160. | `colburn_nusselt` |
| `HTCONV.PETUKHOV_NUSSELT` | `re`: Dimensionless inner-diameter Reynolds number; finite > 0; 1e4 to 5e6.; `pr`: Dimensionless bulk Prandtl number; finite > 0; 0.5 to 2000.; `fd`: Dimensionless Darcy friction factor; finite > 0. | `petukhov_nusselt` |
| `HTCONV.SEBAN_SHIMAZAKI_NUSSELT` | `pe`: Dimensionless bulk Peclet number; finite >= 0; 100 to 1e4. | `seban_shimazaki_nusselt` |
| `HTCONV.SKUPINSKI_NUSSELT` | `pe`: Dimensionless bulk Peclet number; finite >= 0; 100 to 1e4. | `skupinski_nusselt` |
| `HTCONV.LYON_NUSSELT` | `pe`: Dimensionless bulk Peclet number; finite >= 0; 100 to 1e4. | `lyon_nusselt` |
| `HTCONV.HAUSEN_NUSSELT` | `re`: Dimensionless diameter Reynolds number; finite > 0; <= 2300.; `pr`: Dimensionless Prandtl number; finite > 0.; `d_over_l`: Dimensionless inner diameter/length; finite >= 0. | `hausen_nusselt` |
| `HTCONV.SIEDER_TATE_LAMINAR_NUSSELT` | `re`: Dimensionless diameter Reynolds number; finite > 0; <= 2300.; `pr`: Dimensionless Prandtl number; finite > 0; 0.48 to 16700.; `d_over_l`: Dimensionless D/L; finite >= 0; cbrt(Gz)*viscosity_ratio^0.14 >= 2.; `viscosity_ratio`: Dimensionless bulk/wall viscosity; finite > 0; 0.0044 to 9.75. | `sieder_tate_laminar_nusselt` |
| `HTCONV.VDI_LAMINAR_MEAN_NUSSELT_T` | `re`: Dimensionless diameter Reynolds number; finite > 0; <= 2300.; `pr`: Dimensionless Prandtl number; finite > 0; 0.1 to 1000.; `d_over_l`: Dimensionless inner diameter/length; finite >= 0. | `vdi_laminar_mean_nusselt_t` |
| `HTCONV.SHAH_ENTRY_MEAN_NUSSELT_T` | `re`: Dimensionless diameter Reynolds number; finite > 0; <= 2300.; `pr`: Dimensionless Prandtl number; finite > 0.; `d_over_l`: Dimensionless inner diameter/length; finite >= 0. | `shah_entry_mean_nusselt_t` |
| `HTCONV.SHAH_LONDON_RECTANGULAR_NUSSELT_T` | `aspect`: Dimensionless short/long side ratio; finite 0 to 1. | `shah_london_rectangular_nusselt_t` |
| `HTCONV.SHAH_LONDON_RECTANGULAR_NUSSELT_H1` | `aspect`: Dimensionless short/long side ratio; finite 0 to 1. | `shah_london_rectangular_nusselt_h1` |
| `HTCONV.RECTANGULAR_HYDRAULIC_DIAMETER` | `width`: Length in the same unit as height; finite > 0.; `height`: Length in the same unit as width; finite > 0. | `rectangular_hydraulic_diameter` |
| `HTCONV.DITTUS_BOELTER_NUSSELT` | `re`: Dimensionless diameter Reynolds number; finite > 0; >= 1e4; L/D >= 10.; `pr`: Dimensionless bulk Prandtl number; finite > 0; 0.6 to 160.; `heat_flow`: Dimensionless enum: 0 TO_FLUID, 1 FROM_FLUID; whole and finite. | `dittus_boelter_nusselt` |
| `HTCONV.GNIELINSKI_NUSSELT` | `re`: Dimensionless diameter Reynolds number; finite > 0; 3000 to 5e6.; `pr`: Dimensionless Prandtl number; finite > 0; 0.5 to 2000.; `fd`: Dimensionless Darcy friction factor; finite > 0. | `gnielinski_nusselt` |
| `HTCONV.PETUKHOV_FRICTION_FACTOR` | `re`: Dimensionless diameter Reynolds number; finite > 0; 3000 to 5e6. | `petukhov_friction_factor` |
| `HTCONV.HAALAND_FRICTION_FACTOR` | `re`: Dimensionless Reynolds number; finite > 0; 4000 to 1e8.; `rel_roughness`: Dimensionless roughness/diameter; finite >= 0; 0 to 0.05. | `haaland_friction_factor` |
| `HTCONV.SWAMEE_JAIN_FRICTION_FACTOR` | `re`: Dimensionless Reynolds number; finite > 0; 5000 to 1e8.; `rel_roughness`: Dimensionless roughness/diameter; finite >= 0; 1e-6 to 0.05. | `swamee_jain_friction_factor` |
| `HTCONV.COLEBROOK_FRICTION_FACTOR` | `re`: Dimensionless Reynolds number; finite > 0; 4000 to 1e8.; `rel_roughness`: Dimensionless roughness/diameter; finite >= 0; 0 to 0.05. | `colebrook_friction_factor` |
| `HTCONV.CHURCHILL_CHU_VERTICAL_PLATE_NUSSELT` | `ra`: Dimensionless Rayleigh number; finite >= 0; <= 1e12.; `pr`: Dimensionless film Prandtl number; finite > 0. | `churchill_chu_vertical_plate_nusselt` |
| `HTCONV.CHURCHILL_CHU_VERTICAL_PLATE_LAMINAR_NUSSELT` | `ra`: Dimensionless Rayleigh number; finite >= 0; <= 1e9.; `pr`: Dimensionless film Prandtl number; finite > 0. | `churchill_chu_vertical_plate_laminar_nusselt` |
| `HTCONV.CHURCHILL_CHU_HORIZONTAL_CYLINDER_NUSSELT` | `ra`: Dimensionless Rayleigh number; finite >= 0; <= 1e12.; `pr`: Dimensionless film Prandtl number; finite > 0. | `churchill_chu_horizontal_cylinder_nusselt` |
| `HTCONV.CHURCHILL_SPHERE_NATURAL_NUSSELT` | `ra`: Dimensionless Rayleigh number; finite >= 0; <= 1e11.; `pr`: Dimensionless film Prandtl number; finite > 0. Range >= 0.7. | `churchill_sphere_natural_nusselt` |
| `HTCONV.MIXED_CONVECTION_NUSSELT` | `nu_forced`: Dimensionless forced Nusselt number; finite >= 0.; `nu_natural`: Dimensionless natural Nusselt number; finite >= 0; same length scale.; `exponent`: Dimensionless mixing exponent; finite > 0; 3 to 4.; `assisting`: Dimensionless flag: 0 opposing, 1 assisting; whole and finite. | `mixed_convection_nusselt` |
| `HTCONV.RICHARDSON_NUMBER` | `gr`: Dimensionless Grashof number; finite >= 0; Ri = Gr/Re^2: 0.1 to 10.; `re`: Dimensionless Reynolds number; finite > 0; same length scale as Gr. | `richardson_number` |
| `HTCONV.POPIEL_CHURCHILL_VERTICAL_CYLINDER_NUSSELT` | `ra`: Dimensionless height Rayleigh number; finite > 0; <= 1e12.; `pr`: Dimensionless film Prandtl number; finite > 0; 0.01 to 100.; `l_over_d`: Dimensionless height/diameter ratio; finite > 0. | `popiel_churchill_vertical_cylinder_nusselt` |
| `HTCONV.KUEHN_GOLDSTEIN_HORIZONTAL_CYLINDER_NUSSELT` | `ra`: Dimensionless diameter Rayleigh number; finite > 0.; `pr`: Dimensionless film Prandtl number; finite > 0. | `kuehn_goldstein_horizontal_cylinder_nusselt` |
| `HTCONV.ZUKAUSKAS_TUBE_BANK_NUSSELT` | `layout`: Dimensionless enum: 0 ALIGNED, 1 STAGGERED; whole and finite.; `re`: Dimensionless diameter Reynolds number at maximum velocity; finite > 0; 10 to 2e6.; `pr`: Dimensionless bulk Prandtl number; finite > 0; 0.7 to 500.; `pr_wall`: Dimensionless wall Prandtl number; finite > 0.; `st_over_sl`: Dimensionless transverse/longitudinal pitch; finite > 0; aligned >= 0.7. | `zukauskas_tube_bank_nusselt` |
| `HTCONV.ZUKAUSKAS_ROW_CORRECTION` | `layout`: Dimensionless enum: 0 ALIGNED, 1 STAGGERED; whole and finite.; `rows`: Dimensionless row count; finite integer 1 to 4294967295; factor 1 at >= 20. | `zukauskas_row_correction` |
| `HTCONV.TUBE_BANK_MAX_VELOCITY_RATIO` | `layout`: Dimensionless enum: 0 ALIGNED, 1 STAGGERED; whole and finite.; `st_over_d`: Dimensionless transverse pitch/diameter; finite > 1.; `longitudinal_pitch`: Dimensionless longitudinal pitch/diameter; finite > 0; staggered diagonal/D > 1. | `tube_bank_max_velocity_ratio` |

Enums are numeric: `heat_flow` is 0 to fluid or 1 from fluid; `layout` is 0 aligned or 1 staggered; `assisting` is 0 opposing or 1 assisting. These values must be finite whole numbers. `rows` is an integer from 1 to 4294967295.

## Errors

| Cause | Cell code | Hover message |
|---|---|---|
| `HtconvError` kind `INVALID_INPUT` or `NO_VALUE` | `#NUM!` | Original wrapper message, including the input and reason when present |
| Any other `HtconvError`, including a noninteger enum or bad argument count (`BAD_CALL`) | `#VALUE!` | Original wrapper message |
| A valid result outside the correlation range | Numeric value | No range warning; the range flag is discarded |

The wrapper message has the form `kindName (status N): input reason` when input and reason are available. The shared runtime creates a `CustomFunctions.Error` with that message; Excel shows the code in the cell and the explanation on hover. The Node example prints both on one line. An invalid Reynolds number gives `#NUM!`; a noninteger enum value of 0.5 gives `#VALUE!` (an unsupported whole enum value such as 9 gives `#NUM!`). The engine also supports a `#N/A` error factory code, but the current correlation dispatcher does not emit it. Errors that are not `HtconvError` pass through; module initialization failures and WebAssembly traps do not use this mapping.

## How it works

The manifest names `HTCONV`, the metadata URL and the long-lived shared runtime page, `excel/src/functions.html`. That page loads Office.js and `register.js`. After `Office.onReady`, registration fetches `ricemath_ht_conv_wasm.wasm` relative to the page, loads it with the JavaScript wrapper, calls `setEngine`, installs the Excel error factory and associates every ID with its function.

`excel/tools/addin.mjs` generates `excel/generated/functions.json` from the `@customfunction` JSDoc and typed signatures in `excel/src/`. The build compiles erasable TypeScript into JavaScript and copies the page, manifest, metadata, wrapper and available wasm module into the output tree. There is no runtime npm dependency. Office.js is supplied by the Excel host page.

The wrapper calls the plain WebAssembly ABI from `wasm/`, which calls `capi/` and the Rust core. The core uses `libm` for transcendental math. The gate compares native Rust and wasm result bits; see [wasm.md](wasm.md) for the ABI and wrapper details.

## Build and sideload

Owner steps: these instructions require a suitable Excel host and a local HTTPS server. The gate builds and checks files; it does not install certificates, serve HTTPS, sideload into Excel or contact online validators.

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

## Lint and tests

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

## Example

Run [excel/examples/example.ts](../excel/examples/example.ts) from the repository root with Node 22 supporting type stripping:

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
