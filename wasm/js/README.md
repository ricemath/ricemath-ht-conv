# @ricemath/ht-conv, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-conv/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-conv/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-conv/blob/main/cobol/README.md)

This library helps you estimate how well heat moves between a surface and a fluid.
A fluid is a gas or a liquid, such as air or water.
Heat moves by convection when the fluid flows past the surface.
Engineers use these estimates to choose the size of pipes, heaters, and coolers.
For example, you can estimate how well hot water gives heat to a pipe wall.
You supply numbers that describe the flow, the fluid, and the shape.
The library returns a value and warns you when an input is outside the range of its formula.

This package is the JavaScript and TypeScript form of the library.
It has 71 functions, each in `f64` (double precision) and in `f32` (single precision).
Every number comes from the packaged `.wasm` file (a compiled WebAssembly module).
The JavaScript code around it calculates nothing.
The package has its own TypeScript types.

## Install

```sh
npm install @ricemath/ht-conv
```

- Node: use version 22 or later.
- Browsers: any browser that runs WebAssembly. A bundler can serve the `.wasm` file.
- Platforms: all. A function gives the same result on every platform.
- Module type: the package is an ES module only. Use `import`, not `require`.
- Published version: 0.1.1 on npm (2026-12-11). It has the first 31 functions of the list below, up to `tubeBankMaxVelocityRatio`. The other functions are in the repository and come with the next release.

The import line:

```js
import { load, HEAT_FLOW, TUBE_LAYOUT, HtconvError, KIND } from '@ricemath/ht-conv';
```

## Quick start

### In Node

```js
import { load, HEAT_FLOW } from '@ricemath/ht-conv';

const htconv = await load();
const db = htconv.f64.dittusBoelterNusselt(1e5, 0.7, HEAT_FLOW.TO_FLUID);
console.log(db.value.toPrecision(15), db.outOfRange);
const colburn = htconv.f64.colburnNusselt(1e5, 0.7);
console.log(colburn.value.toPrecision(6), colburn.outOfRange);
const single = htconv.f32.dittusBoelterNusselt(1e5, 0.7, HEAT_FLOW.TO_FLUID);
console.log(single.value.toPrecision(6), single.outOfRange);
```

Output:

```text
199.419237807658 null
204.218 null
199.419 null
```

`colburnNusselt(1e5, 0.7)` is in its validity range, so `outOfRange` is `null`.
A call with a bad input throws an error. This program shows it:

```js
import { load, HtconvError } from '@ricemath/ht-conv';

const htconv = await load();
try {
    htconv.f64.colburnNusselt(-1, 0.7);
} catch (error) {
    if (!(error instanceof HtconvError)) throw error;
    console.log(error.kindName, error.kind, error.position);
    console.log(error.input, error.reason);
    console.log(error.message);
}
```

Output:

```text
invalid_input 1 0
re must be finite and greater than 0
invalid_input (status 257): re must be finite and greater than 0
```

An input outside the validity range of a formula is not an error. The result then names the first input that is outside the range:

```js
import { load } from '@ricemath/ht-conv';

const htconv = await load();
const out = htconv.f64.colburnNusselt(1e3, 0.7);
console.log(out.value.toPrecision(6), out.outOfRange);
```

Output:

```text
5.12972 re
```

### In a browser

With no argument, `load()` fetches the file `htconv.wasm` that is next to `htconv.js`.
A bundler can move that file. Then give the bytes or a compiled module to `load()`.

```js
import { load } from '@ricemath/ht-conv';

const bytes = await (await fetch('/assets/htconv.wasm')).arrayBuffer();
const htconv = await load(bytes);
// Or give a WebAssembly.Module:
// const htconv = await load(await WebAssembly.compileStreaming(fetch('/assets/htconv.wasm')));
```

### In TypeScript

```ts
import { load, type Estimate } from '@ricemath/ht-conv';

const htconv = await load();
const result: Estimate = htconv.f64.colburnNusselt(1e5, 0.7);
const value: number = result.value;
const range: string | null = result.outOfRange;
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
`f64` and `f32` have the same members. Each function returns `{ value, outOfRange }`.
The examples below use `htconv`, `HEAT_FLOW` and `TUBE_LAYOUT` as in Quick start.

Other exports:

| Export | Use |
|---|---|
| `load(source?)` | Makes the module ready. `source` is bytes or a `WebAssembly.Module`. |
| `KIND` | Error kind codes. |
| `HEAT_FLOW` | `TO_FLUID` and `FROM_FLUID` for the heat flow argument. |
| `TUBE_LAYOUT` | `ALIGNED` and `STAGGERED` for the tube bank layout. |
| `HtconvError` | The error class. |
| `call(name, args)` | Calls a function by its snake_case name from `functionNames`. |

Index of the functions:

| Function | Section |
|---|---|
| [`dittusBoelterNusselt`](#dittusboelternusselt) | Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. |
| [`gnielinskiNusselt`](#gnielinskinusselt) | Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. |
| [`petukhovFrictionFactor`](#petukhovfrictionfactor) | Tells you the Darcy friction factor of a smooth tube. |
| [`siederTateTurbulentNusselt`](#siedertateturbulentnusselt) | Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. |
| [`colburnNusselt`](#colburnnusselt) | Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. |
| [`petukhovNusselt`](#petukhovnusselt) | Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. |
| [`hausenNusselt`](#hausennusselt) | Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. |
| [`siederTateLaminarNusselt`](#siedertatelaminarnusselt) | Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. |
| [`flatPlateLaminarLocalNusselt`](#flatplatelaminarlocalnusselt) | Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. |
| [`flatPlateLaminarAverageNusselt`](#flatplatelaminaraveragenusselt) | Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. |
| [`flatPlateTurbulentLocalNusselt`](#flatplateturbulentlocalnusselt) | Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. |
| [`flatPlateMixedAverageNusselt`](#flatplatemixedaveragenusselt) | Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. |
| [`churchillOzoeFlatPlateLocalNusselt`](#churchillozoeflatplatelocalnusselt) | Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. |
| [`churchillBernsteinCylinderNusselt`](#churchillbernsteincylindernusselt) | Tells you how well heat moves between a round rod and a fluid that flows across it. |
| [`zukauskasCylinderNusselt`](#zukauskascylindernusselt) | Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. |
| [`whitakerSphereNusselt`](#whitakerspherenusselt) | Tells you how well heat moves between a ball and a fluid that flows past it. |
| [`churchillChuVerticalPlateNusselt`](#churchillchuverticalplatenusselt) | Tells you how well heat moves between a tall wall and the still air or liquid next to it. |
| [`churchillChuVerticalPlateLaminarNusselt`](#churchillchuverticalplatelaminarnusselt) | Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. |
| [`churchillChuHorizontalCylinderNusselt`](#churchillchuhorizontalcylindernusselt) | Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. |
| [`churchillSphereNaturalNusselt`](#churchillspherenaturalnusselt) | Tells you how well heat moves between a ball and the still fluid around it. |
| [`horizontalPlateUpperHotNusselt`](#horizontalplateupperhotnusselt) | Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. |
| [`horizontalPlateLowerHotNusselt`](#horizontalplatelowerhotnusselt) | Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. |
| [`hollandsHorizontalEnclosureNusselt`](#hollandshorizontalenclosurenusselt) | Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. |
| [`globeDropkinHorizontalEnclosureNusselt`](#globedropkinhorizontalenclosurenusselt) | Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. |
| [`cattonVerticalEnclosureNusselt`](#cattonverticalenclosurenusselt) | Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. |
| [`macgregorEmeryVerticalEnclosureNusselt`](#macgregoremeryverticalenclosurenusselt) | Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. |
| [`concentricCylindersConductivityRatio`](#concentriccylindersconductivityratio) | Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. |
| [`concentricSpheresConductivityRatio`](#concentricspheresconductivityratio) | Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. |
| [`zukauskasTubeBankNusselt`](#zukauskastubebanknusselt) | Tells you how well heat moves in a bank of tubes with a fluid that flows across them. |
| [`zukauskasRowCorrection`](#zukauskasrowcorrection) | Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. |
| [`tubeBankMaxVelocityRatio`](#tubebankmaxvelocityratio) | Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. |
| [`fandCylinderNusselt`](#fandcylindernusselt) | Tells you how well heat moves between a round pipe and fluid flowing across it. |
| [`perkinsLeppertCylinderNusselt`](#perkinsleppertcylindernusselt) | Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. |
| [`sanitjaiGoldsteinCylinderNusselt`](#sanitjaigoldsteincylindernusselt) | Tells you how well heat moves between a pipe and fluid flowing across it. |
| [`flatPlateLaminarHeatFluxLocalNusselt`](#flatplatelaminarheatfluxlocalnusselt) | Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. |
| [`flatPlateTurbulentHeatFluxLocalNusselt`](#flatplateturbulentheatfluxlocalnusselt) | Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. |
| [`churchillOzoeHeatFluxLocalNusselt`](#churchillozoeheatfluxlocalnusselt) | Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. |
| [`unheatedStartLaminarFactor`](#unheatedstartlaminarfactor) | Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. |
| [`unheatedStartTurbulentFactor`](#unheatedstartturbulentfactor) | Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. |
| [`sebanShimazakiNusselt`](#sebanshimazakinusselt) | Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. |
| [`skupinskiNusselt`](#skupinskinusselt) | Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. |
| [`lyonNusselt`](#lyonnusselt) | Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. |
| [`vdiLaminarMeanNusseltT`](#vdilaminarmeannusseltt) | Tells you the mean heat transfer in a short tube with smooth flow. |
| [`shahEntryMeanNusseltT`](#shahentrymeannusseltt) | Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. |
| [`shahLondonRectangularNusseltT`](#shahlondonrectangularnusseltt) | Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. |
| [`shahLondonRectangularNusseltH1`](#shahlondonrectangularnusselth1) | Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. |
| [`rectangularHydraulicDiameter`](#rectangularhydraulicdiameter) | Tells you which length to use for flow and heat transfer numbers in a rectangular duct. |
| [`haalandFrictionFactor`](#haalandfrictionfactor) | Tells you how much a rough pipe resists the fluid flowing through it. |
| [`swameeJainFrictionFactor`](#swameejainfrictionfactor) | Tells you how much a rough pipe resists the fluid flowing through it. |
| [`colebrookFrictionFactor`](#colebrookfrictionfactor) | Tells you how much a rough pipe resists the fluid flowing through it. |
| [`mixedConvectionNusselt`](#mixedconvectionnusselt) | Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. |
| [`richardsonNumber`](#richardsonnumber) | Tells you whether natural flow matters next to a forced flow. |
| [`popielChurchillVerticalCylinderNusselt`](#popielchurchillverticalcylindernusselt) | Tells you how well heat moves between an upright pipe and still fluid around it. |
| [`kuehnGoldsteinHorizontalCylinderNusselt`](#kuehngoldsteinhorizontalcylindernusselt) | Tells you how well heat moves between a horizontal pipe and still fluid around it. |

Not in this language: in_range, checked, from_f64, to_f64, abs, sqrt, cbrt, powf, exp, exp_m1, ln, ln_1p, is_nan, is_finite, batch_kernel, flat_plate_laminar_local_nusselt_batch, richardson_number_batch, petukhov_nusselt_batch, new, exact, value, std_dev, dittus_boelter_nusselt_u, dittus_boelter_nusselt_propagate, zuber_large_plate_constant

The package has the nine boiling and film condensation functions that take arguments. It does not offer `zuber_large_plate_constant` (pi/24 = 0.1309): the module calls only functions with at least one argument, and the JavaScript code around it calculates nothing. Pass 0.1309 as the constant of `zuberCriticalHeatFlux`. The wave flag of `nusseltFilmCondensationPlate` and `filmReynoldsNumber` shows as `outOfRange: "other"`, because the C library has no name for it in its table.

The batch functions are in the Rust library only.

These are helpers of the Rust language. In JavaScript the result field `outOfRange` and the thrown `HtconvError` do the same work.

### `dittusBoelterNusselt`

- **In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

- **Call:** `htconv.f64.dittusBoelterNusselt(re, pr, heatFlow)`. For single precision, call `htconv.f32.dittusBoelterNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number of the flow, based on the inner diameter | Must be finite and greater than 0. Good range: 10 000 or more. |
  | `pr` | `number` | none | Prandtl number of the fluid | Must be finite and greater than 0. Good range: 0.6 to 160. |
  | `heatFlow` | `number` (use `HEAT_FLOW`) | none | `HEAT_FLOW.TO_FLUID` if the wall heats the fluid, or `HEAT_FLOW.FROM_FLUID` if the fluid gives heat to the wall | One of the two constants |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number, based on the inner diameter. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `re` or `pr` is not finite or is not greater than 0, or when the result is not a finite positive number. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.dittusBoelterNusselt(1e5, 0.7, HEAT_FLOW.TO_FLUID);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  199.419 null
  ```

- **Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power 0.4 (heating) or 0.3 (cooling).

### `gnielinskiNusselt`

- **In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

- **Call:** `htconv.f64.gnielinskiNusselt(re, pr, fd)`. For single precision, call `htconv.f32.gnielinskiNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 3 000 to 5 000 000. |
  | `pr` | `number` | none | Prandtl number | Must be finite and greater than 0. Good range: 0.5 to 2 000. |
  | `fd` | `number` | none | Darcy friction factor of the tube (not the Fanning factor) | Must be finite and greater than 0. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `re`, `pr` or `fd` is not finite or is not greater than 0, when `re` is 1 000 or less, or when the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.gnielinskiNusselt(1e5, 0.7, 0.02);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  200.146 null
  ```

- **Method:** Uses the Gnielinski formula, which is built from the friction factor, the Reynolds number minus 1 000, and the Prandtl number.

### `petukhovFrictionFactor`

- **In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

- **Call:** `htconv.f64.petukhovFrictionFactor(re)`. For single precision, call `htconv.f32.petukhovFrictionFactor` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 3 000 to 5 000 000. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Darcy friction factor (dimensionless). It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `re` is not finite or is not greater than 0, or when 0.790 times the natural logarithm of `re`, minus 1.64, is not greater than zero. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.petukhovFrictionFactor(1e5);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  0.0179920 null
  ```

- **Method:** Uses the Petukhov formula, one over the square of (0.790 times the natural logarithm of `re`, minus 1.64).

### `siederTateTurbulentNusselt`

- **In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

- **Call:** `htconv.f64.siederTateTurbulentNusselt(re, pr, viscosityRatio)`. For single precision, call `htconv.f32.siederTateTurbulentNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 10 000 or more. |
  | `pr` | `number` | none | Prandtl number of the bulk fluid | Must be finite and greater than 0. Good range: 0.7 to 16 700. |
  | `viscosityRatio` | `number` | none | viscosity of the bulk fluid divided by the viscosity at the wall | Must be finite and greater than 0. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `re`, `pr` or `viscosityRatio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.siederTateTurbulentNusselt(1e5, 0.7, 1.1);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  242.954 null
  ```

- **Method:** Multiplies 0.027, the Reynolds number to the power 0.8, the Prandtl number to the power one third and the viscosity ratio to the power 0.14.

### `colburnNusselt`

- **In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

- **Call:** `htconv.f64.colburnNusselt(re, pr)`. For single precision, call `htconv.f32.colburnNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 10 000 or more. |
  | `pr` | `number` | none | Prandtl number | Must be finite and greater than 0. Good range: 0.7 to 160. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.colburnNusselt(1e5, 0.7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  204.218 null
  ```

- **Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power one third.

### `petukhovNusselt`

- **In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

- **Call:** `htconv.f64.petukhovNusselt(re, pr, fd)`. For single precision, call `htconv.f32.petukhovNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 10 000 to 5 000 000. |
  | `pr` | `number` | none | Prandtl number | Must be finite and greater than 0. Good range: 0.5 to 2 000. |
  | `fd` | `number` | none | Darcy friction factor (not the Fanning factor) | Must be finite and greater than 0. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `re`, `pr` or `fd` is not finite or is not greater than 0, or the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.petukhovNusselt(1e5, 0.7, 0.02);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  187.042 null
  ```

- **Method:** Uses the Petukhov formula, which is built from the friction factor, the Reynolds number and the Prandtl number.

### `hausenNusselt`

- **In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

- **Call:** `htconv.f64.hausenNusselt(re, pr, dOverL)`. For single precision, call `htconv.f32.hausenNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 2 300 or less. |
  | `pr` | `number` | none | Prandtl number | Must be finite and greater than 0. |
  | `dOverL` | `number` | none | inner diameter divided by tube length (both in the same unit) | Must be finite and 0 or more. With 0 you get the long-tube value 3.66. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the mean Nusselt number over the tube length. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `re` or `pr` is not finite or is not greater than 0, or when `dOverL` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.hausenNusselt(1e5, 0.7, 0.05);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  26.5348 re
  ```

- **Method:** Adds an entry-length term to the long-tube value 3.66, as in the Hausen formula.

### `siederTateLaminarNusselt`

- **In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

- **Call:** `htconv.f64.siederTateLaminarNusselt(re, pr, dOverL, viscosityRatio)`. For single precision, call `htconv.f32.siederTateLaminarNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number, based on the inner diameter | Must be finite and greater than 0. Good range: 2 300 or less. |
  | `pr` | `number` | none | Prandtl number | Must be finite and greater than 0. Good range: 0.48 to 16 700. |
  | `dOverL` | `number` | none | inner diameter divided by tube length | Must be finite and 0 or more. |
  | `viscosityRatio` | `number` | none | bulk viscosity divided by wall viscosity | Must be finite and greater than 0. Good range: 0.0044 to 9.75. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `re`, `pr` or `viscosityRatio` is not finite or is not greater than 0, or when `dOverL` is not finite or is less than 0, or when `dOverL` is 0 (the formula gives no positive value). It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.siederTateLaminarNusselt(1e5, 0.7, 0.05, 1.1);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  28.6196 re
  ```

- **Method:** Multiplies 1.86, the cube root of the product of Reynolds number, Prandtl number and `dOverL`, and the viscosity ratio to the power 0.14.

### `flatPlateLaminarLocalNusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

- **Call:** `htconv.f64.flatPlateLaminarLocalNusselt(re, pr)`. For single precision, call `htconv.f32.flatPlateLaminarLocalNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number at the spot, based on the distance from the front edge of the plate | Must be finite and greater than 0. Good range: 500 000 or less. |
  | `pr` | `number` | none | Prandtl number at the film temperature | Must be finite and greater than 0. Good range: 0.6 or more. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the local Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.flatPlateLaminarLocalNusselt(1e5, 0.7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  93.2189 null
  ```

- **Method:** Multiplies 0.332, the square root of the Reynolds number and the cube root of the Prandtl number.

### `flatPlateLaminarAverageNusselt`

- **In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

- **Call:** `htconv.f64.flatPlateLaminarAverageNusselt(re, pr)`. For single precision, call `htconv.f32.flatPlateLaminarAverageNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number based on the plate length | Must be finite and greater than 0. Good range: 500 000 or less. |
  | `pr` | `number` | none | Prandtl number at the film temperature | Must be finite and greater than 0. Good range: 0.6 or more. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the mean Nusselt number of the plate. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.flatPlateLaminarAverageNusselt(1e5, 0.7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  186.438 null
  ```

- **Method:** Multiplies 0.664, the square root of the Reynolds number and the cube root of the Prandtl number.

### `flatPlateTurbulentLocalNusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

- **Call:** `htconv.f64.flatPlateTurbulentLocalNusselt(re, pr)`. For single precision, call `htconv.f32.flatPlateTurbulentLocalNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number at the spot, based on the distance from the front edge | Must be finite and greater than 0. Good range: 500 000 to 100 000 000. |
  | `pr` | `number` | none | Prandtl number at the film temperature | Must be finite and greater than 0. Good range: 0.6 to 60. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the local Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.flatPlateTurbulentLocalNusselt(1e5, 0.7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  262.820 re
  ```

- **Method:** Multiplies 0.0296, the Reynolds number to the power 0.8 and the cube root of the Prandtl number.

### `flatPlateMixedAverageNusselt`

- **In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

- **Call:** `htconv.f64.flatPlateMixedAverageNusselt(re, pr, reC)`. For single precision, call `htconv.f32.flatPlateMixedAverageNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number based on the plate length | Must be finite and greater than 0. Good range: from `reC` up to 100 000 000. |
  | `pr` | `number` | none | Prandtl number at the film temperature | Must be finite and greater than 0. Good range: 0.6 to 60. |
  | `reC` | `number` | none | Reynolds number where the flow turns rough | Must be finite and greater than 0. Often 500 000. Good range: 100 000 to 3 000 000. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the mean Nusselt number of the plate. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `re`, `pr` or `reC` is not finite or is not greater than 0, or when the computed mean Nusselt number is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.flatPlateMixedAverageNusselt(1e6, 0.7, 5e5);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  1299.20 null
  ```

- **Method:** Joins the smooth part and the rough part of the plate with one formula for the mean.

### `churchillOzoeFlatPlateLocalNusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

- **Call:** `htconv.f64.churchillOzoeFlatPlateLocalNusselt(re, pr)`. For single precision, call `htconv.f32.churchillOzoeFlatPlateLocalNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number at the spot, based on the distance from the front edge | Must be finite and greater than 0. Good range: 500 000 or less. |
  | `pr` | `number` | none | Prandtl number at the film temperature | Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.churchillOzoeFlatPlateLocalNusselt(1e5, 0.7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  91.5430 null
  ```

- **Method:** Uses the Churchill and Ozoe formula, which fits all Prandtl numbers with one curve.

### `churchillBernsteinCylinderNusselt`

- **In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

- **Call:** `htconv.f64.churchillBernsteinCylinderNusselt(re, pr)`. For single precision, call `htconv.f32.churchillBernsteinCylinderNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number, based on the cylinder diameter | Must be finite and greater than 0. |
  | `pr` | `number` | none | Prandtl number | Must be finite and greater than 0. Good range: `re` times `pr` must be 0.2 or more. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.churchillBernsteinCylinderNusselt(1e5, 0.7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  214.126 null
  ```

- **Method:** Uses the Churchill and Bernstein formula, which fits all flow speeds with one curve.

### `zukauskasCylinderNusselt`

- **In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

- **Call:** `htconv.f64.zukauskasCylinderNusselt(re, pr, prWall)`. For single precision, call `htconv.f32.zukauskasCylinderNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number, based on the cylinder diameter | Must be finite and greater than 0. Good range: 1 to 1 000 000. |
  | `pr` | `number` | none | Prandtl number of the stream | Must be finite and greater than 0. Good range: 0.7 to 500. |
  | `prWall` | `number` | none | Prandtl number at the wall temperature | Must be finite and greater than 0. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the mean Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `re`, `pr` or `prWall` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.zukauskasCylinderNusselt(1e5, 0.7, 0.72);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  226.256 null
  ```

- **Method:** Multiplies a constant, a power of the Reynolds number and a power of the Prandtl number, taken from a table for the flow range, and a factor for `pr` over `prWall`.

### `whitakerSphereNusselt`

- **In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

- **Call:** `htconv.f64.whitakerSphereNusselt(re, pr, viscosityRatio)`. For single precision, call `htconv.f32.whitakerSphereNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number, based on the sphere diameter | Must be finite and greater than 0. Good range: 3.5 to 76 000. |
  | `pr` | `number` | none | Prandtl number | Must be finite and greater than 0. Good range: 0.71 to 380. |
  | `viscosityRatio` | `number` | none | viscosity of the stream divided by viscosity at the wall | Must be finite and greater than 0. Good range: 1 to 3.2. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the mean Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `re`, `pr` or `viscosityRatio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.whitakerSphereNusselt(1e5, 0.7, 1.1);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  229.099 re
  ```

- **Method:** Uses the Whitaker formula: 2 plus a sum of two powers of the Reynolds number, times a power of the Prandtl number and a power of the viscosity ratio.

### `churchillChuVerticalPlateNusselt`

- **In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

- **Call:** `htconv.f64.churchillChuVerticalPlateNusselt(ra, pr)`. For single precision, call `htconv.f32.churchillChuVerticalPlateNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `number` | none | Rayleigh number, based on the plate height and the film temperature | Must be finite and 0 or more. Good range: 1 000 000 000 000 (10^12) or less. |
  | `pr` | `number` | none | Prandtl number | Must be finite and greater than 0. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the mean Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.churchillChuVerticalPlateNusselt(1e7, 0.7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  31.1562 null
  ```

- **Method:** Uses the Churchill and Chu formula, one curve for the whole range of Rayleigh numbers.

### `churchillChuVerticalPlateLaminarNusselt`

- **In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

- **Call:** `htconv.f64.churchillChuVerticalPlateLaminarNusselt(ra, pr)`. For single precision, call `htconv.f32.churchillChuVerticalPlateLaminarNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `number` | none | Rayleigh number, based on the plate height and the film temperature | Must be finite and 0 or more. Good range: 1 000 000 000 (10^9) or less. |
  | `pr` | `number` | none | Prandtl number | Must be finite and greater than 0. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the mean Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.churchillChuVerticalPlateLaminarNusselt(1e7, 0.7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  29.5521 null
  ```

- **Method:** Uses the laminar form of the Churchill and Chu formula.

### `churchillChuHorizontalCylinderNusselt`

- **In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

- **Call:** `htconv.f64.churchillChuHorizontalCylinderNusselt(ra, pr)`. For single precision, call `htconv.f32.churchillChuHorizontalCylinderNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `number` | none | Rayleigh number, based on the cylinder diameter and the film temperature | Must be finite and 0 or more. Good range: 10^12 or less. |
  | `pr` | `number` | none | Prandtl number | Must be finite and greater than 0. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the mean Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.churchillChuHorizontalCylinderNusselt(1e7, 0.7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  28.2014 null
  ```

- **Method:** Uses the Churchill and Chu formula for a horizontal cylinder.

### `churchillSphereNaturalNusselt`

- **In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

- **Call:** `htconv.f64.churchillSphereNaturalNusselt(ra, pr)`. For single precision, call `htconv.f32.churchillSphereNaturalNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `number` | none | Rayleigh number, based on the sphere diameter and the film temperature | Must be finite and 0 or more. Good range: 10^11 or less. |
  | `pr` | `number` | none | Prandtl number | Must be finite and greater than 0. Good range: 0.7 or more. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the mean Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.churchillSphereNaturalNusselt(1e7, 0.7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  27.5178 null
  ```

- **Method:** Uses the Churchill formula for a sphere: 2 plus a term in the Rayleigh number and the Prandtl number.

### `horizontalPlateUpperHotNusselt`

- **In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

- **Call:** `htconv.f64.horizontalPlateUpperHotNusselt(ra)`. For single precision, call `htconv.f32.horizontalPlateUpperHotNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `number` | none | Rayleigh number, based on the plate area divided by the plate perimeter | Must be finite and 0 or more. Good range: 10 000 to 10^11. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the mean Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.horizontalPlateUpperHotNusselt(1e7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  30.3664 null
  ```

- **Method:** Uses power laws of the Rayleigh number, one for the smooth range and one for the rough range.

### `horizontalPlateLowerHotNusselt`

- **In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

- **Call:** `htconv.f64.horizontalPlateLowerHotNusselt(ra)`. For single precision, call `htconv.f32.horizontalPlateLowerHotNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `number` | none | Rayleigh number, based on the plate area divided by the plate perimeter | Must be finite and 0 or more. Good range: 100 000 to 10^10. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the mean Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.horizontalPlateLowerHotNusselt(1e7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  15.1832 null
  ```

- **Method:** Multiplies 0.27 and the fourth root of the Rayleigh number.

### `hollandsHorizontalEnclosureNusselt`

- **In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

- **Call:** `htconv.f64.hollandsHorizontalEnclosureNusselt(ra)`. For single precision, call `htconv.f32.hollandsHorizontalEnclosureNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `number` | none | Rayleigh number, based on the gap between the plates | Must be finite and 0 or more. Good range: 100 000 or less. Below about 1 708 the result is 1 (heat moves only by conduction). |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.hollandsHorizontalEnclosureNusselt(1e7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  13.4102 ra
  ```

- **Method:** Uses the Hollands formula, a sum of terms in the Rayleigh number.

### `globeDropkinHorizontalEnclosureNusselt`

- **In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

- **Call:** `htconv.f64.globeDropkinHorizontalEnclosureNusselt(ra, pr)`. For single precision, call `htconv.f32.globeDropkinHorizontalEnclosureNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `number` | none | Rayleigh number, based on the gap between the plates | Must be finite and 0 or more. Good range: 300 000 to 7 000 000 000. |
  | `pr` | `number` | none | Prandtl number | Must be finite and greater than 0. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0, or when `ra` is 0. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.globeDropkinHorizontalEnclosureNusselt(1e7, 0.7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  14.4784 null
  ```

- **Method:** Multiplies 0.069, the cube root of the Rayleigh number and the Prandtl number to the power 0.074.

### `cattonVerticalEnclosureNusselt`

- **In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

- **Call:** `htconv.f64.cattonVerticalEnclosureNusselt(ra, pr, hOverL)`. For single precision, call `htconv.f32.cattonVerticalEnclosureNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `number` | none | Rayleigh number, based on the gap between the plates | Must be finite and 0 or more. Good range: `ra` at most 10^10 and `ra * pr / (0.2 + pr)` at least 1 000. |
  | `pr` | `number` | none | Prandtl number | Must be finite and greater than 0. Good range: 0.001 to 100 000. |
  | `hOverL` | `number` | none | height of the layer divided by the gap | Must be finite and greater than 0. Good range: 1 to 10. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `ra` is not finite or is less than 0, when `pr` or `hOverL` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.cattonVerticalEnclosureNusselt(1e7, 0.7, 10);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  10.5163 null
  ```

- **Method:** Uses the Catton formula, which joins a low-flow and a high-flow form.

### `macgregorEmeryVerticalEnclosureNusselt`

- **In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

- **Call:** `htconv.f64.macgregorEmeryVerticalEnclosureNusselt(ra, pr, hOverL)`. For single precision, call `htconv.f32.macgregorEmeryVerticalEnclosureNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `number` | none | Rayleigh number, based on the gap between the plates | Must be finite and 0 or more. Good range: 10 000 to 10 000 000. |
  | `pr` | `number` | none | Prandtl number | Must be finite and greater than 0. Good range: 1 to 20 000. |
  | `hOverL` | `number` | none | height of the layer divided by the gap | Must be finite and greater than 0. Good range: 10 to 40. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `ra` is not finite or is less than 0, when `pr` or `hOverL` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.macgregorEmeryVerticalEnclosureNusselt(1e7, 0.7, 10);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  11.7867 pr
  ```

- **Method:** Multiplies a constant, a power of the Rayleigh number, a power of the Prandtl number and a power of the height over gap.

### `concentricCylindersConductivityRatio`

- **In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

- **Call:** `htconv.f64.concentricCylindersConductivityRatio(ra, pr, diameterRatio)`. For single precision, call `htconv.f32.concentricCylindersConductivityRatio` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `number` | none | Rayleigh number, based on the gap width | Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_c`, not this input directly; see below. |
  | `pr` | `number` | none | Prandtl number | Must be finite and greater than 0. |
  | `diameterRatio` | `number` | none | outer diameter divided by inner diameter | Must be finite and greater than 1. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameterRatio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.concentricCylindersConductivityRatio(1e7, 0.7, 2);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  10.9914 null
  ```

- **Method:** Uses the Raithby-Hollands cylinder formula with an effective Rayleigh number.

With `r = diameter_ratio`, `x = (r - 1) / 2`, and `s = 1 + r^(-3/5)`,
`Ra_c = ln(r)^4 * ra / (x^3 * s^5)`.
The validity range is 100 to 10^7 for `Ra_c`; the flag names `ra`.

### `concentricSpheresConductivityRatio`

- **In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

- **Call:** `htconv.f64.concentricSpheresConductivityRatio(ra, pr, diameterRatio)`. For single precision, call `htconv.f32.concentricSpheresConductivityRatio` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `number` | none | Rayleigh number, based on the gap width | Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_s`, not this input directly; see below. |
  | `pr` | `number` | none | Prandtl number | Must be finite and greater than 0. |
  | `diameterRatio` | `number` | none | outer diameter divided by inner diameter | Must be finite and greater than 1. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameterRatio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.concentricSpheresConductivityRatio(1e7, 0.7, 2);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  9.58166 ra
  ```

- **Method:** Uses the Raithby-Hollands sphere formula with an effective Rayleigh number.

With `r = diameter_ratio`, `x = (r - 1) / 2`, and `s = 1 + r^(-7/5)`,
`Ra_s = x * ra / (r^4 * s^5)`.
The validity range is 100 to 10^4 for `Ra_s`; the flag names `ra`.

### `zukauskasTubeBankNusselt`

- **In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

- **Call:** `htconv.f64.zukauskasTubeBankNusselt(layout, re, pr, prWall, stOverSl)`. For single precision, call `htconv.f32.zukauskasTubeBankNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layout` | `number` (use `TUBE_LAYOUT`) | none | `TUBE_LAYOUT.ALIGNED` (tubes in straight lines) or `TUBE_LAYOUT.STAGGERED` (tubes in a zigzag) | One of the two constants |
  | `re` | `number` | none | Reynolds number, based on the tube diameter and the largest velocity in the bank | Must be finite and greater than 0. Good range: 10 to 2 000 000. |
  | `pr` | `number` | none | Prandtl number of the bulk fluid | Must be finite and greater than 0. Good range: 0.7 to 500. |
  | `prWall` | `number` | none | Prandtl number at the wall | Must be finite and greater than 0. |
  | `stOverSl` | `number` | none | the pitch across the flow divided by the pitch along the flow | Must be finite and greater than 0. For aligned tubes, 0.7 or more. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the mean Nusselt number for a bank of 20 rows or more. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `re`, `pr`, `prWall` or `stOverSl` is not finite or is not greater than 0, or when the result is not a finite positive number. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.zukauskasTubeBankNusselt(TUBE_LAYOUT.STAGGERED, 1e5, 0.7, 0.72, 1);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  305.664 null
  ```

- **Method:** Multiplies a constant and a power of the Reynolds number, taken from a table for the layout, by a power of the Prandtl number and a factor for `pr` over `prWall`.

### `zukauskasRowCorrection`

- **In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

- **Call:** `htconv.f64.zukauskasRowCorrection(layout, rows)`. For single precision, call `htconv.f32.zukauskasRowCorrection` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layout` | `number` (use `TUBE_LAYOUT`) | none | `TUBE_LAYOUT.ALIGNED` or `TUBE_LAYOUT.STAGGERED` | One of the two constants |
  | `rows` | `number` (whole number) | none | the number of tube rows along the flow | A whole number from 1 to 4 294 967 295 (the `u32` limit); no unit. With 20 or more, the factor is 1. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the factor (dimensionless, 1 or less). It has no range flag. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `rows` is 0. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.zukauskasRowCorrection(TUBE_LAYOUT.STAGGERED, 10);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  0.970000 null
  ```

- **Method:** Reads the factor from a table of row counts and interpolates in a straight line between the table points.

### `tubeBankMaxVelocityRatio`

- **In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

- **Call:** `htconv.f64.tubeBankMaxVelocityRatio(layout, stOverD, slOverD)`. For single precision, call `htconv.f32.tubeBankMaxVelocityRatio` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layout` | `number` (use `TUBE_LAYOUT`) | none | `TUBE_LAYOUT.ALIGNED` or `TUBE_LAYOUT.STAGGERED` | One of the two constants |
  | `stOverD` | `number` | none | the pitch across the flow divided by the tube diameter | Must be finite and greater than 1. |
  | `slOverD` | `number` | none | the pitch along the flow divided by the tube diameter | Must be finite and greater than 0. For a staggered bank, the diagonal pitch must also be greater than 1 tube diameter. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the ratio of the largest speed to the approach speed (dimensionless). It has no range flag. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `stOverD` is not finite or is 1 or less, when `slOverD` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. It also fails if the computed result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.tubeBankMaxVelocityRatio(TUBE_LAYOUT.STAGGERED, 1.5, 1.5);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  3.00000 null
  ```

- **Method:** Divides the pitch across the flow by the free gap, and for a staggered bank uses the smaller diagonal gap if it is the narrowest one.

### `fandCylinderNusselt`

- **In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

- **Call:** `htconv.f64.fandCylinderNusselt(re, pr)`. For single precision, call `htconv.f32.fandCylinderNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number on the cylinder diameter; finite and greater than zero | Validity range: 0.1 to 100 000. |
  | `pr` | `number` | none | Prandtl number; finite and greater than zero | none stated |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number (no unit). It is the mean around the cylinder. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.fandCylinderNusselt(1e5, 0.7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  203.980 null
  ```

- **Method:** Uses the Fand cylinder formula.

### `perkinsLeppertCylinderNusselt`

- **In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

- **Call:** `htconv.f64.perkinsLeppertCylinderNusselt(re, pr, viscosityRatio)`. For single precision, call `htconv.f32.perkinsLeppertCylinderNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number on the cylinder diameter; finite and greater than zero | Validity range: 2 000 to 120 000. |
  | `pr` | `number` | none | Prandtl number; finite and greater than zero | Validity range: 1 to 7. |
  | `viscosityRatio` | `number` | none | viscosity in the main flow divided by viscosity at the wall; finite and greater than zero | none stated |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number (no unit). It is the mean around the cylinder. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.perkinsLeppertCylinderNusselt(1e5, 0.7, 1.1);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  305.711 pr
  ```

- **Method:** Uses the Perkins-Leppert formula with the free-stream to wall viscosity ratio.

### `sanitjaiGoldsteinCylinderNusselt`

- **In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

- **Call:** `htconv.f64.sanitjaiGoldsteinCylinderNusselt(re, pr)`. For single precision, call `htconv.f32.sanitjaiGoldsteinCylinderNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number on the cylinder diameter; finite and greater than zero | Validity range: 2 000 to 90 000. |
  | `pr` | `number` | none | Prandtl number; finite and greater than zero | Validity range: 0.7 to 176. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number (no unit). It is the mean around the cylinder. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.sanitjaiGoldsteinCylinderNusselt(1e5, 0.7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  265.394 re
  ```

- **Method:** Uses the Sanitjai-Goldstein formula with a stable exponential term.

### `flatPlateLaminarHeatFluxLocalNusselt`

- **In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

- **Call:** `htconv.f64.flatPlateLaminarHeatFluxLocalNusselt(re, pr)`. For single precision, call `htconv.f32.flatPlateLaminarHeatFluxLocalNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number on the distance from the front edge to the spot; finite and greater than zero | none stated |
  | `pr` | `number` | none | Prandtl number at the film temperature; finite and greater than zero | none stated |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number (no unit). It describes the spot, not the mean over the plate. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.flatPlateLaminarHeatFluxLocalNusselt(1e5, 0.7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  127.193 null
  ```

- **Method:** Multiplies 0.453 by the square root of Re and the cube root of Pr.

### `flatPlateTurbulentHeatFluxLocalNusselt`

- **In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

- **Call:** `htconv.f64.flatPlateTurbulentHeatFluxLocalNusselt(re, pr)`. For single precision, call `htconv.f32.flatPlateTurbulentHeatFluxLocalNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number on the distance from the front edge to the spot; finite and greater than zero | none stated |
  | `pr` | `number` | none | Prandtl number at the film temperature; finite and greater than zero | none stated |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number (no unit). It describes the spot, not the mean over the plate. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.flatPlateTurbulentHeatFluxLocalNusselt(1e5, 0.7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  273.474 re
  ```

- **Method:** Multiplies 0.0308 by Re to the power 0.8 and the cube root of Pr.

### `churchillOzoeHeatFluxLocalNusselt`

- **In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

- **Call:** `htconv.f64.churchillOzoeHeatFluxLocalNusselt(re, pr)`. For single precision, call `htconv.f32.churchillOzoeHeatFluxLocalNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number on the distance from the front edge to the spot; finite and greater than zero | none stated |
  | `pr` | `number` | none | Prandtl number at the film temperature; finite and greater than zero | none stated |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number (no unit). It describes the spot, not the mean over the plate. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.churchillOzoeHeatFluxLocalNusselt(1e5, 0.7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  127.413 null
  ```

- **Method:** Uses the Churchill-Ozoe formula for a fixed heat flux.

### `unheatedStartLaminarFactor`

- **In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

- **Call:** `htconv.f64.unheatedStartLaminarFactor(xiOverX)`. For single precision, call `htconv.f32.unheatedStartLaminarFactor` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xiOverX` | `number` | none | unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1 | Both lengths use the same unit. |

- **Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `xiOverX` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.unheatedStartLaminarFactor(0.5);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  1.35116 null
  ```

- **Method:** Uses the laminar unheated-start power correction.

### `unheatedStartTurbulentFactor`

- **In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

- **Call:** `htconv.f64.unheatedStartTurbulentFactor(xiOverX)`. For single precision, call `htconv.f32.unheatedStartTurbulentFactor` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xiOverX` | `number` | none | unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1 | Both lengths use the same unit. |

- **Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `xiOverX` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.unheatedStartTurbulentFactor(0.5);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  1.08903 null
  ```

- **Method:** Uses the turbulent unheated-start power correction.

### `sebanShimazakiNusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `htconv.f64.sebanShimazakiNusselt(pe)`. For single precision, call `htconv.f32.sebanShimazakiNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pe` | `number` | none | Péclet number on the inner diameter; finite and at least zero | Validity range: 100 to 10 000. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number (no unit). It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.sebanShimazakiNusselt(100);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  5.99527 null
  ```

- **Method:** Uses the Seban-Shimazaki formula, 5 plus 0.025 times Pe to the power 0.8.

### `skupinskiNusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `htconv.f64.skupinskiNusselt(pe)`. For single precision, call `htconv.f32.skupinskiNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pe` | `number` | none | Péclet number on the inner diameter; finite and at least zero | Validity range: 100 to 10 000. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number (no unit). It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.skupinskiNusselt(100);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  5.65401 null
  ```

- **Method:** Uses the Skupinski formula, 4.82 plus 0.0185 times Pe to the power 0.827.

### `lyonNusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `htconv.f64.lyonNusselt(pe)`. For single precision, call `htconv.f32.lyonNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pe` | `number` | none | Péclet number on the inner diameter; finite and at least zero | Validity range: 100 to 10 000. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number (no unit). It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.lyonNusselt(100);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  7.99527 null
  ```

- **Method:** Uses the Lyon formula, 7 plus 0.025 times Pe to the power 0.8.

### `vdiLaminarMeanNusseltT`

- **In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

- **Call:** `htconv.f64.vdiLaminarMeanNusseltT(re, pr, dOverL)`. For single precision, call `htconv.f32.vdiLaminarMeanNusseltT` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number on the inner diameter; finite and greater than zero | Validity limit: at most 2 300. |
  | `pr` | `number` | none | Prandtl number; finite and greater than zero | Validity range: 0.1 to 1 000. |
  | `dOverL` | `number` | none | inner diameter divided by tube length; finite and at least zero | none stated |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: An input is not finite, `re` or `pr` is not greater than zero, or `dOverL` is negative. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.vdiLaminarMeanNusseltT(1e5, 0.7, 0.05);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  44.1186 re
  ```

- **Method:** Uses the VDI entry formula for a wall at a fixed temperature.

### `shahEntryMeanNusseltT`

- **In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

- **Call:** `htconv.f64.shahEntryMeanNusseltT(re, pr, dOverL)`. For single precision, call `htconv.f32.shahEntryMeanNusseltT` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number on the inner diameter; finite and greater than zero | Validity limit: at most 2 300. |
  | `pr` | `number` | none | Prandtl number; finite and greater than zero | none stated |
  | `dOverL` | `number` | none | inner diameter divided by tube length; finite and at least zero | none stated |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: An input is not finite, `re` or `pr` is not greater than zero, or `dOverL` is negative. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.shahEntryMeanNusseltT(1e5, 0.7, 0.05);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  23.8205 re
  ```

- **Method:** Uses the three Shah entry formulas, selected by the inverse of the Graetz number.

### `shahLondonRectangularNusseltT`

- **In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

- **Call:** `htconv.f64.shahLondonRectangularNusseltT(aspect)`. For single precision, call `htconv.f32.shahLondonRectangularNusseltT` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aspect` | `number` | none | shorter side divided by longer side; finite and from 0 to 1, inclusive | Zero is the limit for two very wide plates. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.shahLondonRectangularNusseltT(0.5);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  3.38874 null
  ```

- **Method:** Uses the Shah-London polynomial for this wall condition.

### `shahLondonRectangularNusseltH1`

- **In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

- **Call:** `htconv.f64.shahLondonRectangularNusseltH1(aspect)`. For single precision, call `htconv.f32.shahLondonRectangularNusseltH1` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aspect` | `number` | none | shorter side divided by longer side; finite and from 0 to 1, inclusive | Zero is the limit for two very wide plates. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.shahLondonRectangularNusseltH1(0.5);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  4.12581 null
  ```

- **Method:** Uses the Shah-London polynomial for this wall condition.

### `rectangularHydraulicDiameter`

- **In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

- **Call:** `htconv.f64.rectangularHydraulicDiameter(width, height)`. For single precision, call `htconv.f32.rectangularHydraulicDiameter` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | `number` | any one length unit, the same for both | duct width; finite and greater than zero | none stated |
  | `height` | `number` | any one length unit, the same for both | duct height; finite and greater than zero | none stated |

- **Result:** The hydraulic diameter in the same unit as the inputs, without an Estimate wrapper. The unit is the length unit of the inputs. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.rectangularHydraulicDiameter(0.2, 0.1);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  0.133333 null
  ```

- **Method:** Divides twice the width times the height by their sum.

### `haalandFrictionFactor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `htconv.f64.haalandFrictionFactor(re, relRoughness)`. For single precision, call `htconv.f32.haalandFrictionFactor` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number on the inner diameter; finite and greater than zero | Validity range: 4 000 to 10^8. |
  | `relRoughness` | `number` | none | wall roughness height divided by inner diameter; finite and at least zero | Validity range: 0 to 0.05. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Darcy friction factor (no unit). It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: An input is not finite, `re` is not greater than zero, or `relRoughness` is negative. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.haalandFrictionFactor(1e5, 1e-3);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  0.0219662 null
  ```

- **Method:** Uses the explicit Haaland formula.

### `swameeJainFrictionFactor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `htconv.f64.swameeJainFrictionFactor(re, relRoughness)`. For single precision, call `htconv.f32.swameeJainFrictionFactor` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number on the inner diameter; finite and greater than zero | Validity range: 5 000 to 10^8. |
  | `relRoughness` | `number` | none | wall roughness height divided by inner diameter; finite and at least zero | Validity range: 0.000001 to 0.05. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Darcy friction factor (no unit). It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: An input is not finite, `re` is not greater than zero, or `relRoughness` is negative. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.swameeJainFrictionFactor(1e5, 1e-3);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  0.0223424 null
  ```

- **Method:** Uses the explicit Swamee-Jain formula.

### `colebrookFrictionFactor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `htconv.f64.colebrookFrictionFactor(re, relRoughness)`. For single precision, call `htconv.f32.colebrookFrictionFactor` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `number` | none | Reynolds number on the inner diameter; finite and greater than zero | Validity range: 4 000 to 10^8. |
  | `relRoughness` | `number` | none | wall roughness height divided by inner diameter; finite and at least zero | Validity range: 0 to 0.05. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Darcy friction factor (no unit). It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: An input is not finite, `re` is not greater than zero, or `relRoughness` is negative. It also fails if the solver does not converge within 50 steps. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.colebrookFrictionFactor(1e5, 1e-3);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  0.0221745 null
  ```

- **Method:** Solves the Colebrook equation by Newton steps, starting from the Haaland estimate.

### `mixedConvectionNusselt`

- **In plain words:** Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.

- **Call:** `htconv.f64.mixedConvectionNusselt(nuForced, nuNatural, exponent, assisting)`. For single precision, call `htconv.f32.mixedConvectionNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nuForced` | `number` | none | Nusselt number from forced flow; finite and at least zero | none stated |
  | `nuNatural` | `number` | none | Nusselt number from natural flow; finite and at least zero | Use the same surface and length scale for both numbers. |
  | `exponent` | `number` | none | combination power; finite and greater than zero | Validity range: 3 to 4. |
  | `assisting` | `number` | none | true if natural flow helps forced flow, false if it opposes it; no unit | none stated |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number (no unit). If `nuForced` is zero, it returns the natural value for either direction. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: A number is not finite, either Nusselt number is negative, or the exponent is not greater than zero. With positive forced flow and opposing flow, it fails when the natural term is at least the forced term. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.mixedConvectionNusselt(50, 20, 3, 1);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  51.0447 null
  ```

- **Method:** Combines the Nusselt numbers with a power sum for assisting flow or a power difference for opposing flow.

### `richardsonNumber`

- **In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

- **Call:** `htconv.f64.richardsonNumber(gr, re)`. For single precision, call `htconv.f32.richardsonNumber` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gr` | `number` | none | Grashof number; finite and at least zero | none stated |
  | `re` | `number` | none | Reynolds number; finite and greater than zero | Use the same length scale and fluid properties for both. |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Richardson number (no unit). The validity range for the result is 0.1 to 10. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: An input is not finite, `gr` is negative, or `re` is not greater than zero. A zero `gr` gives NoValue. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.richardsonNumber(1e8, 1e5);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  0.0100000 other
  ```

- **Method:** Divides the Grashof number by the square of the Reynolds number.

### `popielChurchillVerticalCylinderNusselt`

- **In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

- **Call:** `htconv.f64.popielChurchillVerticalCylinderNusselt(ra, pr, lOverD)`. For single precision, call `htconv.f32.popielChurchillVerticalCylinderNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `number` | none | Rayleigh number on the cylinder height; finite and greater than zero | Validity limit: at most 10^12. |
  | `pr` | `number` | none | Prandtl number at the film temperature; finite and greater than zero | Validity range: 0.01 to 100. |
  | `lOverD` | `number` | none | cylinder height divided by diameter; finite and greater than zero | none stated |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number (no unit). It uses cylinder height as its length. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.popielChurchillVerticalCylinderNusselt(1e7, 0.7, 1);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  32.2033 null
  ```

- **Method:** Multiplies the Churchill-Chu vertical plate value by the Popiel-Churchill curvature correction.

### `kuehnGoldsteinHorizontalCylinderNusselt`

- **In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

- **Call:** `htconv.f64.kuehnGoldsteinHorizontalCylinderNusselt(ra, pr)`. For single precision, call `htconv.f32.kuehnGoldsteinHorizontalCylinderNusselt` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `number` | none | Rayleigh number on the cylinder diameter; finite and greater than zero | none stated |
  | `pr` | `number` | none | Prandtl number at the film temperature; finite and greater than zero | none stated |

- **Result:** An object `{ value, outOfRange }`. `value` is a `number` with the Nusselt number (no unit). It uses diameter as its length and has no range flag. It has no unit. `outOfRange` is `null`, or the name of the first input outside the validity range, as a `string`.
- **Errors:** The call throws `HtconvError`. It fails when: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. `kindName` is `invalid_input` for a bad input and `no_value` when the result is not usable. To correct it, give the input values that the Inputs table allows.
- **Example:**

  ```js
  const r = htconv.f64.kuehnGoldsteinHorizontalCylinderNusselt(1e7, 0.7);
  console.log(r.value.toPrecision(6), r.outOfRange);
  ```

  Output:

  ```text
  24.0732 null
  ```

- **Method:** Uses the Kuehn-Goldstein formula with a scaled power sum to avoid overflow.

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

### `rohsenowHeatFlux`

**In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

**Call:** `htconv.f64.rohsenowHeatFlux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.81, 0.013, 1.0, 10.0)`

**Inputs:** Seven fluid properties, gravity g, the constant Csf, the exponent n and the excess temperature delta_t, all > 0 and finite. Units: liquid and vapour density kg/m³ (liquid above vapour), viscosity Pa s, conductivity W/(m K), heat capacity J/(kg K), latent heat J/kg, surface tension N/m, g m/s², delta_t K.

**Result:** Heat flux in W/m².

**Errors:** An input that is not finite and above 0 fails with `invalid_input` and names the input. The liquid density must be above the vapour density. An unrepresentable result fails with no value.

**Method:** Rohsenow: the flux is the cube of the excess temperature times a factor from the fluid. The error of the flux can be 100 percent.

**Example:**

```js
const value = htconv.f64.rohsenowHeatFlux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.81, 0.013, 1.0, 10.0);
console.log(value.value.toPrecision(12));
```

```text
142031.200358
```

### `rohsenowExcessTemperature`

**In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

**Call:** `htconv.f64.rohsenowExcessTemperature(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.81, 0.013, 1.0, 500000.0)`

**Inputs:** The same fluid properties, g, Csf and n as for `rohsenowHeatFlux`, and the heat flux in W/m² (> 0).

**Result:** Excess temperature in K.

**Errors:** An input that is not finite and above 0 fails with `invalid_input` and names the input. The liquid density must be above the vapour density. An unrepresentable result fails with no value.

**Method:** The inverse of the Rohsenow form, with a cube root.

**Example:**

```js
const value = htconv.f64.rohsenowExcessTemperature(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.81, 0.013, 1.0, 500000.0);
console.log(value.value.toPrecision(12));
```

```text
15.2123187095
```

### `zuberCriticalHeatFlux`

**In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

**Call:** `htconv.f64.zuberCriticalHeatFlux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.81, 0.1309)`

**Inputs:** The seven fluid properties, g and the constant (0.1309 for a large flat plate), all > 0.

**Result:** Critical heat flux in W/m².

**Errors:** An input that is not finite and above 0 fails with `invalid_input` and names the input. The liquid density must be above the vapour density. An unrepresentable result fails with no value.

**Method:** Zuber: the constant times the latent heat, the root of the vapour density and the fourth root of surface tension, g and the density difference.

**Example:**

```js
const value = htconv.f64.zuberCriticalHeatFlux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.81, 0.1309);
console.log(value.value.toPrecision(12));
```

```text
1028856.27040
```

### `nusseltFilmThickness`

**In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

**Call:** `htconv.f64.nusseltFilmThickness(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.81, 0.5, 10.0)`

**Inputs:** The seven fluid properties, g, the distance x from the top in m and delta_t in K, all > 0.

**Result:** Film thickness in m.

**Errors:** An input that is not finite and above 0 fails with `invalid_input` and names the input. The liquid density must be above the vapour density. An unrepresentable result fails with no value.

**Method:** The weight of the film balances its shear, and the heat crosses the film by conduction. The film grows as the fourth root of x.

**Example:**

```js
const value = htconv.f64.nusseltFilmThickness(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.81, 0.5, 10.0);
console.log(value.value.toPrecision(12));
```

```text
0.000110600813571
```

### `nusseltFilmLocalCoefficient`

**In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

**Call:** `htconv.f64.nusseltFilmLocalCoefficient(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.81, 0.5, 10.0)`

**Inputs:** The seven fluid properties, g, x in m and delta_t in K, all > 0.

**Result:** Coefficient in W/(m² K).

**Errors:** An input that is not finite and above 0 fails with `invalid_input` and names the input. The liquid density must be above the vapour density. An unrepresentable result fails with no value.

**Method:** The liquid conductivity divided by the film thickness.

**Example:**

```js
const value = htconv.f64.nusseltFilmLocalCoefficient(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.81, 0.5, 10.0);
console.log(value.value.toPrecision(12));
```

```text
5650.95300676
```

### `nusseltFilmCondensationPlate`

**In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

**Call:** `htconv.f64.nusseltFilmCondensationPlate(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.81, 0.2, 5.0)`

**Inputs:** The seven fluid properties, g, the plate height length in m and delta_t in K, all > 0. For an inclined plate, give g cos(angle) from the gravity function (not offered here, see below) or compute it.

**Result:** Mean coefficient in W/(m² K). Above a film Reynolds number of 30, the wave flag is set: `outOfRange` is not `null`. The C library names this range input `"other"`.

**Errors:** An input that is not finite and above 0 fails with `invalid_input` and names the input. The liquid density must be above the vapour density. An unrepresentable result fails with no value.

**Method:** The mean is 4/3 of the local value at the bottom. The film is laminar and the vapour is still.

**Example:**

```js
const value = htconv.f64.nusseltFilmCondensationPlate(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.81, 0.2, 5.0);
console.log(value.value.toPrecision(12));
```

```text
11266.8609219
```

### `condensateFlowPerWidth`

**In plain words:** Tells how much liquid runs off one metre of plate width.

**Call:** `htconv.f64.condensateFlowPerWidth(2000.0, 5.0, 0.2, 2257000)`

**Inputs:** The mean coefficient in W/(m² K), delta_t in K, the length in m and the latent heat in J/kg, all > 0.

**Result:** Flow per width in kg/(m s).

**Errors:** An input that is not finite and above 0 fails with `invalid_input` and names the input. The liquid density must be above the vapour density. An unrepresentable result fails with no value.

**Method:** The heat given by the plate divided by the latent heat.

**Example:**

```js
const value = htconv.f64.condensateFlowPerWidth(2000.0, 5.0, 0.2, 2257000);
console.log(value.value.toPrecision(12));
```

```text
0.000886132033673
```

### `filmReynoldsNumber`

**In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

**Call:** `htconv.f64.filmReynoldsNumber(0.02, 0.000244140625)`

**Inputs:** The flow per width in kg/(m s) and the liquid viscosity in Pa s, both > 0.

**Result:** Dimensionless number, 4 flow / viscosity. Above 30 the wave flag is set: `outOfRange` is `"other"`.

**Errors:** An input that is not finite and above 0 fails with `invalid_input` and names the input. The liquid density must be above the vapour density. An unrepresentable result fails with no value.

**Method:** Four times the flow per width divided by the viscosity.

**Example:**

```js
const value = htconv.f64.filmReynoldsNumber(0.02, 0.000244140625);
console.log(value.value.toPrecision(12));
```

```text
327.680000000
```

### `inclinedPlateGravity`

**In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

**Call:** `htconv.f64.inclinedPlateGravity(9.81, 0.5)`

**Inputs:** Gravity g in m/s² (> 0) and the angle in rad from the vertical, from 0 up to but not including pi/2.

**Result:** g cos(angle) in m/s².

**Errors:** An input that is not finite and above 0 fails with `invalid_input` and names the input. The liquid density must be above the vapour density. An unrepresentable result fails with no value.

**Method:** The film flows under the component of gravity along the plate.

**Example:**

```js
const value = htconv.f64.inclinedPlateGravity(9.81, 0.5);
console.log(value.value.toPrecision(12));
```

```text
8.60908493214
```

## Errors

A call that fails throws `HtconvError`, a subclass of `Error`.
It has the fields `status`, `kind`, `kindName`, `position`, `input` and `reason`.
The `kind` codes are in `KIND`. `kindName` is the same name in lower case, for example `invalid_input`.

| `KIND` name | `kind` | Cause | What to correct |
|---|---|---|---|
| `OK` | 0 | No error. | Nothing. |
| `INVALID_INPUT` | 1 | An input is not finite or is outside the limits of the function. | Give a value inside the limits in the Inputs table. `input` names it. |
| `NO_VALUE` | 2 | The result is not a finite number greater than 0. | Check the inputs. |
| `OUT_OF_RANGE` | 3 | A result is outside the validity range and the call asked for an error. | The wrapper does not use this code. |
| `NULL_POINTER` | 4 | An internal pointer is null. | Report it as a bug. |
| `PANIC` | 5 | The module trapped. | Report it as a bug. |
| `UNKNOWN_ERROR` | 6 | A code that the wrapper does not know. | Report it as a bug. |
| `BAD_CALL` | 100 | An unknown function name, or a wrong number of arguments, in `call()`. | Use a name from `functionNames` and the right argument count. |

The message is `kindName (status N)`, then the input and reason text if there is any.
An input outside the validity range of a correlation is not an error.
The result has `outOfRange` set to the name of the first input that is outside its range.

## Number types

- All numbers are JavaScript numbers. Unless a function says otherwise, every input and result has no unit.
- `re`, `pr` and `ra` are the Reynolds, Prandtl and Rayleigh numbers.
- `f64` uses double precision (about 16 decimal digits).
- `f32` rounds each input to single precision (about 7 decimal digits) and gives a single precision value, as a JavaScript number.
- Integer arguments, such as `layout` and `rows`, must be whole numbers.
- A value of `NaN` or infinity is a bad input.
- One module instance is for one thread.
- TypeScript: each result has the type `Estimate`, `{ value: number; outOfRange: string | null }`. The file `htconv.d.ts` has the exact type of each function.

### Single precision, integer and ratio forms

Most functions have two more forms, with the ending `F32` or `Ratio` on the name.

`nameF32` takes numbers. It rounds each one to single precision with `Math.fround`, and the result is a single precision number.
A number above the range of single precision becomes infinity and is a bad input.

```js
const single = htconv.f64.colburnNusseltF32(10000.1, 0.7);
console.log(single.value, Math.fround(single.value) === single.value);
```

Output:

```text
32.36662292480469 true
```

`nameRatio` takes each real input as a `bigint` or as `{ num, den }` with `bigint` parts. The two kinds may be mixed.
The result is a number, rounded one time from the exact value of the inputs.
A `bigint` must be in the range of a 64-bit integer, and a bare `bigint` must be exact in `f64`: `2n ** 53n + 1n` is an error.
A `{ num, den }` ratio is rounded one time, and a denominator of 0 is an error.

```js
const exact = htconv.f64.colburnNusseltRatio(10000n, { num: 7n, den: 10n });
console.log(exact.value.toPrecision(6), exact.value === htconv.f64.colburnNusselt(10000, 0.7).value);
```

Output:

```text
32.3664 true
```

These functions have no `Ratio` form, because their inputs are not all real numbers that one ratio can carry:
`dittusBoelterNusselt`, `zukauskasTubeBankNusselt`, `zukauskasRowCorrection`, `tubeBankMaxVelocityRatio` and `mixedConvectionNusselt` take a fixed choice or a count;
`rohsenowHeatFlux`, `rohsenowExcessTemperature`, `zuberCriticalHeatFlux`, `nusseltFilmThickness`, `nusseltFilmLocalCoefficient` and `nusseltFilmCondensationPlate` take the properties of a saturated fluid as a group of real numbers;
`unheatedStartLaminarFactor`, `unheatedStartTurbulentFactor` and `rectangularHydraulicDiameter` have a C function of another shape.
The functions for lists (`batch`) are not in this package, so they have neither form.

### Measured inputs

Every function also accepts `{ value, stdDev }` records in place of numbers.
A record is a measured value: `value` is the best number and `stdDev` is its standard deviation.
Records and plain numbers may be mixed in one call.
A plain number is an exact input with a standard deviation of zero.
A fixed choice (a heat-flow direction or a tube layout) is always a plain number.

Plain calls do not change.
When every argument is a number, the call, the declarations, the error messages and the result are the same as before.
Only a call with a record returns the longer result `{ value, stdDev, gradient, outOfRange, warnings, unavailable }`.

Plain call and measured call side by side:

```js
const plain = htconv.f64.whitakerSphereNusselt(5000, 0.9, 1.5);
const r = htconv.f64.whitakerSphereNusselt({ value: 5000, stdDev: 50 }, 0.9, 1.5);
console.log(plain.value.toPrecision(6));
console.log(r.value.toPrecision(6), r.stdDev.toPrecision(4), r.gradient.map(g => g.toPrecision(4)).join(" "));
```

Output:

```text
50.6244
50.6244 0.2741 0.005483 21.61 8.104
```

The `value` is the same number as the plain call.
`gradient` has one entry for each real input, in argument order, for an exact input too.
The call treats the records as independent of each other.
It adds the squares of the gradient-weighted deviations and takes the square root.
If your inputs are correlated, use the gradient and your own correlation matrix `rho`.
The variance is the sum over `i` and `j` of `gradient[i] * gradient[j] * rho[i][j] * s[i] * s[j]`, where `s` holds the standard deviations.
The result `stdDev` is then not the answer; take the square root of that sum.

Limits and errors:

- A negative, infinite or NaN `stdDev` throws `HtconvError`; its `input` names the field, for example `pr.stdDev`.
- A RiceMath `Uncertain` object throws `HtconvError`, because the call would lose its correlations.
  Pass `{ value, stdDev }` records and use the gradient for correlated inputs.
- An out-of-range nominal value or a core error throws as in a plain call.
- If the value, moved by two standard deviations, leaves the range of its formula, the call returns the full result.
  `warnings` then holds `{ kind: "near_limit", input }` and `console.warn` prints the same note.
- Near a jump of the formula the deviation cannot be given. The call throws `HtconvError` with the reason (`no_value`).
  Near a corner the deviation is raised by the size of the step.

## Accuracy

The tests compare every function with the native Rust build of the same library.
They run 8052 test rows (4026 in `f64` and 4026 in `f32`) and require equal bits in each result.
A separate check compares the reference values with an mpmath calculation at 70 digits.
The reference values are the ones that the Rust tests use. See the Technical notes for the test files.

## Release notes

Newest first. Only changes that a JavaScript or TypeScript user can see are listed.

### 0.1.1 (2026-12-11)

- First release of `@ricemath/ht-conv` on npm.
- It wraps the first 31 functions of the library in a WebAssembly module, in `f64` and `f32`.
- Each result has the same bits as the Rust build.
- It gives the types `Estimate` and `Functions`, the error class `HtconvError` and the constants `KIND`, `HEAT_FLOW` and `TUBE_LAYOUT`.

### 0.1.0 (2026-12-08)

- Rust release only. There was no JavaScript package.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-ht-conv/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-ht-conv/issues).

## Technical notes

These notes are for people who maintain the package.

- The package is the wrapper `wasm/js/htconv.js` and the compiled module `htconv.wasm`. The module has no imports. It calls the C library, which calls the Rust core.
- `load(source)` accepts an `ArrayBuffer`, a typed array (also a Node `Buffer`) or a `WebAssembly.Module`. It gives back exactly `version`, `exports`, `functionNames`, `f64` and `f32`.
- `functionNames` is a frozen array of the snake_case names that the module reports. The wrapper finds each function number through this array.
- Build the module: `rustup target add wasm32-unknown-unknown`, then `cargo build --release --target wasm32-unknown-unknown -p ricemath-ht-conv-wasm`. No wasm-bindgen, wasm-pack or npm is needed.
- The check of the types is `wasm/tests/check-types.mjs`. The replay of every test row against the native results is `wasm/tests/replay.mjs`. The check of this page is `wasm/tests/readme.mjs`: it runs each example block and compares its output with the text block after it.
- The full description of the module and its calling interface is in [docs/wasm.md](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
