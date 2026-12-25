# Ada library

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-conv/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-ht-conv/blob/main/cobol/README.md)

`ricemath_ht_conv` is a native Ada 2022 library. It estimates heat transfer in pipes, over plates, around cylinders and spheres, in enclosures and in tube banks. Each function takes plain numbers and returns a Nusselt number, a friction factor or a ratio. It uses no C code and no other library. It works with `Float` and `Long_Float`.

## Install

The crate is not in the Alire index yet. With Alire, use a copy of this repository. Replace `<path of the copy>` with the folder of the copy:

```sh
git clone https://github.com/ricemath/ricemath-ht-conv
alr with ricemath_ht_conv --use=<path of the copy>/ada
```

From a clone of the repository:

```sh
git clone https://github.com/ricemath/ricemath-ht-conv
cd ricemath-ht-conv/ada
alr build
```

Without Alire, build with GNAT: `gprbuild -p -Pricemath_ht_conv.gpr`. To use the library in your own project, write `with "path/to/ada/ricemath_ht_conv.gpr";` in your project file. Use GNAT with Ada 2022 support.

## How to call a function

Each module is a generic package. Instantiate it with `Ricemath_Ht_Conv.Single` (for `Float`) or `Ricemath_Ht_Conv.Double` (for `Long_Float`). All inputs are dimensionless numbers, so form every group with one consistent set of units. Lengths in `Rectangular_Hydraulic_Diameter` must have the same unit, and the result has that unit.

Each function returns a variant record. `Kind` is `Success`, `Invalid_Input`, `No_Value` or `Out_Of_Range`. When `Kind` is `Success`, `Value` holds the number and `Value.Out_Of_Range` names the first input outside the validity range of the correlation (an empty string means none). `In_Range` tests that flag, and `Checked` turns a flagged result into an error. When `Kind` is not `Success`, `Fault` holds the error.

Three functions return `Scalar_Result` instead of `Estimate_Result`: `Rectangular_Hydraulic_Diameter`, `Unheated_Start_Laminar_Factor` and `Unheated_Start_Turbulent_Factor`. They have no range flag. `Zukauskas_Row_Correction` takes the row count as a `Natural`. Tube-bank functions take a `Tube_Layout` (`Aligned` or `Staggered`). `Dittus_Boelter_Nusselt` takes a `Heat_Flow` (`To_Fluid` or `From_Fluid`).

### Straight_Fin_Efficiency_Adiabatic_Tip

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Call:** `F.Straight_Fin_Efficiency_Adiabatic_Tip (1.0)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

Instantiate `package F is new Ricemath_Ht_Conv.Fin (Double);` for double precision.

```ada
Value := F.Straight_Fin_Efficiency_Adiabatic_Tip (1.0);
--  Value.Value.Value = 0.761594155956 (rounded to 12 significant digits).
```

### Straight_Fin_Efficiency_Convective_Tip

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Call:** `F.Straight_Fin_Efficiency_Convective_Tip (1.0, 0.125)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

Instantiate `package F is new Ricemath_Ht_Conv.Fin (Double);` for double precision.

```ada
Value := F.Straight_Fin_Efficiency_Convective_Tip (1.0, 0.125);
--  Value.Value.Value = 0.719580186121 (rounded to 12 significant digits).
```

### Pin_Fin_Efficiency_Adiabatic_Tip

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Call:** `F.Pin_Fin_Efficiency_Adiabatic_Tip (1.0)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

Instantiate `package F is new Ricemath_Ht_Conv.Fin (Double);` for double precision.

```ada
Value := F.Pin_Fin_Efficiency_Adiabatic_Tip (1.0);
--  Value.Value.Value = 0.761594155956 (rounded to 12 significant digits).
```

### Pin_Fin_Efficiency_Convective_Tip

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Call:** `F.Pin_Fin_Efficiency_Convective_Tip (1.0, 0.125)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

Instantiate `package F is new Ricemath_Ht_Conv.Fin (Double);` for double precision.

```ada
Value := F.Pin_Fin_Efficiency_Convective_Tip (1.0, 0.125);
--  Value.Value.Value = 0.719580186121 (rounded to 12 significant digits).
```

### Corrected_Fin_Length

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Call:** `F.Corrected_Fin_Length (0.02, 0.001)`

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m).

**Result:** Corrected length in the input length unit, including zero.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** Add tip area divided by perimeter to the physical length. For a thin plate the correction is thickness/2; for a pin it is diameter/4.

**Example:**

Instantiate `package F is new Ricemath_Ht_Conv.Fin (Double);` for double precision.

```ada
Value := F.Corrected_Fin_Length (0.02, 0.001);
--  Value.Value.Value = 0.0210000000000 (rounded to 12 significant digits).
```

### Overall_Surface_Efficiency

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Call:** `F.Overall_Surface_Efficiency (0.8, 0.75, 1.0)`

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient.

**Result:** Dimensionless surface efficiency in [0,1].

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** Add the heat rates of the exposed base and all fins: 1 - (fin_area/total_area)(1 - fin_efficiency).

**Example:**

Instantiate `package F is new Ricemath_Ht_Conv.Fin (Double);` for double precision.

```ada
Value := F.Overall_Surface_Efficiency (0.8, 0.75, 1.0);
--  Value.Value.Value = 0.850000000000 (rounded to 12 significant digits).
```

### Annular_Fin_Efficiency_Adiabatic_Tip

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Call:** `F.Annular_Fin_Efficiency_Adiabatic_Tip (1.0, 2.0)`

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The radial fin equation with modified Bessel functions.

**Example:**

Instantiate `package F is new Ricemath_Ht_Conv.Fin (Double);` for double precision.

```ada
Value := F.Annular_Fin_Efficiency_Adiabatic_Tip (1.0, 2.0);
--  Value.Value.Value = 0.691539772136 (rounded to 12 significant digits).
```

### Annular_Fin_Efficiency_Convective_Tip

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Call:** `F.Annular_Fin_Efficiency_Convective_Tip (1.0, 2.0, 0.125)`

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The radial fin equation with modified Bessel functions.

**Example:**

Instantiate `package F is new Ricemath_Ht_Conv.Fin (Double);` for double precision.

```ada
Value := F.Annular_Fin_Efficiency_Convective_Tip (1.0, 2.0, 0.125);
--  Value.Value.Value = 0.637204776010 (rounded to 12 significant digits).
```

## Errors

Invalid inputs fail first, in argument order, with `Invalid_Input`. A valid input that gives no finite positive result gives `No_Value`. A result outside the validity range is still a value; its `Out_Of_Range` text names the first failed input. `Display (Fault)` gives the text of an error, for example `invalid input re: must be finite and greater than 0`.

## Example

The program in [ada/examples/](../ada/examples/) calls three functions. The last call fails on purpose. The test `Docs_Tests` in `ada/tests/` keeps this code and this output equal to the files.

<!-- code of ada/examples/heat_example.adb -->
```ada
--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

with Ada.Long_Float_Text_IO;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Internal_Classic;
with Ricemath_Ht_Conv.Internal_Turbulent;

package body Heat_Example is
   use Ricemath_Ht_Conv;
   use Ricemath_Ht_Conv.Double;
   package Classic is new Ricemath_Ht_Conv.Internal_Classic (Double);
   package Turbulent is new Ricemath_Ht_Conv.Internal_Turbulent (Double);

   function Text (Value : Long_Float) return String;
   function Text (Value : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Value, Aft => 4, Exp => 0);
      for Start in Buffer'Range loop
         if Buffer (Start) /= ' ' then
            return Buffer (Start .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Text;

   function Line (Name : String; Item : Estimate_Result) return String;
   function Line (Name : String; Item : Estimate_Result) return String is
   begin
      if Item.Kind /= Success then
         return Name & " error: " & Display (Item.Fault) & ASCII.LF;
      end if;
      return
        Name
        & ": "
        & Text (Item.Value.Value)
        & "; in range: "
        & Boolean'Image (In_Range (Item.Value))
        & ASCII.LF;
   end Line;

   function Report return String is
   begin
      return
        Line ("colburn", Classic.Colburn_Nusselt (20_000.0, 0.7))
        & Line
            ("dittus-boelter",
             Turbulent.Dittus_Boelter_Nusselt (20_000.0, 0.7, To_Fluid))
        & Line
            ("dittus-boelter",
             Turbulent.Dittus_Boelter_Nusselt (0.0, 0.7, To_Fluid));
   end Report;
end Heat_Example;
```

<!-- expected output of ada/examples/run_example.adb -->
```text
colburn: 56.3531; in range: TRUE
dittus-boelter: 55.0289; in range: TRUE
dittus-boelter error: invalid input re: must be finite and greater than 0
```

## Functions

## Annulus

Instantiate the package once: `package Annulus is new Ricemath_Ht_Conv.Annulus (Ricemath_Ht_Conv.Double);`

### Concentric_Cylinders_Conductivity_Ratio

**In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

**Ada call:**

```ada
function Concentric_Cylinders_Conductivity_Ratio
  (Ra, Pr, Diameter_Ratio : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Ra`: Rayleigh number, based on the gap width. Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_c`, not this input directly; see below.
- `Pr`: Prandtl number. Must be finite and greater than 0.
- `Diameter_Ratio`: outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).

**It fails when:** `Ra` is not finite or is less than 0, when `Pr` is not finite or is not greater than 0, when `Diameter_Ratio` is not finite or is 1 or less, or when `Ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Raithby-Hollands cylinder formula with an effective Rayleigh number.

With `r = diameter_ratio`, `x = (r - 1) / 2`, and `s = 1 + r^(-3/5)`,
`Ra_c = ln(r)^4 * ra / (x^3 * s^5)`.
The validity range is 100 to 10^7 for `Ra_c`; the flag names `Ra`.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Annulus.Concentric_Cylinders_Conductivity_Ratio (Ra => Ra, Pr => Pr, Diameter_Ratio => Diameter_Ratio);
```

### Concentric_Spheres_Conductivity_Ratio

**In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

**Ada call:**

```ada
function Concentric_Spheres_Conductivity_Ratio
  (Ra, Pr, Diameter_Ratio : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Ra`: Rayleigh number, based on the gap width. Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_s`, not this input directly; see below.
- `Pr`: Prandtl number. Must be finite and greater than 0.
- `Diameter_Ratio`: outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).

**It fails when:** `Ra` is not finite or is less than 0, when `Pr` is not finite or is not greater than 0, when `Diameter_Ratio` is not finite or is 1 or less, or when `Ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Raithby-Hollands sphere formula with an effective Rayleigh number.

With `r = diameter_ratio`, `x = (r - 1) / 2`, and `s = 1 + r^(-7/5)`,
`Ra_s = x * ra / (r^4 * s^5)`.
The validity range is 100 to 10^4 for `Ra_s`; the flag names `Ra`.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Annulus.Concentric_Spheres_Conductivity_Ratio (Ra => Ra, Pr => Pr, Diameter_Ratio => Diameter_Ratio);
```

## Cylinders and spheres in cross flow

Instantiate the package once: `package Cylinder_Sphere is new Ricemath_Ht_Conv.Cylinder_Sphere (Ricemath_Ht_Conv.Double);`

### Churchill_Bernstein_Cylinder_Nusselt

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

**Ada call:**

```ada
function Churchill_Bernstein_Cylinder_Nusselt
  (Re, Pr : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number, based on the cylinder diameter. Must be finite and greater than 0.
- `Pr`: Prandtl number. Must be finite and greater than 0. Good range: `Re` times `Pr` must be 0.2 or more.

**Result:** An Estimate with the mean Nusselt number. The range flag `pe` shows when `Re` times `Pr` is below 0.2.

**It fails when:** `Re` or `Pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Churchill and Bernstein formula, which fits all flow speeds with one curve.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Cylinder_Sphere.Churchill_Bernstein_Cylinder_Nusselt (Re => Re, Pr => Pr);
```

### Zukauskas_Cylinder_Nusselt

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

**Ada call:**

```ada
function Zukauskas_Cylinder_Nusselt
  (Re, Pr, Pr_Wall : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number, based on the cylinder diameter. Must be finite and greater than 0. Good range: 1 to 1 000 000.
- `Pr`: Prandtl number of the stream. Must be finite and greater than 0. Good range: 0.7 to 500.
- `Pr_Wall`: Prandtl number at the wall temperature. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `Re`, `Pr` or `Pr_Wall` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies a constant, a power of the Reynolds number and a power of the Prandtl number, taken from a table for the flow range, and a factor for `Pr` over `Pr_Wall`.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Cylinder_Sphere.Zukauskas_Cylinder_Nusselt (Re => Re, Pr => Pr, Pr_Wall => Pr_Wall);
```

### Whitaker_Sphere_Nusselt

**In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

**Ada call:**

```ada
function Whitaker_Sphere_Nusselt
  (Re, Pr, Viscosity_Ratio : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number, based on the sphere diameter. Must be finite and greater than 0. Good range: 3.5 to 76 000.
- `Pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.71 to 380.
- `Viscosity_Ratio`: viscosity of the stream divided by viscosity at the wall. Must be finite and greater than 0. Good range: 1 to 3.2.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `Re`, `Pr` or `Viscosity_Ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Whitaker formula: 2 plus a sum of two powers of the Reynolds number, times a power of the Prandtl number and a power of the viscosity ratio.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Cylinder_Sphere.Whitaker_Sphere_Nusselt (Re => Re, Pr => Pr, Viscosity_Ratio => Viscosity_Ratio);
```

### Fand_Cylinder_Nusselt

**In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

**Ada call:**

```ada
function Fand_Cylinder_Nusselt
  (Re, Pr : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 0.1 to 100 000.
- `Pr`: Prandtl number; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Fand cylinder formula.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Cylinder_Sphere.Fand_Cylinder_Nusselt (Re => Re, Pr => Pr);
```

### Perkins_Leppert_Cylinder_Nusselt

**In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

**Ada call:**

```ada
function Perkins_Leppert_Cylinder_Nusselt
  (Re, Pr, Viscosity_Ratio : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 120 000.
- `Pr`: Prandtl number; finite and greater than zero. Validity range: 1 to 7.
- `Viscosity_Ratio`: viscosity in the main flow divided by viscosity at the wall; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Perkins-Leppert formula with the free-stream to wall viscosity ratio.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Cylinder_Sphere.Perkins_Leppert_Cylinder_Nusselt (Re => Re, Pr => Pr, Viscosity_Ratio => Viscosity_Ratio);
```

### Sanitjai_Goldstein_Cylinder_Nusselt

**In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

**Ada call:**

```ada
function Sanitjai_Goldstein_Cylinder_Nusselt
  (Re, Pr : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 90 000.
- `Pr`: Prandtl number; finite and greater than zero. Validity range: 0.7 to 176.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Sanitjai-Goldstein formula with a stable exponential term.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Cylinder_Sphere.Sanitjai_Goldstein_Cylinder_Nusselt (Re => Re, Pr => Pr);
```

## Enclosures

Instantiate the package once: `package Enclosure is new Ricemath_Ht_Conv.Enclosure (Ricemath_Ht_Conv.Double);`

### Hollands_Horizontal_Enclosure_Nusselt

**In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

**Ada call:**

```ada
function Hollands_Horizontal_Enclosure_Nusselt
  (Ra : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 100 000 or less. Below about 1 708 the result is 1 (heat moves only by conduction).

**Result:** An Estimate with the Nusselt number.

**It fails when:** `Ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Hollands formula, a sum of terms in the Rayleigh number.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Enclosure.Hollands_Horizontal_Enclosure_Nusselt (Ra => Ra);
```

### Globe_Dropkin_Horizontal_Enclosure_Nusselt

**In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

**Ada call:**

```ada
function Globe_Dropkin_Horizontal_Enclosure_Nusselt
  (Ra, Pr : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 300 000 to 7 000 000 000.
- `Pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `Ra` is not finite or is less than 0, or `Pr` is not finite or is not greater than 0, or when `Ra` is 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.069, the cube root of the Rayleigh number and the Prandtl number to the power 0.074.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Enclosure.Globe_Dropkin_Horizontal_Enclosure_Nusselt (Ra => Ra, Pr => Pr);
```

### Catton_Vertical_Enclosure_Nusselt

**In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

**Ada call:**

```ada
function Catton_Vertical_Enclosure_Nusselt
  (Ra, Pr, H_Over_L : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: `Ra` at most 10^10 and `ra * pr / (0.2 + pr)` at least 1 000.
- `Pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.001 to 100 000.
- `H_Over_L`: height of the layer divided by the gap. Must be finite and greater than 0. Good range: 1 to 10.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `Ra` is not finite or is less than 0, when `Pr` or `H_Over_L` is not finite or is not greater than 0, or when `Ra` is zero. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Catton formula, which joins a low-flow and a high-flow form.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Enclosure.Catton_Vertical_Enclosure_Nusselt (Ra => Ra, Pr => Pr, H_Over_L => H_Over_L);
```

### Macgregor_Emery_Vertical_Enclosure_Nusselt

**In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

**Ada call:**

```ada
function Macgregor_Emery_Vertical_Enclosure_Nusselt
  (Ra, Pr, H_Over_L : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 10 000 to 10 000 000.
- `Pr`: Prandtl number. Must be finite and greater than 0. Good range: 1 to 20 000.
- `H_Over_L`: height of the layer divided by the gap. Must be finite and greater than 0. Good range: 10 to 40.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `Ra` is not finite or is less than 0, when `Pr` or `H_Over_L` is not finite or is not greater than 0, or when `Ra` is zero. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies a constant, a power of the Rayleigh number, a power of the Prandtl number and a power of the height over gap.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Enclosure.Macgregor_Emery_Vertical_Enclosure_Nusselt (Ra => Ra, Pr => Pr, H_Over_L => H_Over_L);
```

## Flat plates

Instantiate the package once: `package Flat_Plate is new Ricemath_Ht_Conv.Flat_Plate (Ricemath_Ht_Conv.Double);`

### Flat_Plate_Laminar_Local_Nusselt

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

**Ada call:**

```ada
function Flat_Plate_Laminar_Local_Nusselt
  (Re, Pr : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number at the spot, based on the distance from the front edge of the plate. Must be finite and greater than 0. Good range: 500 000 or less.
- `Pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `Re` or `Pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.332, the square root of the Reynolds number and the cube root of the Prandtl number.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Flat_Plate.Flat_Plate_Laminar_Local_Nusselt (Re => Re, Pr => Pr);
```

### Flat_Plate_Laminar_Average_Nusselt

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

**Ada call:**

```ada
function Flat_Plate_Laminar_Average_Nusselt
  (Re, Pr : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number based on the plate length. Must be finite and greater than 0. Good range: 500 000 or less.
- `Pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `Re` or `Pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.664, the square root of the Reynolds number and the cube root of the Prandtl number.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Flat_Plate.Flat_Plate_Laminar_Average_Nusselt (Re => Re, Pr => Pr);
```

### Flat_Plate_Turbulent_Local_Nusselt

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

**Ada call:**

```ada
function Flat_Plate_Turbulent_Local_Nusselt
  (Re, Pr : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 to 100 000 000.
- `Pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `Re` or `Pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.0296, the Reynolds number to the power 0.8 and the cube root of the Prandtl number.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Flat_Plate.Flat_Plate_Turbulent_Local_Nusselt (Re => Re, Pr => Pr);
```

### Flat_Plate_Mixed_Average_Nusselt

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

**Ada call:**

```ada
function Flat_Plate_Mixed_Average_Nusselt
  (Re, Pr, Re_C : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number based on the plate length. Must be finite and greater than 0. Good range: from `Re_C` up to 100 000 000.
- `Pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.
- `Re_C`: Reynolds number where the flow turns rough. Must be finite and greater than 0. Often 500 000. Good range: 100 000 to 3 000 000.

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `Re`, `Pr` or `Re_C` is not finite or is not greater than 0, or when the computed mean Nusselt number is not finite and greater than zero.

**Method:** Joins the smooth part and the rough part of the plate with one formula for the mean.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Flat_Plate.Flat_Plate_Mixed_Average_Nusselt (Re => Re, Pr => Pr, Re_C => Re_C);
```

### Churchill_Ozoe_Flat_Plate_Local_Nusselt

**In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

**Ada call:**

```ada
function Churchill_Ozoe_Flat_Plate_Local_Nusselt
  (Re, Pr : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 or less.
- `Pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: `Re` times `Pr` must be 100 or more.

**Result:** An Estimate with the local Nusselt number. The range flag `pe` shows when `Re` times `Pr` is below 100.

**It fails when:** `Re` or `Pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Churchill and Ozoe formula, which fits all Prandtl numbers with one curve.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Flat_Plate.Churchill_Ozoe_Flat_Plate_Local_Nusselt (Re => Re, Pr => Pr);
```

### Flat_Plate_Laminar_Heat_Flux_Local_Nusselt

**In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

**Ada call:**

```ada
function Flat_Plate_Laminar_Heat_Flux_Local_Nusselt
  (Re, Pr : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `Pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `Re`, less than 500 000; for `Pr`, at least 0.6.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Multiplies 0.453 by the square root of Re and the cube root of Pr.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Flat_Plate.Flat_Plate_Laminar_Heat_Flux_Local_Nusselt (Re => Re, Pr => Pr);
```

### Flat_Plate_Turbulent_Heat_Flux_Local_Nusselt

**In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

**Ada call:**

```ada
function Flat_Plate_Turbulent_Heat_Flux_Local_Nusselt
  (Re, Pr : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `Pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `Re`, 500 000 to 10^8; for `Pr`, 0.6 to 60.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Multiplies 0.0308 by Re to the power 0.8 and the cube root of Pr.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Flat_Plate.Flat_Plate_Turbulent_Heat_Flux_Local_Nusselt (Re => Re, Pr => Pr);
```

### Churchill_Ozoe_Heat_Flux_Local_Nusselt

**In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

**Ada call:**

```ada
function Churchill_Ozoe_Heat_Flux_Local_Nusselt
  (Re, Pr : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `Pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `Re`, at most 500 000; the product `re * pr` must be at least 100.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Churchill-Ozoe formula for a fixed heat flux.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Flat_Plate.Churchill_Ozoe_Heat_Flux_Local_Nusselt (Re => Re, Pr => Pr);
```

### Unheated_Start_Laminar_Factor

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Ada call:**

```ada
function Unheated_Start_Laminar_Factor
  (Xi_Over_X : Long_Float) return Scalar_Result;
```

**Inputs:**

- `Xi_Over_X`: unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

**It fails when:** `Xi_Over_X` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.

**Method:** Uses the laminar unheated-start power correction.

**Ada result:** `Scalar_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value`. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Scalar_Result := Flat_Plate.Unheated_Start_Laminar_Factor (Xi_Over_X => Xi_Over_X);
```

### Unheated_Start_Turbulent_Factor

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**Ada call:**

```ada
function Unheated_Start_Turbulent_Factor
  (Xi_Over_X : Long_Float) return Scalar_Result;
```

**Inputs:**

- `Xi_Over_X`: unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

**It fails when:** `Xi_Over_X` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.

**Method:** Uses the turbulent unheated-start power correction.

**Ada result:** `Scalar_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value`. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Scalar_Result := Flat_Plate.Unheated_Start_Turbulent_Factor (Xi_Over_X => Xi_Over_X);
```

## Horizontal plates

Instantiate the package once: `package Horizontal_Plate is new Ricemath_Ht_Conv.Horizontal_Plate (Ricemath_Ht_Conv.Double);`

### Horizontal_Plate_Upper_Hot_Nusselt

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

**Ada call:**

```ada
function Horizontal_Plate_Upper_Hot_Nusselt
  (Ra : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Ra`: Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 10 000 to 10^11.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `Ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses power laws of the Rayleigh number, one for the smooth range and one for the rough range.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Horizontal_Plate.Horizontal_Plate_Upper_Hot_Nusselt (Ra => Ra);
```

### Horizontal_Plate_Lower_Hot_Nusselt

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

**Ada call:**

```ada
function Horizontal_Plate_Lower_Hot_Nusselt
  (Ra : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Ra`: Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 100 000 to 10^10.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `Ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.27 and the fourth root of the Rayleigh number.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Horizontal_Plate.Horizontal_Plate_Lower_Hot_Nusselt (Ra => Ra);
```

## Internal flow: classic correlations

Instantiate the package once: `package Internal_Classic is new Ricemath_Ht_Conv.Internal_Classic (Ricemath_Ht_Conv.Double);`

### Sieder_Tate_Turbulent_Nusselt

**In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

**Ada call:**

```ada
function Sieder_Tate_Turbulent_Nusselt
  (Re, Pr, Viscosity_Ratio : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `Pr`: Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 16 700.
- `Viscosity_Ratio`: viscosity of the bulk fluid divided by the viscosity at the wall. Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `Re`, `Pr` or `Viscosity_Ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.027, the Reynolds number to the power 0.8, the Prandtl number to the power one third and the viscosity ratio to the power 0.14.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Classic.Sieder_Tate_Turbulent_Nusselt (Re => Re, Pr => Pr, Viscosity_Ratio => Viscosity_Ratio);
```

### Colburn_Nusselt

**In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

**Ada call:**

```ada
function Colburn_Nusselt
  (Re, Pr : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `Pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.7 to 160.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `Re` or `Pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power one third.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Classic.Colburn_Nusselt (Re => Re, Pr => Pr);
```

### Petukhov_Nusselt

**In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

**Ada call:**

```ada
function Petukhov_Nusselt
  (Re, Pr, Fd : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 to 5 000 000.
- `Pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `Fd`: Darcy friction factor (not the Fanning factor). Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `Re`, `Pr` or `Fd` is not finite or is not greater than 0, or the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Petukhov formula, which is built from the friction factor, the Reynolds number and the Prandtl number.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Classic.Petukhov_Nusselt (Re => Re, Pr => Pr, Fd => Fd);
```

### Seban_Shimazaki_Nusselt

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

**Ada call:**

```ada
function Seban_Shimazaki_Nusselt
  (Pe : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `Pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Seban-Shimazaki formula, 5 plus 0.025 times Pe to the power 0.8.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Classic.Seban_Shimazaki_Nusselt (Pe => Pe);
```

### Skupinski_Nusselt

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Ada call:**

```ada
function Skupinski_Nusselt
  (Pe : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `Pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Skupinski formula, 4.82 plus 0.0185 times Pe to the power 0.827.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Classic.Skupinski_Nusselt (Pe => Pe);
```

### Lyon_Nusselt

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**Ada call:**

```ada
function Lyon_Nusselt
  (Pe : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `Pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Lyon formula, 7 plus 0.025 times Pe to the power 0.8.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Classic.Lyon_Nusselt (Pe => Pe);
```

## Internal flow: laminar

Instantiate the package once: `package Internal_Laminar is new Ricemath_Ht_Conv.Internal_Laminar (Ricemath_Ht_Conv.Double);`

### Hausen_Nusselt

**In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

**Ada call:**

```ada
function Hausen_Nusselt
  (Re, Pr, D_Over_L : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `Pr`: Prandtl number. Must be finite and greater than 0.
- `D_Over_L`: inner diameter divided by tube length (both in the same unit). Must be finite and 0 or more. With 0 you get the long-tube value 3.66.

**Result:** An Estimate with the mean Nusselt number over the tube length.

**It fails when:** `Re` or `Pr` is not finite or is not greater than 0, or when `D_Over_L` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Adds an entry-length term to the long-tube value 3.66, as in the Hausen formula.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Laminar.Hausen_Nusselt (Re => Re, Pr => Pr, D_Over_L => D_Over_L);
```

### Sieder_Tate_Laminar_Nusselt

**In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

**Ada call:**

```ada
function Sieder_Tate_Laminar_Nusselt
  (Re, Pr, D_Over_L, Viscosity_Ratio : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `Pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.48 to 16 700.
- `D_Over_L`: inner diameter divided by tube length. Must be finite and 0 or more.
- `Viscosity_Ratio`: bulk viscosity divided by wall viscosity. Must be finite and greater than 0. Good range: 0.0044 to 9.75.

**Result:** An Estimate with the mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2.

**It fails when:** `Re`, `Pr` or `Viscosity_Ratio` is not finite or is not greater than 0, or when `D_Over_L` is not finite or is less than 0, or when `D_Over_L` is 0 (the formula gives no positive value). It also fails if the computed result is not finite and greater than zero.

**Method:** Multiplies 1.86, the cube root of the product of Reynolds number, Prandtl number and `D_Over_L`, and the viscosity ratio to the power 0.14.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Laminar.Sieder_Tate_Laminar_Nusselt (Re => Re, Pr => Pr, D_Over_L => D_Over_L, Viscosity_Ratio => Viscosity_Ratio);
```

### Vdi_Laminar_Mean_Nusselt_T

**In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

**Ada call:**

```ada
function Vdi_Laminar_Mean_Nusselt_T
  (Re, Pr, D_Over_L : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `Pr`: Prandtl number; finite and greater than zero. Validity range: 0.1 to 1 000.
- `D_Over_L`: inner diameter divided by tube length; finite and at least zero.

**Result:** An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66.

**It fails when:** An input is not finite, `Re` or `Pr` is not greater than zero, or `D_Over_L` is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the VDI entry formula for a wall at a fixed temperature.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Laminar.Vdi_Laminar_Mean_Nusselt_T (Re => Re, Pr => Pr, D_Over_L => D_Over_L);
```

### Shah_Entry_Mean_Nusselt_T

**In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

**Ada call:**

```ada
function Shah_Entry_Mean_Nusselt_T
  (Re, Pr, D_Over_L : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `Pr`: Prandtl number; finite and greater than zero.
- `D_Over_L`: inner diameter divided by tube length; finite and at least zero.

**Result:** An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657.

**It fails when:** An input is not finite, `Re` or `Pr` is not greater than zero, or `D_Over_L` is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the three Shah entry formulas, selected by the inverse of the Graetz number.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Laminar.Shah_Entry_Mean_Nusselt_T (Re => Re, Pr => Pr, D_Over_L => D_Over_L);
```

### Shah_London_Rectangular_Nusselt_T

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

**Ada call:**

```ada
function Shah_London_Rectangular_Nusselt_T
  (Aspect : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Aspect`: shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Shah-London polynomial for this wall condition.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Laminar.Shah_London_Rectangular_Nusselt_T (Aspect => Aspect);
```

### Shah_London_Rectangular_Nusselt_H1

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

**Ada call:**

```ada
function Shah_London_Rectangular_Nusselt_H1
  (Aspect : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Aspect`: shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.

**Method:** Uses the Shah-London polynomial for this wall condition.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Laminar.Shah_London_Rectangular_Nusselt_H1 (Aspect => Aspect);
```

### Rectangular_Hydraulic_Diameter

**In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

**Ada call:**

```ada
function Rectangular_Hydraulic_Diameter
  (Width, Height : Long_Float) return Scalar_Result;
```

**Inputs:**

- `Width`: duct width; finite and greater than zero.
- `Height`: duct height; finite and greater than zero.
- Use the same length unit for both inputs, such as metres.

**Result:** The hydraulic diameter in the same unit as the inputs, without an Estimate wrapper.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Method:** Divides twice the width times the height by their sum.

**Ada result:** `Scalar_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value`. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Scalar_Result := Internal_Laminar.Rectangular_Hydraulic_Diameter (Width => Width, Height => Height);
```

## Internal flow: turbulent

Instantiate the package once: `package Internal_Turbulent is new Ricemath_Ht_Conv.Internal_Turbulent (Ricemath_Ht_Conv.Double);`

### Dittus_Boelter_Nusselt

**In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

**Ada call:**

```ada
function Dittus_Boelter_Nusselt
  (Re, Pr : Long_Float; Flow : Heat_Flow) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number of the flow, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `Pr`: Prandtl number of the fluid. Must be finite and greater than 0. Good range: 0.6 to 160.
- `heat_flow`: `HeatFlow::ToFluid` if the wall heats the fluid, or `HeatFlow::FromFluid` if the fluid gives heat to the wall.

**Result:** An Estimate with the Nusselt number, based on the inner diameter.

**It fails when:** `Re` or `Pr` is not finite or is not greater than 0, or when the result is not a finite positive number.

**Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power 0.4 (heating) or 0.3 (cooling).

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Turbulent.Dittus_Boelter_Nusselt (Re => Re, Pr => Pr, Flow => Flow);
```

### Gnielinski_Nusselt

**In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

**Ada call:**

```ada
function Gnielinski_Nusselt
  (Re, Pr, Fd : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.
- `Pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `Fd`: Darcy friction factor of the tube (not the Fanning factor). Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `Re`, `Pr` or `Fd` is not finite or is not greater than 0, when `Re` is 1 000 or less, or when the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Gnielinski formula, which is built from the friction factor, the Reynolds number minus 1 000, and the Prandtl number.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Turbulent.Gnielinski_Nusselt (Re => Re, Pr => Pr, Fd => Fd);
```

### Petukhov_Friction_Factor

**In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

**Ada call:**

```ada
function Petukhov_Friction_Factor
  (Re : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.

**Result:** An Estimate with the Darcy friction factor (dimensionless).

**It fails when:** `Re` is not finite or is not greater than 0, or when 0.790 times the natural logarithm of `Re`, minus 1.64, is not greater than zero. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Petukhov formula, one over the square of (0.790 times the natural logarithm of `Re`, minus 1.64).

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Turbulent.Petukhov_Friction_Factor (Re => Re);
```

### Haaland_Friction_Factor

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Ada call:**

```ada
function Haaland_Friction_Factor
  (Re, Rel_Roughness : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `Rel_Roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `Re` is not greater than zero, or `Rel_Roughness` is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the explicit Haaland formula.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Turbulent.Haaland_Friction_Factor (Re => Re, Rel_Roughness => Rel_Roughness);
```

### Swamee_Jain_Friction_Factor

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Ada call:**

```ada
function Swamee_Jain_Friction_Factor
  (Re, Rel_Roughness : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 5 000 to 10^8.
- `Rel_Roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0.000001 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `Re` is not greater than zero, or `Rel_Roughness` is negative. It also fails if the result is not finite and greater than zero.

**Method:** Uses the explicit Swamee-Jain formula.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Turbulent.Swamee_Jain_Friction_Factor (Re => Re, Rel_Roughness => Rel_Roughness);
```

### Colebrook_Friction_Factor

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**Ada call:**

```ada
function Colebrook_Friction_Factor
  (Re, Rel_Roughness : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `Rel_Roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `Re` is not greater than zero, or `Rel_Roughness` is negative. It also fails if the solver does not converge within 50 steps. It also fails if the result is not finite and greater than zero.

**Method:** Solves the Colebrook equation by Newton steps, starting from the Haaland estimate.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Internal_Turbulent.Colebrook_Friction_Factor (Re => Re, Rel_Roughness => Rel_Roughness);
```

## Natural convection outside bodies

Instantiate the package once: `package Natural_External is new Ricemath_Ht_Conv.Natural_External (Ricemath_Ht_Conv.Double);`

### Churchill_Chu_Vertical_Plate_Nusselt

**In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

**Ada call:**

```ada
function Churchill_Chu_Vertical_Plate_Nusselt
  (Ra, Pr : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Ra`: Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 000 (10^12) or less.
- `Pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `Ra` is not finite or is less than 0, or when `Pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Churchill and Chu formula, one curve for the whole range of Rayleigh numbers.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Natural_External.Churchill_Chu_Vertical_Plate_Nusselt (Ra => Ra, Pr => Pr);
```

### Churchill_Chu_Vertical_Plate_Laminar_Nusselt

**In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

**Ada call:**

```ada
function Churchill_Chu_Vertical_Plate_Laminar_Nusselt
  (Ra, Pr : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Ra`: Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 (10^9) or less.
- `Pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `Ra` is not finite or is less than 0, or when `Pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the laminar form of the Churchill and Chu formula.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Natural_External.Churchill_Chu_Vertical_Plate_Laminar_Nusselt (Ra => Ra, Pr => Pr);
```

### Churchill_Chu_Horizontal_Cylinder_Nusselt

**In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

**Ada call:**

```ada
function Churchill_Chu_Horizontal_Cylinder_Nusselt
  (Ra, Pr : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Ra`: Rayleigh number, based on the cylinder diameter and the film temperature. Must be finite and 0 or more. Good range: 10^12 or less.
- `Pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `Ra` is not finite or is less than 0, or when `Pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Churchill and Chu formula for a horizontal cylinder.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Natural_External.Churchill_Chu_Horizontal_Cylinder_Nusselt (Ra => Ra, Pr => Pr);
```

### Churchill_Sphere_Natural_Nusselt

**In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

**Ada call:**

```ada
function Churchill_Sphere_Natural_Nusselt
  (Ra, Pr : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Ra`: Rayleigh number, based on the sphere diameter and the film temperature. Must be finite and 0 or more. Good range: 10^11 or less.
- `Pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.7 or more.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `Ra` is not finite or is less than 0, or when `Pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Method:** Uses the Churchill formula for a sphere: 2 plus a term in the Rayleigh number and the Prandtl number.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Natural_External.Churchill_Sphere_Natural_Nusselt (Ra => Ra, Pr => Pr);
```

### Mixed_Convection_Nusselt

**In plain words:** Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.

**Ada call:**

```ada
function Mixed_Convection_Nusselt
  (Nu_Forced, Nu_Natural, Exponent : Long_Float; Assisting : Boolean)
   return Estimate_Result;
```

**Inputs:**

- `Nu_Forced`: Nusselt number of the forced flow alone. Must be finite and 0 or more.
- `Nu_Natural`: Nusselt number of the natural flow alone. Must be finite and 0 or more.
- `Exponent`: the exponent of the blend. Must be finite and greater than 0. Good range: 3 to 4.
- `Assisting`: `True` when the two flows push in the same direction; `False` when they oppose each other.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** an input is not finite, or is below its limit. For opposing flow the result is 0 when the natural flow wins, so it is not an error.

**Method:** Blends the two Nusselt numbers with the exponent, as the sum of their powers.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Natural_External.Mixed_Convection_Nusselt (Nu_Forced => Nf, Nu_Natural => Nn, Exponent => 3.0, Assisting => True);
```

### Richardson_Number

**In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

**Ada call:**

```ada
function Richardson_Number (Gr, Re : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Gr`: Grashof number. Must be finite and 0 or more.
- `Re`: Reynolds number. Must be finite and greater than 0.

**Result:** An Estimate with the Richardson number `Gr / Re^2`.

**It fails when:** `Gr` is not finite or is less than 0, or when `Re` is not finite or is not greater than 0.

**Method:** Divides the Grashof number by the square of the Reynolds number.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Natural_External.Richardson_Number (Gr => Gr, Re => Re);
```

### Popiel_Churchill_Vertical_Cylinder_Nusselt

**In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

**Ada call:**

```ada
function Popiel_Churchill_Vertical_Cylinder_Nusselt
  (Ra, Pr, L_Over_D : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Ra`: Rayleigh number, based on the cylinder length. Must be finite and 0 or more. Good range: 10^12 or less.
- `Pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.01 to 100.
- `L_Over_D`: length divided by diameter. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** an input is not finite or is outside its limit given above.

**Method:** Starts from the vertical plate result and multiplies it by a length correction.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Natural_External.Popiel_Churchill_Vertical_Cylinder_Nusselt (Ra => Ra, Pr => Pr, L_Over_D => 20.0);
```

### Kuehn_Goldstein_Horizontal_Cylinder_Nusselt

**In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

**Ada call:**

```ada
function Kuehn_Goldstein_Horizontal_Cylinder_Nusselt
  (Ra, Pr : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Ra`: Rayleigh number, based on the cylinder diameter. Must be finite and greater than 0.
- `Pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `Ra` or `Pr` is not finite, or is not greater than 0.

**Method:** Uses the Kuehn and Goldstein correlation for a horizontal cylinder.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Natural_External.Kuehn_Goldstein_Horizontal_Cylinder_Nusselt (Ra => Ra, Pr => Pr);
```

## Tube banks

Instantiate the package once: `package Tube_Bank is new Ricemath_Ht_Conv.Tube_Bank (Ricemath_Ht_Conv.Double);`

### Zukauskas_Tube_Bank_Nusselt

**In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

**Ada call:**

```ada
function Zukauskas_Tube_Bank_Nusselt
  (Layout : Tube_Layout; Re, Pr, Pr_Wall, St_Over_Sl : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Layout`: `TubeLayout::Aligned` (tubes in straight lines) or `TubeLayout::Staggered` (tubes in a zigzag).
- `Re`: Reynolds number, based on the tube diameter and the largest velocity in the bank. Must be finite and greater than 0. Good range: 10 to 2 000 000.
- `Pr`: Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 500.
- `Pr_Wall`: Prandtl number at the wall. Must be finite and greater than 0.
- `St_Over_Sl`: the pitch across the flow divided by the pitch along the flow. Must be finite and greater than 0. For aligned tubes, 0.7 or more.

**Result:** An Estimate with the mean Nusselt number for a bank of 20 rows or more.

**It fails when:** `Re`, `Pr`, `Pr_Wall` or `St_Over_Sl` is not finite or is not greater than 0, or when the result is not a finite positive number.

**Method:** Multiplies a constant and a power of the Reynolds number, taken from a table for the layout, by a power of the Prandtl number and a factor for `Pr` over `Pr_Wall`.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Tube_Bank.Zukauskas_Tube_Bank_Nusselt (Layout => Layout, Re => Re, Pr => Pr, Pr_Wall => Pr_Wall, St_Over_Sl => St_Over_Sl);
```

### Zukauskas_Row_Correction

**In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

**Ada call:**

```ada
function Zukauskas_Row_Correction
  (Layout : Tube_Layout; Rows : Natural) return Estimate_Result;
```

**Inputs:**

- `Layout`: `TubeLayout::Aligned` or `TubeLayout::Staggered`.
- `Rows`: the number of tube rows along the flow. A whole number from 1 to 4 294 967 295 (the `u32` limit); no unit. With 20 or more, the factor is 1.

**Result:** An Estimate with the factor (dimensionless, 1 or less). It has no range flag.

**It fails when:** `Rows` is 0.

**Method:** Reads the factor from a table of row counts and interpolates in a straight line between the table points.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Tube_Bank.Zukauskas_Row_Correction (Layout => Layout, Rows => Rows);
```

### Tube_Bank_Max_Velocity_Ratio

**In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

**Ada call:**

```ada
function Tube_Bank_Max_Velocity_Ratio
  (Layout : Tube_Layout; St_Over_D, Sl_Over_D : Long_Float) return Estimate_Result;
```

**Inputs:**

- `Layout`: `TubeLayout::Aligned` or `TubeLayout::Staggered`.
- `St_Over_D`: the pitch across the flow divided by the tube diameter. Must be finite and greater than 1.
- `Sl_Over_D`: the pitch along the flow divided by the tube diameter. Must be finite and greater than 0. For a staggered bank, the diagonal pitch must also be greater than 1 tube diameter.

**Result:** An Estimate with the ratio of the largest speed to the approach speed (dimensionless). It has no range flag.

**It fails when:** `St_Over_D` is not finite or is 1 or less, when `Sl_Over_D` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. It also fails if the computed result is not finite and greater than zero.

**Method:** Divides the pitch across the flow by the free gap, and for a staggered bank uses the smaller diagonal gap if it is the narrowest one.

**Ada result:** `Estimate_Result`; read `Item.Kind` first; on `Success` the number is `Item.Value.Value`, and `Item.Value.Out_Of_Range` is the range flag. On any other kind, `Item.Fault` holds the error.

**Example:**

```ada
Item : constant Estimate_Result := Tube_Bank.Tube_Bank_Max_Velocity_Ratio (Layout => Layout, St_Over_D => St_Over_D, Sl_Over_D => Sl_Over_D);
```

### In_Range

**In plain words:** Tells you whether the formula was used within its stated input range. Use it before you rely on an estimate.

**Inputs:**

- `self`: a reference to an Estimate; no unit or numeric restriction.

**Result:** True if there is no range flag; false otherwise.

**It fails when:** It does not return an error.

**Method:** Checks whether `out_of_range` is absent.

**Ada call:**

```ada
function In_Range (Item : Estimate) return Boolean;
```

**Example:**

```ada
Inside : constant Boolean := In_Range (Item.Value);
```

### Checked

**In plain words:** Gives you the value only when the estimate has no range warning. Use it when your program must stop on a value outside the stated range.

**Inputs:**

- `self`: an Estimate, passed by value; the value keeps its original unit.

**Result:** The stored value when no range flag is set.

**It fails when:** A range flag is set; the error is OutOfRange with the input name.

**Method:** Reads the range flag and returns either the stored value or an error.

**Ada call:**

```ada
function Checked (Item : Estimate) return Scalar_Result;
```

**Example:**

```ada
Strict : constant Scalar_Result := Checked (Item.Value);
```

Not in this language: from_f64, to_f64, abs, sqrt, cbrt, powf, exp, exp_m1, ln, ln_1p, is_nan, is_finite, batch_kernel, flat_plate_laminar_local_nusselt_batch, richardson_number_batch, petukhov_nusselt_batch, new, exact, value, std_dev, dittus_boelter_nusselt_u, dittus_boelter_nusselt_propagate

### Boiling and film condensation

The generic package `Ricemath_Ht_Conv.Phase_Change` has `Rohsenow_Heat_Flux`, `Rohsenow_Excess_Temperature`, `Zuber_Large_Plate_Constant`, `Zuber_Critical_Heat_Flux`, `Inclined_Plate_Gravity`, `Nusselt_Film_Thickness`, `Nusselt_Film_Local_Coefficient`, `Nusselt_Film_Condensation_Plate`, `Condensate_Flow_Per_Width` and `Film_Reynolds_Number`. They are written in Ada from the Rust code. Units are SI. The fluid is a `Saturation` record with seven properties. Each function except the constant returns an `Estimate_Result`; a bad input gives `Invalid_Input` that names the argument. Above a film Reynolds number of 30, the flag `film_reynolds_number` is set. The meaning of each function is in the [function list](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/functions.md#boiling-and-film-condensation).

```ada
Water : constant Phase.Saturation :=
  (960.0, 0.5, 0.000244140625, 0.625, 4224.0, 2257000.0, 0.0625);
Q : constant Estimate_Result :=
  Phase.Rohsenow_Heat_Flux (Water, 9.81, 0.013, 1.0, 10.0);
--  Q.Value.Value = 142031.200358
```

`ada/tests/phase_change_tests.adb` replays the reference table of `tests/data/phase_change/` with the Rust tolerance and checks one invalid input per function.

### Rohsenow_Heat_Flux

**In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

**Call:** `Phase.Rohsenow_Heat_Flux (water, 9.81, 0.013, 1.0, 10.0)`

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the constant Csf (dimensionless, for water on copper 0.013, on nickel 0.006, on polished stainless steel 0.0132); the exponent n (1.0 for water, 1.7 for other fluids as a rule); and the excess temperature |Tw - Tsat| [K].

**Result:** Heat flux [W/m²]; it is 8 times larger when the excess temperature doubles.

**Errors:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. The error is `Invalid_Input`.

**Method:** The Rohsenow correlation q = ml hfg sqrt(g (rl - rv)/st) (cpl dT/(Csf hfg Prl^n))^3.

**Example:** The example of the group above uses `Rohsenow_Heat_Flux`; the test `ada/tests/phase_change_tests.adb` runs this function.

### Rohsenow_Excess_Temperature

**In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

**Call:** `Phase.Rohsenow_Excess_Temperature (water, 9.81, 0.013, 1.0, 5.0e5)`

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; Csf; n; and the heat flux q [W/m²].

**Result:** Excess temperature [K].

**Errors:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. The error is `Invalid_Input`.

**Method:** The cube root of the Rohsenow correlation.

**Example:** The example of the group above uses `Rohsenow_Heat_Flux`; the test `ada/tests/phase_change_tests.adb` runs this function.

### Zuber_Large_Plate_Constant

**In plain words:** Gives the number pi/24, about 0.1309, of the critical heat flux theory for a large flat plate.

**Call:** `Phase.Zuber_Large_Plate_Constant`

**Inputs:** None.

**Result:** The constant, dimensionless.

**Errors:** It does not fail. The error is `Invalid_Input`.

**Method:** The value pi/24.

**Example:** The example of the group above uses `Rohsenow_Heat_Flux`; the test `ada/tests/phase_change_tests.adb` runs this function.

### Zuber_Critical_Heat_Flux

**In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

**Call:** `Phase.Zuber_Critical_Heat_Flux (water, 9.81, 0.131)`

**Inputs:** The `Saturation` value (rl, rv, hfg and st are used), gravity g [m/s²] and the constant C (dimensionless, above 0).

**Result:** Critical heat flux [W/m²].

**Errors:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. The error is `Invalid_Input`.

**Method:** q = C hfg sqrt(rv) (st g (rl - rv))^(1/4), with C = pi/24 for a large flat plate.

**Example:** The example of the group above uses `Rohsenow_Heat_Flux`; the test `ada/tests/phase_change_tests.adb` runs this function.

### Inclined_Plate_Gravity

**In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

**Call:** `Phase.Inclined_Plate_Gravity (9.81, 0.5)`

**Inputs:** Gravity g [m/s²] above 0 and the angle from the vertical in radians, from 0 up to but not including pi/2.

**Result:** Effective gravity [m/s²].

**Errors:** The angle is outside its range or g is not above 0. The error is `Invalid_Input`.

**Method:** g cos(angle).

**Example:** The example of the group above uses `Rohsenow_Heat_Flux`; the test `ada/tests/phase_change_tests.adb` runs this function.

### Nusselt_Film_Thickness

**In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

**Call:** `Phase.Nusselt_Film_Thickness (water, 9.81, 0.5, 10.0)`

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the distance x [m]; and the excess temperature [K].

**Result:** Film thickness [m].

**Errors:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. The error is `Invalid_Input`.

**Method:** d = (4 ml kl dT x/(g rl (rl - rv) hfg))^(1/4).

**Example:** The example of the group above uses `Rohsenow_Heat_Flux`; the test `ada/tests/phase_change_tests.adb` runs this function.

### Nusselt_Film_Local_Coefficient

**In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

**Call:** `Phase.Nusselt_Film_Local_Coefficient (water, 9.81, 0.5, 10.0)`

**Inputs:** The same arguments as the film thickness.

**Result:** Local coefficient [W/(m² K)].

**Errors:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. The error is `Invalid_Input`.

**Method:** h = kl/d with the Nusselt film thickness.

**Example:** The example of the group above uses `Rohsenow_Heat_Flux`; the test `ada/tests/phase_change_tests.adb` runs this function.

### Nusselt_Film_Condensation_Plate

**In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

**Call:** `Phase.Nusselt_Film_Condensation_Plate (water, 9.81, 0.5, 10.0)`

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; plate length L [m]; and the excess temperature [K].

**Result:** Mean coefficient [W/(m² K)], with a range flag above film Reynolds number 30.

**Errors:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed. The error is `Invalid_Input`.

**Method:** h = (4/3) kl/d(L) = 0.9428 (g rl (rl - rv) hfg kl^3/(ml L dT))^(1/4).

**Example:** The example of the group above uses `Rohsenow_Heat_Flux`; the test `ada/tests/phase_change_tests.adb` runs this function.

### Condensate_Flow_Per_Width

**In plain words:** Tells how much liquid runs off one metre of plate width.

**Call:** `Phase.Condensate_Flow_Per_Width (5000.0, 10.0, 0.5, 2257000.0)`

**Inputs:** The mean coefficient [W/(m² K)], the excess temperature [K], the length [m] and the latent heat [J/kg], all above 0.

**Result:** Flow [kg/(s m)].

**Errors:** An argument is not finite and above 0. The error is `Invalid_Input`.

**Method:** flow = h dT L/hfg.

**Example:** The example of the group above uses `Rohsenow_Heat_Flux`; the test `ada/tests/phase_change_tests.adb` runs this function.

### Film_Reynolds_Number

**In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

**Call:** `Phase.Film_Reynolds_Number (0.01, 0.000244140625)`

**Inputs:** The flow per metre of width [kg/(s m)] and the liquid viscosity [Pa s], both above 0.

**Result:** Reynolds number, dimensionless, with a range flag above 30.

**Errors:** An argument is not finite and above 0. The error is `Invalid_Input`.

**Method:** Re = 4 flow/ml.

**Example:** The example of the group above uses `Rohsenow_Heat_Flux`; the test `ada/tests/phase_change_tests.adb` runs this function.

## Uncertainty

This section is for a caller who has a standard deviation for each input. A caller who does not can skip it: the plain calls above do not change, and their results, errors and types stay the same.

Package `Ricemath_Ht_Conv.Uncertain` (an instance is `U` in each generic package that has the overloads) has `Measured` (a `Value` and a `Std_Dev`), `Measure`, `Exact` and `Result`. A function with the same name takes one `Measured` for each input, in the order of the plain call, and an optional `Correlation` (a flat array of N times N entries; the default is the identity). These functions have the `Measured` form: `Annular_Fin_Efficiency_Adiabatic_Tip`, `Annular_Fin_Efficiency_Convective_Tip`, `Catton_Vertical_Enclosure_Nusselt`, `Churchill_Bernstein_Cylinder_Nusselt`, `Churchill_Chu_Horizontal_Cylinder_Nusselt`, `Churchill_Chu_Vertical_Plate_Laminar_Nusselt`, `Churchill_Chu_Vertical_Plate_Nusselt`, `Churchill_Ozoe_Flat_Plate_Local_Nusselt`, `Churchill_Ozoe_Heat_Flux_Local_Nusselt`, `Churchill_Sphere_Natural_Nusselt`, `Colburn_Nusselt`, `Colebrook_Friction_Factor`, `Concentric_Cylinders_Conductivity_Ratio`, `Concentric_Spheres_Conductivity_Ratio`, `Corrected_Fin_Length`, `Dittus_Boelter_Nusselt`, `Fand_Cylinder_Nusselt`, `Flat_Plate_Laminar_Average_Nusselt`, `Flat_Plate_Laminar_Heat_Flux_Local_Nusselt`, `Flat_Plate_Laminar_Local_Nusselt`, `Flat_Plate_Mixed_Average_Nusselt`, `Flat_Plate_Turbulent_Heat_Flux_Local_Nusselt`, `Flat_Plate_Turbulent_Local_Nusselt`, `Globe_Dropkin_Horizontal_Enclosure_Nusselt`, `Gnielinski_Nusselt`, `Haaland_Friction_Factor`, `Hausen_Nusselt`, `Hollands_Horizontal_Enclosure_Nusselt`, `Horizontal_Plate_Upper_Hot_Nusselt`, `Horizontal_Plate_Lower_Hot_Nusselt`, `Lyon_Nusselt`, `Macgregor_Emery_Vertical_Enclosure_Nusselt`, `Overall_Surface_Efficiency`, `Perkins_Leppert_Cylinder_Nusselt`, `Petukhov_Friction_Factor`, `Petukhov_Nusselt`, `Pin_Fin_Efficiency_Adiabatic_Tip`, `Pin_Fin_Efficiency_Convective_Tip`, `Rectangular_Hydraulic_Diameter`, `Sanitjai_Goldstein_Cylinder_Nusselt`, `Seban_Shimazaki_Nusselt`, `Shah_London_Rectangular_Nusselt_H1`, `Shah_London_Rectangular_Nusselt_T`, `Sieder_Tate_Laminar_Nusselt`, `Sieder_Tate_Turbulent_Nusselt`, `Skupinski_Nusselt`, `Straight_Fin_Efficiency_Adiabatic_Tip`, `Straight_Fin_Efficiency_Convective_Tip`, `Swamee_Jain_Friction_Factor`, `Unheated_Start_Laminar_Factor`, `Unheated_Start_Turbulent_Factor`, `Shah_Entry_Mean_Nusselt_T`, `Kuehn_Goldstein_Horizontal_Cylinder_Nusselt`, `Mixed_Convection_Nusselt`, `Popiel_Churchill_Vertical_Cylinder_Nusselt`, `Richardson_Number`, `Vdi_Laminar_Mean_Nusselt_T`, `Whitaker_Sphere_Nusselt`, `Zukauskas_Cylinder_Nusselt`, `Zukauskas_Tube_Bank_Nusselt`, `Tube_Bank_Max_Velocity_Ratio`.

Plain call and call with an uncertainty, side by side:

```ada
Plain : constant Double.Estimate_Result := Ic.Colburn_Nusselt (1.0E5, 0.7);
Meas  : constant Ic.U.Result :=
  Ic.Colburn_Nusselt (Ic.U.Measure (1.0E5, 1.0E3), Ic.U.Measure (0.7, 0.02));
--  Plain.Value.Value is 204.217920400798 and Meas.Value is the same bits.
--  Meas.Std_Dev is 2.54005513701431; Meas.Gradient (1 .. 2) is d Nu / d input.
```

The variance is the sum over i and j of g(i) g(j) u(i) u(j) r(i, j), with g the gradient, u the standard deviations and r the correlation. All-exact inputs give a `Std_Dev` of 0. A negative or nonfinite `Std_Dev` gives `Invalid_Input` with the name `std_dev`; a plain error stays the plain error.

`Meas.Note` is empty, or `near_limit: ` and the names of the inputs whose value +/- 2 `Std_Dev` leaves the validity range. A near-limit call is a success. `Image (Meas)` gives the note, or the error text of a failed result.

## Release notes

- 0.1.1: the first Ada release. It has the correlations of internal flow, flat plates, horizontal plates, cylinders and spheres in cross flow, enclosures, annuli, natural convection outside bodies and tube banks, for `Float` and `Long_Float`.

## Licence

MIT or Apache Licence 2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
