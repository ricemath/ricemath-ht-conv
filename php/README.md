# PHP convection estimates

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-conv/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-conv/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-conv/blob/main/cobol/README.md)

This package lets a PHP program estimate how well heat moves between a surface and a fluid.
Use it to size pipes, heaters, and coolers. Supply the flow, fluid, and shape numbers.
Each result holds a value and a flag for inputs outside the useful range of the formula.
Most inputs and results have no unit. Geometry inputs use the same length unit throughout.
The package is a thin layer of PHP over the C library of this project. It uses the FFI extension.

## Install

You need PHP 8.2 or later with the `ffi` extension, and a Rust toolchain to build the C library.

1. Copy the `php/` folder of this repository into your project.
2. Build the C library with cargo: `cargo build --release -p ricemath-ht-conv-capi`.
3. Copy `target/release/libricemath_ht_conv_capi.so` (on macOS, the `.dylib` file) into the `lib/`
   folder of the copied `php/` folder.
4. Add a Composer path repository to the `composer.json` of your project. Set `url` to the copied
   folder, then require the package `ricemath/ht-conv`.

```json
{
    "repositories": [{ "type": "path", "url": "vendor-local/ht-conv" }],
    "require": { "ricemath/ht-conv": "*" }
}
```

The package finds the library in this order: the file named by the environment variable
`RICEMATH_HT_CONV_LIB`, then the `lib/` folder of the package, then the system search path.
When no place works, the exception names each place that it tried.

PHP must allow FFI. The default value of `ffi.enable` is `preload`: it allows FFI only in a
preload script, and the package cannot load the library in a web request. Choose one of two ways:

- Set `ffi.enable=1` in `php.ini` (PHP-FPM or Apache) for a trusted server. In the command line,
  run `php -d ffi.enable=1 your-script.php`.
- Keep `ffi.enable=preload`, and name a preload script in `opcache.preload` that requires the
  files of `php/src/` (`opcache.preload_user` must be set). The classes then load once at the start
  of the server. FFI stays closed to the code of a request, so a call fails with the kind `Library`
  until you set `ffi.enable=1`.

## Example

```php
<?php

declare(strict_types=1);

use RiceMath\HtConv\HtConv;
use RiceMath\HtConv\HtConvException;
use RiceMath\HtConv\Measured;

require_once 'vendor/autoload.php';

$estimate = HtConv::dittusBoelterNusselt(10000.0, 0.7, 0);
printf("Nu = %.4f, out of range = %d\n", $estimate->value, $estimate->outOfRange);

$measured = HtConv::dittusBoelterNusseltU(new Measured(10000.0, 100.0), new Measured(0.7, 0.01), 0);
printf("Nu = %.4f +- %.4f, note: %s\n", $measured->value, $measured->stdDev, $measured->noteText);

try {
    HtConv::colburnNusselt(-1.0, 0.7);
} catch (HtConvException $error) {
    printf("%s in %s: %s (code %d)\n", $error->kind->name, $error->field, $error->reason, $error->getCode());
}
```

Output:

```text
Nu = 31.6058, out of range = 0
Nu = 31.6058 +- 0.3107, note: near_limit: input 0
InvalidInput in re: must be finite and greater than 0 (code 257)
```

## Results and errors

Each call with plain numbers returns `Estimate`: the readonly properties `value` (float) and
`outOfRange` (int). Range codes: 0 means in range; 1 `re`; 2 `pr`; 3 `ra`; 4 `re_c`;
5 `viscosity_ratio`; 6 `h_over_l`; 7 `st_over_sl`; 8 `pe`; 9 `gz`; 255 means another input name.
A code that is not 0 is a warning on a value that was computed.

The suffix `F32` on the name of a call selects single precision (C `float`). PHP numbers are
always `double`; the library rounds each input to `float`.

For `heatFlow`, pass 0 when the wall heats the fluid and 1 when it cools the fluid.
For `layout`, pass 0 for aligned tubes and 1 for staggered tubes.
For `assisting`, pass 0 for opposing flow and 1 for assisting flow.

A rejected call throws `HtConvException`. Read `$error->kind`: a value of the enum `ErrorKind`
(`InvalidInput`, `NoValue`, `OutOfRange`, `NullPointer`, `Panic`, `UnknownError`, `BadStdDev`,
`BadCorrelation`; `BadArgument` for a wrong PHP argument; `Library` when the library does not load).
`$error->getCode()` is the C code. The properties `field` and `reason` tell which input
failed and why. The properties `set`, `expected`, `found`, `index`, `expectedValue` and
`foundValue` copy the detail of the C library. The mask `set` tells which of them are valid:
1 `expected`, 2 `found`, 4 `index`, 8 `expectedValue`, 16 `foundValue`. The integer fields hold
the unsigned 64-bit patterns of C. A call never returns a status code.

## Uncertainty propagation

Some calls take a standard deviation with each input. The suffix `U` names the call with
`Measured` inputs, for example `dittusBoelterNusseltU(Measured $re, Measured $pr, int $heatFlow)`.
It returns `MeasuredOut` with the properties `value`, `stdDev`, `note` and `noteText`.
A note of 0 means there is nothing to report. A note that is not 0 is a warning on a valid result:
the note kind is `note & 255` (1: near a limit or a corner; 2: no valid standard deviation, and
the value and the standard deviation are NaN), and `note >> 8` minus 1 is the position of the input.
`noteText` is the text of the note, for example `near_limit: input 0`.

The suffix `Propagate` names the call with lists. Pass the lists `$value` and `$stdDev` (one entry
for each input, in the order of the plain call), the fixed choices as integers, and an optional
`$corr`: a row-major list of the correlation matrix, or `null` when the inputs are independent.
It returns `Propagation` with `value`, `stdDev`, `note`, `noteText` and `gradient` (one entry for
each input). A wrong length of a list throws `HtConvException` with the kind `BadArgument`.
A negative or NaN standard deviation gives `BadStdDev`. A matrix that is not valid gives
`BadCorrelation`.

## Functions

The column Forms lists the calls that share a line: `double` is the plain call, `float` is the call
with the suffix `F32`, `measured` is the suffix `U`, and `propagate` is the suffix `Propagate`.
Units are in square brackets; a result or an input without a unit has none.

<!-- BEGIN GENERATED: function table -->

| PHP call | Forms | Inputs and units | Result and unit |
| --- | --- | --- | --- |
| `HtConv::errorKind` | double | code (int, from an error) | kind number (int) |
| `HtConv::errorKindName` | double | code (int, from an error) | name of the kind (string) |
| `HtConv::version` | double | none | version of the core library (string) |
| `HtConv::dittusBoelterNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number, based on the inner diameter. |
| `HtConv::gnielinskiNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number. |
| `HtConv::petukhovFrictionFactor` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Darcy friction factor (dimensionless). |
| `HtConv::siederTateTurbulentNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number. |
| `HtConv::colburnNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number. |
| `HtConv::petukhovNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number. |
| `HtConv::hausenNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the mean Nusselt number over the tube length. |
| `HtConv::siederTateLaminarNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2. |
| `HtConv::zuberLargePlateConstant` | double, float | None. | The constant, dimensionless. |
| `HtConv::flatPlateLaminarLocalNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the local Nusselt number. |
| `HtConv::flatPlateLaminarAverageNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the mean Nusselt number of the plate. |
| `HtConv::flatPlateTurbulentLocalNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the local Nusselt number. |
| `HtConv::flatPlateMixedAverageNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the mean Nusselt number of the plate. |
| `HtConv::churchillOzoeFlatPlateLocalNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100. |
| `HtConv::churchillBernsteinCylinderNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2. |
| `HtConv::zukauskasCylinderNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the mean Nusselt number. |
| `HtConv::whitakerSphereNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the mean Nusselt number. |
| `HtConv::churchillChuVerticalPlateNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the mean Nusselt number. |
| `HtConv::churchillChuVerticalPlateLaminarNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the mean Nusselt number. |
| `HtConv::churchillChuHorizontalCylinderNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the mean Nusselt number. |
| `HtConv::churchillSphereNaturalNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the mean Nusselt number. |
| `HtConv::horizontalPlateUpperHotNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the mean Nusselt number. |
| `HtConv::horizontalPlateLowerHotNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the mean Nusselt number. |
| `HtConv::hollandsHorizontalEnclosureNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number. |
| `HtConv::globeDropkinHorizontalEnclosureNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number. |
| `HtConv::cattonVerticalEnclosureNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number. |
| `HtConv::macgregorEmeryVerticalEnclosureNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number. |
| `HtConv::concentricCylindersConductivityRatio` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). |
| `HtConv::concentricSpheresConductivityRatio` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). |
| `HtConv::zukauskasTubeBankNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the mean Nusselt number for a bank of 20 rows or more. |
| `HtConv::zukauskasRowCorrection` | double, float |  | An Estimate with the factor (dimensionless, 1 or less). It has no range flag. |
| `HtConv::tubeBankMaxVelocityRatio` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the ratio of the largest speed to the approach speed (dimensionless). It has no range flag. |
| `HtConv::fandCylinderNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number (no unit). It is the mean around the cylinder. |
| `HtConv::perkinsLeppertCylinderNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number (no unit). It is the mean around the cylinder. |
| `HtConv::sanitjaiGoldsteinCylinderNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number (no unit). It is the mean around the cylinder. |
| `HtConv::flatPlateLaminarHeatFluxLocalNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate. |
| `HtConv::flatPlateTurbulentHeatFluxLocalNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate. |
| `HtConv::churchillOzoeHeatFluxLocalNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate. |
| `HtConv::unheatedStartLaminarFactor` | double, float, measured, propagate, measured, float, propagate, float |  | A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1. |
| `HtConv::unheatedStartTurbulentFactor` | double, float, measured, propagate, measured, float, propagate, float |  | A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1. |
| `HtConv::sebanShimazakiNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number (no unit). |
| `HtConv::skupinskiNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number (no unit). |
| `HtConv::lyonNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number (no unit). |
| `HtConv::vdiLaminarMeanNusseltT` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66. |
| `HtConv::shahEntryMeanNusseltT` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657. |
| `HtConv::shahLondonRectangularNusseltT` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag. |
| `HtConv::shahLondonRectangularNusseltH1` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag. |
| `HtConv::rectangularHydraulicDiameter` | double, float, measured, propagate, measured, float, propagate, float |  | The hydraulic diameter in the same unit as the inputs, without an Estimate wrapper. |
| `HtConv::haalandFrictionFactor` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Darcy friction factor (no unit). |
| `HtConv::swameeJainFrictionFactor` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Darcy friction factor (no unit). |
| `HtConv::colebrookFrictionFactor` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Darcy friction factor (no unit). |
| `HtConv::mixedConvectionNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number (no unit). If `nu_forced` is zero, it returns the natural value for either direction. |
| `HtConv::richardsonNumber` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Richardson number (no unit). The validity range for the result is 0.1 to 10. |
| `HtConv::popielChurchillVerticalCylinderNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number (no unit). It uses cylinder height as its length. |
| `HtConv::kuehnGoldsteinHorizontalCylinderNusselt` | double, float, measured, propagate, measured, float, propagate, float |  | An Estimate with the Nusselt number (no unit). It uses diameter as its length and has no range flag. |
| `HtConv::straightFinEfficiencyAdiabaticTip` | double, float, measured, propagate, measured, float, propagate, float | Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. | Efficiency, dimensionless, with no empirical range flag; zero length gives 1. |
| `HtConv::straightFinEfficiencyConvectiveTip` | double, float, measured, propagate, measured, float, propagate, float | Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. | Efficiency, dimensionless, with no empirical range flag; zero length gives 1. |
| `HtConv::pinFinEfficiencyAdiabaticTip` | double, float, measured, propagate, measured, float, propagate, float | Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. | Efficiency, dimensionless, with no empirical range flag; zero length gives 1. |
| `HtConv::pinFinEfficiencyConvectiveTip` | double, float, measured, propagate, measured, float, propagate, float | Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. | Efficiency, dimensionless, with no empirical range flag; zero length gives 1. |
| `HtConv::correctedFinLength` | double, float, measured, propagate, measured, float, propagate, float | Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m). | Corrected length in the input length unit, including zero. |
| `HtConv::overallSurfaceEfficiency` | double, float, measured, propagate, measured, float, propagate, float | Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient. | Dimensionless surface efficiency in [0,1]. |
| `HtConv::annularFinEfficiencyAdiabaticTip` | double, float, measured, propagate, measured, float, propagate, float | Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. | Efficiency, dimensionless, with no empirical range flag; zero length gives 1. |
| `HtConv::annularFinEfficiencyConvectiveTip` | double, float, measured, propagate, measured, float, propagate, float | Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. | Efficiency, dimensionless, with no empirical range flag; zero length gives 1. |
| `HtConv::rohsenowHeatFlux` | double, float | Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the constant Csf (dimensionless, for water on copper 0.013, on nickel 0.006, on polished stainless steel 0.0132); the exponent n (1.0 for water, 1.7 for other fluids as a rule); and the excess temperature /Tw - Tsat/ [K]. | Heat flux [W/m²]; it is 8 times larger when the excess temperature doubles. |
| `HtConv::rohsenowExcessTemperature` | double, float | Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; Csf; n; and the heat flux q [W/m²]. | Excess temperature [K]. |
| `HtConv::zuberCriticalHeatFlux` | double, float | The `Saturation` value (rl, rv, hfg and st are used), gravity g [m/s²] and the constant C (dimensionless, above 0). | Critical heat flux [W/m²]. |
| `HtConv::nusseltFilmThickness` | double, float | Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the distance x [m]; and the excess temperature [K]. | Film thickness [m]. |
| `HtConv::nusseltFilmLocalCoefficient` | double, float | The same arguments as the film thickness. | Local coefficient [W/(m² K)]. |
| `HtConv::nusseltFilmCondensationPlate` | double, float | Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; plate length L [m]; and the excess temperature [K]. | Mean coefficient [W/(m² K)], with a range flag above film Reynolds number 30. |
| `HtConv::condensateFlowPerWidth` | double, float | The mean coefficient [W/(m² K)], the excess temperature [K], the length [m] and the latent heat [J/kg], all above 0. | Flow [kg/(s m)]. |
| `HtConv::filmReynoldsNumber` | double, float | The flow per metre of width [kg/(s m)] and the liquid viscosity [Pa s], both above 0. | Reynolds number, dimensionless, with a range flag above 30. |
| `HtConv::inclinedPlateGravity` | double, float | Gravity g [m/s²] above 0 and the angle from the vertical in radians, from 0 up to but not including pi/2. | Effective gravity [m/s²]. |
| `HtConv::noteText` | double | note (int, from a result) | text of the note (string) |

<!-- END GENERATED: function table -->

<!-- BEGIN GENERATED: sections -->

### dittusBoelterNusselt

`HtConv::dittusBoelterNusselt`

**In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

**Inputs:** 

**Result:** An Estimate with the Nusselt number, based on the inner diameter.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when the result is not a finite positive number.


### gnielinskiNusselt

`HtConv::gnielinskiNusselt`

**In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

**Inputs:** 

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, when `re` is 1 000 or less, or when the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.


### petukhovFrictionFactor

`HtConv::petukhovFrictionFactor`

**In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

**Inputs:** 

**Result:** An Estimate with the Darcy friction factor (dimensionless).

**It fails when:** `re` is not finite or is not greater than 0, or when 0.790 times the natural logarithm of `re`, minus 1.64, is not greater than zero. It also fails if the computed result is not finite and greater than zero.


### siederTateTurbulentNusselt

`HtConv::siederTateTurbulentNusselt`

**In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

**Inputs:** 

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.


### colburnNusselt

`HtConv::colburnNusselt`

**In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

**Inputs:** 

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.


### petukhovNusselt

`HtConv::petukhovNusselt`

**In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

**Inputs:** 

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, or the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.


### hausenNusselt

`HtConv::hausenNusselt`

**In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

**Inputs:** 

**Result:** An Estimate with the mean Nusselt number over the tube length.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.


### siederTateLaminarNusselt

`HtConv::siederTateLaminarNusselt`

**In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

**Inputs:** 

**Result:** An Estimate with the mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0, or when `d_over_l` is 0 (the formula gives no positive value). It also fails if the computed result is not finite and greater than zero.


### zuberLargePlateConstant

`HtConv::zuberLargePlateConstant`

**In plain words:** Gives the number pi/24, about 0.1309, of the critical heat flux theory for a large flat plate.

**Inputs:** None.

**Result:** The constant, dimensionless.

**It fails when:** It does not fail.


### flatPlateLaminarLocalNusselt

`HtConv::flatPlateLaminarLocalNusselt`

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

**Inputs:** 

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.


### flatPlateLaminarAverageNusselt

`HtConv::flatPlateLaminarAverageNusselt`

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

**Inputs:** 

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.


### flatPlateTurbulentLocalNusselt

`HtConv::flatPlateTurbulentLocalNusselt`

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

**Inputs:** 

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.


### flatPlateMixedAverageNusselt

`HtConv::flatPlateMixedAverageNusselt`

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

**Inputs:** 

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `re`, `pr` or `re_c` is not finite or is not greater than 0, or when the computed mean Nusselt number is not finite and greater than zero.


### churchillOzoeFlatPlateLocalNusselt

`HtConv::churchillOzoeFlatPlateLocalNusselt`

**In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

**Inputs:** 

**Result:** An Estimate with the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.


### churchillBernsteinCylinderNusselt

`HtConv::churchillBernsteinCylinderNusselt`

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

**Inputs:** 

**Result:** An Estimate with the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.


### zukauskasCylinderNusselt

`HtConv::zukauskasCylinderNusselt`

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

**Inputs:** 

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `re`, `pr` or `pr_wall` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.


### whitakerSphereNusselt

`HtConv::whitakerSphereNusselt`

**In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

**Inputs:** 

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.


### churchillChuVerticalPlateNusselt

`HtConv::churchillChuVerticalPlateNusselt`

**In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

**Inputs:** 

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.


### churchillChuVerticalPlateLaminarNusselt

`HtConv::churchillChuVerticalPlateLaminarNusselt`

**In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

**Inputs:** 

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.


### churchillChuHorizontalCylinderNusselt

`HtConv::churchillChuHorizontalCylinderNusselt`

**In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

**Inputs:** 

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.


### churchillSphereNaturalNusselt

`HtConv::churchillSphereNaturalNusselt`

**In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

**Inputs:** 

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.


### horizontalPlateUpperHotNusselt

`HtConv::horizontalPlateUpperHotNusselt`

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

**Inputs:** 

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.


### horizontalPlateLowerHotNusselt

`HtConv::horizontalPlateLowerHotNusselt`

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

**Inputs:** 

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.


### hollandsHorizontalEnclosureNusselt

`HtConv::hollandsHorizontalEnclosureNusselt`

**In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

**Inputs:** 

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.


### globeDropkinHorizontalEnclosureNusselt

`HtConv::globeDropkinHorizontalEnclosureNusselt`

**In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

**Inputs:** 

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0, or when `ra` is 0. It also fails if the computed result is not finite and greater than zero.


### cattonVerticalEnclosureNusselt

`HtConv::cattonVerticalEnclosureNusselt`

**In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

**Inputs:** 

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero.


### macgregorEmeryVerticalEnclosureNusselt

`HtConv::macgregorEmeryVerticalEnclosureNusselt`

**In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

**Inputs:** 

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero.


### concentricCylindersConductivityRatio

`HtConv::concentricCylindersConductivityRatio`

**In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

**Inputs:** 

**Result:** An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).

**It fails when:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero.


### concentricSpheresConductivityRatio

`HtConv::concentricSpheresConductivityRatio`

**In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

**Inputs:** 

**Result:** An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).

**It fails when:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero.


### zukauskasTubeBankNusselt

`HtConv::zukauskasTubeBankNusselt`

**In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

**Inputs:** 

**Result:** An Estimate with the mean Nusselt number for a bank of 20 rows or more.

**It fails when:** `re`, `pr`, `pr_wall` or `st_over_sl` is not finite or is not greater than 0, or when the result is not a finite positive number.


### zukauskasRowCorrection

`HtConv::zukauskasRowCorrection`

**In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

**Inputs:** 

**Result:** An Estimate with the factor (dimensionless, 1 or less). It has no range flag.

**It fails when:** `rows` is 0.


### tubeBankMaxVelocityRatio

`HtConv::tubeBankMaxVelocityRatio`

**In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

**Inputs:** 

**Result:** An Estimate with the ratio of the largest speed to the approach speed (dimensionless). It has no range flag.

**It fails when:** `st_over_d` is not finite or is 1 or less, when `sl_over_d` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. It also fails if the computed result is not finite and greater than zero.


### fandCylinderNusselt

`HtConv::fandCylinderNusselt`

**In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

**Inputs:** 

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.


### perkinsLeppertCylinderNusselt

`HtConv::perkinsLeppertCylinderNusselt`

**In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

**Inputs:** 

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.


### sanitjaiGoldsteinCylinderNusselt

`HtConv::sanitjaiGoldsteinCylinderNusselt`

**In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

**Inputs:** 

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.


### flatPlateLaminarHeatFluxLocalNusselt

`HtConv::flatPlateLaminarHeatFluxLocalNusselt`

**In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

**Inputs:** 

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.


### flatPlateTurbulentHeatFluxLocalNusselt

`HtConv::flatPlateTurbulentHeatFluxLocalNusselt`

**In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

**Inputs:** 

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.


### churchillOzoeHeatFluxLocalNusselt

`HtConv::churchillOzoeHeatFluxLocalNusselt`

**In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

**Inputs:** 

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.


### unheatedStartLaminarFactor

`HtConv::unheatedStartLaminarFactor`

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Inputs:** 

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.


### unheatedStartTurbulentFactor

`HtConv::unheatedStartTurbulentFactor`

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Inputs:** 

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.


### sebanShimazakiNusselt

`HtConv::sebanShimazakiNusselt`

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:** 

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.


### skupinskiNusselt

`HtConv::skupinskiNusselt`

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:** 

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.


### lyonNusselt

`HtConv::lyonNusselt`

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:** 

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.


### vdiLaminarMeanNusseltT

`HtConv::vdiLaminarMeanNusseltT`

**In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

**Inputs:** 

**Result:** An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero.


### shahEntryMeanNusseltT

`HtConv::shahEntryMeanNusseltT`

**In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

**Inputs:** 

**Result:** An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero.


### shahLondonRectangularNusseltT

`HtConv::shahLondonRectangularNusseltT`

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

**Inputs:** 

**Result:** An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.


### shahLondonRectangularNusseltH1

`HtConv::shahLondonRectangularNusseltH1`

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

**Inputs:** 

**Result:** An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.


### rectangularHydraulicDiameter

`HtConv::rectangularHydraulicDiameter`

**In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

**Inputs:** 

**Result:** The hydraulic diameter in the same unit as the inputs, without an Estimate wrapper.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.


### haalandFrictionFactor

`HtConv::haalandFrictionFactor`

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:** 

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero.


### swameeJainFrictionFactor

`HtConv::swameeJainFrictionFactor`

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:** 

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero.


### colebrookFrictionFactor

`HtConv::colebrookFrictionFactor`

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:** 

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the solver does not converge within 50 steps. It also fails if the result is not finite and greater than zero.


### mixedConvectionNusselt

`HtConv::mixedConvectionNusselt`

**In plain words:** Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.

**Inputs:** 

**Result:** An Estimate with the Nusselt number (no unit). If `nu_forced` is zero, it returns the natural value for either direction.

**It fails when:** A number is not finite, either Nusselt number is negative, or the exponent is not greater than zero. With positive forced flow and opposing flow, it fails when the natural term is at least the forced term. It also fails if the result is not finite and greater than zero.


### richardsonNumber

`HtConv::richardsonNumber`

**In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

**Inputs:** 

**Result:** An Estimate with the Richardson number (no unit). The validity range for the result is 0.1 to 10.

**It fails when:** An input is not finite, `gr` is negative, or `re` is not greater than zero. A zero `gr` gives NoValue. It also fails if the result is not finite and greater than zero.


### popielChurchillVerticalCylinderNusselt

`HtConv::popielChurchillVerticalCylinderNusselt`

**In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

**Inputs:** 

**Result:** An Estimate with the Nusselt number (no unit). It uses cylinder height as its length.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.


### kuehnGoldsteinHorizontalCylinderNusselt

`HtConv::kuehnGoldsteinHorizontalCylinderNusselt`

**In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

**Inputs:** 

**Result:** An Estimate with the Nusselt number (no unit). It uses diameter as its length and has no range flag.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.


### straightFinEfficiencyAdiabaticTip

`HtConv::straightFinEfficiencyAdiabaticTip`

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.


### straightFinEfficiencyConvectiveTip

`HtConv::straightFinEfficiencyConvectiveTip`

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.


### pinFinEfficiencyAdiabaticTip

`HtConv::pinFinEfficiencyAdiabaticTip`

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.


### pinFinEfficiencyConvectiveTip

`HtConv::pinFinEfficiencyConvectiveTip`

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.


### correctedFinLength

`HtConv::correctedFinLength`

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m).

**Result:** Corrected length in the input length unit, including zero.

**It fails when:** An argument violates these limits or a finite result cannot be computed.


### overallSurfaceEfficiency

`HtConv::overallSurfaceEfficiency`

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient.

**Result:** Dimensionless surface efficiency in [0,1].

**It fails when:** An argument violates these limits or a finite result cannot be computed.


### annularFinEfficiencyAdiabaticTip

`HtConv::annularFinEfficiencyAdiabaticTip`

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.


### annularFinEfficiencyConvectiveTip

`HtConv::annularFinEfficiencyConvectiveTip`

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.


### rohsenowHeatFlux

`HtConv::rohsenowHeatFlux`

**In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the constant Csf (dimensionless, for water on copper 0.013, on nickel 0.006, on polished stainless steel 0.0132); the exponent n (1.0 for water, 1.7 for other fluids as a rule); and the excess temperature |Tw - Tsat| [K].

**Result:** Heat flux [W/m²]; it is 8 times larger when the excess temperature doubles.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.


### rohsenowExcessTemperature

`HtConv::rohsenowExcessTemperature`

**In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; Csf; n; and the heat flux q [W/m²].

**Result:** Excess temperature [K].

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.


### zuberCriticalHeatFlux

`HtConv::zuberCriticalHeatFlux`

**In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

**Inputs:** The `Saturation` value (rl, rv, hfg and st are used), gravity g [m/s²] and the constant C (dimensionless, above 0).

**Result:** Critical heat flux [W/m²].

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.


### nusseltFilmThickness

`HtConv::nusseltFilmThickness`

**In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the distance x [m]; and the excess temperature [K].

**Result:** Film thickness [m].

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.


### nusseltFilmLocalCoefficient

`HtConv::nusseltFilmLocalCoefficient`

**In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

**Inputs:** The same arguments as the film thickness.

**Result:** Local coefficient [W/(m² K)].

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.


### nusseltFilmCondensationPlate

`HtConv::nusseltFilmCondensationPlate`

**In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; plate length L [m]; and the excess temperature [K].

**Result:** Mean coefficient [W/(m² K)], with a range flag above film Reynolds number 30.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.


### condensateFlowPerWidth

`HtConv::condensateFlowPerWidth`

**In plain words:** Tells how much liquid runs off one metre of plate width.

**Inputs:** The mean coefficient [W/(m² K)], the excess temperature [K], the length [m] and the latent heat [J/kg], all above 0.

**Result:** Flow [kg/(s m)].

**It fails when:** An argument is not finite and above 0.


### filmReynoldsNumber

`HtConv::filmReynoldsNumber`

**In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

**Inputs:** The flow per metre of width [kg/(s m)] and the liquid viscosity [Pa s], both above 0.

**Result:** Reynolds number, dimensionless, with a range flag above 30.

**It fails when:** An argument is not finite and above 0.


### inclinedPlateGravity

`HtConv::inclinedPlateGravity`

**In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

**Inputs:** Gravity g [m/s²] above 0 and the angle from the vertical in radians, from 0 up to but not including pi/2.

**Result:** Effective gravity [m/s²].

**It fails when:** The angle is outside its range or g is not above 0.


Not in this language: abs, batch_kernel, cbrt, checked, exact, exp, exp_m1, flat_plate_laminar_local_nusselt_batch, from_f64, in_range, is_finite, is_nan, ln, ln_1p, new, petukhov_nusselt_batch, powf, richardson_number_batch, sqrt, std_dev, to_f64, value.

<!-- END GENERATED: sections -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
