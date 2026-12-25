# Java convection estimates

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#vb)

This library estimates how well heat moves between a surface and a fluid.
Use it to size pipes, heaters, and coolers. Supply the flow, fluid, and shape numbers.
The result holds a value and a flag for inputs outside the formula's useful range.
Most inputs and results have no unit. Geometry inputs use the same length unit throughout.

## Install

Use JDK 22 or later. Add one dependency; the jar includes the C library.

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

Bundled platforms: Linux x86_64 and aarch64 (glibc), macOS x86_64 and aarch64,
and Windows x86_64. Windows aarch64 is not bundled.
Enable native access with `--enable-native-access=ALL-UNNAMED` when running your program.

The loader tries the system property `ricemath.ht-conv.lib`, then the environment variable
`RICEMATH_HT_CONV_LIB`, then `/native/<os>-<arch>/<library file name>` inside the jar,
then the system library path. It extracts the bundled file to a private process temporary
folder and closes and removes it at normal process shutdown. If a choice fails, it tries
the next choice. A missing library gives an `UnsatisfiedLinkError` naming the platform
and `ricemath.ht-conv.lib` property. Use that property to supply a library on other platforms.
On Linux the file is `libricemath_ht_conv_capi.so`; on macOS it is
`libricemath_ht_conv_capi.dylib`; on Windows it is `ricemath_ht_conv_capi.dll`.

To build and test a jar for the current Linux platform offline, run `tools/gate.sh`.
It writes `target/ricemath-ht-conv.jar`, with source and javadoc jars alongside it.

## Example

Save this complete program as `Example.java`:

```java
import com.ricemath.htconv.HtConv;
import com.ricemath.htconv.HtConvException;
import java.util.Locale;

public class Example {
    public static void main(String[] args) {
        var fd = HtConv.petukhovFrictionFactor(10000.0);
        var nu = HtConv.gnielinskiNusselt(10000.0, 0.7, fd.value());
        System.out.printf(Locale.ROOT, "fd = %.6f%n", fd.value());
        System.out.printf(Locale.ROOT, "Nu = %.4f, range = %d%n", nu.value(), nu.outOfRange());
        try {
            HtConv.colburnNusselt(-1.0, 0.7);
        } catch (HtConvException error) {
            System.out.println(error.getMessage());
        }
    }
}
```

Compile and run it on Linux:

```sh
javac --release 22 -cp target/ricemath-ht-conv.jar Example.java
java --enable-native-access=ALL-UNNAMED \
  -cp target/ricemath-ht-conv.jar:. Example
```

Output:

```text
fd = 0.031480
Nu = 29.8174, range = 0
INVALID_INPUT: re: must be finite and greater than 0
```

## Results and errors

Each calculation returns `HtConv.Estimate(double value, int outOfRange)`.
Pass `float` arguments to select single precision and get `HtConv.EstimateF32`.
The integer-only correction uses `zukauskasRowCorrectionF32(int layout, int rows)`
for single precision because Java cannot overload on a return type alone.

Range codes: 0 means in range; 1 `re`; 2 `pr`; 3 `ra`; 4 `re_c`; 5 `viscosity_ratio`;
6 `h_over_l`; 7 `st_over_sl`; 8 `pe`; 9 `gz`; 255 means another input name.
A nonzero range code is a warning on a computed value.

For `heatFlow`, pass 0 when the wall heats the fluid and 1 when it cools the fluid.
For `layout`, pass 0 for aligned tubes and 1 for staggered tubes.
For `assisting`, pass 0 for opposing flow and 1 for assisting flow.
The `rows` integer carries the unsigned 32-bit C bit pattern; normally use a positive integer.

A rejected call throws `HtConvException`. Its `kind` is an enum: `INVALID_INPUT`, `NO_VALUE`,
`OUT_OF_RANGE`, `NULL_POINTER`, `PANIC`, or `UNKNOWN_ERROR`. The message names the kind,
input `field`, and `reason`. The exception also holds `code`, `set`, `expected`, `found`,
`index`, `expectedValue`, and `foundValue`, copied into Java memory.
The `set` mask tells which optional fields are valid: 1 expected, 2 found, 4 index,
8 expectedValue, 16 foundValue. The long integer fields hold unsigned C bit patterns.
Calculation methods never return a numeric status code.

Each call owns its temporary native memory. Results remain valid after the call.
Calls from multiple threads are safe. The loaded library stays open for the life of the process.

## Uncertainty propagation

Each calculation method also has a same-name overload that takes one `Measured` per input, in the
same order, and returns `Uncertain`. A lower-level method ending in `Propagate` takes arrays of
values and standard deviations and an optional correlation matrix (null means independent inputs).
Both call the C propagate function. Plain calls do not change. The `double` and `float`
methods keep their signatures, results and error messages, and need no cast.

A plain call and the measured call side by side:

```java
var plain = HtConv.colburnNusselt(5e4, 5.0);
var measured = HtConv.colburnNusselt(new Measured(5e4, 2500.0), new Measured(5.0, 0.25));
// measured.value() has the same bits as plain.value();
// measured.stdDev() and measured.gradient() describe the uncertainty.
```

The `Propagate` methods are:

- `annularFinEfficiencyAdiabaticTipPropagate`
- `annularFinEfficiencyConvectiveTipPropagate`
- `cattonVerticalEnclosureNusseltPropagate`
- `churchillBernsteinCylinderNusseltPropagate`
- `churchillChuHorizontalCylinderNusseltPropagate`
- `churchillChuVerticalPlateLaminarNusseltPropagate`
- `churchillChuVerticalPlateNusseltPropagate`
- `churchillOzoeFlatPlateLocalNusseltPropagate`
- `churchillOzoeHeatFluxLocalNusseltPropagate`
- `churchillSphereNaturalNusseltPropagate`
- `colburnNusseltPropagate`
- `colebrookFrictionFactorPropagate`
- `concentricCylindersConductivityRatioPropagate`
- `concentricSpheresConductivityRatioPropagate`
- `correctedFinLengthPropagate`
- `dittusBoelterNusseltPropagate`
- `fandCylinderNusseltPropagate`
- `flatPlateLaminarAverageNusseltPropagate`
- `flatPlateLaminarHeatFluxLocalNusseltPropagate`
- `flatPlateLaminarLocalNusseltPropagate`
- `flatPlateMixedAverageNusseltPropagate`
- `flatPlateTurbulentHeatFluxLocalNusseltPropagate`
- `flatPlateTurbulentLocalNusseltPropagate`
- `globeDropkinHorizontalEnclosureNusseltPropagate`
- `gnielinskiNusseltPropagate`
- `haalandFrictionFactorPropagate`
- `hausenNusseltPropagate`
- `hollandsHorizontalEnclosureNusseltPropagate`
- `horizontalPlateLowerHotNusseltPropagate`
- `horizontalPlateUpperHotNusseltPropagate`
- `kuehnGoldsteinHorizontalCylinderNusseltPropagate`
- `lyonNusseltPropagate`
- `macgregorEmeryVerticalEnclosureNusseltPropagate`
- `mixedConvectionNusseltPropagate`
- `overallSurfaceEfficiencyPropagate`
- `perkinsLeppertCylinderNusseltPropagate`
- `petukhovFrictionFactorPropagate`
- `petukhovNusseltPropagate`
- `pinFinEfficiencyAdiabaticTipPropagate`
- `pinFinEfficiencyConvectiveTipPropagate`
- `popielChurchillVerticalCylinderNusseltPropagate`
- `rectangularHydraulicDiameterPropagate`
- `richardsonNumberPropagate`
- `sanitjaiGoldsteinCylinderNusseltPropagate`
- `sebanShimazakiNusseltPropagate`
- `shahEntryMeanNusseltTPropagate`
- `shahLondonRectangularNusseltH1Propagate`
- `shahLondonRectangularNusseltTPropagate`
- `siederTateLaminarNusseltPropagate`
- `siederTateTurbulentNusseltPropagate`
- `skupinskiNusseltPropagate`
- `straightFinEfficiencyAdiabaticTipPropagate`
- `straightFinEfficiencyConvectiveTipPropagate`
- `swameeJainFrictionFactorPropagate`
- `tubeBankMaxVelocityRatioPropagate`
- `unheatedStartLaminarFactorPropagate`
- `unheatedStartTurbulentFactorPropagate`
- `vdiLaminarMeanNusseltTPropagate`
- `whitakerSphereNusseltPropagate`
- `zukauskasCylinderNusseltPropagate`
- `zukauskasTubeBankNusseltPropagate`

## Functions

The methods below are static members of `HtConv`. Use lowerCamelCase names as shown.
Both precision forms take arguments in the same order. The inputs, units and results follow.
C functions currently take no slices or callbacks; there is no callback exception boundary to cross.

### dittusBoelterNusselt

`HtConv.dittusBoelterNusselt(double re, double pr, int heatFlow)`

**In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

**Inputs:**

- `re`: Reynolds number of the flow, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number of the fluid. Must be finite and greater than 0. Good range: 0.6 to 160.
- `heat_flow`: `0 (to fluid)` if the wall heats the fluid, or `1 (from fluid)` if the fluid gives heat to the wall.

**Result:** An Estimate with the Nusselt number, based on the inner diameter.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when the result is not a finite positive number.

**Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power 0.4 (heating) or 0.3 (cooling).

### gnielinskiNusselt

`HtConv.gnielinskiNusselt(double re, double pr, double fd)`

**In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd`: Darcy friction factor of the tube (not the Fanning factor). Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, when `re` is 1 000 or less, or when the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Gnielinski formula, which is built from the friction factor, the Reynolds number minus 1 000, and the Prandtl number.

### petukhovFrictionFactor

`HtConv.petukhovFrictionFactor(double re)`

**In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.

**Result:** An Estimate with the Darcy friction factor (dimensionless).

**It fails when:** `re` is not finite or is not greater than 0, or when 0.790 times the natural logarithm of `re`, minus 1.64, is not greater than zero. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Petukhov formula, one over the square of (0.790 times the natural logarithm of `re`, minus 1.64).

### siederTateTurbulentNusselt

`HtConv.siederTateTurbulentNusselt(double re, double pr, double viscosityRatio)`

**In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 16 700.
- `viscosity_ratio`: viscosity of the bulk fluid divided by the viscosity at the wall. Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.027, the Reynolds number to the power 0.8, the Prandtl number to the power one third and the viscosity ratio to the power 0.14.

### colburnNusselt

`HtConv.colburnNusselt(double re, double pr)`

**In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.7 to 160.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power one third.

### petukhovNusselt

`HtConv.petukhovNusselt(double re, double pr, double fd)`

**In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 to 5 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd`: Darcy friction factor (not the Fanning factor). Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, or the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Petukhov formula, which is built from the friction factor, the Reynolds number and the Prandtl number.

### hausenNusselt

`HtConv.hausenNusselt(double re, double pr, double dOverL)`

**In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `d_over_l`: inner diameter divided by tube length (both in the same unit). Must be finite and 0 or more. With 0 you get the long-tube value 3.66.

**Result:** An Estimate with the mean Nusselt number over the tube length.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Adds an entry-length term to the long-tube value 3.66, as in the Hausen formula.

### siederTateLaminarNusselt

`HtConv.siederTateLaminarNusselt(double re, double pr, double dOverL, double viscosityRatio)`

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

`HtConv.flatPlateLaminarLocalNusselt(double re, double pr)`

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

**Inputs:**

- `re`: Reynolds number at the spot, based on the distance from the front edge of the plate. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.332, the square root of the Reynolds number and the cube root of the Prandtl number.

### flatPlateLaminarAverageNusselt

`HtConv.flatPlateLaminarAverageNusselt(double re, double pr)`

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

**Inputs:**

- `re`: Reynolds number based on the plate length. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.664, the square root of the Reynolds number and the cube root of the Prandtl number.

### flatPlateTurbulentLocalNusselt

`HtConv.flatPlateTurbulentLocalNusselt(double re, double pr)`

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

**Inputs:**

- `re`: Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 to 100 000 000.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.0296, the Reynolds number to the power 0.8 and the cube root of the Prandtl number.

### flatPlateMixedAverageNusselt

`HtConv.flatPlateMixedAverageNusselt(double re, double pr, double reC)`

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

**Inputs:**

- `re`: Reynolds number based on the plate length. Must be finite and greater than 0. Good range: from `re_c` up to 100 000 000.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.
- `re_c`: Reynolds number where the flow turns rough. Must be finite and greater than 0. Often 500 000. Good range: 100 000 to 3 000 000.

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `re`, `pr` or `re_c` is not finite or is not greater than 0, or when the computed mean Nusselt number is not finite and greater than zero.

**Method:** Joins the smooth part and the rough part of the plate with one formula for the mean.

### churchillOzoeFlatPlateLocalNusselt

`HtConv.churchillOzoeFlatPlateLocalNusselt(double re, double pr)`

**In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

**Inputs:**

- `re`: Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more.

**Result:** An Estimate with the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Churchill and Ozoe formula, which fits all Prandtl numbers with one curve.

### churchillBernsteinCylinderNusselt

`HtConv.churchillBernsteinCylinderNusselt(double re, double pr)`

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

**Inputs:**

- `re`: Reynolds number, based on the cylinder diameter. Must be finite and greater than 0.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: `re` times `pr` must be 0.2 or more.

**Result:** An Estimate with the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Churchill and Bernstein formula, which fits all flow speeds with one curve.

### zukauskasCylinderNusselt

`HtConv.zukauskasCylinderNusselt(double re, double pr, double prWall)`

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

**Inputs:**

- `re`: Reynolds number, based on the cylinder diameter. Must be finite and greater than 0. Good range: 1 to 1 000 000.
- `pr`: Prandtl number of the stream. Must be finite and greater than 0. Good range: 0.7 to 500.
- `pr_wall`: Prandtl number at the wall temperature. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `re`, `pr` or `pr_wall` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies a constant, a power of the Reynolds number and a power of the Prandtl number, taken from a table for the flow range, and a factor for `pr` over `pr_wall`.

### whitakerSphereNusselt

`HtConv.whitakerSphereNusselt(double re, double pr, double viscosityRatio)`

**In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

**Inputs:**

- `re`: Reynolds number, based on the sphere diameter. Must be finite and greater than 0. Good range: 3.5 to 76 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.71 to 380.
- `viscosity_ratio`: viscosity of the stream divided by viscosity at the wall. Must be finite and greater than 0. Good range: 1 to 3.2.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Whitaker formula: 2 plus a sum of two powers of the Reynolds number, times a power of the Prandtl number and a power of the viscosity ratio.

### zukauskasTubeBankNusselt

`HtConv.zukauskasTubeBankNusselt(int layout, double re, double pr, double prWall, double stOverSl)`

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

`HtConv.zukauskasRowCorrection(int layout, int rows)`

**In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

**Inputs:**

- `layout`: `0 (aligned)` or `1 (staggered)`.
- `rows`: the number of tube rows along the flow. A whole number from 1 to 4 294 967 295 (the `u32` limit); no unit. With 20 or more, the factor is 1.

**Result:** An Estimate with the factor (dimensionless, 1 or less). It has no range flag.

**It fails when:** `rows` is 0.

**Method:** Reads the factor from a table of row counts and interpolates in a straight line between the table points.

### tubeBankMaxVelocityRatio

`HtConv.tubeBankMaxVelocityRatio(int layout, double stOverD, double slOverD)`

**In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

**Inputs:**

- `layout`: `0 (aligned)` or `1 (staggered)`.
- `st_over_d`: the pitch across the flow divided by the tube diameter. Must be finite and greater than 1.
- `sl_over_d`: the pitch along the flow divided by the tube diameter. Must be finite and greater than 0. For a staggered bank, the diagonal pitch must also be greater than 1 tube diameter.

**Result:** An Estimate with the ratio of the largest speed to the approach speed (dimensionless). It has no range flag.

**It fails when:** `st_over_d` is not finite or is 1 or less, when `sl_over_d` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. It also fails if the computed result is not finite and greater than zero.

**Method:** Divides the pitch across the flow by the free gap, and for a staggered bank uses the smaller diagonal gap if it is the narrowest one.

### churchillChuVerticalPlateNusselt

`HtConv.churchillChuVerticalPlateNusselt(double ra, double pr)`

**In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

**Inputs:**

- `ra`: Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 000 (10^12) or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Churchill and Chu formula, one curve for the whole range of Rayleigh numbers.

### churchillChuVerticalPlateLaminarNusselt

`HtConv.churchillChuVerticalPlateLaminarNusselt(double ra, double pr)`

**In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

**Inputs:**

- `ra`: Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 (10^9) or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the laminar form of the Churchill and Chu formula.

### churchillChuHorizontalCylinderNusselt

`HtConv.churchillChuHorizontalCylinderNusselt(double ra, double pr)`

**In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

**Inputs:**

- `ra`: Rayleigh number, based on the cylinder diameter and the film temperature. Must be finite and 0 or more. Good range: 10^12 or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Churchill and Chu formula for a horizontal cylinder.

### churchillSphereNaturalNusselt

`HtConv.churchillSphereNaturalNusselt(double ra, double pr)`

**In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

**Inputs:**

- `ra`: Rayleigh number, based on the sphere diameter and the film temperature. Must be finite and 0 or more. Good range: 10^11 or less.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.7 or more.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Churchill formula for a sphere: 2 plus a term in the Rayleigh number and the Prandtl number.

### horizontalPlateUpperHotNusselt

`HtConv.horizontalPlateUpperHotNusselt(double ra)`

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

**Inputs:**

- `ra`: Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 10 000 to 10^11.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses power laws of the Rayleigh number, one for the smooth range and one for the rough range.

### horizontalPlateLowerHotNusselt

`HtConv.horizontalPlateLowerHotNusselt(double ra)`

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

**Inputs:**

- `ra`: Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 100 000 to 10^10.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.27 and the fourth root of the Rayleigh number.

### hollandsHorizontalEnclosureNusselt

`HtConv.hollandsHorizontalEnclosureNusselt(double ra)`

**In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

**Inputs:**

- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 100 000 or less. Below about 1 708 the result is 1 (heat moves only by conduction).

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Hollands formula, a sum of terms in the Rayleigh number.

### globeDropkinHorizontalEnclosureNusselt

`HtConv.globeDropkinHorizontalEnclosureNusselt(double ra, double pr)`

**In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

**Inputs:**

- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 300 000 to 7 000 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0, or when `ra` is 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.069, the cube root of the Rayleigh number and the Prandtl number to the power 0.074.

### cattonVerticalEnclosureNusselt

`HtConv.cattonVerticalEnclosureNusselt(double ra, double pr, double hOverL)`

**In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

**Inputs:**

- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: `ra` at most 10^10 and `ra * pr / (0.2 + pr)` at least 1 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.001 to 100 000.
- `h_over_l`: height of the layer divided by the gap. Must be finite and greater than 0. Good range: 1 to 10.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Catton formula, which joins a low-flow and a high-flow form.

### macgregorEmeryVerticalEnclosureNusselt

`HtConv.macgregorEmeryVerticalEnclosureNusselt(double ra, double pr, double hOverL)`

**In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

**Inputs:**

- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 10 000 to 10 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 1 to 20 000.
- `h_over_l`: height of the layer divided by the gap. Must be finite and greater than 0. Good range: 10 to 40.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies a constant, a power of the Rayleigh number, a power of the Prandtl number and a power of the height over gap.

### concentricCylindersConductivityRatio

`HtConv.concentricCylindersConductivityRatio(double ra, double pr, double diameterRatio)`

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

`HtConv.concentricSpheresConductivityRatio(double ra, double pr, double diameterRatio)`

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

### haalandFrictionFactor

`HtConv.haalandFrictionFactor(double re, double relRoughness)`

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the explicit Haaland formula.

### swameeJainFrictionFactor

`HtConv.swameeJainFrictionFactor(double re, double relRoughness)`

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 5 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0.000001 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the explicit Swamee-Jain formula.

### colebrookFrictionFactor

`HtConv.colebrookFrictionFactor(double re, double relRoughness)`

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the solver does not converge within 50 steps. It also fails if the result is not finite and greater than zero.

**Method:** Solves the Colebrook equation by Newton steps, starting from the Haaland estimate.

### vdiLaminarMeanNusseltT

`HtConv.vdiLaminarMeanNusseltT(double re, double pr, double dOverL)`

**In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 0.1 to 1 000.
- `d_over_l`: inner diameter divided by tube length; finite and at least zero.

**Result:** An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the VDI entry formula for a wall at a fixed temperature.

### shahEntryMeanNusseltT

`HtConv.shahEntryMeanNusseltT(double re, double pr, double dOverL)`

**In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `pr`: Prandtl number; finite and greater than zero.
- `d_over_l`: inner diameter divided by tube length; finite and at least zero.

**Result:** An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the three Shah entry formulas, selected by the inverse of the Graetz number.

### shahLondonRectangularNusseltT

`HtConv.shahLondonRectangularNusseltT(double aspect)`

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

**Inputs:**

- `aspect`: shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Shah-London polynomial for this wall condition.

### shahLondonRectangularNusseltH1

`HtConv.shahLondonRectangularNusseltH1(double aspect)`

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

**Inputs:**

- `aspect`: shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Shah-London polynomial for this wall condition.

### rectangularHydraulicDiameter

`HtConv.rectangularHydraulicDiameter(double width, double height)`

**In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

**Inputs:**

- `width`: duct width; finite and greater than zero.
- `height`: duct height; finite and greater than zero.
- Use the same length unit for both inputs, such as metres.

**Result:** The hydraulic diameter in the same unit as the inputs, without an Estimate wrapper.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Divides twice the width times the height by their sum.

### sebanShimazakiNusselt

`HtConv.sebanShimazakiNusselt(double pe)`

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:**

- `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Seban-Shimazaki formula, 5 plus 0.025 times Pe to the power 0.8.

### skupinskiNusselt

`HtConv.skupinskiNusselt(double pe)`

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:**

- `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Skupinski formula, 4.82 plus 0.0185 times Pe to the power 0.827.

### lyonNusselt

`HtConv.lyonNusselt(double pe)`

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:**

- `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Lyon formula, 7 plus 0.025 times Pe to the power 0.8.

### flatPlateLaminarHeatFluxLocalNusselt

`HtConv.flatPlateLaminarHeatFluxLocalNusselt(double re, double pr)`

**In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

**Inputs:**

- `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, less than 500 000; for `pr`, at least 0.6.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Multiplies 0.453 by the square root of Re and the cube root of Pr.

### flatPlateTurbulentHeatFluxLocalNusselt

`HtConv.flatPlateTurbulentHeatFluxLocalNusselt(double re, double pr)`

**In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

**Inputs:**

- `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, 500 000 to 10^8; for `pr`, 0.6 to 60.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Multiplies 0.0308 by Re to the power 0.8 and the cube root of Pr.

### churchillOzoeHeatFluxLocalNusselt

`HtConv.churchillOzoeHeatFluxLocalNusselt(double re, double pr)`

**In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

**Inputs:**

- `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, at most 500 000; the product `re * pr` must be at least 100.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Churchill-Ozoe formula for a fixed heat flux.

### unheatedStartLaminarFactor

`HtConv.unheatedStartLaminarFactor(double xiOverX)`

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Inputs:**

- `xi_over_x`: unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.

**Method:** Uses the laminar unheated-start power correction.

### unheatedStartTurbulentFactor

`HtConv.unheatedStartTurbulentFactor(double xiOverX)`

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Inputs:**

- `xi_over_x`: unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.

**Method:** Uses the turbulent unheated-start power correction.

### fandCylinderNusselt

`HtConv.fandCylinderNusselt(double re, double pr)`

**In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

**Inputs:**

- `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 0.1 to 100 000.
- `pr`: Prandtl number; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Fand cylinder formula.

### perkinsLeppertCylinderNusselt

`HtConv.perkinsLeppertCylinderNusselt(double re, double pr, double viscosityRatio)`

**In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

**Inputs:**

- `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 120 000.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 1 to 7.
- `viscosity_ratio`: viscosity in the main flow divided by viscosity at the wall; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Perkins-Leppert formula with the free-stream to wall viscosity ratio.

### sanitjaiGoldsteinCylinderNusselt

`HtConv.sanitjaiGoldsteinCylinderNusselt(double re, double pr)`

**In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

**Inputs:**

- `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 90 000.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 0.7 to 176.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Sanitjai-Goldstein formula with a stable exponential term.

### popielChurchillVerticalCylinderNusselt

`HtConv.popielChurchillVerticalCylinderNusselt(double ra, double pr, double lOverD)`

**In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

**Inputs:**

- `ra`: Rayleigh number on the cylinder height; finite and greater than zero. Validity limit: at most 10^12.
- `pr`: Prandtl number at the film temperature; finite and greater than zero. Validity range: 0.01 to 100.
- `l_over_d`: cylinder height divided by diameter; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It uses cylinder height as its length.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Multiplies the Churchill-Chu vertical plate value by the Popiel-Churchill curvature correction.

### kuehnGoldsteinHorizontalCylinderNusselt

`HtConv.kuehnGoldsteinHorizontalCylinderNusselt(double ra, double pr)`

**In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

**Inputs:**

- `ra`: Rayleigh number on the cylinder diameter; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It uses diameter as its length and has no range flag.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Kuehn-Goldstein formula with a scaled power sum to avoid overflow.

### mixedConvectionNusselt

`HtConv.mixedConvectionNusselt(double nuForced, double nuNatural, double exponent, int assisting)`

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

`HtConv.richardsonNumber(double gr, double re)`

**In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

**Inputs:**

- `gr`: Grashof number; finite and at least zero.
- `re`: Reynolds number; finite and greater than zero. Use the same length scale and fluid properties for both.

**Result:** An Estimate with the Richardson number (no unit). The validity range for the result is 0.1 to 10.

**It fails when:** An input is not finite, `gr` is negative, or `re` is not greater than zero. A zero `gr` gives NoValue. It also fails if the result is not finite and greater than zero.

**Method:** Divides the Grashof number by the square of the Reynolds number.

## Other public operations

Not in this language: abs, batch_kernel, cbrt, checked, exp, exp_m1, flat_plate_laminar_local_nusselt_batch, from_f64, in_range, is_finite, is_nan, ln, ln_1p, petukhov_nusselt_batch, powf, richardson_number_batch, sqrt, to_f64, new, exact, value, std_dev, dittus_boelter_nusselt_u, dittus_boelter_nusselt_propagate

These Rust helpers have no corresponding function in the C header. Use the Java standard library
for basic arithmetic, or inspect the result range code directly.

### version

`HtConv.version()` returns the core library version as a Java string. It has no inputs or units.

### errorKind

`HtConv.errorKind(int code)` returns the error-kind enum for a C error code. No units.

### errorKindName

`HtConv.errorKindName(int code)` returns the C error-kind name as a Java string. No units.

## C header coverage

Every function in `ricemath_htconv.h` is callable. There are no excluded C functions.
Remove the `rm_htconv_` prefix and use lowerCamelCase. An `_f32` function uses the float
overload, except `rm_htconv_zukauskas_row_correction_f32`, which uses
`zukauskasRowCorrectionF32` because its inputs are integers in both forms.

### rohsenowHeatFlux

**In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `HtConv.rohsenowHeatFlux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 10).value()` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 10` gives about 81 550 W/m².

### rohsenowExcessTemperature

**In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `HtConv.rohsenowExcessTemperature(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 100000).value()` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 100000` gives about 10.70 K.

### zuberCriticalHeatFlux

**In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `HtConv.zuberCriticalHeatFlux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.131).value()` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.131` gives about 1.028e6 W/m².

### nusseltFilmThickness

**In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `HtConv.nusseltFilmThickness(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10).value()` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10` gives about 1.108e-4 m.

### nusseltFilmLocalCoefficient

**In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `HtConv.nusseltFilmLocalCoefficient(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10).value()` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10` gives about 5642 W/(m² K).

### nusseltFilmCondensationPlate

**In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `HtConv.nusseltFilmCondensationPlate(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 1, 10).value()` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 1, 10` gives about 6326 W/(m² K), with the wave flag set.

### condensateFlowPerWidth

**In plain words:** Tells how much liquid runs off one metre of plate width.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `HtConv.condensateFlowPerWidth(5000, 10, 1, 2257000).value()` with `5000, 10, 1, 2257000` gives about 0.02215 kg/(m s).

### filmReynoldsNumber

**In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `HtConv.filmReynoldsNumber(0.02, 0.000244140625).value()` with `0.02, 0.000244140625` gives 327.68, with the wave flag set.

### inclinedPlateGravity

**In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `HtConv.inclinedPlateGravity(9.75, 0.5).value()` with `9.75, 0.5` gives about 8.556 m/s².

### zuberLargePlateConstant

**In plain words:** Gives the number pi/24, about 0.1309, of the critical heat flux theory for a large flat plate.

**Inputs:** None.

**Result:** The constant, dimensionless. It cannot fail.

**Example:** `HtConv.zuberLargePlateConstant()` with `` gives about 0.1309.

## Release notes

Version 0.1.2 adds Java access to every C correlation in both precisions, detailed errors,
and concurrent calls. Requires Java 22 or later.

[Java source and downloads](https://github.com/ricemath/ricemath-ht-conv/tree/main/java)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Fin efficiencies

Lengths use one common length unit. Areas use its square. Other inputs and efficiencies have no unit.
Inputs outside the stated limits report InvalidInput; an unrepresentable result reports NoValue.
The result holds a value and a range flag. Straight and pin fins use the constant-section fin equation; annular fins use its radial form.

### straightFinEfficiencyAdiabaticTip

`HtConv.straightFinEfficiencyAdiabaticTip(0.0).value()` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### straightFinEfficiencyConvectiveTip

`HtConv.straightFinEfficiencyConvectiveTip(0.0, 0.0).value()` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### pinFinEfficiencyAdiabaticTip

`HtConv.pinFinEfficiencyAdiabaticTip(0.0).value()` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### pinFinEfficiencyConvectiveTip

`HtConv.pinFinEfficiencyConvectiveTip(0.0, 0.0).value()` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### correctedFinLength

`HtConv.correctedFinLength(1.0, 1.0).value()` gives `2`.

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m). **Result:** Length plus area/perimeter, in the input length unit, including zero. The correction is thickness/2 for a thin plate and diameter/4 for a pin.

### overallSurfaceEfficiency

`HtConv.overallSurfaceEfficiency(0.5, 1.0, 2.0).value()` gives `0.75`.

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient. **Result:** Dimensionless surface efficiency: 1 - (fin_area/total_area)(1 - fin_efficiency), in [0,1].

### annularFinEfficiencyAdiabaticTip

`HtConv.annularFinEfficiencyAdiabaticTip(1.0, 1.0).value()` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### annularFinEfficiencyConvectiveTip

`HtConv.annularFinEfficiencyConvectiveTip(1.0, 1.0, 1.0).value()` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

Use float arguments for the single precision overload.
