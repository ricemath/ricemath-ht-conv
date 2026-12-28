# Swift convection estimates

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-conv/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-conv/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-conv/blob/main/cobol/README.md)

This library estimates how well heat moves between a surface and a fluid.
Use it to size pipes, heaters, and coolers. Supply the flow, fluid, and shape numbers.
The result holds a value and a flag for inputs outside the useful range of the formula.
Most inputs and results have no unit. Geometry inputs use the same length unit throughout.
The package is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

Build the C library with cargo, then use the `swift/` folder as a path dependency.

```sh
cargo build --release -p ricemath-ht-conv-capi
```

In the `Package.swift` of your program, add the dependency and the product:

```swift
dependencies: [.package(path: "../ricemath-ht-conv/swift")],
targets: [.executableTarget(name: "App", dependencies: [
    .product(name: "RiceMathHtConv", package: "swift")])]
```

Build and run with the folder of the C library on the linker path:

```sh
swift run -Xlinker -L../ricemath-ht-conv/target/release \
  -Xlinker -rpath -Xlinker $PWD/../ricemath-ht-conv/target/release
```

This package is not on a package index. Use the path dependency.

## Example

This complete program is `Sources/RiceMathHtConvExample/main.swift`:

```swift
import RiceMathHtConv

do {
    let fd = try petukhovFrictionFactor(re: 10000.0)
    let nu = try gnielinskiNusselt(re: 10000.0, pr: 0.7, fd: fd.value)
    print("fd = \(fd.value)")
    print("Nu = \(nu.value), range = \(nu.outOfRange)")
    let measured = try colburnNusselt(
        re: Measured(value: 50000.0, stdDev: 500.0),
        pr: Measured(value: 5.0, stdDev: 0.05))
    print("Nu = \(measured.value), std dev = \(measured.stdDev), note = \(measured.note == nil ? "none" : "yes")")
    _ = try colburnNusselt(re: -1.0, pr: 0.7)
} catch let error as HtConvError {
    print("\(error.kind): \(error.field): \(error.reason)")
}
```

Output:

```text
fd = 0.03147980275674669
Nu = 29.8174118459253, range = 0
Nu = 225.88835405868235, std dev = 1.9576990685085804, note = none
invalidInput: re: must be finite and greater than 0
```

## Results and errors

A plain call returns `Estimate(value, outOfRange)`. Pass `Float` arguments to get
`EstimateFloat`. The `outOfRange` code is 0 when all inputs are in range. A code of 1 means `re`,
2 `pr`, 3 `ra`, 4 `re_c`, 5 `viscosity_ratio`, 6 `h_over_l`, 7 `st_over_sl`, 8 `pe`, 9 `gz`
and 255 another input. A code that is not 0 is a warning on a computed value.

For `heatFlow`, pass 0 when the wall heats the fluid and 1 when it cools the fluid.
For `layout`, pass 0 for aligned tubes and 1 for staggered tubes.

A call that fails throws `HtConvError`. Its `kind` is `invalidInput`, `noValue`, `outOfRange`,
`nullPointer`, `panic`, `unknownError`, `badStdDev` or `badCorrelation`. The `field` names the
input and the `reason` tells what is wrong. The `argumentIndex` is the position of the input, or nil.
Calls from many threads are safe.

## Numbers with a standard deviation

Each calculation also takes one `Measured(value:stdDev:)` for each input, in the same order, and
returns `MeasuredResult` with `value`, `stdDev` and `note`. A call that ends in `Propagate` takes
the arrays `values` and `stdDevs`, and an optional `correlation` matrix (row by row; nil means
independent inputs). It returns `Propagation` with also the `gradient` of each input.

The `note` is nil when there is nothing to report. When it is not nil, the result is valid and the
note is a warning. Its `kind` is `nearLimit` (an input is near the end of its good range) or
`unavailable` (the value and `stdDev` are NaN). `inputIndex` is the position of the input, and
`text` is a sentence. `MeasuredFloat`, `MeasuredResultFloat` and `PropagationFloat` are the
single precision forms.

## Functions

The `Float` and `Measured` forms share the line of the function. Inputs and results with no unit
are numbers without a unit.

<!-- swift-table:begin -->
| Function | Inputs, with units | Result, with unit | Other forms |
| --- | --- | --- | --- |
| `annularFinEfficiencyAdiabaticTip` | none | Efficiency, dimensionless, with no empirical range flag; zero length gives 1. | Double, Float, Measured, Propagate |
| `annularFinEfficiencyConvectiveTip` | none | Efficiency, dimensionless, with no empirical range flag; zero length gives 1. | Double, Float, Measured, Propagate |
| `cattonVerticalEnclosureNusselt` | `ra`: Rayleigh number, based on the gap between the plates; `pr`: Prandtl number; `h_over_l`: height of the layer divided by the gap | An Estimate with the Nusselt number. | Double, Float, Measured, Propagate |
| `churchillBernsteinCylinderNusselt` | `re`: Reynolds number, based on the cylinder diameter; `pr`: Prandtl number | An Estimate with the mean Nusselt number | Double, Float, Measured, Propagate |
| `churchillChuHorizontalCylinderNusselt` | `ra`: Rayleigh number, based on the cylinder diameter and the film temperature; `pr`: Prandtl number | An Estimate with the mean Nusselt number. | Double, Float, Measured, Propagate |
| `churchillChuVerticalPlateLaminarNusselt` | `ra`: Rayleigh number, based on the plate height and the film temperature; `pr`: Prandtl number | An Estimate with the mean Nusselt number. | Double, Float, Measured, Propagate |
| `churchillChuVerticalPlateNusselt` | `ra`: Rayleigh number, based on the plate height and the film temperature; `pr`: Prandtl number | An Estimate with the mean Nusselt number. | Double, Float, Measured, Propagate |
| `churchillOzoeFlatPlateLocalNusselt` | `re`: Reynolds number at the spot, based on the distance from the front edge; `pr`: Prandtl number at the film temperature | An Estimate with the local Nusselt number | Double, Float, Measured, Propagate |
| `churchillOzoeHeatFluxLocalNusselt` | `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.; `pr`: Prandtl number at the film temperature; finite and greater than zero. | An Estimate with the Nusselt number (no unit) | Double, Float, Measured, Propagate |
| `churchillSphereNaturalNusselt` | `ra`: Rayleigh number, based on the sphere diameter and the film temperature; `pr`: Prandtl number | An Estimate with the mean Nusselt number. | Double, Float, Measured, Propagate |
| `colburnNusselt` | `re`: Reynolds number, based on the inner diameter; `pr`: Prandtl number | An Estimate with the Nusselt number. | Double, Float, Measured, Propagate |
| `colebrookFrictionFactor` | `re`: Reynolds number on the inner diameter; finite and greater than zero; `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero | An Estimate with the Darcy friction factor (no unit). | Double, Float, Measured, Propagate |
| `concentricCylindersConductivityRatio` | `ra`: Rayleigh number, based on the gap width; `pr`: Prandtl number; `diameter_ratio`: outer diameter divided by inner diameter | An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). | Double, Float, Measured, Propagate |
| `concentricSpheresConductivityRatio` | `ra`: Rayleigh number, based on the gap width; `pr`: Prandtl number; `diameter_ratio`: outer diameter divided by inner diameter | An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). | Double, Float, Measured, Propagate |
| `condensateFlowPerWidth` | none | Flow [kg/(s m)]. | Double, Float |
| `correctedFinLength` | none | Corrected length in the input length unit, including zero. | Double, Float, Measured, Propagate |
| `dittusBoelterNusselt` | `re`: Reynolds number of the flow, based on the inner diameter; `pr`: Prandtl number of the fluid; `heat_flow`: `HeatFlow::ToFluid` if the wall heats the fluid, or `HeatFlow::FromFluid` if the fluid gives heat to the wall. | An Estimate with the Nusselt number, based on the inner diameter. | Double, Float, Measured, Propagate |
| `fandCylinderNusselt` | `re`: Reynolds number on the cylinder diameter; finite and greater than zero; `pr`: Prandtl number; finite and greater than zero. | An Estimate with the Nusselt number (no unit) | Double, Float, Measured, Propagate |
| `filmReynoldsNumber` | none | Reynolds number, dimensionless, with a range flag above 30. | Double, Float |
| `flatPlateLaminarAverageNusselt` | `re`: Reynolds number based on the plate length; `pr`: Prandtl number at the film temperature | An Estimate with the mean Nusselt number of the plate. | Double, Float, Measured, Propagate |
| `flatPlateLaminarHeatFluxLocalNusselt` | `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.; `pr`: Prandtl number at the film temperature; finite and greater than zero. | An Estimate with the Nusselt number (no unit) | Double, Float, Measured, Propagate |
| `flatPlateLaminarLocalNusselt` | `re`: Reynolds number at the spot, based on the distance from the front edge of the plate; `pr`: Prandtl number at the film temperature | An Estimate with the local Nusselt number. | Double, Float, Measured, Propagate |
| `flatPlateMixedAverageNusselt` | `re`: Reynolds number based on the plate length; `pr`: Prandtl number at the film temperature; `re_c`: Reynolds number where the flow turns rough | An Estimate with the mean Nusselt number of the plate. | Double, Float, Measured, Propagate |
| `flatPlateTurbulentHeatFluxLocalNusselt` | `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.; `pr`: Prandtl number at the film temperature; finite and greater than zero. | An Estimate with the Nusselt number (no unit) | Double, Float, Measured, Propagate |
| `flatPlateTurbulentLocalNusselt` | `re`: Reynolds number at the spot, based on the distance from the front edge; `pr`: Prandtl number at the film temperature | An Estimate with the local Nusselt number. | Double, Float, Measured, Propagate |
| `globeDropkinHorizontalEnclosureNusselt` | `ra`: Rayleigh number, based on the gap between the plates; `pr`: Prandtl number | An Estimate with the Nusselt number. | Double, Float, Measured, Propagate |
| `gnielinskiNusselt` | `re`: Reynolds number, based on the inner diameter; `pr`: Prandtl number; `fd`: Darcy friction factor of the tube (not the Fanning factor) | An Estimate with the Nusselt number. | Double, Float, Measured, Propagate |
| `haalandFrictionFactor` | `re`: Reynolds number on the inner diameter; finite and greater than zero; `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero | An Estimate with the Darcy friction factor (no unit). | Double, Float, Measured, Propagate |
| `hausenNusselt` | `re`: Reynolds number, based on the inner diameter; `pr`: Prandtl number; `d_over_l`: inner diameter divided by tube length (both in the same unit) | An Estimate with the mean Nusselt number over the tube length. | Double, Float, Measured, Propagate |
| `hollandsHorizontalEnclosureNusselt` | `ra`: Rayleigh number, based on the gap between the plates | An Estimate with the Nusselt number. | Double, Float, Measured, Propagate |
| `horizontalPlateLowerHotNusselt` | `ra`: Rayleigh number, based on the plate area divided by the plate perimeter | An Estimate with the mean Nusselt number. | Double, Float, Measured, Propagate |
| `horizontalPlateUpperHotNusselt` | `ra`: Rayleigh number, based on the plate area divided by the plate perimeter | An Estimate with the mean Nusselt number. | Double, Float, Measured, Propagate |
| `inclinedPlateGravity` | none | Effective gravity [m/s²]. | Double, Float |
| `kuehnGoldsteinHorizontalCylinderNusselt` | `ra`: Rayleigh number on the cylinder diameter; finite and greater than zero.; `pr`: Prandtl number at the film temperature; finite and greater than zero. | An Estimate with the Nusselt number (no unit) | Double, Float, Measured, Propagate |
| `lyonNusselt` | `pe`: Péclet number on the inner diameter; finite and at least zero | An Estimate with the Nusselt number (no unit). | Double, Float, Measured, Propagate |
| `macgregorEmeryVerticalEnclosureNusselt` | `ra`: Rayleigh number, based on the gap between the plates; `pr`: Prandtl number; `h_over_l`: height of the layer divided by the gap | An Estimate with the Nusselt number. | Double, Float, Measured, Propagate |
| `mixedConvectionNusselt` | `nu_forced`: Nusselt number from forced flow; finite and at least zero.; `nu_natural`: Nusselt number from natural flow; finite and at least zero; `exponent`: combination power; finite and greater than zero; `assisting`: true if natural flow helps forced flow, false if it opposes it; no unit. | An Estimate with the Nusselt number (no unit) | Double, Float, Measured, Propagate |
| `nusseltFilmCondensationPlate` | none | Mean coefficient [W/(m² K)], with a range flag above film Reynolds number 30. | Double, Float |
| `nusseltFilmLocalCoefficient` | none | Local coefficient [W/(m² K)]. | Double, Float |
| `nusseltFilmThickness` | none | Film thickness [m]. | Double, Float |
| `overallSurfaceEfficiency` | none | Dimensionless surface efficiency in [0,1]. | Double, Float, Measured, Propagate |
| `perkinsLeppertCylinderNusselt` | `re`: Reynolds number on the cylinder diameter; finite and greater than zero; `pr`: Prandtl number; finite and greater than zero; `viscosity_ratio`: viscosity in the main flow divided by viscosity at the wall; finite and greater than zero. | An Estimate with the Nusselt number (no unit) | Double, Float, Measured, Propagate |
| `petukhovFrictionFactor` | `re`: Reynolds number, based on the inner diameter | An Estimate with the Darcy friction factor (dimensionless). | Double, Float, Measured, Propagate |
| `petukhovNusselt` | `re`: Reynolds number, based on the inner diameter; `pr`: Prandtl number; `fd`: Darcy friction factor (not the Fanning factor) | An Estimate with the Nusselt number. | Double, Float, Measured, Propagate |
| `pinFinEfficiencyAdiabaticTip` | none | Efficiency, dimensionless, with no empirical range flag; zero length gives 1. | Double, Float, Measured, Propagate |
| `pinFinEfficiencyConvectiveTip` | none | Efficiency, dimensionless, with no empirical range flag; zero length gives 1. | Double, Float, Measured, Propagate |
| `popielChurchillVerticalCylinderNusselt` | `ra`: Rayleigh number on the cylinder height; finite and greater than zero; `pr`: Prandtl number at the film temperature; finite and greater than zero; `l_over_d`: cylinder height divided by diameter; finite and greater than zero. | An Estimate with the Nusselt number (no unit) | Double, Float, Measured, Propagate |
| `rectangularHydraulicDiameter` | `width`: duct width; finite and greater than zero.; `height`: duct height; finite and greater than zero. | The hydraulic diameter in the same unit as the inputs, without an Estimate wrapper. | Double, Float, Measured, Propagate |
| `richardsonNumber` | `gr`: Grashof number; finite and at least zero.; `re`: Reynolds number; finite and greater than zero | An Estimate with the Richardson number (no unit) | Double, Float, Measured, Propagate |
| `rohsenowExcessTemperature` | none | Excess temperature [K]. | Double, Float |
| `rohsenowHeatFlux` | none | Heat flux [W/m²]; it is 8 times larger when the excess temperature doubles. | Double, Float |
| `sanitjaiGoldsteinCylinderNusselt` | `re`: Reynolds number on the cylinder diameter; finite and greater than zero; `pr`: Prandtl number; finite and greater than zero | An Estimate with the Nusselt number (no unit) | Double, Float, Measured, Propagate |
| `sebanShimazakiNusselt` | `pe`: Péclet number on the inner diameter; finite and at least zero | An Estimate with the Nusselt number (no unit). | Double, Float, Measured, Propagate |
| `shahEntryMeanNusseltT` | `re`: Reynolds number on the inner diameter; finite and greater than zero; `pr`: Prandtl number; finite and greater than zero.; `d_over_l`: inner diameter divided by tube length; finite and at least zero. | An Estimate with the Nusselt number (no unit) | Double, Float, Measured, Propagate |
| `shahLondonRectangularNusseltH1` | `aspect`: shorter side divided by longer side; finite and from 0 to 1, inclusive | An Estimate with the Nusselt number (no unit) | Double, Float, Measured, Propagate |
| `shahLondonRectangularNusseltT` | `aspect`: shorter side divided by longer side; finite and from 0 to 1, inclusive | An Estimate with the Nusselt number (no unit) | Double, Float, Measured, Propagate |
| `siederTateLaminarNusselt` | `re`: Reynolds number, based on the inner diameter; `pr`: Prandtl number; `d_over_l`: inner diameter divided by tube length; `viscosity_ratio`: bulk viscosity divided by wall viscosity | An Estimate with the mean Nusselt number over the tube length | Double, Float, Measured, Propagate |
| `siederTateTurbulentNusselt` | `re`: Reynolds number, based on the inner diameter; `pr`: Prandtl number of the bulk fluid; `viscosity_ratio`: viscosity of the bulk fluid divided by the viscosity at the wall | An Estimate with the Nusselt number. | Double, Float, Measured, Propagate |
| `skupinskiNusselt` | `pe`: Péclet number on the inner diameter; finite and at least zero | An Estimate with the Nusselt number (no unit). | Double, Float, Measured, Propagate |
| `straightFinEfficiencyAdiabaticTip` | none | Efficiency, dimensionless, with no empirical range flag; zero length gives 1. | Double, Float, Measured, Propagate |
| `straightFinEfficiencyConvectiveTip` | none | Efficiency, dimensionless, with no empirical range flag; zero length gives 1. | Double, Float, Measured, Propagate |
| `swameeJainFrictionFactor` | `re`: Reynolds number on the inner diameter; finite and greater than zero; `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero | An Estimate with the Darcy friction factor (no unit). | Double, Float, Measured, Propagate |
| `tubeBankMaxVelocityRatio` | `layout`: `TubeLayout::Aligned` or `TubeLayout::Staggered`.; `st_over_d`: the pitch across the flow divided by the tube diameter; `sl_over_d`: the pitch along the flow divided by the tube diameter | An Estimate with the ratio of the largest speed to the approach speed (dimensionless) | Double, Float, Measured, Propagate |
| `unheatedStartLaminarFactor` | `xi_over_x`: unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1 | A factor with no unit, without an Estimate wrapper | Double, Float, Measured, Propagate |
| `unheatedStartTurbulentFactor` | `xi_over_x`: unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1 | A factor with no unit, without an Estimate wrapper | Double, Float, Measured, Propagate |
| `vdiLaminarMeanNusseltT` | `re`: Reynolds number on the inner diameter; finite and greater than zero; `pr`: Prandtl number; finite and greater than zero; `d_over_l`: inner diameter divided by tube length; finite and at least zero. | An Estimate with the Nusselt number (no unit) | Double, Float, Measured, Propagate |
| `whitakerSphereNusselt` | `re`: Reynolds number, based on the sphere diameter; `pr`: Prandtl number; `viscosity_ratio`: viscosity of the stream divided by viscosity at the wall | An Estimate with the mean Nusselt number. | Double, Float, Measured, Propagate |
| `zuberCriticalHeatFlux` | none | Critical heat flux [W/m²]. | Double, Float |
| `zukauskasCylinderNusselt` | `re`: Reynolds number, based on the cylinder diameter; `pr`: Prandtl number of the stream; `pr_wall`: Prandtl number at the wall temperature | An Estimate with the mean Nusselt number. | Double, Float, Measured, Propagate |
| `zukauskasRowCorrection` | `layout`: `TubeLayout::Aligned` or `TubeLayout::Staggered`.; `rows`: the number of tube rows along the flow | An Estimate with the factor (dimensionless, 1 or less) | Double, Float |
| `zukauskasTubeBankNusselt` | `layout`: `TubeLayout::Aligned` (tubes in straight lines) or `TubeLayout::Staggered` (tubes in a zigzag).; `re`: Reynolds number, based on the tube diameter and the largest velocity in the bank; `pr`: Prandtl number of the bulk fluid; `pr_wall`: Prandtl number at the wall; `st_over_sl`: the pitch across the flow divided by the pitch along the flow | An Estimate with the mean Nusselt number for a bank of 20 rows or more. | Double, Float, Measured, Propagate |
| `errorKind` | a code or note number | The error kind of a code (`code & 255`). | none |
| `errorKindName` | a code or note number | The name of the error kind of a code, as a static C string. | none |
| `version` | none | The version of the core crate as a static, zero-terminated C string. | none |
| `zuberLargePlateConstant` | none | The Zuber constant of a large flat plate, `f64`. | none |
| `zuberLargePlateConstantF32` | none | The Zuber constant of a large flat plate, `f32`. | none |
| `noteText` | a code or note number | Static text of a note; do not free. | none |
<!-- swift-table:end -->

<!-- swift-sections:begin -->
### annularFinEfficiencyAdiabaticTip

`annularFinEfficiencyAdiabaticTip(innerMr: Double, outerMr: Double) throws -> Estimate`

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

### annularFinEfficiencyConvectiveTip

`annularFinEfficiencyConvectiveTip(innerMr: Double, outerMr: Double, tipParameter: Double) throws -> Estimate`

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

### cattonVerticalEnclosureNusselt

`cattonVerticalEnclosureNusselt(ra: Double, pr: Double, hOverL: Double) throws -> Estimate`

**In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

**Inputs:** - `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: `ra` at most 10^10 and `ra * pr / (0.2 + pr)` at least 1 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.001 to 100 000.
- `h_over_l`: height of the layer divided by the gap. Must be finite and greater than 0. Good range: 1 to 10.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero.

### churchillBernsteinCylinderNusselt

`churchillBernsteinCylinderNusselt(re: Double, pr: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

**Inputs:** - `re`: Reynolds number, based on the cylinder diameter. Must be finite and greater than 0.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: `re` times `pr` must be 0.2 or more.

**Result:** An Estimate with the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### churchillChuHorizontalCylinderNusselt

`churchillChuHorizontalCylinderNusselt(ra: Double, pr: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

**Inputs:** - `ra`: Rayleigh number, based on the cylinder diameter and the film temperature. Must be finite and 0 or more. Good range: 10^12 or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### churchillChuVerticalPlateLaminarNusselt

`churchillChuVerticalPlateLaminarNusselt(ra: Double, pr: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

**Inputs:** - `ra`: Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 (10^9) or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### churchillChuVerticalPlateNusselt

`churchillChuVerticalPlateNusselt(ra: Double, pr: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

**Inputs:** - `ra`: Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 000 (10^12) or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### churchillOzoeFlatPlateLocalNusselt

`churchillOzoeFlatPlateLocalNusselt(re: Double, pr: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

**Inputs:** - `re`: Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more.

**Result:** An Estimate with the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### churchillOzoeHeatFluxLocalNusselt

`churchillOzoeHeatFluxLocalNusselt(re: Double, pr: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

**Inputs:** - `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, at most 500 000; the product `re * pr` must be at least 100.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### churchillSphereNaturalNusselt

`churchillSphereNaturalNusselt(ra: Double, pr: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

**Inputs:** - `ra`: Rayleigh number, based on the sphere diameter and the film temperature. Must be finite and 0 or more. Good range: 10^11 or less.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.7 or more.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### colburnNusselt

`colburnNusselt(re: Double, pr: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

**Inputs:** - `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.7 to 160.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### colebrookFrictionFactor

`colebrookFrictionFactor(re: Double, relRoughness: Double) throws -> Estimate`

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:** - `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the solver does not converge within 50 steps. It also fails if the result is not finite and greater than zero.

### concentricCylindersConductivityRatio

`concentricCylindersConductivityRatio(ra: Double, pr: Double, diameterRatio: Double) throws -> Estimate`

**In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

**Inputs:** - `ra`: Rayleigh number, based on the gap width. Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_c`, not this input directly; see below.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `diameter_ratio`: outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).

**It fails when:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero.

### concentricSpheresConductivityRatio

`concentricSpheresConductivityRatio(ra: Double, pr: Double, diameterRatio: Double) throws -> Estimate`

**In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

**Inputs:** - `ra`: Rayleigh number, based on the gap width. Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_s`, not this input directly; see below.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `diameter_ratio`: outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).

**It fails when:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero.

### condensateFlowPerWidth

`condensateFlowPerWidth(meanCoefficient: Double, deltaT: Double, length: Double, latentHeat: Double) throws -> Estimate`

**In plain words:** Tells how much liquid runs off one metre of plate width.

**Inputs:** The mean coefficient [W/(m² K)], the excess temperature [K], the length [m] and the latent heat [J/kg], all above 0.

**Result:** Flow [kg/(s m)].

**It fails when:** An argument is not finite and above 0.

### correctedFinLength

`correctedFinLength(length: Double, areaOverPerimeter: Double) throws -> Estimate`

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m).

**Result:** Corrected length in the input length unit, including zero.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

### dittusBoelterNusselt

`dittusBoelterNusselt(re: Double, pr: Double, heatFlow: Int32) throws -> Estimate`

**In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

**Inputs:** - `re`: Reynolds number of the flow, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number of the fluid. Must be finite and greater than 0. Good range: 0.6 to 160.
- `heat_flow`: `HeatFlow::ToFluid` if the wall heats the fluid, or `HeatFlow::FromFluid` if the fluid gives heat to the wall.

**Result:** An Estimate with the Nusselt number, based on the inner diameter.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when the result is not a finite positive number.

### fandCylinderNusselt

`fandCylinderNusselt(re: Double, pr: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

**Inputs:** - `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 0.1 to 100 000.
- `pr`: Prandtl number; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### filmReynoldsNumber

`filmReynoldsNumber(flow: Double, liquidViscosity: Double) throws -> Estimate`

**In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

**Inputs:** The flow per metre of width [kg/(s m)] and the liquid viscosity [Pa s], both above 0.

**Result:** Reynolds number, dimensionless, with a range flag above 30.

**It fails when:** An argument is not finite and above 0.

### flatPlateLaminarAverageNusselt

`flatPlateLaminarAverageNusselt(re: Double, pr: Double) throws -> Estimate`

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

**Inputs:** - `re`: Reynolds number based on the plate length. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### flatPlateLaminarHeatFluxLocalNusselt

`flatPlateLaminarHeatFluxLocalNusselt(re: Double, pr: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

**Inputs:** - `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, less than 500 000; for `pr`, at least 0.6.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### flatPlateLaminarLocalNusselt

`flatPlateLaminarLocalNusselt(re: Double, pr: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

**Inputs:** - `re`: Reynolds number at the spot, based on the distance from the front edge of the plate. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### flatPlateMixedAverageNusselt

`flatPlateMixedAverageNusselt(re: Double, pr: Double, reC: Double) throws -> Estimate`

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

**Inputs:** - `re`: Reynolds number based on the plate length. Must be finite and greater than 0. Good range: from `re_c` up to 100 000 000.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.
- `re_c`: Reynolds number where the flow turns rough. Must be finite and greater than 0. Often 500 000. Good range: 100 000 to 3 000 000.

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `re`, `pr` or `re_c` is not finite or is not greater than 0, or when the computed mean Nusselt number is not finite and greater than zero.

### flatPlateTurbulentHeatFluxLocalNusselt

`flatPlateTurbulentHeatFluxLocalNusselt(re: Double, pr: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

**Inputs:** - `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, 500 000 to 10^8; for `pr`, 0.6 to 60.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### flatPlateTurbulentLocalNusselt

`flatPlateTurbulentLocalNusselt(re: Double, pr: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

**Inputs:** - `re`: Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 to 100 000 000.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### globeDropkinHorizontalEnclosureNusselt

`globeDropkinHorizontalEnclosureNusselt(ra: Double, pr: Double) throws -> Estimate`

**In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

**Inputs:** - `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 300 000 to 7 000 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0, or when `ra` is 0. It also fails if the computed result is not finite and greater than zero.

### gnielinskiNusselt

`gnielinskiNusselt(re: Double, pr: Double, fd: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

**Inputs:** - `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd`: Darcy friction factor of the tube (not the Fanning factor). Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, when `re` is 1 000 or less, or when the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.

### haalandFrictionFactor

`haalandFrictionFactor(re: Double, relRoughness: Double) throws -> Estimate`

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:** - `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero.

### hausenNusselt

`hausenNusselt(re: Double, pr: Double, dOverL: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

**Inputs:** - `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `d_over_l`: inner diameter divided by tube length (both in the same unit). Must be finite and 0 or more. With 0 you get the long-tube value 3.66.

**Result:** An Estimate with the mean Nusselt number over the tube length.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

### hollandsHorizontalEnclosureNusselt

`hollandsHorizontalEnclosureNusselt(ra: Double) throws -> Estimate`

**In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

**Inputs:** - `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 100 000 or less. Below about 1 708 the result is 1 (heat moves only by conduction).

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

### horizontalPlateLowerHotNusselt

`horizontalPlateLowerHotNusselt(ra: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

**Inputs:** - `ra`: Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 100 000 to 10^10.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

### horizontalPlateUpperHotNusselt

`horizontalPlateUpperHotNusselt(ra: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

**Inputs:** - `ra`: Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 10 000 to 10^11.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

### inclinedPlateGravity

`inclinedPlateGravity(g: Double, angle: Double) throws -> Estimate`

**In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

**Inputs:** Gravity g [m/s²] above 0 and the angle from the vertical in radians, from 0 up to but not including pi/2.

**Result:** Effective gravity [m/s²].

**It fails when:** The angle is outside its range or g is not above 0.

### kuehnGoldsteinHorizontalCylinderNusselt

`kuehnGoldsteinHorizontalCylinderNusselt(ra: Double, pr: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

**Inputs:** - `ra`: Rayleigh number on the cylinder diameter; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It uses diameter as its length and has no range flag.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### lyonNusselt

`lyonNusselt(pe: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:** - `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

### macgregorEmeryVerticalEnclosureNusselt

`macgregorEmeryVerticalEnclosureNusselt(ra: Double, pr: Double, hOverL: Double) throws -> Estimate`

**In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

**Inputs:** - `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 10 000 to 10 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 1 to 20 000.
- `h_over_l`: height of the layer divided by the gap. Must be finite and greater than 0. Good range: 10 to 40.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero.

### mixedConvectionNusselt

`mixedConvectionNusselt(nuForced: Double, nuNatural: Double, exponent: Double, assisting: Int32) throws -> Estimate`

**In plain words:** Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.

**Inputs:** - `nu_forced`: Nusselt number from forced flow; finite and at least zero.
- `nu_natural`: Nusselt number from natural flow; finite and at least zero. Use the same surface and length scale for both numbers.
- `exponent`: combination power; finite and greater than zero. Validity range: 3 to 4.
- `assisting`: true if natural flow helps forced flow, false if it opposes it; no unit.

**Result:** An Estimate with the Nusselt number (no unit). If `nu_forced` is zero, it returns the natural value for either direction.

**It fails when:** A number is not finite, either Nusselt number is negative, or the exponent is not greater than zero. With positive forced flow and opposing flow, it fails when the natural term is at least the forced term. It also fails if the result is not finite and greater than zero.

### nusseltFilmCondensationPlate

`nusseltFilmCondensationPlate(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, length: Double, deltaT: Double) throws -> Estimate`

**In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; plate length L [m]; and the excess temperature [K].

**Result:** Mean coefficient [W/(m² K)], with a range flag above film Reynolds number 30.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

### nusseltFilmLocalCoefficient

`nusseltFilmLocalCoefficient(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, x: Double, deltaT: Double) throws -> Estimate`

**In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

**Inputs:** The same arguments as the film thickness.

**Result:** Local coefficient [W/(m² K)].

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

### nusseltFilmThickness

`nusseltFilmThickness(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, x: Double, deltaT: Double) throws -> Estimate`

**In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the distance x [m]; and the excess temperature [K].

**Result:** Film thickness [m].

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

### overallSurfaceEfficiency

`overallSurfaceEfficiency(finEfficiency: Double, finArea: Double, totalArea: Double) throws -> Estimate`

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient.

**Result:** Dimensionless surface efficiency in [0,1].

**It fails when:** An argument violates these limits or a finite result cannot be computed.

### perkinsLeppertCylinderNusselt

`perkinsLeppertCylinderNusselt(re: Double, pr: Double, viscosityRatio: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

**Inputs:** - `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 120 000.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 1 to 7.
- `viscosity_ratio`: viscosity in the main flow divided by viscosity at the wall; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### petukhovFrictionFactor

`petukhovFrictionFactor(re: Double) throws -> Estimate`

**In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

**Inputs:** - `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.

**Result:** An Estimate with the Darcy friction factor (dimensionless).

**It fails when:** `re` is not finite or is not greater than 0, or when 0.790 times the natural logarithm of `re`, minus 1.64, is not greater than zero. It also fails if the computed result is not finite and greater than zero.

### petukhovNusselt

`petukhovNusselt(re: Double, pr: Double, fd: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

**Inputs:** - `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 to 5 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd`: Darcy friction factor (not the Fanning factor). Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, or the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.

### pinFinEfficiencyAdiabaticTip

`pinFinEfficiencyAdiabaticTip(ml: Double) throws -> Estimate`

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

### pinFinEfficiencyConvectiveTip

`pinFinEfficiencyConvectiveTip(ml: Double, tipParameter: Double) throws -> Estimate`

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

### popielChurchillVerticalCylinderNusselt

`popielChurchillVerticalCylinderNusselt(ra: Double, pr: Double, lOverD: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

**Inputs:** - `ra`: Rayleigh number on the cylinder height; finite and greater than zero. Validity limit: at most 10^12.
- `pr`: Prandtl number at the film temperature; finite and greater than zero. Validity range: 0.01 to 100.
- `l_over_d`: cylinder height divided by diameter; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It uses cylinder height as its length.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### rectangularHydraulicDiameter

`rectangularHydraulicDiameter(width: Double, height: Double) throws -> Estimate`

**In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

**Inputs:** - `width`: duct width; finite and greater than zero.
- `height`: duct height; finite and greater than zero.
- Use the same length unit for both inputs, such as metres.

**Result:** The hydraulic diameter in the same unit as the inputs, without an Estimate wrapper.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### richardsonNumber

`richardsonNumber(gr: Double, re: Double) throws -> Estimate`

**In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

**Inputs:** - `gr`: Grashof number; finite and at least zero.
- `re`: Reynolds number; finite and greater than zero. Use the same length scale and fluid properties for both.

**Result:** An Estimate with the Richardson number (no unit). The validity range for the result is 0.1 to 10.

**It fails when:** An input is not finite, `gr` is negative, or `re` is not greater than zero. A zero `gr` gives NoValue. It also fails if the result is not finite and greater than zero.

### rohsenowExcessTemperature

`rohsenowExcessTemperature(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, csf: Double, n: Double, heatFlux: Double) throws -> Estimate`

**In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; Csf; n; and the heat flux q [W/m²].

**Result:** Excess temperature [K].

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

### rohsenowHeatFlux

`rohsenowHeatFlux(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, csf: Double, n: Double, deltaT: Double) throws -> Estimate`

**In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the constant Csf (dimensionless, for water on copper 0.013, on nickel 0.006, on polished stainless steel 0.0132); the exponent n (1.0 for water, 1.7 for other fluids as a rule); and the excess temperature |Tw - Tsat| [K].

**Result:** Heat flux [W/m²]; it is 8 times larger when the excess temperature doubles.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

### sanitjaiGoldsteinCylinderNusselt

`sanitjaiGoldsteinCylinderNusselt(re: Double, pr: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

**Inputs:** - `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 90 000.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 0.7 to 176.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### sebanShimazakiNusselt

`sebanShimazakiNusselt(pe: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:** - `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

### shahEntryMeanNusseltT

`shahEntryMeanNusseltT(re: Double, pr: Double, dOverL: Double) throws -> Estimate`

**In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

**Inputs:** - `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `pr`: Prandtl number; finite and greater than zero.
- `d_over_l`: inner diameter divided by tube length; finite and at least zero.

**Result:** An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero.

### shahLondonRectangularNusseltH1

`shahLondonRectangularNusseltH1(aspect: Double) throws -> Estimate`

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

**Inputs:** - `aspect`: shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.

### shahLondonRectangularNusseltT

`shahLondonRectangularNusseltT(aspect: Double) throws -> Estimate`

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

**Inputs:** - `aspect`: shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.

### siederTateLaminarNusselt

`siederTateLaminarNusselt(re: Double, pr: Double, dOverL: Double, viscosityRatio: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

**Inputs:** - `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.48 to 16 700.
- `d_over_l`: inner diameter divided by tube length. Must be finite and 0 or more.
- `viscosity_ratio`: bulk viscosity divided by wall viscosity. Must be finite and greater than 0. Good range: 0.0044 to 9.75.

**Result:** An Estimate with the mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0, or when `d_over_l` is 0 (the formula gives no positive value). It also fails if the computed result is not finite and greater than zero.

### siederTateTurbulentNusselt

`siederTateTurbulentNusselt(re: Double, pr: Double, viscosityRatio: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

**Inputs:** - `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 16 700.
- `viscosity_ratio`: viscosity of the bulk fluid divided by the viscosity at the wall. Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### skupinskiNusselt

`skupinskiNusselt(pe: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:** - `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

### straightFinEfficiencyAdiabaticTip

`straightFinEfficiencyAdiabaticTip(ml: Double) throws -> Estimate`

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

### straightFinEfficiencyConvectiveTip

`straightFinEfficiencyConvectiveTip(ml: Double, tipParameter: Double) throws -> Estimate`

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

### swameeJainFrictionFactor

`swameeJainFrictionFactor(re: Double, relRoughness: Double) throws -> Estimate`

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:** - `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 5 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0.000001 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero.

### tubeBankMaxVelocityRatio

`tubeBankMaxVelocityRatio(layout: Int32, stOverD: Double, slOverD: Double) throws -> Estimate`

**In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

**Inputs:** - `layout`: `TubeLayout::Aligned` or `TubeLayout::Staggered`.
- `st_over_d`: the pitch across the flow divided by the tube diameter. Must be finite and greater than 1.
- `sl_over_d`: the pitch along the flow divided by the tube diameter. Must be finite and greater than 0. For a staggered bank, the diagonal pitch must also be greater than 1 tube diameter.

**Result:** An Estimate with the ratio of the largest speed to the approach speed (dimensionless). It has no range flag.

**It fails when:** `st_over_d` is not finite or is 1 or less, when `sl_over_d` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. It also fails if the computed result is not finite and greater than zero.

### unheatedStartLaminarFactor

`unheatedStartLaminarFactor(xiOverX: Double) throws -> Estimate`

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Inputs:** - `xi_over_x`: unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.

### unheatedStartTurbulentFactor

`unheatedStartTurbulentFactor(xiOverX: Double) throws -> Estimate`

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Inputs:** - `xi_over_x`: unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.

### vdiLaminarMeanNusseltT

`vdiLaminarMeanNusseltT(re: Double, pr: Double, dOverL: Double) throws -> Estimate`

**In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

**Inputs:** - `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 0.1 to 1 000.
- `d_over_l`: inner diameter divided by tube length; finite and at least zero.

**Result:** An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero.

### whitakerSphereNusselt

`whitakerSphereNusselt(re: Double, pr: Double, viscosityRatio: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

**Inputs:** - `re`: Reynolds number, based on the sphere diameter. Must be finite and greater than 0. Good range: 3.5 to 76 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.71 to 380.
- `viscosity_ratio`: viscosity of the stream divided by viscosity at the wall. Must be finite and greater than 0. Good range: 1 to 3.2.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### zuberCriticalHeatFlux

`zuberCriticalHeatFlux(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, constant: Double) throws -> Estimate`

**In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

**Inputs:** The `Saturation` value (rl, rv, hfg and st are used), gravity g [m/s²] and the constant C (dimensionless, above 0).

**Result:** Critical heat flux [W/m²].

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

### zukauskasCylinderNusselt

`zukauskasCylinderNusselt(re: Double, pr: Double, prWall: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

**Inputs:** - `re`: Reynolds number, based on the cylinder diameter. Must be finite and greater than 0. Good range: 1 to 1 000 000.
- `pr`: Prandtl number of the stream. Must be finite and greater than 0. Good range: 0.7 to 500.
- `pr_wall`: Prandtl number at the wall temperature. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `re`, `pr` or `pr_wall` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### zukauskasRowCorrection

`zukauskasRowCorrection(layout: Int32, rows: UInt32) throws -> Estimate`

**In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

**Inputs:** - `layout`: `TubeLayout::Aligned` or `TubeLayout::Staggered`.
- `rows`: the number of tube rows along the flow. A whole number from 1 to 4 294 967 295 (the `u32` limit); no unit. With 20 or more, the factor is 1.

**Result:** An Estimate with the factor (dimensionless, 1 or less). It has no range flag.

**It fails when:** `rows` is 0.

### zukauskasTubeBankNusselt

`zukauskasTubeBankNusselt(layout: Int32, re: Double, pr: Double, prWall: Double, stOverSl: Double) throws -> Estimate`

**In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

**Inputs:** - `layout`: `TubeLayout::Aligned` (tubes in straight lines) or `TubeLayout::Staggered` (tubes in a zigzag).
- `re`: Reynolds number, based on the tube diameter and the largest velocity in the bank. Must be finite and greater than 0. Good range: 10 to 2 000 000.
- `pr`: Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 500.
- `pr_wall`: Prandtl number at the wall. Must be finite and greater than 0.
- `st_over_sl`: the pitch across the flow divided by the pitch along the flow. Must be finite and greater than 0. For aligned tubes, 0.7 or more.

**Result:** An Estimate with the mean Nusselt number for a bank of 20 rows or more.

**It fails when:** `re`, `pr`, `pr_wall` or `st_over_sl` is not finite or is not greater than 0, or when the result is not a finite positive number.


Not in this language: abs, batch_kernel, cbrt, checked, exact, exp, exp_m1, flat_plate_laminar_local_nusselt_batch, from_f64, in_range, is_finite, is_nan, ln, ln_1p, new, petukhov_nusselt_batch, powf, richardson_number_batch, sqrt, std_dev, to_f64, value, zuber_large_plate_constant

<!-- swift-sections:end -->

## Release notes

No release yet. The package is built from this repository.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
