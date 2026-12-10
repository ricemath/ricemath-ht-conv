# @ricemath/ht-conv

This package calculates the Nusselt number for forced and natural convection heat transfer.
It also gives friction factors and conductivity ratios that go with the correlations.
It has 31 functions, in `f64` and in `f32`.
Every number comes from the packaged `.wasm` file. The JavaScript wrapper calculates nothing.

## Install

```sh
npm install @ricemath/ht-conv
```

Use Node 22 or later.
The package is an ES module only.

## Example (Node)

```js
import { load, HEAT_FLOW } from '@ricemath/ht-conv';

const htconv = await load();
const db = htconv.f64.dittusBoelterNusselt(1e5, 0.7, HEAT_FLOW.TO_FLUID);
console.log(db.value.toPrecision(15), db.outOfRange);
// 199.419237807658 null
const colburn = htconv.f64.colburnNusselt(1e5, 0.7);
console.log(colburn.value.toPrecision(6), colburn.outOfRange);
// 204.218 null
const single = htconv.f32.dittusBoelterNusselt(1e5, 0.7, HEAT_FLOW.TO_FLUID);
console.log(single.value.toPrecision(6), single.outOfRange);
// 199.419 null
```

## Example (browser)

With no argument, `load()` fetches the file `htconv.wasm` that is next to `htconv.js`.
A bundler can move that file.
Then give the bytes or a compiled module to `load()`.

```js
import { load } from '@ricemath/ht-conv';

const bytes = await (await fetch('/assets/htconv.wasm')).arrayBuffer();
const htconv = await load(bytes);
// Or give a WebAssembly.Module:
// const htconv = await load(await WebAssembly.compileStreaming(fetch('/assets/htconv.wasm')));
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
`f64` and `f32` have the same members. Each function returns `{ value, outOfRange }`.

| Export or group | Use |
|---|---|
| `load(source?)` | Instantiates the module. `source` is bytes or a `WebAssembly.Module`. |
| `KIND` | Error kind codes. |
| `HEAT_FLOW` | `TO_FLUID` and `FROM_FLUID` for the heat flow argument. |
| `TUBE_LAYOUT` | `ALIGNED` and `STAGGERED` for the tube bank layout. |
| `HtconvError` | The error class. |
| `call(name, args)` | Calls a function by its snake_case name from `functionNames`. |
| `dittusBoelterNusselt`, `gnielinskiNusselt`, `petukhovNusselt`, `colburnNusselt`, `siederTateTurbulentNusselt`, `hausenNusselt`, `siederTateLaminarNusselt` | Pipe flow Nusselt numbers. |
| `petukhovFrictionFactor` | Darcy friction factor. |
| `flatPlate*Nusselt`, `churchillOzoeFlatPlateLocalNusselt` | Flat plate Nusselt numbers. |
| `churchillBernsteinCylinderNusselt`, `zukauskasCylinderNusselt`, `whitakerSphereNusselt` | Cross flow over a cylinder or a sphere. |
| `churchillChu*Nusselt`, `churchillSphereNaturalNusselt`, `horizontalPlate*Nusselt` | Natural convection on plates, cylinders and spheres. |
| `hollandsHorizontalEnclosureNusselt`, `globeDropkinHorizontalEnclosureNusselt`, `cattonVerticalEnclosureNusselt`, `macgregorEmeryVerticalEnclosureNusselt` | Enclosures. |
| `concentricCylindersConductivityRatio`, `concentricSpheresConductivityRatio` | Effective conductivity ratio of annuli. |
| `zukauskasTubeBankNusselt`, `zukauskasRowCorrection`, `tubeBankMaxVelocityRatio` | Tube banks. |

The file `htconv.d.ts` has the exact type of each function.

## Errors

A call that fails throws `HtconvError`, a subclass of `Error`.
It has the fields `status`, `kind`, `kindName`, `position`, `input` and `reason`.
The `kind` codes are in `KIND`: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `OUT_OF_RANGE` 3, `NULL_POINTER` 4, `PANIC` 5, `UNKNOWN_ERROR` 6 and `BAD_CALL` 100.
The message is `kindName (status N)`, then the input and reason text if there is any.
An unknown function name or a wrong argument count gives `BAD_CALL`.
An input outside the validity range of a correlation is not an error.
The result has `outOfRange` set to the name of the first input that is outside its range.

## Numbers and accuracy

All numbers are JavaScript numbers. All inputs are dimensionless.
The numbers `re`, `pr` and `ra` are the Reynolds, Prandtl and Rayleigh numbers.
`f64` uses double precision.
`f32` rounds each floating input to f32 and gives an f32 value.
Integer arguments, such as `layout` and `rows`, must be whole numbers.
One module instance is for one thread.

The repository tests run 8052 fixture rows (4026 in `f64` and 4026 in `f32`) and requires equal bits with the native Rust results.
An mpmath oracle at 70 digits checks the fixture values.

## Documentation

Full documentation: https://github.com/ricemath/ricemath-ht-conv/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
