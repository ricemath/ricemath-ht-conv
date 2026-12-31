# Kotlin convection estimates

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-conv/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-conv/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-conv/blob/main/cobol/README.md)

This package lets a Kotlin program estimate how well heat moves between a surface and a fluid.
Use it to size pipes, heaters and coolers. You give the flow, fluid and shape numbers. The result
holds a value and a flag for an input that is outside the useful range of the formula.
Most inputs and results have no unit. Geometry inputs use the same length unit throughout.
Each function has named arguments. A result has field names.

The package is for the desktop and server JVM, with Java 22 or later. It is not for Android.
It does no calculation itself: it is a thin layer over the [Java package](../java/README.md),
which calls the C library.

## Install

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-ht-conv</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation("com.ricemath:ricemath-ht-conv:0.1.2")
```

If the registry does not have this version, build it from the source folder. You need Java 22 or
later, `kotlinc` and `cargo`. Start in a clone of the repository:

```sh
cargo build --release -p ricemath-ht-conv-capi
mkdir -p target/kotlin-build/java target/kotlin-build/kotlin
javac --release 22 -d target/kotlin-build/java $(find java/src/main/java -name '*.java')
kotlinc -jvm-target 22 -cp target/kotlin-build/java -d target/kotlin-build/kotlin \
  $(find kotlin/src/main/kotlin -name '*.kt')
```

Put `target/kotlin-build/java`, `target/kotlin-build/kotlin` and the Kotlin standard library
(`kotlin-stdlib.jar`) on the class path. Run your program with
`--enable-native-access=ALL-UNNAMED` and with
`-Dricemath.ht-conv.lib=<full path of libricemath_ht_conv_capi.so in target/release/>`.
On macOS the file is `libricemath_ht_conv_capi.dylib`. On Windows it is
`ricemath_ht_conv_capi.dll`.

## Example

Save this complete program as `Example.kt`:

```kotlin
import com.ricemath.htconv.kotlin.HtConvException
import com.ricemath.htconv.kotlin.colburnNusselt
import com.ricemath.htconv.kotlin.gnielinskiNusselt
import com.ricemath.htconv.kotlin.measured
import com.ricemath.htconv.kotlin.petukhovFrictionFactor
import java.util.Locale

fun main() {
    val fd = petukhovFrictionFactor(re = 10000.0)
    val nu = gnielinskiNusselt(re = 10000.0, pr = 0.7, fd = fd.value)
    println(String.format(Locale.ROOT, "fd = %.6f", fd.value))
    println(String.format(Locale.ROOT, "Nu = %.4f, range = %d", nu.value, nu.outOfRange))
    val spread = colburnNusselt(re = measured(5e4, 2500.0), pr = measured(5.0, 0.25))
    println(String.format(Locale.ROOT, "Nu = %.2f, deviation = %.2f", spread.value, spread.stdDev))
    try {
        colburnNusselt(re = -1.0, pr = 0.7)
    } catch (error: HtConvException) {
        println(error.message)
    }
}
```

Compile and run it on Linux. `$K` is the folder `target/kotlin-build`:

```sh
kotlinc -jvm-target 22 -cp $K/java:$K/kotlin Example.kt -d $K/example
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.ht-conv.lib="$PWD/target/release/libricemath_ht_conv_capi.so" \
  -cp $K/java:$K/kotlin:$K/example:<kotlin-stdlib.jar> ExampleKt
```

Output:

```text
fd = 0.031480
Nu = 29.8174, range = 0
Nu = 225.89, deviation = 9.79
INVALID_INPUT: re: must be finite and greater than 0
```

## Results and errors

A plain call returns `Estimate(value: Double, outOfRange: Int)`. Pass `Float` arguments to get
`EstimateF32(value: Float, outOfRange: Int)`. The integer-only correction for a tube bank uses
`zukauskasRowCorrectionF32(layout, rows)` for single precision.

Range codes: 0 means in range; 1 `re`; 2 `pr`; 3 `ra`; 4 `re_c`; 5 `viscosity_ratio`;
6 `h_over_l`; 7 `st_over_sl`; 8 `pe`; 9 `gz`; 255 means another input name.
A code that is not 0 is a warning on a value that was computed.

For `heatFlow`, pass 0 when the wall heats the fluid and 1 when it cools the fluid.
For `layout`, pass 0 for aligned tubes and 1 for staggered tubes.
For `assisting`, pass 0 for opposing flow and 1 for assisting flow.

A rejected call throws `HtConvException`. Its `kind` is `INVALID_INPUT`, `NO_VALUE`,
`OUT_OF_RANGE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`, `INVALID_STD_DEV` or
`INVALID_CORRELATION`. The message names the kind, the input `field` and the `reason`.
The exception also holds `code`, `set`, `expected`, `found`, `index`, `expectedValue` and
`foundValue`. A calculation never returns a status code.

## Results with a standard deviation

Give each input as `measured(value, stdDev)`, in the order of the plain function. Use
`measured(value)` for an exact input. The call returns
`UncertainResult(value, stdDev, gradient, warnings)`. The `gradient` is the slope of the value for
each input. A warning has a `kind` and the `input` that caused it. The kind `near_limit` means that
the value plus or minus two standard deviations of that input leaves the good range of the formula.
The value is still valid.

A function with the ending `Propagate` takes arrays of values and standard deviations and an
optional correlation matrix (`null` means independent inputs). When the output has no value, the
call throws `HtConvException` with the kind `NO_VALUE` and the reason.

## Functions

Each name below is a top-level function of the package `com.ricemath.htconv.kotlin`. A function
with the forms `Double` and `Float` takes the same arguments in each precision. A function with
the form `Measured` also has a call with one `measured` input for each input, and a call with the
ending `Propagate`. The table and the sections up to the next heading are generated.

<!-- functions:begin -->

| Function | Inputs with units | Result unit | Forms |
|---|---|---|---|
| `rohsenowHeatFlux` | rl (no unit), rv (no unit), ml (no unit), kl (no unit), cpl (no unit), hfg (no unit), st (no unit), g (no unit), csf (no unit), n (no unit), delta_t (no unit) | no unit | `Double`, `Float` |
| `rohsenowExcessTemperature` | rl (no unit), rv (no unit), ml (no unit), kl (no unit), cpl (no unit), hfg (no unit), st (no unit), g (no unit), csf (no unit), n (no unit), heat_flux (no unit) | see below | `Double`, `Float` |
| `zuberCriticalHeatFlux` | rl (no unit), rv (no unit), ml (no unit), kl (no unit), cpl (no unit), hfg (no unit), st (no unit), g (no unit), constant (no unit) | see below | `Double`, `Float` |
| `nusseltFilmThickness` | rl (no unit), rv (no unit), ml (no unit), kl (no unit), cpl (no unit), hfg (no unit), st (no unit), g (no unit), x (no unit), delta_t (no unit) | see below | `Double`, `Float` |
| `nusseltFilmLocalCoefficient` | rl (no unit), rv (no unit), ml (no unit), kl (no unit), cpl (no unit), hfg (no unit), st (no unit), g (no unit), x (no unit), delta_t (no unit) | see below | `Double`, `Float` |
| `nusseltFilmCondensationPlate` | rl (no unit), rv (no unit), ml (no unit), kl (no unit), cpl (no unit), hfg (no unit), st (no unit), g (no unit), length (no unit), delta_t (no unit) | see below | `Double`, `Float` |
| `condensateFlowPerWidth` | mean_coefficient (no unit), delta_t (no unit), length (no unit), latent_heat (no unit) | see below | `Double`, `Float` |
| `filmReynoldsNumber` | flow (no unit), liquid_viscosity (no unit) | see below | `Double`, `Float` |
| `inclinedPlateGravity` | g (no unit), angle (no unit) | see below | `Double`, `Float` |
| `zuberLargePlateConstant` | none | no unit | `Double`, `Float` |
| `zuberLargePlateConstantF32` | none | no unit | `Double`, `Float` |
| `version` | none | see below | `Double`, `Float` |
| `errorKind` | code (no unit) | see below | `Double`, `Float` |
| `errorKindName` | code (no unit) | see below | `Double`, `Float` |
| `dittusBoelterNusselt` | re (no unit), pr (no unit), heat_flow (no unit) | no unit | `Double`, `Float`, `Measured` |
| `gnielinskiNusselt` | re (no unit), pr (no unit), fd (no unit) | no unit | `Double`, `Float`, `Measured` |
| `petukhovFrictionFactor` | re (no unit) | see below | `Double`, `Float`, `Measured` |
| `siederTateTurbulentNusselt` | re (no unit), pr (no unit), viscosity_ratio (no unit) | no unit | `Double`, `Float`, `Measured` |
| `colburnNusselt` | re (no unit), pr (no unit) | no unit | `Double`, `Float`, `Measured` |
| `petukhovNusselt` | re (no unit), pr (no unit), fd (no unit) | no unit | `Double`, `Float`, `Measured` |
| `hausenNusselt` | re (no unit), pr (no unit), d_over_l (no unit) | no unit | `Double`, `Float`, `Measured` |
| `siederTateLaminarNusselt` | re (no unit), pr (no unit), d_over_l (no unit), viscosity_ratio (no unit) | no unit | `Double`, `Float`, `Measured` |
| `flatPlateLaminarLocalNusselt` | re (no unit), pr (no unit) | no unit | `Double`, `Float`, `Measured` |
| `flatPlateLaminarAverageNusselt` | re (no unit), pr (no unit) | no unit | `Double`, `Float`, `Measured` |
| `flatPlateTurbulentLocalNusselt` | re (no unit), pr (no unit) | no unit | `Double`, `Float`, `Measured` |
| `flatPlateMixedAverageNusselt` | re (no unit), pr (no unit), re_c (no unit) | no unit | `Double`, `Float`, `Measured` |
| `churchillOzoeFlatPlateLocalNusselt` | re (no unit), pr (no unit) | no unit | `Double`, `Float`, `Measured` |
| `churchillBernsteinCylinderNusselt` | re (no unit), pr (no unit) | no unit | `Double`, `Float`, `Measured` |
| `zukauskasCylinderNusselt` | re (no unit), pr (no unit), pr_wall (no unit) | no unit | `Double`, `Float`, `Measured` |
| `whitakerSphereNusselt` | re (no unit), pr (no unit), viscosity_ratio (no unit) | no unit | `Double`, `Float`, `Measured` |
| `churchillChuVerticalPlateNusselt` | ra (no unit), pr (no unit) | no unit | `Double`, `Float`, `Measured` |
| `churchillChuVerticalPlateLaminarNusselt` | ra (no unit), pr (no unit) | no unit | `Double`, `Float`, `Measured` |
| `churchillChuHorizontalCylinderNusselt` | ra (no unit), pr (no unit) | no unit | `Double`, `Float`, `Measured` |
| `churchillSphereNaturalNusselt` | ra (no unit), pr (no unit) | no unit | `Double`, `Float`, `Measured` |
| `horizontalPlateUpperHotNusselt` | ra (no unit) | no unit | `Double`, `Float`, `Measured` |
| `horizontalPlateLowerHotNusselt` | ra (no unit) | no unit | `Double`, `Float`, `Measured` |
| `hollandsHorizontalEnclosureNusselt` | ra (no unit) | no unit | `Double`, `Float`, `Measured` |
| `globeDropkinHorizontalEnclosureNusselt` | ra (no unit), pr (no unit) | no unit | `Double`, `Float`, `Measured` |
| `cattonVerticalEnclosureNusselt` | ra (no unit), pr (no unit), h_over_l (no unit) | no unit | `Double`, `Float`, `Measured` |
| `macgregorEmeryVerticalEnclosureNusselt` | ra (no unit), pr (no unit), h_over_l (no unit) | no unit | `Double`, `Float`, `Measured` |
| `concentricCylindersConductivityRatio` | ra (no unit), pr (no unit), diameter_ratio (no unit) | see below | `Double`, `Float`, `Measured` |
| `concentricSpheresConductivityRatio` | ra (no unit), pr (no unit), diameter_ratio (no unit) | see below | `Double`, `Float`, `Measured` |
| `zukauskasTubeBankNusselt` | layout (no unit), re (no unit), pr (no unit), pr_wall (no unit), st_over_sl (no unit) | no unit | `Double`, `Float`, `Measured` |
| `zukauskasRowCorrection` | layout (no unit), rows (no unit) | see below | `Double`, `Float` |
| `zukauskasRowCorrectionF32` | layout (no unit), rows (no unit) | see below | `Double`, `Float` |
| `tubeBankMaxVelocityRatio` | layout (no unit), st_over_d (no unit), sl_over_d (no unit) | see below | `Double`, `Float`, `Measured` |
| `fandCylinderNusselt` | re (no unit), pr (no unit) | no unit | `Double`, `Float`, `Measured` |
| `perkinsLeppertCylinderNusselt` | re (no unit), pr (no unit), viscosity_ratio (no unit) | no unit | `Double`, `Float`, `Measured` |
| `sanitjaiGoldsteinCylinderNusselt` | re (no unit), pr (no unit) | no unit | `Double`, `Float`, `Measured` |
| `flatPlateLaminarHeatFluxLocalNusselt` | re (no unit), pr (no unit) | no unit | `Double`, `Float`, `Measured` |
| `flatPlateTurbulentHeatFluxLocalNusselt` | re (no unit), pr (no unit) | no unit | `Double`, `Float`, `Measured` |
| `churchillOzoeHeatFluxLocalNusselt` | re (no unit), pr (no unit) | no unit | `Double`, `Float`, `Measured` |
| `unheatedStartLaminarFactor` | xi_over_x (no unit) | no unit | `Double`, `Float`, `Measured` |
| `unheatedStartTurbulentFactor` | xi_over_x (no unit) | no unit | `Double`, `Float`, `Measured` |
| `sebanShimazakiNusselt` | pe (no unit) | no unit | `Double`, `Float`, `Measured` |
| `skupinskiNusselt` | pe (no unit) | no unit | `Double`, `Float`, `Measured` |
| `lyonNusselt` | pe (no unit) | no unit | `Double`, `Float`, `Measured` |
| `vdiLaminarMeanNusseltT` | re (no unit), pr (no unit), d_over_l (no unit) | no unit | `Double`, `Float`, `Measured` |
| `shahEntryMeanNusseltT` | re (no unit), pr (no unit), d_over_l (no unit) | no unit | `Double`, `Float`, `Measured` |
| `shahLondonRectangularNusseltT` | aspect (no unit) | no unit | `Double`, `Float`, `Measured` |
| `shahLondonRectangularNusseltH1` | aspect (no unit) | no unit | `Double`, `Float`, `Measured` |
| `rectangularHydraulicDiameter` | width (no unit), height (no unit) | see below | `Double`, `Float`, `Measured` |
| `haalandFrictionFactor` | re (no unit), rel_roughness (no unit) | no unit | `Double`, `Float`, `Measured` |
| `swameeJainFrictionFactor` | re (no unit), rel_roughness (no unit) | no unit | `Double`, `Float`, `Measured` |
| `colebrookFrictionFactor` | re (no unit), rel_roughness (no unit) | no unit | `Double`, `Float`, `Measured` |
| `mixedConvectionNusselt` | nu_forced (no unit), nu_natural (no unit), exponent (no unit), assisting (no unit) | no unit | `Double`, `Float`, `Measured` |
| `richardsonNumber` | gr (no unit), re (no unit) | no unit | `Double`, `Float`, `Measured` |
| `popielChurchillVerticalCylinderNusselt` | ra (no unit), pr (no unit), l_over_d (no unit) | no unit | `Double`, `Float`, `Measured` |
| `kuehnGoldsteinHorizontalCylinderNusselt` | ra (no unit), pr (no unit) | no unit | `Double`, `Float`, `Measured` |
| `straightFinEfficiencyAdiabaticTip` | ml (no unit) | see below | `Double`, `Float`, `Measured` |
| `straightFinEfficiencyConvectiveTip` | ml (no unit), tip_parameter (no unit) | see below | `Double`, `Float`, `Measured` |
| `pinFinEfficiencyAdiabaticTip` | ml (no unit) | see below | `Double`, `Float`, `Measured` |
| `pinFinEfficiencyConvectiveTip` | ml (no unit), tip_parameter (no unit) | see below | `Double`, `Float`, `Measured` |
| `correctedFinLength` | length (no unit), area_over_perimeter (no unit) | see below | `Double`, `Float`, `Measured` |
| `overallSurfaceEfficiency` | fin_efficiency (no unit), fin_area (no unit), total_area (no unit) | 0,1 | `Double`, `Float`, `Measured` |
| `annularFinEfficiencyAdiabaticTip` | inner_mr (no unit), outer_mr (no unit) | see below | `Double`, `Float`, `Measured` |
| `annularFinEfficiencyConvectiveTip` | inner_mr (no unit), outer_mr (no unit), tip_parameter (no unit) | see below | `Double`, `Float`, `Measured` |

Not in this language: abs, batch_kernel, cbrt, checked, exp, exp_m1, flat_plate_laminar_local_nusselt_batch, from_f64, in_range, is_finite, is_nan, ln, ln_1p, petukhov_nusselt_batch, powf, richardson_number_batch, sqrt, to_f64, new, exact, value, std_dev, dittus_boelter_nusselt_u, dittus_boelter_nusselt_propagate

### rohsenowHeatFlux

**In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `rohsenowHeatFlux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 10).value()` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 10` gives about 81 550 W/m².

### rohsenowExcessTemperature

**In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `rohsenowExcessTemperature(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 100000).value()` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 100000` gives about 10.70 K.

### zuberCriticalHeatFlux

**In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `zuberCriticalHeatFlux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.131).value()` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.131` gives about 1.028e6 W/m².

### nusseltFilmThickness

**In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `nusseltFilmThickness(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10).value()` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10` gives about 1.108e-4 m.

### nusseltFilmLocalCoefficient

**In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `nusseltFilmLocalCoefficient(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10).value()` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10` gives about 5642 W/(m² K).

### nusseltFilmCondensationPlate

**In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `nusseltFilmCondensationPlate(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 1, 10).value()` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 1, 10` gives about 6326 W/(m² K), with the wave flag set.

### condensateFlowPerWidth

**In plain words:** Tells how much liquid runs off one metre of plate width.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `condensateFlowPerWidth(5000, 10, 1, 2257000).value()` with `5000, 10, 1, 2257000` gives about 0.02215 kg/(m s).

### filmReynoldsNumber

**In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `filmReynoldsNumber(0.02, 0.000244140625).value()` with `0.02, 0.000244140625` gives 327.68, with the wave flag set.

### inclinedPlateGravity

**In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `inclinedPlateGravity(9.75, 0.5).value()` with `9.75, 0.5` gives about 8.556 m/s².

### zuberLargePlateConstant

**In plain words:** Gives the number pi/24, about 0.1309, of the critical heat flux theory for a large flat plate.

**Inputs:** None.  
**Result:** The constant, dimensionless. It cannot fail. `zuberLargePlateConstantF32` gives the same number as a `float`.  
**Example:** `zuberLargePlateConstant()` takes no input and gives about 0.1309.

### version

`version()` returns the core library version as a string. It has no inputs or units.

### errorKind

`errorKind(int code)` returns the error-kind enum for a C error code. No units.

### errorKindName

`errorKindName(int code)` returns the C error-kind name as a string. No units.

### dittusBoelterNusselt

`dittusBoelterNusselt(re: Double, pr: Double, heatFlow: Int): Estimate`

**In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

**Inputs:**

- `re`: Reynolds number of the flow, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number of the fluid. Must be finite and greater than 0. Good range: 0.6 to 160.
- `heat_flow`: `0 (to fluid)` if the wall heats the fluid, or `1 (from fluid)` if the fluid gives heat to the wall.

**Result:** An Estimate with the Nusselt number, based on the inner diameter.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when the result is not a finite positive number.

**Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power 0.4 (heating) or 0.3 (cooling).

### gnielinskiNusselt

`gnielinskiNusselt(re: Double, pr: Double, fd: Double): Estimate`

**In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd`: Darcy friction factor of the tube (not the Fanning factor). Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, when `re` is 1 000 or less, or when the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Gnielinski formula, which is built from the friction factor, the Reynolds number minus 1 000, and the Prandtl number.

### petukhovFrictionFactor

`petukhovFrictionFactor(re: Double): Estimate`

**In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.

**Result:** An Estimate with the Darcy friction factor (dimensionless).

**It fails when:** `re` is not finite or is not greater than 0, or when 0.790 times the natural logarithm of `re`, minus 1.64, is not greater than zero. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Petukhov formula, one over the square of (0.790 times the natural logarithm of `re`, minus 1.64).

### siederTateTurbulentNusselt

`siederTateTurbulentNusselt(re: Double, pr: Double, viscosityRatio: Double): Estimate`

**In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 16 700.
- `viscosity_ratio`: viscosity of the bulk fluid divided by the viscosity at the wall. Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.027, the Reynolds number to the power 0.8, the Prandtl number to the power one third and the viscosity ratio to the power 0.14.

### colburnNusselt

`colburnNusselt(re: Double, pr: Double): Estimate`

**In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.7 to 160.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power one third.

### petukhovNusselt

`petukhovNusselt(re: Double, pr: Double, fd: Double): Estimate`

**In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 to 5 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd`: Darcy friction factor (not the Fanning factor). Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, or the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Petukhov formula, which is built from the friction factor, the Reynolds number and the Prandtl number.

### hausenNusselt

`hausenNusselt(re: Double, pr: Double, dOverL: Double): Estimate`

**In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `d_over_l`: inner diameter divided by tube length (both in the same unit). Must be finite and 0 or more. With 0 you get the long-tube value 3.66.

**Result:** An Estimate with the mean Nusselt number over the tube length.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Adds an entry-length term to the long-tube value 3.66, as in the Hausen formula.

### siederTateLaminarNusselt

`siederTateLaminarNusselt(re: Double, pr: Double, dOverL: Double, viscosityRatio: Double): Estimate`

**In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.48 to 16 700.
- `d_over_l`: inner diameter divided by tube length. Must be finite and 0 or more.
- `viscosity_ratio`: bulk viscosity divided by wall viscosity. Must be finite and greater than 0. Good range: 0.0044 to 9.75.

**Result:** An Estimate with the mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0, or when `d_over_l` is 0 (the formula gives no positive value). It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 1.86, the cube root of the product of Reynolds number, Prandtl number and `d_over_l`, and the viscosity ratio to the power 0.14.

### flatPlateLaminarLocalNusselt

`flatPlateLaminarLocalNusselt(re: Double, pr: Double): Estimate`

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

**Inputs:**

- `re`: Reynolds number at the spot, based on the distance from the front edge of the plate. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.332, the square root of the Reynolds number and the cube root of the Prandtl number.

### flatPlateLaminarAverageNusselt

`flatPlateLaminarAverageNusselt(re: Double, pr: Double): Estimate`

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

**Inputs:**

- `re`: Reynolds number based on the plate length. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.664, the square root of the Reynolds number and the cube root of the Prandtl number.

### flatPlateTurbulentLocalNusselt

`flatPlateTurbulentLocalNusselt(re: Double, pr: Double): Estimate`

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

**Inputs:**

- `re`: Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 to 100 000 000.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.0296, the Reynolds number to the power 0.8 and the cube root of the Prandtl number.

### flatPlateMixedAverageNusselt

`flatPlateMixedAverageNusselt(re: Double, pr: Double, reC: Double): Estimate`

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

**Inputs:**

- `re`: Reynolds number based on the plate length. Must be finite and greater than 0. Good range: from `re_c` up to 100 000 000.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.
- `re_c`: Reynolds number where the flow turns rough. Must be finite and greater than 0. Often 500 000. Good range: 100 000 to 3 000 000.

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `re`, `pr` or `re_c` is not finite or is not greater than 0, or when the computed mean Nusselt number is not finite and greater than zero.

**Method:** Joins the smooth part and the rough part of the plate with one formula for the mean.

### churchillOzoeFlatPlateLocalNusselt

`churchillOzoeFlatPlateLocalNusselt(re: Double, pr: Double): Estimate`

**In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

**Inputs:**

- `re`: Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more.

**Result:** An Estimate with the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Churchill and Ozoe formula, which fits all Prandtl numbers with one curve.

### churchillBernsteinCylinderNusselt

`churchillBernsteinCylinderNusselt(re: Double, pr: Double): Estimate`

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

**Inputs:**

- `re`: Reynolds number, based on the cylinder diameter. Must be finite and greater than 0.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: `re` times `pr` must be 0.2 or more.

**Result:** An Estimate with the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Churchill and Bernstein formula, which fits all flow speeds with one curve.

### zukauskasCylinderNusselt

`zukauskasCylinderNusselt(re: Double, pr: Double, prWall: Double): Estimate`

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

**Inputs:**

- `re`: Reynolds number, based on the cylinder diameter. Must be finite and greater than 0. Good range: 1 to 1 000 000.
- `pr`: Prandtl number of the stream. Must be finite and greater than 0. Good range: 0.7 to 500.
- `pr_wall`: Prandtl number at the wall temperature. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `re`, `pr` or `pr_wall` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies a constant, a power of the Reynolds number and a power of the Prandtl number, taken from a table for the flow range, and a factor for `pr` over `pr_wall`.

### whitakerSphereNusselt

`whitakerSphereNusselt(re: Double, pr: Double, viscosityRatio: Double): Estimate`

**In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

**Inputs:**

- `re`: Reynolds number, based on the sphere diameter. Must be finite and greater than 0. Good range: 3.5 to 76 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.71 to 380.
- `viscosity_ratio`: viscosity of the stream divided by viscosity at the wall. Must be finite and greater than 0. Good range: 1 to 3.2.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Whitaker formula: 2 plus a sum of two powers of the Reynolds number, times a power of the Prandtl number and a power of the viscosity ratio.

### churchillChuVerticalPlateNusselt

`churchillChuVerticalPlateNusselt(ra: Double, pr: Double): Estimate`

**In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

**Inputs:**

- `ra`: Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 000 (10^12) or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Churchill and Chu formula, one curve for the whole range of Rayleigh numbers.

### churchillChuVerticalPlateLaminarNusselt

`churchillChuVerticalPlateLaminarNusselt(ra: Double, pr: Double): Estimate`

**In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

**Inputs:**

- `ra`: Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 (10^9) or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the laminar form of the Churchill and Chu formula.

### churchillChuHorizontalCylinderNusselt

`churchillChuHorizontalCylinderNusselt(ra: Double, pr: Double): Estimate`

**In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

**Inputs:**

- `ra`: Rayleigh number, based on the cylinder diameter and the film temperature. Must be finite and 0 or more. Good range: 10^12 or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Churchill and Chu formula for a horizontal cylinder.

### churchillSphereNaturalNusselt

`churchillSphereNaturalNusselt(ra: Double, pr: Double): Estimate`

**In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

**Inputs:**

- `ra`: Rayleigh number, based on the sphere diameter and the film temperature. Must be finite and 0 or more. Good range: 10^11 or less.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.7 or more.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Churchill formula for a sphere: 2 plus a term in the Rayleigh number and the Prandtl number.

### horizontalPlateUpperHotNusselt

`horizontalPlateUpperHotNusselt(ra: Double): Estimate`

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

**Inputs:**

- `ra`: Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 10 000 to 10^11.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses power laws of the Rayleigh number, one for the smooth range and one for the rough range.

### horizontalPlateLowerHotNusselt

`horizontalPlateLowerHotNusselt(ra: Double): Estimate`

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

**Inputs:**

- `ra`: Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 100 000 to 10^10.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.27 and the fourth root of the Rayleigh number.

### hollandsHorizontalEnclosureNusselt

`hollandsHorizontalEnclosureNusselt(ra: Double): Estimate`

**In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

**Inputs:**

- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 100 000 or less. Below about 1 708 the result is 1 (heat moves only by conduction).

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Hollands formula, a sum of terms in the Rayleigh number.

### globeDropkinHorizontalEnclosureNusselt

`globeDropkinHorizontalEnclosureNusselt(ra: Double, pr: Double): Estimate`

**In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

**Inputs:**

- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 300 000 to 7 000 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0, or when `ra` is 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.069, the cube root of the Rayleigh number and the Prandtl number to the power 0.074.

### cattonVerticalEnclosureNusselt

`cattonVerticalEnclosureNusselt(ra: Double, pr: Double, hOverL: Double): Estimate`

**In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

**Inputs:**

- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: `ra` at most 10^10 and `ra * pr / (0.2 + pr)` at least 1 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.001 to 100 000.
- `h_over_l`: height of the layer divided by the gap. Must be finite and greater than 0. Good range: 1 to 10.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Catton formula, which joins a low-flow and a high-flow form.

### macgregorEmeryVerticalEnclosureNusselt

`macgregorEmeryVerticalEnclosureNusselt(ra: Double, pr: Double, hOverL: Double): Estimate`

**In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

**Inputs:**

- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 10 000 to 10 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 1 to 20 000.
- `h_over_l`: height of the layer divided by the gap. Must be finite and greater than 0. Good range: 10 to 40.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies a constant, a power of the Rayleigh number, a power of the Prandtl number and a power of the height over gap.

### concentricCylindersConductivityRatio

`concentricCylindersConductivityRatio(ra: Double, pr: Double, diameterRatio: Double): Estimate`

**In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

**Inputs:**

- `ra`: Rayleigh number, based on the gap width. Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_c`, not this input directly; see below.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `diameter_ratio`: outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).

**It fails when:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Raithby-Hollands cylinder formula with an effective Rayleigh number.

With `r = diameter_ratio`, `x = (r - 1) / 2`, and `s = 1 + r^(-3/5)`,
`Ra_c = ln(r)^4 * ra / (x^3 * s^5)`.
The validity range is 100 to 10^7 for `Ra_c`; the flag names `ra`.

### concentricSpheresConductivityRatio

`concentricSpheresConductivityRatio(ra: Double, pr: Double, diameterRatio: Double): Estimate`

**In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

**Inputs:**

- `ra`: Rayleigh number, based on the gap width. Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_s`, not this input directly; see below.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `diameter_ratio`: outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).

**It fails when:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Raithby-Hollands sphere formula with an effective Rayleigh number.

With `r = diameter_ratio`, `x = (r - 1) / 2`, and `s = 1 + r^(-7/5)`,
`Ra_s = x * ra / (r^4 * s^5)`.
The validity range is 100 to 10^4 for `Ra_s`; the flag names `ra`.

### zukauskasTubeBankNusselt

`zukauskasTubeBankNusselt(layout: Int, re: Double, pr: Double, prWall: Double, stOverSl: Double): Estimate`

**In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

**Inputs:**

- `layout`: `0 (aligned)` (tubes in straight lines) or `1 (staggered)` (tubes in a zigzag).
- `re`: Reynolds number, based on the tube diameter and the largest velocity in the bank. Must be finite and greater than 0. Good range: 10 to 2 000 000.
- `pr`: Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 500.
- `pr_wall`: Prandtl number at the wall. Must be finite and greater than 0.
- `st_over_sl`: the pitch across the flow divided by the pitch along the flow. Must be finite and greater than 0. For aligned tubes, 0.7 or more.

**Result:** An Estimate with the mean Nusselt number for a bank of 20 rows or more.

**It fails when:** `re`, `pr`, `pr_wall` or `st_over_sl` is not finite or is not greater than 0, or when the result is not a finite positive number.

**Method:** Multiplies a constant and a power of the Reynolds number, taken from a table for the layout, by a power of the Prandtl number and a factor for `pr` over `pr_wall`.

### zukauskasRowCorrection

`zukauskasRowCorrection(layout: Int, rows: Int): Estimate`

**In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

**Inputs:**

- `layout`: `0 (aligned)` or `1 (staggered)`.
- `rows`: the number of tube rows along the flow. A whole number from 1 to 4 294 967 295 (the `u32` limit); no unit. With 20 or more, the factor is 1.

**Result:** An Estimate with the factor (dimensionless, 1 or less). It has no range flag.

**It fails when:** `rows` is 0.

**Method:** Reads the factor from a table of row counts and interpolates in a straight line between the table points.

### tubeBankMaxVelocityRatio

`tubeBankMaxVelocityRatio(layout: Int, stOverD: Double, slOverD: Double): Estimate`

**In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

**Inputs:**

- `layout`: `0 (aligned)` or `1 (staggered)`.
- `st_over_d`: the pitch across the flow divided by the tube diameter. Must be finite and greater than 1.
- `sl_over_d`: the pitch along the flow divided by the tube diameter. Must be finite and greater than 0. For a staggered bank, the diagonal pitch must also be greater than 1 tube diameter.

**Result:** An Estimate with the ratio of the largest speed to the approach speed (dimensionless). It has no range flag.

**It fails when:** `st_over_d` is not finite or is 1 or less, when `sl_over_d` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. It also fails if the computed result is not finite and greater than zero.

**Method:** Divides the pitch across the flow by the free gap, and for a staggered bank uses the smaller diagonal gap if it is the narrowest one.

### fandCylinderNusselt

`fandCylinderNusselt(re: Double, pr: Double): Estimate`

**In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

**Inputs:**

- `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 0.1 to 100 000.
- `pr`: Prandtl number; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Fand cylinder formula.

### perkinsLeppertCylinderNusselt

`perkinsLeppertCylinderNusselt(re: Double, pr: Double, viscosityRatio: Double): Estimate`

**In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

**Inputs:**

- `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 120 000.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 1 to 7.
- `viscosity_ratio`: viscosity in the main flow divided by viscosity at the wall; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Perkins-Leppert formula with the free-stream to wall viscosity ratio.

### sanitjaiGoldsteinCylinderNusselt

`sanitjaiGoldsteinCylinderNusselt(re: Double, pr: Double): Estimate`

**In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

**Inputs:**

- `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 90 000.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 0.7 to 176.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Sanitjai-Goldstein formula with a stable exponential term.

### flatPlateLaminarHeatFluxLocalNusselt

`flatPlateLaminarHeatFluxLocalNusselt(re: Double, pr: Double): Estimate`

**In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

**Inputs:**

- `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, less than 500 000; for `pr`, at least 0.6.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Multiplies 0.453 by the square root of Re and the cube root of Pr.

### flatPlateTurbulentHeatFluxLocalNusselt

`flatPlateTurbulentHeatFluxLocalNusselt(re: Double, pr: Double): Estimate`

**In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

**Inputs:**

- `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, 500 000 to 10^8; for `pr`, 0.6 to 60.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Multiplies 0.0308 by Re to the power 0.8 and the cube root of Pr.

### churchillOzoeHeatFluxLocalNusselt

`churchillOzoeHeatFluxLocalNusselt(re: Double, pr: Double): Estimate`

**In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

**Inputs:**

- `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, at most 500 000; the product `re * pr` must be at least 100.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Churchill-Ozoe formula for a fixed heat flux.

### unheatedStartLaminarFactor

`unheatedStartLaminarFactor(xiOverX: Double): Estimate`

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Inputs:**

- `xi_over_x`: unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.

**Method:** Uses the laminar unheated-start power correction.

### unheatedStartTurbulentFactor

`unheatedStartTurbulentFactor(xiOverX: Double): Estimate`

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Inputs:**

- `xi_over_x`: unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.

**Method:** Uses the turbulent unheated-start power correction.

### sebanShimazakiNusselt

`sebanShimazakiNusselt(pe: Double): Estimate`

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:**

- `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Seban-Shimazaki formula, 5 plus 0.025 times Pe to the power 0.8.

### skupinskiNusselt

`skupinskiNusselt(pe: Double): Estimate`

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:**

- `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Skupinski formula, 4.82 plus 0.0185 times Pe to the power 0.827.

### lyonNusselt

`lyonNusselt(pe: Double): Estimate`

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:**

- `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Lyon formula, 7 plus 0.025 times Pe to the power 0.8.

### vdiLaminarMeanNusseltT

`vdiLaminarMeanNusseltT(re: Double, pr: Double, dOverL: Double): Estimate`

**In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 0.1 to 1 000.
- `d_over_l`: inner diameter divided by tube length; finite and at least zero.

**Result:** An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the VDI entry formula for a wall at a fixed temperature.

### shahEntryMeanNusseltT

`shahEntryMeanNusseltT(re: Double, pr: Double, dOverL: Double): Estimate`

**In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `pr`: Prandtl number; finite and greater than zero.
- `d_over_l`: inner diameter divided by tube length; finite and at least zero.

**Result:** An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the three Shah entry formulas, selected by the inverse of the Graetz number.

### shahLondonRectangularNusseltT

`shahLondonRectangularNusseltT(aspect: Double): Estimate`

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

**Inputs:**

- `aspect`: shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Shah-London polynomial for this wall condition.

### shahLondonRectangularNusseltH1

`shahLondonRectangularNusseltH1(aspect: Double): Estimate`

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

**Inputs:**

- `aspect`: shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Shah-London polynomial for this wall condition.

### rectangularHydraulicDiameter

`rectangularHydraulicDiameter(width: Double, height: Double): Estimate`

**In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

**Inputs:**

- `width`: duct width; finite and greater than zero.
- `height`: duct height; finite and greater than zero.
- Use the same length unit for both inputs, such as metres.

**Result:** The hydraulic diameter in the same unit as the inputs, without an Estimate wrapper.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Divides twice the width times the height by their sum.

### haalandFrictionFactor

`haalandFrictionFactor(re: Double, relRoughness: Double): Estimate`

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the explicit Haaland formula.

### swameeJainFrictionFactor

`swameeJainFrictionFactor(re: Double, relRoughness: Double): Estimate`

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 5 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0.000001 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the explicit Swamee-Jain formula.

### colebrookFrictionFactor

`colebrookFrictionFactor(re: Double, relRoughness: Double): Estimate`

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the solver does not converge within 50 steps. It also fails if the result is not finite and greater than zero.

**Method:** Solves the Colebrook equation by Newton steps, starting from the Haaland estimate.

### mixedConvectionNusselt

`mixedConvectionNusselt(nuForced: Double, nuNatural: Double, exponent: Double, assisting: Int): Estimate`

**In plain words:** Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.

**Inputs:**

- `nu_forced`: Nusselt number from forced flow; finite and at least zero.
- `nu_natural`: Nusselt number from natural flow; finite and at least zero. Use the same surface and length scale for both numbers.
- `exponent`: combination power; finite and greater than zero. Validity range: 3 to 4.
- `assisting`: true if natural flow helps forced flow, false if it opposes it; no unit.

**Result:** An Estimate with the Nusselt number (no unit). If `nu_forced` is zero, it returns the natural value for either direction.

**It fails when:** A number is not finite, either Nusselt number is negative, or the exponent is not greater than zero. With positive forced flow and opposing flow, it fails when the natural term is at least the forced term. It also fails if the result is not finite and greater than zero.

**Method:** Combines the Nusselt numbers with a power sum for assisting flow or a power difference for opposing flow.

### richardsonNumber

`richardsonNumber(gr: Double, re: Double): Estimate`

**In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

**Inputs:**

- `gr`: Grashof number; finite and at least zero.
- `re`: Reynolds number; finite and greater than zero. Use the same length scale and fluid properties for both.

**Result:** An Estimate with the Richardson number (no unit). The validity range for the result is 0.1 to 10.

**It fails when:** An input is not finite, `gr` is negative, or `re` is not greater than zero. A zero `gr` gives NoValue. It also fails if the result is not finite and greater than zero.

**Method:** Divides the Grashof number by the square of the Reynolds number.

### popielChurchillVerticalCylinderNusselt

`popielChurchillVerticalCylinderNusselt(ra: Double, pr: Double, lOverD: Double): Estimate`

**In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

**Inputs:**

- `ra`: Rayleigh number on the cylinder height; finite and greater than zero. Validity limit: at most 10^12.
- `pr`: Prandtl number at the film temperature; finite and greater than zero. Validity range: 0.01 to 100.
- `l_over_d`: cylinder height divided by diameter; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It uses cylinder height as its length.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Multiplies the Churchill-Chu vertical plate value by the Popiel-Churchill curvature correction.

### kuehnGoldsteinHorizontalCylinderNusselt

`kuehnGoldsteinHorizontalCylinderNusselt(ra: Double, pr: Double): Estimate`

**In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

**Inputs:**

- `ra`: Rayleigh number on the cylinder diameter; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It uses diameter as its length and has no range flag.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Kuehn-Goldstein formula with a scaled power sum to avoid overflow.

### straightFinEfficiencyAdiabaticTip

`straightFinEfficiencyAdiabaticTip(0.0).value()` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### straightFinEfficiencyConvectiveTip

`straightFinEfficiencyConvectiveTip(0.0, 0.0).value()` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### pinFinEfficiencyAdiabaticTip

`pinFinEfficiencyAdiabaticTip(0.0).value()` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### pinFinEfficiencyConvectiveTip

`pinFinEfficiencyConvectiveTip(0.0, 0.0).value()` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### correctedFinLength

`correctedFinLength(1.0, 1.0).value()` gives `2`.

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m). **Result:** Length plus area/perimeter, in the input length unit, including zero. The correction is thickness/2 for a thin plate and diameter/4 for a pin.

### overallSurfaceEfficiency

`overallSurfaceEfficiency(0.5, 1.0, 2.0).value()` gives `0.75`.

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient. **Result:** Dimensionless surface efficiency: 1 - (fin_area/total_area)(1 - fin_efficiency), in [0,1].

### annularFinEfficiencyAdiabaticTip

`annularFinEfficiencyAdiabaticTip(1.0, 1.0).value()` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### annularFinEfficiencyConvectiveTip

`annularFinEfficiencyConvectiveTip(1.0, 1.0, 1.0).value()` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

Use float arguments for the single precision overload.

<!-- functions:end -->

## Release notes

Version 0.1.2: first Kotlin package. It wraps the Java package and has the same functions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
