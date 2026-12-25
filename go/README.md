# htconv, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/ht-conv.svg)](https://pkg.go.dev/ricemath.com/ht-conv)

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-conv/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-ht-conv/blob/main/cobol/README.md)

This library helps you estimate how well heat moves between a surface and a fluid.
A fluid is a gas or a liquid, such as air or water.
Heat moves by convection when the fluid flows past the surface.
Engineers use these estimates to choose the size of pipes, heaters, and coolers.
For example, you can estimate how well hot water gives heat to a pipe wall.
You supply numbers that describe the flow, the fluid, and the shape.
The library returns a value and warns you when an input is outside the range of its formula.

`htconv` is the Go package of the library `ricemath-ht-conv`. It is pure Go and uses the standard library only.

## Install

Install version 0.1.2 with `go get ricemath.com/ht-conv@v0.1.2`. To build it from a checkout of the repository instead:

```sh
git clone https://github.com/ricemath/ricemath-ht-conv.git
cd ricemath-ht-conv/go
go build ./...
go test ./...
```

- Go version: 1.24 or later. The `go` line in [go.mod](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/go.mod) names it.
- Platforms: any platform that Go supports. The package needs no cgo and no other module.
- To use the package in your own program, work inside the module `ricemath.com/ht-conv` in the `go/` folder of the checkout.

Import line:

```go
import htconv "ricemath.com/ht-conv"
```

## Quick start

This program gets a result. The flag `ra` means that the input `ra` is outside the good range of the formula, so the value is an extrapolation.

```go
package main

import (
	"fmt"

	htconv "ricemath.com/ht-conv"
)

func main() {
	estimate, err := htconv.ConcentricCylindersConductivityRatio(100.0, 0.01, 1.0000000000000002)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("conductivity ratio: %.10g; in range: %t; flag: %s\n", estimate.Value, estimate.InRange(), estimate.OutOfRange)
}
```

```text
conductivity ratio: 3.44887794e-05; in range: false; flag: ra
```

This program shows an error. A Reynolds number of 0 is not valid.

```go
package main

import (
	"errors"
	"fmt"

	htconv "ricemath.com/ht-conv"
)

func main() {
	_, err := htconv.DittusBoelterNusselt(0.0, 0.7, htconv.HeatFlowToFluid)
	fmt.Printf("invalid input: %t\n", errors.Is(err, htconv.ErrInvalidInput))
	var invalid *htconv.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("field: %s; reason: %s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("error: %v\n", err)
}
```

```text
invalid input: true
field: re; reason: must be finite and greater than 0
error: invalid input re: must be finite and greater than 0
```

## Functions

Every function takes dimensionless numbers (and a few enum or integer values) and returns a result and an `error`. Each function is generic: `T` is `float64` or `float32`. Go infers `T` from typed arguments. Untyped constants give `float64`.

| Function or method | What it does |
|---|---|
| [`ConcentricCylindersConductivityRatio`](#concentriccylindersconductivityratio) | Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. |
| [`ConcentricSpheresConductivityRatio`](#concentricspheresconductivityratio) | Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. |
| [`ChurchillBernsteinCylinderNusselt`](#churchillbernsteincylindernusselt) | Tells you how well heat moves between a round rod and a fluid that flows across it. |
| [`ZukauskasCylinderNusselt`](#zukauskascylindernusselt) | Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. |
| [`WhitakerSphereNusselt`](#whitakerspherenusselt) | Tells you how well heat moves between a ball and a fluid that flows past it. |
| [`FandCylinderNusselt`](#fandcylindernusselt) | Tells you how well heat moves between a round pipe and fluid flowing across it. |
| [`PerkinsLeppertCylinderNusselt`](#perkinsleppertcylindernusselt) | Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. |
| [`SanitjaiGoldsteinCylinderNusselt`](#sanitjaigoldsteincylindernusselt) | Tells you how well heat moves between a pipe and fluid flowing across it. |
| [`HollandsHorizontalEnclosureNusselt`](#hollandshorizontalenclosurenusselt) | Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. |
| [`GlobeDropkinHorizontalEnclosureNusselt`](#globedropkinhorizontalenclosurenusselt) | Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. |
| [`CattonVerticalEnclosureNusselt`](#cattonverticalenclosurenusselt) | Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. |
| [`MacgregorEmeryVerticalEnclosureNusselt`](#macgregoremeryverticalenclosurenusselt) | Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. |
| [`FlatPlateLaminarLocalNusselt`](#flatplatelaminarlocalnusselt) | Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. |
| [`FlatPlateLaminarAverageNusselt`](#flatplatelaminaraveragenusselt) | Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. |
| [`FlatPlateTurbulentLocalNusselt`](#flatplateturbulentlocalnusselt) | Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. |
| [`FlatPlateMixedAverageNusselt`](#flatplatemixedaveragenusselt) | Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. |
| [`ChurchillOzoeFlatPlateLocalNusselt`](#churchillozoeflatplatelocalnusselt) | Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. |
| [`FlatPlateLaminarHeatFluxLocalNusselt`](#flatplatelaminarheatfluxlocalnusselt) | Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. |
| [`FlatPlateTurbulentHeatFluxLocalNusselt`](#flatplateturbulentheatfluxlocalnusselt) | Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. |
| [`ChurchillOzoeHeatFluxLocalNusselt`](#churchillozoeheatfluxlocalnusselt) | Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. |
| [`UnheatedStartLaminarFactor`](#unheatedstartlaminarfactor) | Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. |
| [`UnheatedStartTurbulentFactor`](#unheatedstartturbulentfactor) | Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. |
| [`HorizontalPlateUpperHotNusselt`](#horizontalplateupperhotnusselt) | Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. |
| [`HorizontalPlateLowerHotNusselt`](#horizontalplatelowerhotnusselt) | Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. |
| [`SiederTateTurbulentNusselt`](#siedertateturbulentnusselt) | Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. |
| [`ColburnNusselt`](#colburnnusselt) | Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. |
| [`PetukhovNusselt`](#petukhovnusselt) | Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. |
| [`SebanShimazakiNusselt`](#sebanshimazakinusselt) | Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. |
| [`SkupinskiNusselt`](#skupinskinusselt) | Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. |
| [`LyonNusselt`](#lyonnusselt) | Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. |
| [`HausenNusselt`](#hausennusselt) | Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. |
| [`SiederTateLaminarNusselt`](#siedertatelaminarnusselt) | Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. |
| [`VdiLaminarMeanNusseltT`](#vdilaminarmeannusseltt) | Tells you the mean heat transfer in a short tube with smooth flow. |
| [`ShahEntryMeanNusseltT`](#shahentrymeannusseltt) | Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. |
| [`ShahLondonRectangularNusseltT`](#shahlondonrectangularnusseltt) | Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. |
| [`ShahLondonRectangularNusseltH1`](#shahlondonrectangularnusselth1) | Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. |
| [`RectangularHydraulicDiameter`](#rectangularhydraulicdiameter) | Tells you which length to use for flow and heat transfer numbers in a rectangular duct. |
| [`DittusBoelterNusselt`](#dittusboelternusselt) | Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. |
| [`GnielinskiNusselt`](#gnielinskinusselt) | Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. |
| [`PetukhovFrictionFactor`](#petukhovfrictionfactor) | Tells you the Darcy friction factor of a smooth tube. |
| [`HaalandFrictionFactor`](#haalandfrictionfactor) | Tells you how much a rough pipe resists the fluid flowing through it. |
| [`SwameeJainFrictionFactor`](#swameejainfrictionfactor) | Tells you how much a rough pipe resists the fluid flowing through it. |
| [`ColebrookFrictionFactor`](#colebrookfrictionfactor) | Tells you how much a rough pipe resists the fluid flowing through it. |
| [`ChurchillChuVerticalPlateNusselt`](#churchillchuverticalplatenusselt) | Tells you how well heat moves between a tall wall and the still air or liquid next to it. |
| [`ChurchillChuVerticalPlateLaminarNusselt`](#churchillchuverticalplatelaminarnusselt) | Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. |
| [`ChurchillChuHorizontalCylinderNusselt`](#churchillchuhorizontalcylindernusselt) | Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. |
| [`ChurchillSphereNaturalNusselt`](#churchillspherenaturalnusselt) | Tells you how well heat moves between a ball and the still fluid around it. |
| [`MixedConvectionNusselt`](#mixedconvectionnusselt) | Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. |
| [`RichardsonNumber`](#richardsonnumber) | Tells you whether natural flow matters next to a forced flow. |
| [`PopielChurchillVerticalCylinderNusselt`](#popielchurchillverticalcylindernusselt) | Tells you how well heat moves between an upright pipe and still fluid around it. |
| [`KuehnGoldsteinHorizontalCylinderNusselt`](#kuehngoldsteinhorizontalcylindernusselt) | Tells you how well heat moves between a horizontal pipe and still fluid around it. |
| [`ZukauskasTubeBankNusselt`](#zukauskastubebanknusselt) | Tells you how well heat moves in a bank of tubes with a fluid that flows across them. |
| [`ZukauskasRowCorrection`](#zukauskasrowcorrection) | Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. |
| [`TubeBankMaxVelocityRatio`](#tubebankmaxvelocityratio) | Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. |
| [`InRange`](#inrange) | Tells you whether the formula was used within its stated input range. |
| [`Checked`](#checked) | Gives you the value only when the estimate has no range warning. |

Not in this language: from_f64, to_f64, abs, sqrt, cbrt, powf, exp, exp_m1, ln, ln_1p, is_nan, is_finite, batch_kernel, flat_plate_laminar_local_nusselt_batch, richardson_number_batch, petukhov_nusselt_batch, new, exact, value, std_dev, dittus_boelter_nusselt_u, dittus_boelter_nusselt_propagate

## Boiling and film condensation

The package has `RohsenowHeatFlux`, `RohsenowExcessTemperature`, `ZuberLargePlateConstant`, `ZuberCriticalHeatFlux`, `InclinedPlateGravity`, `NusseltFilmThickness`, `NusseltFilmLocalCoefficient`, `NusseltFilmCondensationPlate`, `CondensateFlowPerWidth` and `FilmReynoldsNumber`. They are written in Go from the Rust code. The units are SI: the plain call comes first, and the fluid is a `Saturation[T]` value with seven properties (liquid and vapour density, liquid viscosity, conductivity and heat capacity, latent heat and surface tension). A result is an `Estimate[T]`; above a film Reynolds number of 30, `OutOfRange` is `"film_reynolds_number"`. A bad input gives an `*InvalidInputError` that names the argument. The meaning of each function is in [the function list](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/functions.md#boiling-and-film-condensation).

```go
water := htconv.Saturation[float64]{LiquidDensity: 960, VapourDensity: 0.5, LiquidViscosity: 0.000244140625,
	LiquidConductivity: 0.625, LiquidHeatCapacity: 4224, LatentHeat: 2257000, SurfaceTension: 0.0625}
q, err := htconv.RohsenowHeatFlux(water, 9.81, 0.013, 1.0, 10.0)
fmt.Printf("%.12g %v\n", q.Value, err)
```

```text
142031.200358 <nil>
```

The test `ExampleRohsenowHeatFlux` in `go/phase_change_test.go` checks this output.

The batch functions are in the Rust library only.

The Rust crate has number operations for its own use. In Go, the package keeps them private. Go has its own `math` package.

Other names in the package:

| Name | Meaning |
|---|---|
| `Float` | Generic floating-point width: `float32` or `float64`. |
| `Estimate[T]` | A value with an applicability flag. Methods: `InRange`, `Checked`. |
| `HeatFlow` | Heat direction for Dittus-Boelter: `HeatFlowToFluid`, `HeatFlowFromFluid`. |
| `TubeLayout` | Tube-bank geometry: `TubeLayoutAligned`, `TubeLayoutStaggered`. |
| `Version` | The version of the library, a string constant. |

### `RohsenowHeatFlux`

**In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

**Call:** `htconv.RohsenowHeatFlux(water, 9.81, 0.013, 1.0, 10.0)`. The fluid is a `Saturation[T]` value.

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the constant Csf (dimensionless, for water on copper 0.013, on nickel 0.006, on polished stainless steel 0.0132); the exponent n (1.0 for water, 1.7 for other fluids as a rule); and the excess temperature |Tw - Tsat| [K].

**Result:** Heat flux [W/m²]; it is 8 times larger when the excess temperature doubles. An `Estimate[T]` and an `error`.

**Errors:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. The error is `*InvalidInputError`.

**Method:** The Rohsenow correlation q = ml hfg sqrt(g (rl - rv)/st) (cpl dT/(Csf hfg Prl^n))^3.

### `RohsenowExcessTemperature`

**In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

**Call:** `htconv.RohsenowExcessTemperature(water, 9.81, 0.013, 1.0, 5.0e5)`. The fluid is a `Saturation[T]` value.

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; Csf; n; and the heat flux q [W/m²].

**Result:** Excess temperature [K]. An `Estimate[T]` and an `error`.

**Errors:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. The error is `*InvalidInputError`.

**Method:** The cube root of the Rohsenow correlation.

### `ZuberLargePlateConstant`

**In plain words:** Gives the number pi/24, about 0.1309, of the critical heat flux theory for a large flat plate.

**Call:** `htconv.ZuberLargePlateConstant[float64]()`. The fluid is a `Saturation[T]` value.

**Inputs:** None.

**Result:** The constant, dimensionless. A bare `T`.

**Errors:** It does not fail. The error is `*InvalidInputError`.

**Method:** The value pi/24.

### `ZuberCriticalHeatFlux`

**In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

**Call:** `htconv.ZuberCriticalHeatFlux(water, 9.81, 0.131)`. The fluid is a `Saturation[T]` value.

**Inputs:** The `Saturation` value (rl, rv, hfg and st are used), gravity g [m/s²] and the constant C (dimensionless, above 0).

**Result:** Critical heat flux [W/m²]. An `Estimate[T]` and an `error`.

**Errors:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. The error is `*InvalidInputError`.

**Method:** q = C hfg sqrt(rv) (st g (rl - rv))^(1/4), with C = pi/24 for a large flat plate.

### `InclinedPlateGravity`

**In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

**Call:** `htconv.InclinedPlateGravity(9.81, 0.5)`. The fluid is a `Saturation[T]` value.

**Inputs:** Gravity g [m/s²] above 0 and the angle from the vertical in radians, from 0 up to but not including pi/2.

**Result:** Effective gravity [m/s²]. An `Estimate[T]` and an `error`.

**Errors:** The angle is outside its range or g is not above 0. The error is `*InvalidInputError`.

**Method:** g cos(angle).

### `NusseltFilmThickness`

**In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

**Call:** `htconv.NusseltFilmThickness(water, 9.81, 0.5, 10.0)`. The fluid is a `Saturation[T]` value.

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the distance x [m]; and the excess temperature [K].

**Result:** Film thickness [m]. An `Estimate[T]` and an `error`.

**Errors:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. The error is `*InvalidInputError`.

**Method:** d = (4 ml kl dT x/(g rl (rl - rv) hfg))^(1/4).

### `NusseltFilmLocalCoefficient`

**In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

**Call:** `htconv.NusseltFilmLocalCoefficient(water, 9.81, 0.5, 10.0)`. The fluid is a `Saturation[T]` value.

**Inputs:** The same arguments as the film thickness.

**Result:** Local coefficient [W/(m² K)]. An `Estimate[T]` and an `error`.

**Errors:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. The error is `*InvalidInputError`.

**Method:** h = kl/d with the Nusselt film thickness.

### `NusseltFilmCondensationPlate`

**In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

**Call:** `htconv.NusseltFilmCondensationPlate(water, 9.81, 0.5, 10.0)`. The fluid is a `Saturation[T]` value.

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; plate length L [m]; and the excess temperature [K].

**Result:** Mean coefficient [W/(m² K)], with a range flag above film Reynolds number 30. An `Estimate[T]` and an `error`.

**Errors:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. The error is `*InvalidInputError`.

**Method:** h = (4/3) kl/d(L) = 0.9428 (g rl (rl - rv) hfg kl^3/(ml L dT))^(1/4).

### `CondensateFlowPerWidth`

**In plain words:** Tells how much liquid runs off one metre of plate width.

**Call:** `htconv.CondensateFlowPerWidth(5000.0, 10.0, 0.5, 2257000.0)`. The fluid is a `Saturation[T]` value.

**Inputs:** The mean coefficient [W/(m² K)], the excess temperature [K], the length [m] and the latent heat [J/kg], all above 0.

**Result:** Flow [kg/(s m)]. An `Estimate[T]` and an `error`.

**Errors:** An argument is not finite and above 0. The error is `*InvalidInputError`.

**Method:** flow = h dT L/hfg.

### `FilmReynoldsNumber`

**In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

**Call:** `htconv.FilmReynoldsNumber(0.01, 0.000244140625)`. The fluid is a `Saturation[T]` value.

**Inputs:** The flow per metre of width [kg/(s m)] and the liquid viscosity [Pa s], both above 0.

**Result:** Reynolds number, dimensionless, with a range flag above 30. An `Estimate[T]` and an `error`.

**Errors:** An argument is not finite and above 0. The error is `*InvalidInputError`.

**Method:** Re = 4 flow/ml.

### `ConcentricCylindersConductivityRatio`

- **In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

- **Call:** `func ConcentricCylindersConductivityRatio[T Float](ra, pr, diameterRatio T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.ConcentricCylindersConductivityRatio[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `T` | none (dimensionless) | Rayleigh number, based on the gap width. | Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_c`, not this input directly; see below. |
| `pr` | `T` | none (dimensionless) | Prandtl number. | Must be finite and greater than 0. |
| `diameterRatio` | `T` | none (dimensionless) | outer diameter divided by inner diameter. | Must be finite and greater than 1. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).
- **Errors:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.ConcentricCylindersConductivityRatio(100000.0, 0.7, 2.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
3.475797018 "" <nil>
```

- **Method:** Uses the Raithby-Hollands cylinder formula with an effective Rayleigh number.

With `r = diameter_ratio`, `x = (r - 1) / 2`, and `s = 1 + r^(-3/5)`,
`Ra_c = ln(r)^4 * ra / (x^3 * s^5)`.
The validity range is 100 to 10^7 for `Ra_c`; the flag names `ra`.

### `ConcentricSpheresConductivityRatio`

- **In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

- **Call:** `func ConcentricSpheresConductivityRatio[T Float](ra, pr, diameterRatio T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.ConcentricSpheresConductivityRatio[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `T` | none (dimensionless) | Rayleigh number, based on the gap width. | Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_s`, not this input directly; see below. |
| `pr` | `T` | none (dimensionless) | Prandtl number. | Must be finite and greater than 0. |
| `diameterRatio` | `T` | none (dimensionless) | outer diameter divided by inner diameter. | Must be finite and greater than 1. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).
- **Errors:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.ConcentricSpheresConductivityRatio(100000.0, 0.7, 2.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
3.029985653 "" <nil>
```

- **Method:** Uses the Raithby-Hollands sphere formula with an effective Rayleigh number.

With `r = diameter_ratio`, `x = (r - 1) / 2`, and `s = 1 + r^(-7/5)`,
`Ra_s = x * ra / (r^4 * s^5)`.
The validity range is 100 to 10^4 for `Ra_s`; the flag names `ra`.

### `ChurchillBernsteinCylinderNusselt`

- **In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

- **Call:** `func ChurchillBernsteinCylinderNusselt[T Float](re, pr T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.ChurchillBernsteinCylinderNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number, based on the cylinder diameter. | Must be finite and greater than 0. |
| `pr` | `T` | none (dimensionless) | Prandtl number. | Must be finite and greater than 0. Good range: `re` times `pr` must be 0.2 or more. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2.
- **Errors:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.ChurchillBernsteinCylinderNusselt(10000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
53.32778867 "" <nil>
```

- **Method:** Uses the Churchill and Bernstein formula, which fits all flow speeds with one curve.

### `ZukauskasCylinderNusselt`

- **In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

- **Call:** `func ZukauskasCylinderNusselt[T Float](re, pr, prWall T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.ZukauskasCylinderNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number, based on the cylinder diameter. | Must be finite and greater than 0. Good range: 1 to 1 000 000. |
| `pr` | `T` | none (dimensionless) | Prandtl number of the stream. | Must be finite and greater than 0. Good range: 0.7 to 500. |
| `prWall` | `T` | none (dimensionless) | Prandtl number at the wall temperature. | Must be finite and greater than 0. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the mean Nusselt number.
- **Errors:** `re`, `pr` or `pr_wall` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.ZukauskasCylinderNusselt(10000.0, 0.7, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
57.23472794 "" <nil>
```

- **Method:** Multiplies a constant, a power of the Reynolds number and a power of the Prandtl number, taken from a table for the flow range, and a factor for `pr` over `pr_wall`.

### `WhitakerSphereNusselt`

- **In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

- **Call:** `func WhitakerSphereNusselt[T Float](re, pr, viscosityRatio T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.WhitakerSphereNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number, based on the sphere diameter. | Must be finite and greater than 0. Good range: 3.5 to 76 000. |
| `pr` | `T` | none (dimensionless) | Prandtl number. | Must be finite and greater than 0. Good range: 0.71 to 380. |
| `viscosityRatio` | `T` | none (dimensionless) | viscosity of the stream divided by viscosity at the wall. | Must be finite and greater than 0. Good range: 1 to 3.2. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the mean Nusselt number.
- **Errors:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.WhitakerSphereNusselt(10000.0, 0.7, 1.1)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
62.24683687 "pr" <nil>
```

- **Method:** Uses the Whitaker formula: 2 plus a sum of two powers of the Reynolds number, times a power of the Prandtl number and a power of the viscosity ratio.

### `FandCylinderNusselt`

- **In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

- **Call:** `func FandCylinderNusselt[T Float](re, pr T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.FandCylinderNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 0.1 to 100 000. | none stated |
| `pr` | `T` | none (dimensionless) | Prandtl number; finite and greater than zero. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number (no unit). It is the mean around the cylinder.
- **Errors:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.FandCylinderNusselt(1000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
17.38180763 "" <nil>
```

- **Method:** Uses the Fand cylinder formula.

### `PerkinsLeppertCylinderNusselt`

- **In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

- **Call:** `func PerkinsLeppertCylinderNusselt[T Float](re, pr, viscosityRatio T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.PerkinsLeppertCylinderNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 120 000. | none stated |
| `pr` | `T` | none (dimensionless) | Prandtl number; finite and greater than zero. Validity range: 1 to 7. | none stated |
| `viscosityRatio` | `T` | none (dimensionless) | viscosity in the main flow divided by viscosity at the wall; finite and greater than zero. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number (no unit). It is the mean around the cylinder.
- **Errors:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.PerkinsLeppertCylinderNusselt(10000.0, 0.7, 1.1)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
74.27621267 "pr" <nil>
```

- **Method:** Uses the Perkins-Leppert formula with the free-stream to wall viscosity ratio.

### `SanitjaiGoldsteinCylinderNusselt`

- **In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

- **Call:** `func SanitjaiGoldsteinCylinderNusselt[T Float](re, pr T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.SanitjaiGoldsteinCylinderNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 90 000. | none stated |
| `pr` | `T` | none (dimensionless) | Prandtl number; finite and greater than zero. Validity range: 0.7 to 176. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number (no unit). It is the mean around the cylinder.
- **Errors:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.SanitjaiGoldsteinCylinderNusselt(10000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
58.58173303 "" <nil>
```

- **Method:** Uses the Sanitjai-Goldstein formula with a stable exponential term.

### `HollandsHorizontalEnclosureNusselt`

- **In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

- **Call:** `func HollandsHorizontalEnclosureNusselt[T Float](ra T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.HollandsHorizontalEnclosureNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `T` | none (dimensionless) | Rayleigh number, based on the gap between the plates. | Must be finite and 0 or more. Good range: 100 000 or less. Below about 1 708 the result is 1 (heat moves only by conduction). |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number.
- **Errors:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.HollandsHorizontalEnclosureNusselt(100000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
3.994360102 "" <nil>
```

- **Method:** Uses the Hollands formula, a sum of terms in the Rayleigh number.

### `GlobeDropkinHorizontalEnclosureNusselt`

- **In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

- **Call:** `func GlobeDropkinHorizontalEnclosureNusselt[T Float](ra, pr T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.GlobeDropkinHorizontalEnclosureNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `T` | none (dimensionless) | Rayleigh number, based on the gap between the plates. | Must be finite and 0 or more. Good range: 300 000 to 7 000 000 000. |
| `pr` | `T` | none (dimensionless) | Prandtl number. | Must be finite and greater than 0. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number.
- **Errors:** `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0, or when `ra` is 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.GlobeDropkinHorizontalEnclosureNusselt(100000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
3.119270316 "ra" <nil>
```

- **Method:** Multiplies 0.069, the cube root of the Rayleigh number and the Prandtl number to the power 0.074.

### `CattonVerticalEnclosureNusselt`

- **In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

- **Call:** `func CattonVerticalEnclosureNusselt[T Float](ra, pr, hOverL T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.CattonVerticalEnclosureNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `T` | none (dimensionless) | Rayleigh number, based on the gap between the plates. | Must be finite and 0 or more. Good range: `ra` at most 10^10 and `ra * pr / (0.2 + pr)` at least 1 000. |
| `pr` | `T` | none (dimensionless) | Prandtl number. | Must be finite and greater than 0. Good range: 0.001 to 100 000. |
| `hOverL` | `T` | none (dimensionless) | height of the layer divided by the gap. | Must be finite and greater than 0. Good range: 1 to 10. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number.
- **Errors:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.CattonVerticalEnclosureNusselt(100000.0, 0.7, 10.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
2.896424613 "" <nil>
```

- **Method:** Uses the Catton formula, which joins a low-flow and a high-flow form.

### `MacgregorEmeryVerticalEnclosureNusselt`

- **In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

- **Call:** `func MacgregorEmeryVerticalEnclosureNusselt[T Float](ra, pr, hOverL T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.MacgregorEmeryVerticalEnclosureNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `T` | none (dimensionless) | Rayleigh number, based on the gap between the plates. | Must be finite and 0 or more. Good range: 10 000 to 10 000 000. |
| `pr` | `T` | none (dimensionless) | Prandtl number. | Must be finite and greater than 0. Good range: 1 to 20 000. |
| `hOverL` | `T` | none (dimensionless) | height of the layer divided by the gap. | Must be finite and greater than 0. Good range: 10 to 40. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number.
- **Errors:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.MacgregorEmeryVerticalEnclosureNusselt(100000.0, 0.7, 10.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
3.727266679 "pr" <nil>
```

- **Method:** Multiplies a constant, a power of the Rayleigh number, a power of the Prandtl number and a power of the height over gap.

### `FlatPlateLaminarLocalNusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

- **Call:** `func FlatPlateLaminarLocalNusselt[T Float](re, pr T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.FlatPlateLaminarLocalNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number at the spot, based on the distance from the front edge of the plate. | Must be finite and greater than 0. Good range: 500 000 or less. |
| `pr` | `T` | none (dimensionless) | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: 0.6 or more. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the local Nusselt number.
- **Errors:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.FlatPlateLaminarLocalNusselt(50000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
65.91573502 "" <nil>
```

- **Method:** Multiplies 0.332, the square root of the Reynolds number and the cube root of the Prandtl number.

### `FlatPlateLaminarAverageNusselt`

- **In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

- **Call:** `func FlatPlateLaminarAverageNusselt[T Float](re, pr T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.FlatPlateLaminarAverageNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number based on the plate length. | Must be finite and greater than 0. Good range: 500 000 or less. |
| `pr` | `T` | none (dimensionless) | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: 0.6 or more. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the mean Nusselt number of the plate.
- **Errors:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.FlatPlateLaminarAverageNusselt(50000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
131.83147 "" <nil>
```

- **Method:** Multiplies 0.664, the square root of the Reynolds number and the cube root of the Prandtl number.

### `FlatPlateTurbulentLocalNusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

- **Call:** `func FlatPlateTurbulentLocalNusselt[T Float](re, pr T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.FlatPlateTurbulentLocalNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number at the spot, based on the distance from the front edge. | Must be finite and greater than 0. Good range: 500 000 to 100 000 000. |
| `pr` | `T` | none (dimensionless) | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: 0.6 to 60. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the local Nusselt number.
- **Errors:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.FlatPlateTurbulentLocalNusselt(1000000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
1658.279471 "" <nil>
```

- **Method:** Multiplies 0.0296, the Reynolds number to the power 0.8 and the cube root of the Prandtl number.

### `FlatPlateMixedAverageNusselt`

- **In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

- **Call:** `func FlatPlateMixedAverageNusselt[T Float](re, pr, reC T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.FlatPlateMixedAverageNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number based on the plate length. | Must be finite and greater than 0. Good range: from `re_c` up to 100 000 000. |
| `pr` | `T` | none (dimensionless) | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: 0.6 to 60. |
| `reC` | `T` | none (dimensionless) | Reynolds number where the flow turns rough. | Must be finite and greater than 0. Often 500 000. Good range: 100 000 to 3 000 000. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the mean Nusselt number of the plate.
- **Errors:** `re`, `pr` or `re_c` is not finite or is not greater than 0, or when the computed mean Nusselt number is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.FlatPlateMixedAverageNusselt(1000000.0, 0.7, 500000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
1299.197739 "" <nil>
```

- **Method:** Joins the smooth part and the rough part of the plate with one formula for the mean.

### `ChurchillOzoeFlatPlateLocalNusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

- **Call:** `func ChurchillOzoeFlatPlateLocalNusselt[T Float](re, pr T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.ChurchillOzoeFlatPlateLocalNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number at the spot, based on the distance from the front edge. | Must be finite and greater than 0. Good range: 500 000 or less. |
| `pr` | `T` | none (dimensionless) | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100.
- **Errors:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.ChurchillOzoeFlatPlateLocalNusselt(100000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
91.54300391 "" <nil>
```

- **Method:** Uses the Churchill and Ozoe formula, which fits all Prandtl numbers with one curve.

### `FlatPlateLaminarHeatFluxLocalNusselt`

- **In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

- **Call:** `func FlatPlateLaminarHeatFluxLocalNusselt[T Float](re, pr T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.FlatPlateLaminarHeatFluxLocalNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number on the distance from the front edge to the spot; finite and greater than zero. | none stated |
| `pr` | `T` | none (dimensionless) | Prandtl number at the film temperature; finite and greater than zero. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number (no unit). It describes the spot, not the mean over the plate.
- **Errors:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.FlatPlateLaminarHeatFluxLocalNusselt(50000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
89.93924085 "" <nil>
```

- **Method:** Multiplies 0.453 by the square root of Re and the cube root of Pr.

### `FlatPlateTurbulentHeatFluxLocalNusselt`

- **In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

- **Call:** `func FlatPlateTurbulentHeatFluxLocalNusselt[T Float](re, pr T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.FlatPlateTurbulentHeatFluxLocalNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number on the distance from the front edge to the spot; finite and greater than zero. | none stated |
| `pr` | `T` | none (dimensionless) | Prandtl number at the film temperature; finite and greater than zero. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number (no unit). It describes the spot, not the mean over the plate.
- **Errors:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.FlatPlateTurbulentHeatFluxLocalNusselt(1000000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
1725.507017 "" <nil>
```

- **Method:** Multiplies 0.0308 by Re to the power 0.8 and the cube root of Pr.

### `ChurchillOzoeHeatFluxLocalNusselt`

- **In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

- **Call:** `func ChurchillOzoeHeatFluxLocalNusselt[T Float](re, pr T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.ChurchillOzoeHeatFluxLocalNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number on the distance from the front edge to the spot; finite and greater than zero. | none stated |
| `pr` | `T` | none (dimensionless) | Prandtl number at the film temperature; finite and greater than zero. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number (no unit). It describes the spot, not the mean over the plate.
- **Errors:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.ChurchillOzoeHeatFluxLocalNusselt(100000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
127.4126131 "" <nil>
```

- **Method:** Uses the Churchill-Ozoe formula for a fixed heat flux.

### `UnheatedStartLaminarFactor`

- **In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

- **Call:** `func UnheatedStartLaminarFactor[T Float](xiOverX T) (T, error)`. `T` is `float64` or `float32`; for single precision write `htconv.UnheatedStartLaminarFactor[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xiOverX` | `T` | none (dimensionless) | unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit. | none stated |

- **Result:** `T` and an `error`. A factor with no unit, without an `Estimate` wrapper. Zero unheated length gives 1.
- **Errors:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
value, err := htconv.UnheatedStartLaminarFactor(0.5)
fmt.Println(value, err)
```

```text
1.351159717164716 <nil>
```

- **Method:** Uses the laminar unheated-start power correction.

### `UnheatedStartTurbulentFactor`

- **In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

- **Call:** `func UnheatedStartTurbulentFactor[T Float](xiOverX T) (T, error)`. `T` is `float64` or `float32`; for single precision write `htconv.UnheatedStartTurbulentFactor[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xiOverX` | `T` | none (dimensionless) | unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit. | none stated |

- **Result:** `T` and an `error`. A factor with no unit, without an `Estimate` wrapper. Zero unheated length gives 1.
- **Errors:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
value, err := htconv.UnheatedStartTurbulentFactor(0.5)
fmt.Println(value, err)
```

```text
1.0890348542862751 <nil>
```

- **Method:** Uses the turbulent unheated-start power correction.

### `HorizontalPlateUpperHotNusselt`

- **In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

- **Call:** `func HorizontalPlateUpperHotNusselt[T Float](ra T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.HorizontalPlateUpperHotNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `T` | none (dimensionless) | Rayleigh number, based on the plate area divided by the plate perimeter. | Must be finite and 0 or more. Good range: 10 000 to 10^11. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the mean Nusselt number.
- **Errors:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.HorizontalPlateUpperHotNusselt(1000000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
17.07629936 "" <nil>
```

- **Method:** Uses power laws of the Rayleigh number, one for the smooth range and one for the rough range.

### `HorizontalPlateLowerHotNusselt`

- **In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

- **Call:** `func HorizontalPlateLowerHotNusselt[T Float](ra T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.HorizontalPlateLowerHotNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `T` | none (dimensionless) | Rayleigh number, based on the plate area divided by the plate perimeter. | Must be finite and 0 or more. Good range: 100 000 to 10^10. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the mean Nusselt number.
- **Errors:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.HorizontalPlateLowerHotNusselt(1000000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
8.538149682 "" <nil>
```

- **Method:** Multiplies 0.27 and the fourth root of the Rayleigh number.

### `SiederTateTurbulentNusselt`

- **In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

- **Call:** `func SiederTateTurbulentNusselt[T Float](re, pr, viscosityRatio T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.SiederTateTurbulentNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 10 000 or more. |
| `pr` | `T` | none (dimensionless) | Prandtl number of the bulk fluid. | Must be finite and greater than 0. Good range: 0.7 to 16 700. |
| `viscosityRatio` | `T` | none (dimensionless) | viscosity of the bulk fluid divided by the viscosity at the wall. | Must be finite and greater than 0. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number.
- **Errors:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.SiederTateTurbulentNusselt(50000.0, 5.0, 1.1)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
268.7353171 "" <nil>
```

- **Method:** Multiplies 0.027, the Reynolds number to the power 0.8, the Prandtl number to the power one third and the viscosity ratio to the power 0.14.

### `ColburnNusselt`

- **In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

- **Call:** `func ColburnNusselt[T Float](re, pr T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.ColburnNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 10 000 or more. |
| `pr` | `T` | none (dimensionless) | Prandtl number. | Must be finite and greater than 0. Good range: 0.7 to 160. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number.
- **Errors:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.ColburnNusselt(50000.0, 5.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
225.8883541 "" <nil>
```

- **Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power one third.

### `PetukhovNusselt`

- **In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

- **Call:** `func PetukhovNusselt[T Float](re, pr, fd T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.PetukhovNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 10 000 to 5 000 000. |
| `pr` | `T` | none (dimensionless) | Prandtl number. | Must be finite and greater than 0. Good range: 0.5 to 2 000. |
| `fd` | `T` | none (dimensionless) | Darcy friction factor (not the Fanning factor). | Must be finite and greater than 0. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number.
- **Errors:** `re`, `pr` or `fd` is not finite or is not greater than 0, or the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.PetukhovNusselt(50000.0, 5.0, 0.021)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
282.6321717 "" <nil>
```

- **Method:** Uses the Petukhov formula, which is built from the friction factor, the Reynolds number and the Prandtl number.

### `SebanShimazakiNusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `func SebanShimazakiNusselt[T Float](pe T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.SebanShimazakiNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pe` | `T` | none (dimensionless) | Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number (no unit).
- **Errors:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.SebanShimazakiNusselt(1000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
11.27971608 "" <nil>
```

- **Method:** Uses the Seban-Shimazaki formula, 5 plus 0.025 times Pe to the power 0.8.

### `SkupinskiNusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `func SkupinskiNusselt[T Float](pe T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.SkupinskiNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pe` | `T` | none (dimensionless) | Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number (no unit).
- **Errors:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.SkupinskiNusselt(1000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
10.41978984 "" <nil>
```

- **Method:** Uses the Skupinski formula, 4.82 plus 0.0185 times Pe to the power 0.827.

### `LyonNusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `func LyonNusselt[T Float](pe T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.LyonNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pe` | `T` | none (dimensionless) | Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number (no unit).
- **Errors:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.LyonNusselt(1000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
13.27971608 "" <nil>
```

- **Method:** Uses the Lyon formula, 7 plus 0.025 times Pe to the power 0.8.

### `HausenNusselt`

- **In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

- **Call:** `func HausenNusselt[T Float](re, pr, dOverL T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.HausenNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 2 300 or less. |
| `pr` | `T` | none (dimensionless) | Prandtl number. | Must be finite and greater than 0. |
| `dOverL` | `T` | none (dimensionless) | inner diameter divided by tube length (both in the same unit). | Must be finite and 0 or more. With 0 you get the long-tube value 3.66. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the mean Nusselt number over the tube length.
- **Errors:** `re` or `pr` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.HausenNusselt(1000.0, 5.0, 0.01)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
5.8247778 "" <nil>
```

- **Method:** Adds an entry-length term to the long-tube value 3.66, as in the Hausen formula.

### `SiederTateLaminarNusselt`

- **In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

- **Call:** `func SiederTateLaminarNusselt[T Float](re, pr, dOverL, viscosityRatio T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.SiederTateLaminarNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 2 300 or less. |
| `pr` | `T` | none (dimensionless) | Prandtl number. | Must be finite and greater than 0. Good range: 0.48 to 16 700. |
| `dOverL` | `T` | none (dimensionless) | inner diameter divided by tube length. | Must be finite and 0 or more. |
| `viscosityRatio` | `T` | none (dimensionless) | bulk viscosity divided by wall viscosity. | Must be finite and greater than 0. Good range: 0.0044 to 9.75. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2.
- **Errors:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0, or when `d_over_l` is 0 (the formula gives no positive value). It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.SiederTateLaminarNusselt(1000.0, 5.0, 0.01, 1.1)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
6.944344459 "" <nil>
```

- **Method:** Multiplies 1.86, the cube root of the product of Reynolds number, Prandtl number and `d_over_l`, and the viscosity ratio to the power 0.14.

### `VdiLaminarMeanNusseltT`

- **In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

- **Call:** `func VdiLaminarMeanNusseltT[T Float](re, pr, dOverL T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.VdiLaminarMeanNusseltT[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300. | none stated |
| `pr` | `T` | none (dimensionless) | Prandtl number; finite and greater than zero. Validity range: 0.1 to 1 000. | none stated |
| `dOverL` | `T` | none (dimensionless) | inner diameter divided by tube length; finite and at least zero. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66.
- **Errors:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.VdiLaminarMeanNusseltT(1000.0, 5.0, 0.01)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
6.227453824 "" <nil>
```

- **Method:** Uses the VDI entry formula for a wall at a fixed temperature.

### `ShahEntryMeanNusseltT`

- **In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

- **Call:** `func ShahEntryMeanNusseltT[T Float](re, pr, dOverL T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.ShahEntryMeanNusseltT[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300. | none stated |
| `pr` | `T` | none (dimensionless) | Prandtl number; finite and greater than zero. | none stated |
| `dOverL` | `T` | none (dimensionless) | inner diameter divided by tube length; finite and at least zero. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657.
- **Errors:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.ShahEntryMeanNusseltT(1000.0, 5.0, 0.01)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
5.74971087 "" <nil>
```

- **Method:** Uses the three Shah entry formulas, selected by the inverse of the Graetz number.

### `ShahLondonRectangularNusseltT`

- **In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

- **Call:** `func ShahLondonRectangularNusseltT[T Float](aspect T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.ShahLondonRectangularNusseltT[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aspect` | `T` | none (dimensionless) | shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.
- **Errors:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.ShahLondonRectangularNusseltT(0.5)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
3.388736875 "" <nil>
```

- **Method:** Uses the Shah-London polynomial for this wall condition.

### `ShahLondonRectangularNusseltH1`

- **In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

- **Call:** `func ShahLondonRectangularNusseltH1[T Float](aspect T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.ShahLondonRectangularNusseltH1[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aspect` | `T` | none (dimensionless) | shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.
- **Errors:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.ShahLondonRectangularNusseltH1(0.5)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
4.125812203 "" <nil>
```

- **Method:** Uses the Shah-London polynomial for this wall condition.

### `RectangularHydraulicDiameter`

- **In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

- **Call:** `func RectangularHydraulicDiameter[T Float](width, height T) (T, error)`. `T` is `float64` or `float32`; for single precision write `htconv.RectangularHydraulicDiameter[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `T` | length; use one unit for both | duct width; finite and greater than zero. | none stated |
| `height` | `T` | length; use one unit for both | duct height; finite and greater than zero. | none stated |

- **Result:** `T` and an `error`. The hydraulic diameter in the same unit as the inputs, without an `Estimate` wrapper.
- **Errors:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
value, err := htconv.RectangularHydraulicDiameter(0.2, 0.1)
fmt.Println(value, err)
```

```text
0.13333333333333333 <nil>
```

- **Method:** Divides twice the width times the height by their sum.

### `DittusBoelterNusselt`

- **In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

- **Call:** `func DittusBoelterNusselt[T Float](re, pr T, heatFlow HeatFlow) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.DittusBoelterNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number of the flow, based on the inner diameter. | Must be finite and greater than 0. Good range: 10 000 or more. |
| `pr` | `T` | none (dimensionless) | Prandtl number of the fluid. | Must be finite and greater than 0. Good range: 0.6 to 160. |
| `heatFlow` | `htconv.HeatFlow` | none | `htconv.HeatFlowToFluid` if the wall heats the fluid, or `htconv.HeatFlowFromFluid` if the fluid gives heat to the wall. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number, based on the inner diameter.
- **Errors:** `re` or `pr` is not finite or is not greater than 0, or when the result is not a finite positive number. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.DittusBoelterNusselt(50000.0, 0.7, htconv.HeatFlowToFluid)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
114.5362752 "" <nil>
```

- **Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power 0.4 (heating) or 0.3 (cooling).

### `GnielinskiNusselt`

- **In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

- **Call:** `func GnielinskiNusselt[T Float](re, pr, fd T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.GnielinskiNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 3 000 to 5 000 000. |
| `pr` | `T` | none (dimensionless) | Prandtl number. | Must be finite and greater than 0. Good range: 0.5 to 2 000. |
| `fd` | `T` | none (dimensionless) | Darcy friction factor of the tube (not the Fanning factor). | Must be finite and greater than 0. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number.
- **Errors:** `re`, `pr` or `fd` is not finite or is not greater than 0, when `re` is 1 000 or less, or when the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.GnielinskiNusselt(10000.0, 5.0, 0.03)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
67.59913834 "" <nil>
```

- **Method:** Uses the Gnielinski formula, which is built from the friction factor, the Reynolds number minus 1 000, and the Prandtl number.

### `PetukhovFrictionFactor`

- **In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

- **Call:** `func PetukhovFrictionFactor[T Float](re T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.PetukhovFrictionFactor[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 3 000 to 5 000 000. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Darcy friction factor (dimensionless).
- **Errors:** `re` is not finite or is not greater than 0, or when 0.790 times the natural logarithm of `re`, minus 1.64, is not greater than zero. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.PetukhovFrictionFactor(50000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
0.02095764667 "" <nil>
```

- **Method:** Uses the Petukhov formula, one over the square of (0.790 times the natural logarithm of `re`, minus 1.64).

### `HaalandFrictionFactor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `func HaalandFrictionFactor[T Float](re, relRoughness T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.HaalandFrictionFactor[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8. | none stated |
| `relRoughness` | `T` | none (dimensionless) | wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Darcy friction factor (no unit).
- **Errors:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.HaalandFrictionFactor(50000.0, 0.001)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
0.02372950358 "" <nil>
```

- **Method:** Uses the explicit Haaland formula.

### `SwameeJainFrictionFactor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `func SwameeJainFrictionFactor[T Float](re, relRoughness T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.SwameeJainFrictionFactor[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number on the inner diameter; finite and greater than zero. Validity range: 5 000 to 10^8. | none stated |
| `relRoughness` | `T` | none (dimensionless) | wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0.000001 to 0.05. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Darcy friction factor (no unit).
- **Errors:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.SwameeJainFrictionFactor(50000.0, 0.001)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
0.02418090203 "" <nil>
```

- **Method:** Uses the explicit Swamee-Jain formula.

### `ColebrookFrictionFactor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `func ColebrookFrictionFactor[T Float](re, relRoughness T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.ColebrookFrictionFactor[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none (dimensionless) | Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8. | none stated |
| `relRoughness` | `T` | none (dimensionless) | wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Darcy friction factor (no unit).
- **Errors:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the solver does not converge within 50 steps. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.ColebrookFrictionFactor(50000.0, 0.001)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
0.02402078398 "" <nil>
```

- **Method:** Solves the Colebrook equation by Newton steps, starting from the Haaland estimate.

### `ChurchillChuVerticalPlateNusselt`

- **In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

- **Call:** `func ChurchillChuVerticalPlateNusselt[T Float](ra, pr T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.ChurchillChuVerticalPlateNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `T` | none (dimensionless) | Rayleigh number, based on the plate height and the film temperature. | Must be finite and 0 or more. Good range: 1 000 000 000 000 (10^12) or less. |
| `pr` | `T` | none (dimensionless) | Prandtl number. | Must be finite and greater than 0. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the mean Nusselt number.
- **Errors:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.ChurchillChuVerticalPlateNusselt(1000000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
16.53036688 "" <nil>
```

- **Method:** Uses the Churchill and Chu formula, one curve for the whole range of Rayleigh numbers.

### `ChurchillChuVerticalPlateLaminarNusselt`

- **In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

- **Call:** `func ChurchillChuVerticalPlateLaminarNusselt[T Float](ra, pr T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.ChurchillChuVerticalPlateLaminarNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `T` | none (dimensionless) | Rayleigh number, based on the plate height and the film temperature. | Must be finite and 0 or more. Good range: 1 000 000 000 (10^9) or less. |
| `pr` | `T` | none (dimensionless) | Prandtl number. | Must be finite and greater than 0. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the mean Nusselt number.
- **Errors:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.ChurchillChuVerticalPlateLaminarNusselt(1000000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
16.91595103 "" <nil>
```

- **Method:** Uses the laminar form of the Churchill and Chu formula.

### `ChurchillChuHorizontalCylinderNusselt`

- **In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

- **Call:** `func ChurchillChuHorizontalCylinderNusselt[T Float](ra, pr T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.ChurchillChuHorizontalCylinderNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `T` | none (dimensionless) | Rayleigh number, based on the cylinder diameter and the film temperature. | Must be finite and 0 or more. Good range: 10^12 or less. |
| `pr` | `T` | none (dimensionless) | Prandtl number. | Must be finite and greater than 0. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the mean Nusselt number.
- **Errors:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.ChurchillChuHorizontalCylinderNusselt(1000000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
14.51019085 "" <nil>
```

- **Method:** Uses the Churchill and Chu formula for a horizontal cylinder.

### `ChurchillSphereNaturalNusselt`

- **In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

- **Call:** `func ChurchillSphereNaturalNusselt[T Float](ra, pr T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.ChurchillSphereNaturalNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `T` | none (dimensionless) | Rayleigh number, based on the sphere diameter and the film temperature. | Must be finite and 0 or more. Good range: 10^11 or less. |
| `pr` | `T` | none (dimensionless) | Prandtl number. | Must be finite and greater than 0. Good range: 0.7 or more. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the mean Nusselt number.
- **Errors:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.ChurchillSphereNaturalNusselt(1000000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
16.34970734 "" <nil>
```

- **Method:** Uses the Churchill formula for a sphere: 2 plus a term in the Rayleigh number and the Prandtl number.

### `MixedConvectionNusselt`

- **In plain words:** Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.

- **Call:** `func MixedConvectionNusselt[T Float](nuForced, nuNatural, exponent T, assisting bool) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.MixedConvectionNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nuForced` | `T` | none (dimensionless) | Nusselt number from forced flow; finite and at least zero. | none stated |
| `nuNatural` | `T` | none (dimensionless) | Nusselt number from natural flow; finite and at least zero. Use the same surface and length scale for both numbers. | none stated |
| `exponent` | `T` | none (dimensionless) | combination power; finite and greater than zero. Validity range: 3 to 4. | none stated |
| `assisting` | `bool` | none | true if natural flow helps forced flow, false if it opposes it; no unit. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number (no unit). If `nu_forced` is zero, it returns the natural value for either direction.
- **Errors:** A number is not finite, either Nusselt number is negative, or the exponent is not greater than zero. With positive forced flow and opposing flow, it fails when the natural term is at least the forced term. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.MixedConvectionNusselt(20.0, 10.0, 3.0, true)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
20.80083823 "" <nil>
```

- **Method:** Combines the Nusselt numbers with a power sum for assisting flow or a power difference for opposing flow.

### `RichardsonNumber`

- **In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

- **Call:** `func RichardsonNumber[T Float](gr, re T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.RichardsonNumber[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gr` | `T` | none (dimensionless) | Grashof number; finite and at least zero. | none stated |
| `re` | `T` | none (dimensionless) | Reynolds number; finite and greater than zero. Use the same length scale and fluid properties for both. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Richardson number (no unit). The validity range for the result is 0.1 to 10.
- **Errors:** An input is not finite, `gr` is negative, or `re` is not greater than zero. A zero `gr` gives NoValue. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.RichardsonNumber(1000000.0, 1000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
1 "" <nil>
```

- **Method:** Divides the Grashof number by the square of the Reynolds number.

### `PopielChurchillVerticalCylinderNusselt`

- **In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

- **Call:** `func PopielChurchillVerticalCylinderNusselt[T Float](ra, pr, lOverD T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.PopielChurchillVerticalCylinderNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `T` | none (dimensionless) | Rayleigh number on the cylinder height; finite and greater than zero. Validity limit: at most 10^12. | none stated |
| `pr` | `T` | none (dimensionless) | Prandtl number at the film temperature; finite and greater than zero. Validity range: 0.01 to 100. | none stated |
| `lOverD` | `T` | none (dimensionless) | cylinder height divided by diameter; finite and greater than zero. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number (no unit). It uses cylinder height as its length.
- **Errors:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.PopielChurchillVerticalCylinderNusselt(1000000.0, 0.7, 5.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
20.57761039 "" <nil>
```

- **Method:** Multiplies the Churchill-Chu vertical plate value by the Popiel-Churchill curvature correction.

### `KuehnGoldsteinHorizontalCylinderNusselt`

- **In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

- **Call:** `func KuehnGoldsteinHorizontalCylinderNusselt[T Float](ra, pr T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.KuehnGoldsteinHorizontalCylinderNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | `T` | none (dimensionless) | Rayleigh number on the cylinder diameter; finite and greater than zero. | none stated |
| `pr` | `T` | none (dimensionless) | Prandtl number at the film temperature; finite and greater than zero. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the Nusselt number (no unit). It uses diameter as its length and has no range flag.
- **Errors:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.KuehnGoldsteinHorizontalCylinderNusselt(1000000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
13.61065344 "" <nil>
```

- **Method:** Uses the Kuehn-Goldstein formula with a scaled power sum to avoid overflow.

### `ZukauskasTubeBankNusselt`

- **In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

- **Call:** `func ZukauskasTubeBankNusselt[T Float](layout TubeLayout, re, pr, prWall, stOverSl T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.ZukauskasTubeBankNusselt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layout` | `htconv.TubeLayout` | none | `htconv.TubeLayoutAligned` (tubes in straight lines) or `htconv.TubeLayoutStaggered` (tubes in a zigzag). | none stated |
| `re` | `T` | none (dimensionless) | Reynolds number, based on the tube diameter and the largest velocity in the bank. | Must be finite and greater than 0. Good range: 10 to 2 000 000. |
| `pr` | `T` | none (dimensionless) | Prandtl number of the bulk fluid. | Must be finite and greater than 0. Good range: 0.7 to 500. |
| `prWall` | `T` | none (dimensionless) | Prandtl number at the wall. | Must be finite and greater than 0. |
| `stOverSl` | `T` | none (dimensionless) | the pitch across the flow divided by the pitch along the flow. | Must be finite and greater than 0. For aligned tubes, 0.7 or more. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the mean Nusselt number for a bank of 20 rows or more.
- **Errors:** `re`, `pr`, `pr_wall` or `st_over_sl` is not finite or is not greater than 0, or when the result is not a finite positive number. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.ZukauskasTubeBankNusselt(htconv.TubeLayoutStaggered, 10000.0, 0.7, 0.7, 1.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
77.32204626 "" <nil>
```

- **Method:** Multiplies a constant and a power of the Reynolds number, taken from a table for the layout, by a power of the Prandtl number and a factor for `pr` over `pr_wall`.

### `ZukauskasRowCorrection`

- **In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

- **Call:** `func ZukauskasRowCorrection[T Float](layout TubeLayout, rows uint32) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.ZukauskasRowCorrection[float32](...)`. `T` cannot be inferred from the arguments here, so write the type: `[float64]` or `[float32]`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layout` | `htconv.TubeLayout` | none | `htconv.TubeLayoutAligned` or `htconv.TubeLayoutStaggered`. | none stated |
| `rows` | `uint32` | none | the number of tube rows along the flow. A whole number from 1 to 4 294 967 295 (the `u32` limit); no unit. With 20 or more, the factor is 1. | none stated |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the factor (dimensionless, 1 or less). It has no range flag.
- **Errors:** `rows` is 0. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.ZukauskasRowCorrection[float64](htconv.TubeLayoutStaggered, 10)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
0.97 "" <nil>
```

- **Method:** Reads the factor from a table of row counts and interpolates in a straight line between the table points.

### `TubeBankMaxVelocityRatio`

- **In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

- **Call:** `func TubeBankMaxVelocityRatio[T Float](layout TubeLayout, stOverD, longitudinalPitch T) (Estimate[T], error)`. `T` is `float64` or `float32`; for single precision write `htconv.TubeBankMaxVelocityRatio[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layout` | `htconv.TubeLayout` | none | `htconv.TubeLayoutAligned` or `htconv.TubeLayoutStaggered`. | none stated |
| `stOverD` | `T` | none (dimensionless) | the pitch across the flow divided by the tube diameter. | Must be finite and greater than 1. |
| `longitudinalPitch` | `T` | none (dimensionless) | the pitch along the flow divided by the tube diameter. | Must be finite and greater than 0. For a staggered bank, the diagonal pitch must also be greater than 1 tube diameter. |

- **Result:** an `Estimate[T]` and an `error`. The field `Value` (type `T`, no unit) holds the result. The field `OutOfRange` (type `string`) is empty when all inputs are in their good range. Otherwise it names the first input outside its good range. An `Estimate` with the ratio of the largest speed to the approach speed (dimensionless). It has no range flag.
- **Errors:** `st_over_d` is not finite or is 1 or less, when `sl_over_d` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. It also fails if the computed result is not finite and greater than zero. The error is `*InvalidInputError` (test with `errors.Is(err, htconv.ErrInvalidInput)`) when an input is not valid. It is `*NoValueError` (test with `errors.Is(err, htconv.ErrNoValue)`) when the result is not a finite number greater than 0. Correct the input that the error names. On error, the estimate is the zero value.
- **Example:**

```go
estimate, err := htconv.TubeBankMaxVelocityRatio(htconv.TubeLayoutStaggered, 1.5, 1.2)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
```

```text
3 "" <nil>
```

- **Method:** Divides the pitch across the flow by the free gap, and for a staggered bank uses the smaller diagonal gap if it is the narrowest one.

### `InRange`

- **In plain words:** Tells you whether the formula was used within its stated input range. Use it before you rely on an estimate.

- **Call:** `func (e Estimate[T]) InRange() bool`. It is a method of `Estimate`.
- **Inputs:** none. The receiver is an `Estimate[T]`.
- **Result:** a `bool`. It is true when `OutOfRange` is empty.
- **Errors:** none.
- **Example:**

```go
estimate, _ := htconv.HorizontalPlateUpperHotNusselt(1.0)
fmt.Println(estimate.InRange())
```

```text
false
```

- **Method:** Checks whether `out_of_range` is absent.

### `Checked`

- **In plain words:** Gives you the value only when the estimate has no range warning. Use it when your program must stop on a value outside the stated range.

- **Call:** `func (e Estimate[T]) Checked() (T, error)`. It is a method of `Estimate`.
- **Inputs:** none. The receiver is an `Estimate[T]`.
- **Result:** the `Value` (type `T`) and an `error`. The value is the zero value when the error is set.
- **Errors:** `*OutOfRangeError` when `OutOfRange` is not empty; the field `Name` holds the input name. Test with `errors.Is(err, htconv.ErrOutOfRange)` or `errors.As`. Use inputs inside the good range, or accept the extrapolated value from `Value`.
- **Example:**

```go
estimate, _ := htconv.HorizontalPlateUpperHotNusselt(1.0)
value, err := estimate.Checked()
fmt.Println(value, err, errors.Is(err, htconv.ErrOutOfRange))
```

```text
0 ra is outside the validity range of the correlation true
```

- **Method:** Reads the range flag and returns either the stored value or an error.

### `StraightFinEfficiencyAdiabaticTip`

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Call:** `htconv.StraightFinEfficiencyAdiabaticTip(1.0)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

```go
value, err := htconv.StraightFinEfficiencyAdiabaticTip(1.0)
fmt.Printf("%.12g %v\n", value.Value, err)
```

```text
0.761594155956 <nil>
```

### `StraightFinEfficiencyConvectiveTip`

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Call:** `htconv.StraightFinEfficiencyConvectiveTip(1.0, 0.125)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

```go
value, err := htconv.StraightFinEfficiencyConvectiveTip(1.0, 0.125)
fmt.Printf("%.12g %v\n", value.Value, err)
```

```text
0.719580186121 <nil>
```

### `PinFinEfficiencyAdiabaticTip`

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Call:** `htconv.PinFinEfficiencyAdiabaticTip(1.0)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

```go
value, err := htconv.PinFinEfficiencyAdiabaticTip(1.0)
fmt.Printf("%.12g %v\n", value.Value, err)
```

```text
0.761594155956 <nil>
```

### `PinFinEfficiencyConvectiveTip`

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Call:** `htconv.PinFinEfficiencyConvectiveTip(1.0, 0.125)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

```go
value, err := htconv.PinFinEfficiencyConvectiveTip(1.0, 0.125)
fmt.Printf("%.12g %v\n", value.Value, err)
```

```text
0.719580186121 <nil>
```

### `CorrectedFinLength`

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Call:** `htconv.CorrectedFinLength(0.02, 0.001)`

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m).

**Result:** Corrected length in the input length unit, including zero.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** Add tip area divided by perimeter to the physical length. For a thin plate the correction is thickness/2; for a pin it is diameter/4.

**Example:**

```go
value, err := htconv.CorrectedFinLength(0.02, 0.001)
fmt.Printf("%.12g %v\n", value.Value, err)
```

```text
0.021 <nil>
```

### `OverallSurfaceEfficiency`

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Call:** `htconv.OverallSurfaceEfficiency(0.8, 0.75, 1.0)`

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient.

**Result:** Dimensionless surface efficiency in [0,1].

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** Add the heat rates of the exposed base and all fins: 1 - (fin_area/total_area)(1 - fin_efficiency).

**Example:**

```go
value, err := htconv.OverallSurfaceEfficiency(0.8, 0.75, 1.0)
fmt.Printf("%.12g %v\n", value.Value, err)
```

```text
0.85 <nil>
```

### `AnnularFinEfficiencyAdiabaticTip`

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Call:** `htconv.AnnularFinEfficiencyAdiabaticTip(1.0, 2.0)`

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The radial fin equation with modified Bessel functions.

**Example:**

```go
value, err := htconv.AnnularFinEfficiencyAdiabaticTip(1.0, 2.0)
fmt.Printf("%.12g %v\n", value.Value, err)
```

```text
0.691539772136 <nil>
```

### `AnnularFinEfficiencyConvectiveTip`

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Call:** `htconv.AnnularFinEfficiencyConvectiveTip(1.0, 2.0, 0.125)`

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The radial fin equation with modified Bessel functions.

**Example:**

```go
value, err := htconv.AnnularFinEfficiencyConvectiveTip(1.0, 2.0, 0.125)
fmt.Printf("%.12g %v\n", value.Value, err)
```

```text
0.63720477601 <nil>
```

## Errors

- Invalid inputs fail before the formula runs. The error is `*InvalidInputError`, with the fields `Name` and `Reason`. Test it with `errors.Is(err, htconv.ErrInvalidInput)`.
- A valid input can still give no finite number greater than 0. The error is `*NoValueError`, with the field `Reason`. Test it with `errors.Is(err, htconv.ErrNoValue)`.
- An input outside the good range does not fail. The function returns the value, and `OutOfRange` names the first input that failed its check. `Checked()` turns this flag into `*OutOfRangeError`, with the field `Name`. Test it with `errors.Is(err, htconv.ErrOutOfRange)`.
- Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*OutOfRangeError` to read the fields.

## Number types

- `Float` is `~float32 | ~float64`. Named types with these underlying types also work.
- Go infers `T` from typed arguments. To choose, write the type: `htconv.HollandsHorizontalEnclosureNusselt[float32](100000)`.
- A `float32` function computes each transcendental step (power, exponent, logarithm) in `float64` and rounds the result to `float32`.
- `HeatFlow` and `TubeLayout` are integer types with the constants shown above. `ZukauskasRowCorrection` takes the row count as `uint32`. `MixedConvectionNusselt` takes `assisting` as a `bool`.

## Accuracy

The Go functions take the steps of the Rust code. The `math` functions of Go differ from the `libm` of Rust, so results can differ in the last bits and are not bit-identical to Rust. The tests compare every Go result with reference values that mpmath computed with high precision. Each result stays within the tolerance of its reference row.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-ht-conv/blob/main/CHANGELOG.md) and [go/CHANGELOG.md](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/CHANGELOG.md).

### 0.1.2

- First Go release in the repository: 54 correlation functions for internal flow, flat plates, cylinders and spheres, natural convection, enclosures, annuli and tube banks.
- The types `Estimate`, `HeatFlow` and `TubeLayout`, the constant `Version`, and the errors `ErrInvalidInput`, `ErrNoValue` and `ErrOutOfRange` with their concrete types.
- The Go package is not on a registry yet. Build it from a checkout.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-ht-conv/issues).

## Technical notes

- The package is a port of the Rust crate. It takes the steps of the Rust code, in the same order. It uses the Go standard library only and needs no cgo.
- Each release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.2`. The version is the version of the Rust crate. Version v0 makes no stability promise.
- Maintainer notes are in [docs/go.md](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/go.md) and [go/INSTALL.md](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/INSTALL.md).
- The Go reference page is https://pkg.go.dev/ricemath.com/ht-conv.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
