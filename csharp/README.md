# C# and .NET convection estimates

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-conv/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-ht-conv/blob/main/cobol/README.md)

This library estimates how well heat moves between a surface and a fluid.
Use it to size pipes, heaters, and coolers. Supply the flow, fluid, and shape numbers.
Each result holds a value and a flag for inputs outside the formula's useful range.
Most inputs and results have no unit. Geometry inputs use the same length unit throughout.

## Install

Use .NET 10 or later. The package is `RiceMath.HtConv`; it is not on NuGet yet. It needs no other package and no
separate C library: the package holds the C library `ricemath_ht_conv_capi` for each platform.
The assembly calls it through source-generated P/Invoke.

Until then, build it from the source. Start in a clone of the repository:

```
cargo build --release -p ricemath-ht-conv-capi
dotnet build csharp/src/RiceMath.HtConv.csproj
dotnet add reference csharp/src/RiceMath.HtConv.csproj
```

Set the environment variable `RICEMATH_HT_CONV_LIB` to the full path of the C library that
`cargo build` wrote in `target/release/` (for example `libricemath_ht_conv_capi.so` on Linux).

When the package is on NuGet, this command installs it:

```
dotnet add package RiceMath.HtConv
```

Platforms in the package (folder `runtimes/<rid>/native/`): `linux-x64`, `linux-arm64`, `osx-x64`,
`osx-arm64` and `win-x64`. The package has no library for `win-arm64`, because no release workflow
builds that platform. On a platform that the package does not cover, set `RICEMATH_HT_CONV_LIB`
or put the C library on the system search path.

The assembly looks for the C library in this order:

1. The file named by the environment variable `RICEMATH_HT_CONV_LIB`.
2. The library that comes with the package, next to the assembly.
3. The system library search.

If none works, the error message names `RICEMATH_HT_CONV_LIB` and the file name it expected,
for example `libricemath_ht_conv_capi.so` on Linux.

## Example

```csharp
using System;
using RiceMath.HtConv;

Estimate e = HtConv.DittusBoelterNusselt(10000.0, 0.7, HeatFlow.ToFluid);
Console.WriteLine($"Nusselt = {e.Value:F4}, out of range = {e.OutOfRange}");
```

Output:

```
Nusselt = 31.6058, out of range = 0
```

Each function has a `double` form. Where the C library has a single precision form,
the same method name also takes `float` arguments and returns a result with a `float` value.
A slice argument is a `ReadOnlySpan<double>` or a `ReadOnlySpan<float>`.
A C struct result is a `readonly record struct`.
A callback argument is a delegate. If your delegate throws, the solve stops and the same
exception is thrown again from the method.

## Results and errors

A result has `Value` and `OutOfRange`. `OutOfRange` is 0 when the inputs are inside the useful
range of the formula, and not 0 when they are outside it. The value is still given.

When the library rejects an input, the method throws `HtConvException`. The process does not stop.
The exception has these members:

- `Kind`: the `ErrorKind`, one of `InvalidInput`, `NoValue`, `OutOfRange`, `NullPointer` and the
  other members of the enum.
- `ArgumentPosition`: the zero-based position of the argument, or -1 when none is named.
- `Field` and `Reason`: the name of the argument and the reason in plain words.
- `Expected`, `Found`, `Index`, `ExpectedValue`, `FoundValue`: the counts and values of the error
  detail. `Set` tells which of them are valid.

```csharp
try
{
    HtConv.DittusBoelterNusselt(-1.0, 0.7, HeatFlow.ToFluid);
}
catch (HtConvException ex)
{
    Console.WriteLine($"{ex.Kind} at argument {ex.ArgumentPosition}, field {ex.Field}: {ex.Reason}");
}
```

Output:

```
InvalidInput at argument 0, field re: must be finite and greater than 0
```

A status code of the C library never reaches your code as a number.

## F# example

```fsharp
open RiceMath.HtConv

let e = HtConv.DittusBoelterNusselt(10000.0, 0.7, HeatFlow.ToFluid)
printfn "Nusselt = %.4f, out of range = %d" e.Value e.OutOfRange
```

## Visual Basic example

```vb
Imports RiceMath.HtConv

Module Example
    Sub Main()
        Dim e As Estimate = HtConv.DittusBoelterNusselt(10000.0, 0.7, HeatFlow.ToFluid)
        Console.WriteLine("Nusselt = {0:F4}, out of range = {1}", e.Value, e.OutOfRange)
    End Sub
End Module
```

## Numbers with an uncertainty

A measured number is a value and a standard deviation, in the unit of the value. Each method
that takes real numbers has an overload with the same name that takes `Measured` for each real
input, in the order of the plain method. A fixed choice such as `HeatFlow` stays as it is.
`Measured.Exact(x)` is an exact input (standard deviation 0). The plain call and the uncertain
call, side by side:

```csharp
using System;
using RiceMath.HtConv;

double plain = HtConv.ColburnNusselt(20000.0, 0.8).Value;
UncertainEstimate r = HtConv.ColburnNusselt(new Measured(20000.0, 200.0), new Measured(0.8, 0.06));
Console.WriteLine($"plain = {plain:F4}");
Console.WriteLine($"value = {r.Value:F4}, std_dev = {r.StdDev:F4}");
foreach (string w in r.Warnings)
{
    Console.WriteLine(w);
}
```

Output:

```
plain = 58.9181
value = 58.9181, std_dev = 1.5465
near_limit: pr
```

The value of the uncertain result has the same bits as the plain result. `Gradient` holds the
partial derivatives. A warning `near_limit` means that the value plus or minus 2 standard
deviations of an input leaves the range of that input: the result is complete, the warning names
the input, and `ToString()` shows it. When an output is unavailable (a jump), `IsAvailable` is
false and a read of `Value` or `StdDev` throws `HtConvException` with the reason. A standard
deviation that is negative, infinite or NaN throws `HtConvException` with the kind `BadStdDev`.
For correlated inputs, the method with the ending `Propagate` takes spans of values and
standard deviations and a row-major correlation matrix (an empty span means independent inputs).

Plain calls do not change.

## Functions that this binding does not wrap

The C library has two helper functions that C# does not need. The binding gives the error kind
as the `ErrorKind` enum and the name as `ErrorKind.ToString()`.

- `rm_htconv_error_kind`: it reads a status code, and the binding never gives a status code to the caller.
- `rm_htconv_error_kind_name`: it returns a C string, and the enum name replaces it.

## Functions

Method names are the function names in PascalCase, for example `DittusBoelterNusselt`.
Where the library has a single precision form, call the same method with `float` arguments.

### Abs

**In plain words:** Gives the size of a number without its sign. Use it to compare how far a difference is from zero.

**Inputs:** - `self`: any number; its unit is kept.

**Result:** The absolute value.

**It fails when:** It returns no error; NaN gives NaN.

### AnnularFinEfficiencyAdiabaticTip

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

### AnnularFinEfficiencyConvectiveTip

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

### BatchKernel

**In plain words:** Tells you which kernel runs the batch lanes. Today the answer is scalar.

**Inputs:** None.

**Result:** The text `scalar`.

**It fails when:** It does not fail.

### CattonVerticalEnclosureNusselt

**In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

**Inputs:** - `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: `ra` at most 10^10 and `ra * pr / (0.2 + pr)` at least 1 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.001 to 100 000.
- `h_over_l`: height of the layer divided by the gap. Must be finite and greater than 0. Good range: 1 to 10.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero.

### Cbrt

**In plain words:** Finds the number which gives your input when multiplied by itself three times. Use it when a calculation needs a cube root.

**Inputs:** - `self`: any number; use no unit or account for the cube root of its unit.

**Result:** The real cube root; negative inputs give negative roots.

**It fails when:** It returns no error; NaN gives NaN.

### Checked

**In plain words:** Gives you the value only when the estimate has no range warning. Use it when your program must stop on a value outside the stated range.

**Inputs:** - `self`: an Estimate, passed by value; the value keeps its original unit.

**Result:** The stored value when no range flag is set.

**It fails when:** A range flag is set; the error is OutOfRange with the input name.

### ChurchillBernsteinCylinderNusselt

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

**Inputs:** - `re`: Reynolds number, based on the cylinder diameter. Must be finite and greater than 0.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: `re` times `pr` must be 0.2 or more.

**Result:** An Estimate with the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### ChurchillChuHorizontalCylinderNusselt

**In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

**Inputs:** - `ra`: Rayleigh number, based on the cylinder diameter and the film temperature. Must be finite and 0 or more. Good range: 10^12 or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### ChurchillChuVerticalPlateLaminarNusselt

**In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

**Inputs:** - `ra`: Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 (10^9) or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### ChurchillChuVerticalPlateNusselt

**In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

**Inputs:** - `ra`: Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 000 (10^12) or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### ChurchillOzoeFlatPlateLocalNusselt

**In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

**Inputs:** - `re`: Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more.

**Result:** An Estimate with the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### ChurchillOzoeHeatFluxLocalNusselt

**In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

**Inputs:** - `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, at most 500 000; the product `re * pr` must be at least 100.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### ChurchillSphereNaturalNusselt

**In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

**Inputs:** - `ra`: Rayleigh number, based on the sphere diameter and the film temperature. Must be finite and 0 or more. Good range: 10^11 or less.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.7 or more.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### ColburnNusselt

**In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

**Inputs:** - `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.7 to 160.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### ColebrookFrictionFactor

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:** - `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the solver does not converge within 50 steps. It also fails if the result is not finite and greater than zero.

### ConcentricCylindersConductivityRatio

**In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

**Inputs:** - `ra`: Rayleigh number, based on the gap width. Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_c`, not this input directly; see below.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `diameter_ratio`: outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).

**It fails when:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero.

### ConcentricSpheresConductivityRatio

**In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

**Inputs:** - `ra`: Rayleigh number, based on the gap width. Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_s`, not this input directly; see below.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `diameter_ratio`: outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).

**It fails when:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero.

### CorrectedFinLength

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m).

**Result:** Corrected length in the input length unit, including zero.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

### DittusBoelterNusselt

**In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

**Inputs:** - `re`: Reynolds number of the flow, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number of the fluid. Must be finite and greater than 0. Good range: 0.6 to 160.
- `heat_flow`: `HeatFlow::ToFluid` if the wall heats the fluid, or `HeatFlow::FromFluid` if the fluid gives heat to the wall.

**Result:** An Estimate with the Nusselt number, based on the inner diameter.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when the result is not a finite positive number.

### Exp

**In plain words:** Finds how much a quantity grows under a natural exponential rule. Use it for formulas that describe growth or decay.

**Inputs:** - `self`: any number with no unit.

**Result:** e raised to the input.

**It fails when:** It returns no error; large positive inputs can give infinity and large negative inputs can round to zero.

### ExpM1

**In plain words:** Finds the change from one in an exponential value. Use it when the input is close to zero and small changes matter.

**Inputs:** - `self`: any number with no unit.

**Result:** e raised to the input, minus one.

**It fails when:** It returns no error; large positive inputs can give infinity and NaN gives NaN.

### FandCylinderNusselt

**In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

**Inputs:** - `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 0.1 to 100 000.
- `pr`: Prandtl number; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### FlatPlateLaminarAverageNusselt

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

**Inputs:** - `re`: Reynolds number based on the plate length. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### FlatPlateLaminarHeatFluxLocalNusselt

**In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

**Inputs:** - `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, less than 500 000; for `pr`, at least 0.6.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### FlatPlateLaminarLocalNusselt

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

**Inputs:** - `re`: Reynolds number at the spot, based on the distance from the front edge of the plate. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### FlatPlateLaminarLocalNusseltBatch

**In plain words:** Runs the laminar flat plate local Nusselt number for many inputs in one call. Each result is the same as the single call.

**Inputs:** - One slice for each input of the single function, all of the same length.
- `out`: a slice of results, of the same length.

**Result:** One result in `out` for each lane. The same bits or the same error as `flat_plate_laminar_local_nusselt`.

**It fails when:** A slice has a different length. The call then returns a length error and writes nothing.

### FlatPlateMixedAverageNusselt

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

**Inputs:** - `re`: Reynolds number based on the plate length. Must be finite and greater than 0. Good range: from `re_c` up to 100 000 000.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.
- `re_c`: Reynolds number where the flow turns rough. Must be finite and greater than 0. Often 500 000. Good range: 100 000 to 3 000 000.

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `re`, `pr` or `re_c` is not finite or is not greater than 0, or when the computed mean Nusselt number is not finite and greater than zero.

### FlatPlateTurbulentHeatFluxLocalNusselt

**In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

**Inputs:** - `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, 500 000 to 10^8; for `pr`, 0.6 to 60.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### FlatPlateTurbulentLocalNusselt

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

**Inputs:** - `re`: Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 to 100 000 000.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### FromF64

**In plain words:** Converts a number to the number type your calculation uses. Use it to give the same constant to code that supports either number type.

**Inputs:** - `v`: any f64 number, including infinity and NaN; its unit is kept.

**Result:** The nearest value in the selected type; a value too large for f32 becomes infinity.

**It fails when:** It returns no error; NaN remains NaN.

### GlobeDropkinHorizontalEnclosureNusselt

**In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

**Inputs:** - `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 300 000 to 7 000 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0, or when `ra` is 0. It also fails if the computed result is not finite and greater than zero.

### GnielinskiNusselt

**In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

**Inputs:** - `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd`: Darcy friction factor of the tube (not the Fanning factor). Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, when `re` is 1 000 or less, or when the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.

### HaalandFrictionFactor

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:** - `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero.

### HausenNusselt

**In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

**Inputs:** - `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `d_over_l`: inner diameter divided by tube length (both in the same unit). Must be finite and 0 or more. With 0 you get the long-tube value 3.66.

**Result:** An Estimate with the mean Nusselt number over the tube length.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

### HollandsHorizontalEnclosureNusselt

**In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

**Inputs:** - `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 100 000 or less. Below about 1 708 the result is 1 (heat moves only by conduction).

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

### HorizontalPlateLowerHotNusselt

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

**Inputs:** - `ra`: Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 100 000 to 10^10.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

### HorizontalPlateUpperHotNusselt

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

**Inputs:** - `ra`: Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 10 000 to 10^11.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

### InRange

**In plain words:** Tells you whether the formula was used within its stated input range. Use it before you rely on an estimate.

**Inputs:** - `self`: a reference to an Estimate; no unit or numeric restriction.

**Result:** True if there is no range flag; false otherwise.

**It fails when:** It does not return an error.

### IsFinite

**In plain words:** Tells you whether a number has a finite value. Use it to reject infinity and undefined results.

**Inputs:** - `self`: any number; no unit restriction.

**Result:** True for a finite number; false for infinity and NaN.

**It fails when:** It does not return an error.

### IsNan

**In plain words:** Tells you whether a number is the undefined-number marker. Use it to detect an undefined calculation.

**Inputs:** - `self`: any number; no unit restriction.

**Result:** True for NaN; false for all other values.

**It fails when:** It does not return an error.

### KuehnGoldsteinHorizontalCylinderNusselt

**In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

**Inputs:** - `ra`: Rayleigh number on the cylinder diameter; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It uses diameter as its length and has no range flag.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### Ln

**In plain words:** Finds the natural logarithm of a number. This is the power of e that would give that number.

**Inputs:** - `self`: a positive number with no unit.

**Result:** The natural logarithm.

**It fails when:** It returns no error; zero gives negative infinity, and negative inputs give NaN.

### Ln1p

**In plain words:** Finds the natural logarithm after adding one to a number. Use it when the input is close to zero and adding one would lose detail.

**Inputs:** - `self`: a number greater than minus one, with no unit.

**Result:** The natural logarithm of one plus the input.

**It fails when:** It returns no error; minus one gives negative infinity, and smaller values give NaN.

### LyonNusselt

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:** - `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

### MacgregorEmeryVerticalEnclosureNusselt

**In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

**Inputs:** - `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 10 000 to 10 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 1 to 20 000.
- `h_over_l`: height of the layer divided by the gap. Must be finite and greater than 0. Good range: 10 to 40.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero.

### MixedConvectionNusselt

**In plain words:** Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.

**Inputs:** - `nu_forced`: Nusselt number from forced flow; finite and at least zero.
- `nu_natural`: Nusselt number from natural flow; finite and at least zero. Use the same surface and length scale for both numbers.
- `exponent`: combination power; finite and greater than zero. Validity range: 3 to 4.
- `assisting`: true if natural flow helps forced flow, false if it opposes it; no unit.

**Result:** An Estimate with the Nusselt number (no unit). If `nu_forced` is zero, it returns the natural value for either direction.

**It fails when:** A number is not finite, either Nusselt number is negative, or the exponent is not greater than zero. With positive forced flow and opposing flow, it fails when the natural term is at least the forced term. It also fails if the result is not finite and greater than zero.

### OverallSurfaceEfficiency

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient.

**Result:** Dimensionless surface efficiency in [0,1].

**It fails when:** An argument violates these limits or a finite result cannot be computed.

### PerkinsLeppertCylinderNusselt

**In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

**Inputs:** - `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 120 000.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 1 to 7.
- `viscosity_ratio`: viscosity in the main flow divided by viscosity at the wall; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### PetukhovFrictionFactor

**In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

**Inputs:** - `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.

**Result:** An Estimate with the Darcy friction factor (dimensionless).

**It fails when:** `re` is not finite or is not greater than 0, or when 0.790 times the natural logarithm of `re`, minus 1.64, is not greater than zero. It also fails if the computed result is not finite and greater than zero.

### PetukhovNusselt

**In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

**Inputs:** - `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 to 5 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd`: Darcy friction factor (not the Fanning factor). Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, or the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.

### PetukhovNusseltBatch

**In plain words:** Runs the Petukhov Nusselt number for many inputs in one call. Each result is the same as the single call.

**Inputs:** - One slice for each input of the single function, all of the same length.
- `out`: a slice of results, of the same length.

**Result:** One result in `out` for each lane. The same bits or the same error as `petukhov_nusselt`.

**It fails when:** A slice has a different length. The call then returns a length error and writes nothing.

### PinFinEfficiencyAdiabaticTip

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

### PinFinEfficiencyConvectiveTip

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

### PopielChurchillVerticalCylinderNusselt

**In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

**Inputs:** - `ra`: Rayleigh number on the cylinder height; finite and greater than zero. Validity limit: at most 10^12.
- `pr`: Prandtl number at the film temperature; finite and greater than zero. Validity range: 0.01 to 100.
- `l_over_d`: cylinder height divided by diameter; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It uses cylinder height as its length.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### Powf

**In plain words:** Raises a number to a chosen power. Use it when a formula calls for a power that is not a whole number.

**Inputs:** - `self`: the base, with no unit.
- `p`: the power, with no unit; a negative base requires a whole-number power for a real result.

**Result:** The base raised to the power.

**It fails when:** It returns no error; undefined real powers give NaN and results too large can become infinity.

### RectangularHydraulicDiameter

**In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

**Inputs:** - `width`: duct width; finite and greater than zero.
- `height`: duct height; finite and greater than zero.
- Use the same length unit for both inputs, such as metres.

**Result:** The hydraulic diameter in the same unit as the inputs, without an Estimate wrapper.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### RichardsonNumber

**In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

**Inputs:** - `gr`: Grashof number; finite and at least zero.
- `re`: Reynolds number; finite and greater than zero. Use the same length scale and fluid properties for both.

**Result:** An Estimate with the Richardson number (no unit). The validity range for the result is 0.1 to 10.

**It fails when:** An input is not finite, `gr` is negative, or `re` is not greater than zero. A zero `gr` gives NoValue. It also fails if the result is not finite and greater than zero.

### RichardsonNumberBatch

**In plain words:** Runs the Richardson number for many inputs in one call. Each result is the same as the single call.

**Inputs:** - One slice for each input of the single function, all of the same length.
- `out`: a slice of results, of the same length.

**Result:** One result in `out` for each lane. The same bits or the same error as `richardson_number`.

**It fails when:** A slice has a different length. The call then returns a length error and writes nothing.

### SanitjaiGoldsteinCylinderNusselt

**In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

**Inputs:** - `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 90 000.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 0.7 to 176.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

### SebanShimazakiNusselt

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:** - `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

### ShahEntryMeanNusseltT

**In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

**Inputs:** - `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `pr`: Prandtl number; finite and greater than zero.
- `d_over_l`: inner diameter divided by tube length; finite and at least zero.

**Result:** An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero.

### ShahLondonRectangularNusseltH1

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

**Inputs:** - `aspect`: shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.

### ShahLondonRectangularNusseltT

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

**Inputs:** - `aspect`: shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.

### SiederTateLaminarNusselt

**In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

**Inputs:** - `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.48 to 16 700.
- `d_over_l`: inner diameter divided by tube length. Must be finite and 0 or more.
- `viscosity_ratio`: bulk viscosity divided by wall viscosity. Must be finite and greater than 0. Good range: 0.0044 to 9.75.

**Result:** An Estimate with the mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0, or when `d_over_l` is 0 (the formula gives no positive value). It also fails if the computed result is not finite and greater than zero.

### SiederTateTurbulentNusselt

**In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

**Inputs:** - `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 16 700.
- `viscosity_ratio`: viscosity of the bulk fluid divided by the viscosity at the wall. Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### SkupinskiNusselt

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Inputs:** - `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

### Sqrt

**In plain words:** Finds the number which gives your input when multiplied by itself. Use it when a calculation needs a square root.

**Inputs:** - `self`: a number at least zero; use no unit or account for the square root of its unit.

**Result:** The square root.

**It fails when:** It returns no error; negative numbers give NaN.

### StraightFinEfficiencyAdiabaticTip

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

### StraightFinEfficiencyConvectiveTip

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

### SwameeJainFrictionFactor

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Inputs:** - `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 5 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0.000001 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero.

### ToF64

**In plain words:** Converts a number to the wider number type. Use it to read either supported number type as f64.

**Inputs:** - `self`: any f32 or f64 number; its unit is kept.

**Result:** The same value as f64, with no rounding loss.

**It fails when:** It returns no error; infinity and NaN are kept.

### TubeBankMaxVelocityRatio

**In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

**Inputs:** - `layout`: `TubeLayout::Aligned` or `TubeLayout::Staggered`.
- `st_over_d`: the pitch across the flow divided by the tube diameter. Must be finite and greater than 1.
- `sl_over_d`: the pitch along the flow divided by the tube diameter. Must be finite and greater than 0. For a staggered bank, the diagonal pitch must also be greater than 1 tube diameter.

**Result:** An Estimate with the ratio of the largest speed to the approach speed (dimensionless). It has no range flag.

**It fails when:** `st_over_d` is not finite or is 1 or less, when `sl_over_d` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. It also fails if the computed result is not finite and greater than zero.

### UnheatedStartLaminarFactor

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Inputs:** - `xi_over_x`: unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.

### UnheatedStartTurbulentFactor

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Inputs:** - `xi_over_x`: unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.

### VdiLaminarMeanNusseltT

**In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

**Inputs:** - `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 0.1 to 1 000.
- `d_over_l`: inner diameter divided by tube length; finite and at least zero.

**Result:** An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero.

### WhitakerSphereNusselt

**In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

**Inputs:** - `re`: Reynolds number, based on the sphere diameter. Must be finite and greater than 0. Good range: 3.5 to 76 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.71 to 380.
- `viscosity_ratio`: viscosity of the stream divided by viscosity at the wall. Must be finite and greater than 0. Good range: 1 to 3.2.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### ZukauskasCylinderNusselt

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

**Inputs:** - `re`: Reynolds number, based on the cylinder diameter. Must be finite and greater than 0. Good range: 1 to 1 000 000.
- `pr`: Prandtl number of the stream. Must be finite and greater than 0. Good range: 0.7 to 500.
- `pr_wall`: Prandtl number at the wall temperature. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `re`, `pr` or `pr_wall` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

### ZukauskasRowCorrection

**In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

**Inputs:** - `layout`: `TubeLayout::Aligned` or `TubeLayout::Staggered`.
- `rows`: the number of tube rows along the flow. A whole number from 1 to 4 294 967 295 (the `u32` limit); no unit. With 20 or more, the factor is 1.

**Result:** An Estimate with the factor (dimensionless, 1 or less). It has no range flag.

**It fails when:** `rows` is 0.

### ZukauskasTubeBankNusselt

**In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

**Inputs:** - `layout`: `TubeLayout::Aligned` (tubes in straight lines) or `TubeLayout::Staggered` (tubes in a zigzag).
- `re`: Reynolds number, based on the tube diameter and the largest velocity in the bank. Must be finite and greater than 0. Good range: 10 to 2 000 000.
- `pr`: Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 500.
- `pr_wall`: Prandtl number at the wall. Must be finite and greater than 0.
- `st_over_sl`: the pitch across the flow divided by the pitch along the flow. Must be finite and greater than 0. For aligned tubes, 0.7 or more.

**Result:** An Estimate with the mean Nusselt number for a bank of 20 rows or more.

**It fails when:** `re`, `pr`, `pr_wall` or `st_over_sl` is not finite or is not greater than 0, or when the result is not a finite positive number.

## Other public operations

Not in this language: new, exact, value, std_dev, dittus_boelter_nusselt_u, dittus_boelter_nusselt_propagate

These Rust helpers build or read an uncertain number. The C# binding has no matching function.

### RohsenowHeatFlux

**In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `HtConv.RohsenowHeatFlux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 10).Value` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 10` gives about 81 550 W/m².

### RohsenowExcessTemperature

**In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `HtConv.RohsenowExcessTemperature(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 100000).Value` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 100000` gives about 10.70 K.

### ZuberCriticalHeatFlux

**In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `HtConv.ZuberCriticalHeatFlux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.131).Value` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.131` gives about 1.028e6 W/m².

### NusseltFilmThickness

**In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `HtConv.NusseltFilmThickness(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10).Value` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10` gives about 1.108e-4 m.

### NusseltFilmLocalCoefficient

**In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `HtConv.NusseltFilmLocalCoefficient(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10).Value` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10` gives about 5642 W/(m² K).

### NusseltFilmCondensationPlate

**In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `HtConv.NusseltFilmCondensationPlate(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 1, 10).Value` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 1, 10` gives about 6326 W/(m² K), with the wave flag set.

### CondensateFlowPerWidth

**In plain words:** Tells how much liquid runs off one metre of plate width.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `HtConv.CondensateFlowPerWidth(5000, 10, 1, 2257000).Value` with `5000, 10, 1, 2257000` gives about 0.02215 kg/(m s).

### FilmReynoldsNumber

**In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `HtConv.FilmReynoldsNumber(0.02, 0.000244140625).Value` with `0.02, 0.000244140625` gives 327.68, with the wave flag set.

### InclinedPlateGravity

**In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `HtConv.InclinedPlateGravity(9.75, 0.5).Value` with `9.75, 0.5` gives about 8.556 m/s².

### ZuberLargePlateConstant

**In plain words:** Gives the number pi/24, about 0.1309, of the critical heat flux theory for a large flat plate.

**Inputs:** None.  
**Result:** The constant, dimensionless. It cannot fail.  
**Example:** `HtConv.ZuberLargePlateConstant()` with `` gives about 0.1309.

## Release notes

- First release of the C# binding. It covers every function of the C library except the two named above.

Source and issues: https://github.com/ricemath/ricemath-ht-conv/tree/main/csharp

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
