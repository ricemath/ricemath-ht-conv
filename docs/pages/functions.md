# ricemath-ht-conv

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-conv/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-conv/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-conv/blob/main/cobol/README.md)

## In plain words

This library tells you how well heat passes from a surface into a <abbr title="A gas or liquid.">fluid</abbr>, or the other way. A fluid is a gas or a liquid, such as air or water. The library gives an <abbr title="A result that holds a value and a range flag.">estimate</abbr> from a formula that engineers published after experiments.

**What you can do with it:**

- Estimate how well hot water warms a pipe wall with [`dittus_boelter_nusselt`](#dittus_boelter_nusselt).
- Find the <abbr title="A dimensionless measure of resistance to flow in a pipe.">friction factor</abbr> of a smooth tube with [`petukhov_friction_factor`](#petukhov_friction_factor).
- Estimate <abbr title="The movement of heat from a warmer place to a cooler place.">heat transfer</abbr> for air across a bank of tubes with [`zukauskas_tube_bank_nusselt`](#zukauskas_tube_bank_nusselt).
- Estimate heat transfer on a tall hot wall in still air with [`churchill_chu_vertical_plate_nusselt`](#churchill_chu_vertical_plate_nusselt).
- Decide whether natural flow matters beside a forced flow with [`richardson_number`](#richardson_number).
- Check whether an answer is inside the formula's stated range with [`in_range`](#in_range).

**Who uses it:**

- A heating engineer sizes a pipe or a cooler and needs the heat transfer of the fluid inside it.
- A student checks a hand calculation of heat transfer against a tested function.
- A software developer builds a design tool and needs the same results in many languages.

**Main topics:**

- [<abbr title="Heat carried by a moving fluid.">Convection</abbr>](https://en.wikipedia.org/wiki/Convection): heat moves with a flowing gas or liquid, and most functions here cover it.
- [<abbr title="The heat transfer coefficient times a length, divided by the fluid conductivity.">Nusselt number</abbr>](https://en.wikipedia.org/wiki/Nusselt_number): this is the result of most functions, and it shows how much better flow moves heat than still fluid would.
- [<abbr title="Flow speed times a length, divided by kinematic viscosity; it describes the flow pattern.">Reynolds number</abbr>](https://en.wikipedia.org/wiki/Reynolds_number) and [<abbr title="A fluid property that compares how fast motion spreads with how fast heat spreads.">Prandtl number</abbr>](https://en.wikipedia.org/wiki/Prandtl_number): these two inputs describe the flow and the fluid.
- [<abbr title="Flow that starts because temperature differences change fluid density.">Natural convection</abbr>](https://en.wikipedia.org/wiki/Natural_convection): warm fluid rises by itself, and the library has formulas for walls, cylinders, spheres and closed boxes.
- [<abbr title="The heat a real fin gives up divided by the heat it would give up if the whole fin were at the base temperature.">Fin efficiency</abbr>](https://en.wikipedia.org/wiki/Fin_(extended_surface)): these functions tell how well a <abbr title="A thin extra surface fixed to a wall to give heat more area to leave from.">fin</abbr> passes heat compared with an ideal <abbr title="A thin extra surface fixed to a wall to give heat more area to leave from.">fin</abbr>.

**A worked example.** Warm water flows in a smooth tube with a <abbr title="Flow speed times a chosen length divided by kinematic viscosity, used to describe the flow pattern.">Reynolds number</abbr> of 20 000 and a <abbr title="A fluid property that compares how fast motion spreads with how fast heat spreads.">Prandtl number</abbr> of 5. The wall heats the fluid. Call `dittus_boelter_nusselt(20000.0, 5.0, HeatFlow::ToFluid)`. The function multiplies 0.023, 20 000 to the power 0.8 and 5 to the power 0.4. The <abbr title="The heat transfer coefficient times a chosen length, divided by the fluid conductivity, with no unit.">Nusselt number</abbr> is about 120.8. Both inputs are inside the good range, so the <abbr title="The name of the first input outside the validity range, which warns that the estimate needs further review.">range flag</abbr> is empty.

Each result is an Estimate. It holds a value and a range flag. The range flag names the first input outside the formula's stated range.

## Words to know

- **<abbr title="The movement of heat from a warmer place to a cooler place.">Heat transfer</abbr>:** the movement of heat from a warmer place to a cooler place.
- **<abbr title="Heat transferred per square metre per degree of temperature difference, measured in watts per square metre per kelvin.">Heat transfer coefficient</abbr>:** heat transferred per square metre per degree of temperature difference, measured in watts per square metre per kelvin.
- **<abbr title="How readily a material carries heat through itself, measured in watts per metre per kelvin.">Conductivity</abbr>:** how readily a material carries heat through itself, measured in watts per metre per kelvin.
- **<abbr title="Heat movement through a material without bulk fluid movement.">Conduction</abbr>:** heat movement through a material without bulk fluid movement.
- **<abbr title="A number with no unit, such as a ratio of two lengths in the same unit.">Dimensionless</abbr>:** a number with no unit, such as a ratio of two lengths in the same unit.
- **<abbr title="The heat transfer coefficient times a chosen length, divided by the fluid conductivity, with no unit.">Nusselt number (Nu)</abbr>:** the heat transfer coefficient times a chosen length, divided by the fluid conductivity, with no unit.
- **<abbr title="A measure of how strongly a fluid resists sliding flow, which is high for honey and low for water.">Viscosity</abbr>:** a measure of how strongly a fluid resists sliding flow, which is high for honey and low for water.
- **<abbr title="Viscosity divided by fluid density.">Kinematic viscosity</abbr>:** viscosity divided by fluid density.
- **<abbr title="Mass per unit volume.">Density</abbr>:** mass per unit volume.
- **<abbr title="Flow speed times a chosen length divided by kinematic viscosity, used to describe the flow pattern.">Reynolds number (Re)</abbr>:** flow speed times a chosen length divided by kinematic viscosity, used to describe the flow pattern.
- **<abbr title="A fluid property that compares how fast motion spreads with how fast heat spreads.">Prandtl number (Pr)</abbr>:** a fluid property that compares how fast motion spreads with how fast heat spreads.
- **<abbr title="A number that describes the strength of flow caused by temperature differences.">Rayleigh number (Ra)</abbr>:** a number that describes the strength of flow caused by temperature differences.
- **<abbr title="The Rayleigh number divided by the Prandtl number, used to compare buoyancy with resistance from viscosity.">Grashof number (Gr)</abbr>:** the Rayleigh number divided by the Prandtl number, used to compare buoyancy with resistance from viscosity.
- **<abbr title="The force that makes lighter fluid rise through heavier fluid.">Buoyancy</abbr>:** the force that makes lighter fluid rise through heavier fluid.
- **<abbr title="The Grashof number divided by the square of the Reynolds number, used to compare natural flow with forced flow.">Richardson number</abbr>:** the Grashof number divided by the square of the Reynolds number, used to compare natural flow with forced flow.
- **<abbr title="The Reynolds number times the Prandtl number.">Péclet number (Pe)</abbr>:** the Reynolds number times the Prandtl number.
- **<abbr title="The Reynolds number times the Prandtl number times the tube diameter divided by tube length.">Graetz number (Gz)</abbr>:** the Reynolds number times the Prandtl number times the tube diameter divided by tube length.
- **<abbr title="Smooth flow in layers.">Laminar flow</abbr>:** smooth flow in layers.
- **<abbr title="Flow with swirls and mixing.">Turbulent flow</abbr>:** flow with swirls and mixing.
- **<abbr title="Flow whose pattern across the tube has stopped changing along the tube.">Fully developed flow</abbr>:** flow whose pattern across the tube has stopped changing along the tube.
- **<abbr title="Heat transfer by flow that starts because temperature differences change the fluid density.">Natural convection</abbr>:** heat transfer by flow that starts because temperature differences change the fluid density.
- **<abbr title="Heat transfer by flow driven by a fan, pump, or other outside force.">Forced convection</abbr>:** heat transfer by flow driven by a fan, pump, or other outside force.
- **<abbr title="Fluid away from the wall, described by its mean properties.">Bulk fluid</abbr>:** fluid away from the wall, described by its mean properties.
- **<abbr title="Viscosity at one location divided by viscosity at another location, in the order each function states.">Viscosity ratio</abbr>:** viscosity at one location divided by viscosity at another location, in the order each function states.
- **<abbr title="A number for pipe pressure loss that is four times the Fanning friction factor.">Darcy friction factor</abbr>:** a number for pipe pressure loss that is four times the Fanning friction factor.
- **<abbr title="A thin region next to a surface where fluid speed or temperature changes rapidly.">Boundary layer</abbr>:** a thin region next to a surface where fluid speed or temperature changes rapidly.
- **<abbr title="The mean of the wall temperature and the fluid temperature.">Film temperature</abbr>:** the mean of the wall temperature and the fluid temperature.
- **<abbr title="The distance between the centres of adjacent tubes.">Pitch</abbr>:** the distance between the centres of adjacent tubes.
- **<abbr title="One shape dimension divided by another, in the order each function states.">Aspect ratio</abbr>:** one shape dimension divided by another, in the order each function states.
- **<abbr title="Four times the flow area divided by the wall perimeter touched by the fluid.">Hydraulic diameter</abbr>:** four times the flow area divided by the wall perimeter touched by the fluid.
- **<abbr title="A value at one position, rather than a mean over the whole surface.">Local value</abbr>:** a value at one position, rather than a mean over the whole surface.
- **<abbr title="The input range for which a formula is intended.">Validity range</abbr>:** the input range for which a formula is intended.
- **<abbr title="The name of the first input outside the validity range, which warns that the estimate needs further review.">Range flag</abbr>:** the name of the first input outside the validity range, which warns that the estimate needs further review.
- **<abbr title="A result that holds a value and a range flag.">Estimate</abbr>:** a result that holds a value and a range flag.
- **<abbr title="An InvalidInput for a bad input, a NoValue for an unusable computed result, or an OutOfRange from `checked()` for a range flag.">Error</abbr>:** an InvalidInput for a bad input, a NoValue for an unusable computed result, or an OutOfRange from `checked()` for a range flag.
- **<abbr title="A thin extra surface fixed to a wall to give heat more area to leave from.">Fin</abbr>:** a thin extra surface fixed to a wall to give heat more area to leave from; see <abbr title="A thin extra surface fixed to a wall to give heat more area to leave from.">fin (extended surface)</abbr>.
- **<abbr title="The heat a real fin gives up divided by the heat it would give up if the whole fin were at the base temperature.">Fin efficiency</abbr>:** the heat a real fin gives up divided by the heat it would give up if the whole fin were at the base temperature.
- **<abbr title="The routine that does the arithmetic for each lane of a batch call.">Kernel</abbr>:** the routine that does the arithmetic for each lane of a batch call.
- **<abbr title="One set of inputs in a batch call.">Lane</abbr>:** one set of inputs in a batch call.
- **<abbr title="Heat flow per square metre of surface, in watts per square metre.">Heat flux</abbr>:** heat flow per square metre of surface, in watts per square metre; see <abbr title="Heat flow per square metre of surface, in watts per square metre.">heat flux</abbr>.
- **<abbr title="The list of function groups on this page, in the order of the sections below.">Function map</abbr>:** the list of function groups on this page, in the order of the sections below.

- **<abbr title="A fin end assumed to lose no heat.">Adiabatic tip</abbr>:** A fin end assumed to lose no heat.
- **<abbr title="A fin end that transfers heat to the surrounding fluid.">Convective tip</abbr>:** A fin end that transfers heat to the surrounding fluid.
- **<abbr title="Held at the same temperature over the stated surface.">Isothermal</abbr>:** Held at the same temperature over the stated surface.
- **<abbr title="The boundary length of a flow cross section that touches the fluid.">Wetted perimeter</abbr>:** The boundary length of a flow cross section that touches the fluid.
- **<abbr title="An equation in which the unknown also occurs inside the expression being solved.">Implicit equation</abbr>:** An equation in which the unknown also occurs inside the expression being solved.
- **<abbr title="A formula that gives the answer directly from known inputs.">Explicit formula</abbr>:** A formula that gives the answer directly from known inputs.
- **<abbr title="Repeated corrections that use the slope of an equation to approach its solution.">Newton steps</abbr>:** Repeated corrections that use the slope of an equation to approach its solution.
- **<abbr title="A sum of constant multiples of whole-number powers of an input.">Polynomial</abbr>:** A sum of constant multiples of whole-number powers of an input.
- **<abbr title="Functions that describe certain radial heat-spreading equations, including the ring-fin equation.">Modified Bessel functions</abbr>:** Functions that describe certain radial heat-spreading equations, including the ring-fin equation.
- **<abbr title="A function with a fixed base raised to a changing power.">Exponential</abbr>:** A function with a fixed base raised to a changing power.
- **<abbr title="The power of e that gives a positive input.">Natural logarithm</abbr>:** The power of e that gives a positive input.
- **<abbr title="A result or intermediate value too large for the chosen number type.">Overflow</abbr>:** A result or intermediate value too large for the chosen number type.
- **<abbr title="Replacing an exact number by a nearby value that the number type can store.">Rounding</abbr>:** Replacing an exact number by a nearby value that the number type can store.
- **<abbr title="How many digits a number type can retain.">Precision</abbr>:** How many digits a number type can retain.
- **<abbr title="A formula fitted to measurements or other reference results.">Correlation</abbr>:** A formula fitted to measurements or other reference results.
- **<abbr title="The change from laminar flow to turbulent flow.">Transition</abbr>:** The change from laminar flow to turbulent flow.
- **<abbr title="The geometry length used consistently in a flow or heat-transfer number.">Characteristic length</abbr>:** The geometry length used consistently in a flow or heat-transfer number.
- **<abbr title="The conductivity that would give the same heat rate through the same gap by conduction alone.">Effective conductivity</abbr>:** The conductivity that would give the same heat rate through the same gap by conduction alone.
- **<abbr title="Flow across the axis of a cylinder or tube bank.">Cross flow</abbr>:** Flow across the axis of a cylinder or tube bank.
- **<abbr title="Shaped like a ring.">Annular</abbr>:** Shaped like a ring.
- **<abbr title="Along the length of a tube or fin.">Axial</abbr>:** Along the length of a tube or fin.
- **<abbr title="Toward or away from a centre or axis.">Radial</abbr>:** Toward or away from a centre or axis.
- **<abbr title="Based on observed results.">Empirical</abbr>:** Based on observed results.
- **<abbr title="The allowed numerical difference in a comparison.">Tolerance</abbr>:** The allowed numerical difference in a comparison.
- **<abbr title="Heat transferred per unit time, measured in watts.">Heat rate</abbr>:** Heat transferred per unit time, measured in watts.
- **<abbr title="The total length around a shape.">Perimeter</abbr>:** The total length around a shape.
- **<abbr title="The reciprocal of a number, formed by dividing one by it.">Inverse</abbr>:** The reciprocal of a number, formed by dividing one by it.
- **<abbr title="A rule that multiplies a constant by a fixed power of an input.">Power law</abbr>:** A rule that multiplies a constant by a fixed power of an input.
- **<abbr title="The entrance region over which a flow or temperature pattern develops.">Entry length</abbr>:** The entrance region over which a flow or temperature pattern develops.
- **<abbr title="A fin cross section whose shape and area stay the same along its length.">Constant section</abbr>:** A fin cross section whose shape and area stay the same along its length.
- **<abbr title="The way temperature varies across or along a region.">Temperature profile</abbr>:** The way temperature varies across or along a region.
- **<abbr title="The way fluid speed varies across a flow passage.">Velocity profile</abbr>:** The way fluid speed varies across a flow passage.
- **<abbr title="The transfer of thermal energy between regions.">Heat flow</abbr>:** The transfer of thermal energy between regions.
- **<abbr title="A gas or liquid.">Fluid</abbr>:** A gas or liquid.
- **<abbr title="A routine that evaluates one set of inputs at a time.">Scalar</abbr>:** A routine that evaluates one set of inputs at a time.
- **<abbr title="The mathematical library used for powers, roots and other mathematical functions.">libm</abbr>:** The mathematical library used for powers, roots and other mathematical functions.
- **<abbr title="A function used to describe how temperature falls along a straight fin.">Hyperbolic tangent</abbr>:** A function used to describe how temperature falls along a straight fin.

- **<abbr title="A dimensionless measure of resistance to flow in a pipe.">Friction factor</abbr>:** A dimensionless measure of resistance to flow in a pipe.
- **<abbr title="A pipe friction factor equal to one quarter of the Darcy friction factor.">Fanning friction factor</abbr>:** A pipe friction factor equal to one quarter of the Darcy friction factor.
- **<abbr title="A number that is neither infinity nor NaN.">Finite number</abbr>:** A number that is neither infinity nor NaN.
- **<abbr title="A marker for a magnitude beyond any finite bound.">Infinity</abbr>:** A marker for a magnitude beyond any finite bound.
- **<abbr title="A slice through an object perpendicular to its length.">Cross section</abbr>:** A slice through an object perpendicular to its length.
- **<abbr title="The same heat input per unit surface area over the heated region.">Uniform heat flux</abbr>:** The same heat input per unit surface area over the heated region.
- **<abbr title="The specified temperature or heat input at a surface.">Wall condition</abbr>:** The specified temperature or heat input at a surface.
- **<abbr title="The height of surface irregularities that affect fluid flow.">Roughness</abbr>:** The height of surface irregularities that affect fluid flow.
- **<abbr title="The distance over which the fluid temperature pattern develops after heating starts.">Thermal entry length</abbr>:** The distance over which the fluid temperature pattern develops after heating starts.
- **<abbr title="The near-wall region in which fluid temperature differs from the main stream.">Thermal boundary layer</abbr>:** The near-wall region in which fluid temperature differs from the main stream.
- **<abbr title="A multiplying factor in a formula.">Coefficient</abbr>:** A multiplying factor in a formula.
- **<abbr title="Estimating between listed points using the stated joining rule.">Interpolation</abbr>:** Estimating between listed points using the stated joining rule.
- **<abbr title="Sharing the same centre or axis.">Concentric</abbr>:** Sharing the same centre or axis.
- **<abbr title="Mass times velocity; its spread helps describe resistance to fluid flow.">Momentum</abbr>:** Mass times velocity; its spread helps describe resistance to fluid flow.
- **<abbr title="The SI unit of temperature and temperature difference.">Kelvin</abbr>:** The SI unit of temperature and temperature difference.
- **<abbr title="The SI unit of heat transfer rate or power.">Watt</abbr>:** The SI unit of heat transfer rate or power.
- **<abbr title="The International System of Units.">SI</abbr>:** The International System of Units.
- **<abbr title="The stored indication that a correlation was used outside a stated range.">Range warning</abbr>:** The stored indication that a correlation was used outside a stated range.
- **<abbr title="The stated range of inputs for which a correlation is intended.">Empirical range</abbr>:** The stated range of inputs for which a correlation is intended.
- **<abbr title="A borrowed sequence of values in a Rust batch input or output.">Slice</abbr>:** A borrowed sequence of values in a Rust batch input or output.
- **<abbr title="An idealized description of a physical system used to estimate its behavior.">Physical model</abbr>:** An idealized description of a physical system used to estimate its behavior.

The number types `f32` and `f64` store numbers with about 7 and 16 decimal digits of precision.
Each function `name` takes `f64`. `name_f32` takes `f32` and rounds one time at the result. `name_u` takes measured numbers. `name_ratio` takes integers and exact ratios. The ratio result is exact when the function has an exact formula and the integer arithmetic fits in 128 bits; otherwise it rounds once to `f64`. A 64-bit integer that `f64` cannot hold is an error, not a rounded input. See [docs/number-forms.tsv](../number-forms.tsv) for the list.

Examples: `colburn_nusselt(100_000.0, 1.0)` returns `Ok(Estimate { value: 230.338773559917, out_of_range: None })`; `colburn_nusselt_f32(100_000.0_f32, 1.0)` returns `Ok(Estimate { value: 230.33878, out_of_range: None })`; `colburn_nusselt_u(100_000.0, 1.0)` returns the same measured estimate with no uncertainty; `colburn_nusselt_ratio(100_000_i64, 1_i64)` returns the same estimate rounded once to `f64`. For example, `9_007_199_254_740_993_i64` is refused because `f64` cannot hold it.
All functions work with these two number types.
Unless stated otherwise, every numeric input and result has no unit.
A finite number is neither infinity nor <abbr title="A marker for an undefined number.">NaN</abbr> (a marker for an undefined number).
The allowed input limits and the validity limits are different.
An input outside a validity limit gives a range flag, if the formula can still give a value.
Every function that returns an Estimate can fail with NoValue if its computed result is not finite and greater than zero. A function gives the same result on every platform.

## How the parts fit together

- Start from a flow type. Use the tube sections for flow inside a tube, the plate, cylinder, sphere and tube-bank sections for flow over a body, and the natural convection sections when temperature differences drive the flow.
- Find the Reynolds and Prandtl numbers first. They are inputs to the forced convection functions. For a tube bank, `tube_bank_max_velocity_ratio` gives the speed for the Reynolds number that `zukauskas_tube_bank_nusselt` needs.
- For rough flow in a tube, `dittus_boelter_nusselt` needs only `re`, `pr` and the heat flow direction. As an alternative, `petukhov_friction_factor` feeds its result as `fd` into `gnielinski_nusselt`, and `petukhov_nusselt` and `colburn_nusselt` give other estimates for the same case.
- For smooth flow in a tube, `hausen_nusselt` and `sieder_tate_laminar_nusselt` are alternatives. The liquid metal functions replace the tube formulas when the Prandtl number is very low.
- On a flat plate, the local functions give the value at one point and the average functions give the mean. `unheated_start_laminar_factor` and `unheated_start_turbulent_factor` give a factor that you multiply with the local value. `zukauskas_row_correction` does the same for a bank with fewer than 20 rows.
- For natural convection, the Rayleigh number is the input. The Churchill and Chu functions cover walls, cylinders and spheres, the horizontal plate functions cover a hot top or a hot bottom face, and the enclosure and shell functions cover closed spaces.
- When both flows act, `richardson_number` tells whether natural flow matters. `mixed_convection_nusselt` then combines a forced and a natural Nusselt number for assisting or opposing flow.
- A batch function runs one function for many inputs and gives the same result as a single call. `batch_kernel` names the routine that runs it.
- Every function that returns an Estimate gives a range flag. `in_range` tells whether the flag is empty, and `checked` turns a flag into an error.
- The number operations section holds helper functions for `f32` and `f64`, and the fin section is separate: it needs no Reynolds number. `overall_surface_efficiency` takes a fin efficiency from a fin function and combines it with the base area.


![A smooth-tube calculation: Reynolds and Prandtl inputs feed a heat-transfer formula, optionally using a friction factor, followed by a range check.](../images/tube-calculation.svg)

The arrows show input and result relationships; illustration, not to scale. Read the path as: flow inputs, friction factor when needed, Nusselt estimate, range check.

## Forced convection in a tube, turbulent flow

### dittus_boelter_nusselt

**In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

**More detail:** Heating and cooling use different powers of the Prandtl number because the fluid responds differently to the direction of heat flow. The [Dittus-Boelter method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_turbulent.rs#L65) multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power 0.4 (heating) or 0.3 (cooling). The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Use [gnielinski_nusselt](#gnielinski_nusselt) when you have a Darcy friction factor instead.

**Inputs:**

- `re`: Reynolds number of the flow, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number of the fluid. Must be finite and greater than 0. Good range: 0.6 to 160.
- `heat_flow`: `HeatFlow::ToFluid` if the wall heats the fluid, or `HeatFlow::FromFluid` if the fluid gives heat to the wall.

**Result:** An Estimate with the Nusselt number, based on the inner diameter.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when the result is not a finite positive number.

**Uncertain form:** `dittus_boelter_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` of 1e4 or more; `pr` from 0.6 to 160.0. No corner and no jump.

**Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power 0.4 (heating) or 0.3 (cooling).

**Sources:** Dittus and Boelter (1985), missing (not read); Lienhard and Lienhard (2024), eq. (7.39b), p. 368 (read directly). Status: not complete: the book has 0.0243; the crate has 0.023. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_turbulent.md#dittus_boelter_nusselt).

### gnielinski_nusselt

**In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

**More detail:** The friction factor connects resistance to flow with heat transfer, while subtracting from the Reynolds number changes the prediction near the lower flow limit. The [Gnielinski method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_turbulent.rs#L121) uses the Gnielinski formula, which is built from the friction factor, the Reynolds number minus 1 000, and the Prandtl number. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Get the smooth-tube friction input from [petukhov_friction_factor](#petukhov_friction_factor).

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd`: Darcy friction factor of the tube (not the Fanning factor). Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, when `re` is 1 000 or less, or when the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `gnielinski_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 3000.0 to 5e6; `pr` from 0.5 to 2000.0. No corner and no jump.

**Method:** Uses the Gnielinski formula, which is built from the friction factor, the Reynolds number minus 1 000, and the Prandtl number.

**Sources:** Lienhard and Lienhard (2024), eq. (7.41), p. 369 (read directly); Gnielinski (1976), eq. (7.41), p. 369 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_turbulent.md#gnielinski_nusselt).

### petukhov_friction_factor

**In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

**More detail:** This result measures flow resistance rather than heat transfer; the logarithm makes its change with flow speed gradual. The [Petukhov method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_turbulent.rs#L172) uses the Petukhov formula, one over the square of (0.790 times the natural logarithm of `re`, minus 1.64). The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Pass its value as `fd` to [gnielinski_nusselt](#gnielinski_nusselt) or [petukhov_nusselt](#petukhov_nusselt).

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.

**Result:** An Estimate with the Darcy friction factor (dimensionless).

**It fails when:** `re` is not finite or is not greater than 0, or when 0.790 times the natural logarithm of `re`, minus 1.64, is not greater than zero. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `petukhov_friction_factor_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 3000.0 to 5e6. No corner and no jump.

**Method:** Uses the Petukhov formula, one over the square of (0.790 times the natural logarithm of `re`, minus 1.64).

**Sources:** Lienhard and Lienhard (2024), eq. (7.42), p. 369 (read directly); Petukhov (1970), eq. (7.42), p. 369 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_turbulent.md#petukhov_friction_factor).

### sieder_tate_turbulent_nusselt

**In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

**More detail:** The viscosity ratio corrects a turbulent tube estimate for a fluid whose resistance to flow changes between the main stream and the wall. The [Sieder-Tate turbulent method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_classic.rs#L61) multiplies 0.027, the Reynolds number to the power 0.8, the Prandtl number to the power one third and the viscosity ratio to the power 0.14. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Compare [colburn_nusselt](#colburn_nusselt) when a wall-viscosity correction is unnecessary.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 16 700.
- `viscosity_ratio`: viscosity of the bulk fluid divided by the viscosity at the wall. Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `sieder_tate_turbulent_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` of 1e4 or more; `pr` from 0.7 to 16700.0. No corner and no jump.

**Method:** Multiplies 0.027, the Reynolds number to the power 0.8, the Prandtl number to the power one third and the viscosity ratio to the power 0.14.

**Sources:** Sieder and Tate (1936), eq. (7.40), p. 368 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read); Lienhard and Lienhard (2024), eq. (7.40), p. 368 (read directly). Status: not complete: the book has 0.023 (eq. 7.40, p. 368); the crate has 0.027. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_classic.md#sieder_tate_turbulent_nusselt).

### colburn_nusselt

**In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

**More detail:** A power of flow speed and a power of the fluid property number set the estimate, without a separate wall correction. The [Colburn method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_classic.rs#L106) multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power one third. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Use [sieder_tate_turbulent_nusselt](#sieder_tate_turbulent_nusselt) when wall and bulk viscosities differ.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.7 to 160.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `colburn_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` of 1e4 or more; `pr` from 0.7 to 160.0. No corner and no jump.

**Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power one third.

**Sources:** Lienhard and Lienhard (2024), eq. (7.39a), p. 368 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_classic.md#colburn_nusselt).

### petukhov_nusselt

**In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

**More detail:** The numerator represents transport driven by flow, and the denominator adjusts how momentum and heat spread differently through the fluid. The [Petukhov method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_classic.rs#L149) uses the Petukhov formula, which is built from the friction factor, the Reynolds number and the Prandtl number. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Obtain `fd` from [petukhov_friction_factor](#petukhov_friction_factor), then compare [gnielinski_nusselt](#gnielinski_nusselt) within their shared ranges.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 to 5 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd`: Darcy friction factor (not the Fanning factor). Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, or the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `petukhov_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 1e4 to 5e6; `pr` from 0.5 to 2000.0. No corner and no jump.

**Method:** Uses the Petukhov formula, which is built from the friction factor, the Reynolds number and the Prandtl number.

**Sources:** Petukhov (1970), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_classic.md#petukhov_nusselt).

## Forced convection in a tube, smooth laminar flow

### hausen_nusselt

**In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

**More detail:** Heat transfer is stronger near the entrance because the temperature pattern is still forming, and the entry contribution fades as the tube becomes long. The [Hausen method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_laminar.rs#L84) adds an entry-length term to the long-tube value 3.66, as in the Hausen formula. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Compare [vdi_laminar_mean_nusselt_t](#vdi_laminar_mean_nusselt_t) when the speed pattern is also developing.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `d_over_l`: inner diameter divided by tube length (both in the same unit). Must be finite and 0 or more. With 0 you get the long-tube value 3.66.

**Result:** An Estimate with the mean Nusselt number over the tube length.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `hausen_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** Adds an entry-length term to the long-tube value 3.66, as in the Hausen formula.

**Sources:** Lienhard and Lienhard (2024), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_laminar.md#hausen_nusselt).

### sieder_tate_laminar_nusselt

**In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

**More detail:** The diameter-to-length ratio measures the importance of the entrance, while the viscosity ratio accounts for the wall temperature changing fluid properties. The [Sieder-Tate laminar method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_laminar.rs#L127) multiplies 1.86, the cube root of the product of Reynolds number, Prandtl number and `d_over_l`, and the viscosity ratio to the power 0.14. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Use [hausen_nusselt](#hausen_nusselt) when a finite long-tube limit matters.

**Inputs:**

- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.48 to 16 700.
- `d_over_l`: inner diameter divided by tube length. Must be finite and 0 or more.
- `viscosity_ratio`: bulk viscosity divided by wall viscosity. Must be finite and greater than 0. Good range: 0.0044 to 9.75.

**Result:** An Estimate with the mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0, or when `d_over_l` is 0 (the formula gives no positive value). It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `sieder_tate_laminar_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pr` from 0.48 to 16700.0; `viscosity_ratio` from 0.0044 to 9.75; `gz` of 2.0 or more. No corner and no jump.

**Method:** Multiplies 1.86, the cube root of the product of Reynolds number, Prandtl number and `d_over_l`, and the viscosity ratio to the power 0.14.

**Sources:** Sieder and Tate (1936), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_laminar.md#sieder_tate_laminar_nusselt).

## Forced convection over a flat plate

### flat_plate_laminar_local_nusselt

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

**More detail:** The distance from the front edge determines the Reynolds number and the heat transfer at the chosen point, rather than a mean over the plate. The [flat plate laminar local method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/flat_plate.rs#L96) multiplies 0.332, the square root of the Reynolds number and the cube root of the Prandtl number. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Use [flat_plate_laminar_average_nusselt](#flat_plate_laminar_average_nusselt) for the whole surface.

**Inputs:**

- `re`: Reynolds number at the spot, based on the distance from the front edge of the plate. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `flat_plate_laminar_local_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pr` of 0.6 or more. No corner and no jump.

**Method:** Multiplies 0.332, the square root of the Reynolds number and the cube root of the Prandtl number.

**Sources:** Lienhard and Lienhard (2024), eq. (6.58), p. 306 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#flat_plate_laminar_local_nusselt).

### flat_plate_laminar_average_nusselt

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

**More detail:** The mean includes the stronger heat transfer near the front edge and is twice the local Nusselt form at the same end position. The [flat plate laminar average method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/flat_plate.rs#L139) multiplies 0.664, the square root of the Reynolds number and the cube root of the Prandtl number. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Compare [flat_plate_laminar_local_nusselt](#flat_plate_laminar_local_nusselt) for the value at one point.

**Inputs:**

- `re`: Reynolds number based on the plate length. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `flat_plate_laminar_average_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pr` of 0.6 or more. No corner and no jump.

**Method:** Multiplies 0.664, the square root of the Reynolds number and the cube root of the Prandtl number.

**Sources:** Lienhard and Lienhard (2024), eq. (6.68), p. 309 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#flat_plate_laminar_average_nusselt).

### flat_plate_turbulent_local_nusselt

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

**More detail:** Mixing near the wall changes the power of the Reynolds number, so this local estimate responds more strongly to flow speed than the laminar form. The [flat plate turbulent local method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/flat_plate.rs#L182) multiplies 0.0296, the Reynolds number to the power 0.8 and the cube root of the Prandtl number. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Use [flat_plate_mixed_average_nusselt](#flat_plate_mixed_average_nusselt) for a plate with a laminar entrance and a turbulent later part.

**Inputs:**

- `re`: Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 to 100 000 000.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `flat_plate_turbulent_local_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 5e5 to 1e8; `pr` from 0.6 to 60.0. No corner and no jump.

**Method:** Multiplies 0.0296, the Reynolds number to the power 0.8 and the cube root of the Prandtl number.

**Sources:** Lienhard and Lienhard (2024), eq. (6.112), p. 326 (read directly). Status: not complete: the book has Pr^0.6 (eq. 6.112); the crate has Pr^(1/3). [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#flat_plate_turbulent_local_nusselt).

### flat_plate_mixed_average_nusselt

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

**More detail:** The mean joins contributions from the smooth entrance and the later mixing region, using the chosen transition point. The [flat plate mixed average method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/flat_plate.rs#L230) joins the smooth part and the rough part of the plate with one formula for the mean. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Use [flat_plate_laminar_average_nusselt](#flat_plate_laminar_average_nusselt) if flow stays laminar across the entire plate.

**Inputs:**

- `re`: Reynolds number based on the plate length. Must be finite and greater than 0. Good range: from `re_c` up to 100 000 000.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.
- `re_c`: Reynolds number where the flow turns rough. Must be finite and greater than 0. Often 500 000. Good range: 100 000 to 3 000 000.

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `re`, `pr` or `re_c` is not finite or is not greater than 0, or when the computed mean Nusselt number is not finite and greater than zero.

**Uncertain form:** `flat_plate_mixed_average_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pr` from 0.6 to 60.0; `re_c` from 1e5 to 3e6. No corner and no jump.

**Method:** Joins the smooth part and the rough part of the plate with one formula for the mean.

**Sources:** Lienhard and Lienhard (2024), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#flat_plate_mixed_average_nusselt).

### churchill_ozoe_flat_plate_local_nusselt

**In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

**More detail:** A correction in the denominator extends the local laminar formula to fluids in which heat spreads much faster than motion. The [Churchill-Ozoe flat plate local method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/flat_plate.rs#L283) uses the Churchill and Ozoe formula, which fits all Prandtl numbers with one curve. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Compare [flat_plate_laminar_local_nusselt](#flat_plate_laminar_local_nusselt) within its narrower Prandtl range.

**Inputs:**

- `re`: Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more.

**Result:** An Estimate with the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `churchill_ozoe_flat_plate_local_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pe` of 100.0 or more. No corner and no jump.

**Method:** Uses the Churchill and Ozoe formula, which fits all Prandtl numbers with one curve.

**Sources:** Churchill and Ozoe (1973), eq. (6.63), p. 308 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read); Lienhard and Lienhard (2024), eq. (6.63), p. 308 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#churchill_ozoe_flat_plate_local_nusselt).

## Forced convection over a cylinder or a sphere

### churchill_bernstein_cylinder_nusselt

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

**More detail:** Several flow contributions join in one curve, so the cylinder estimate does not need a table lookup for each Reynolds interval. The [Churchill-Bernstein cylinder method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/cylinder_sphere.rs#L94) uses the Churchill and Bernstein formula, which fits all flow speeds with one curve. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Compare [zukauskas_cylinder_nusselt](#zukauskas_cylinder_nusselt) when you need a wall-property correction.

**Inputs:**

- `re`: Reynolds number, based on the cylinder diameter. Must be finite and greater than 0.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: `re` times `pr` must be 0.2 or more.

**Result:** An Estimate with the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2.

**It fails when:** `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `churchill_bernstein_cylinder_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pe` of 0.2 or more. No corner and no jump.

**Method:** Uses the Churchill and Bernstein formula, which fits all flow speeds with one curve.

**Sources:** Churchill and Bernstein (1977), eq. (7.65), p. 390 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read); Lienhard and Lienhard (2024), eq. (7.65), p. 390 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/cylinder_sphere.md#churchill_bernstein_cylinder_nusselt).

### zukauskas_cylinder_nusselt

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

**More detail:** Different Reynolds intervals choose different constants and powers, while a wall Prandtl ratio adjusts for temperature-dependent properties. The [Zukauskas cylinder method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/cylinder_sphere.rs#L144) multiplies a constant, a power of the Reynolds number and a power of the Prandtl number, taken from a table for the flow range, and a factor for `pr` over `pr_wall`. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Use [churchill_bernstein_cylinder_nusselt](#churchill_bernstein_cylinder_nusselt) as an alternative without a wall-Prandtl input.

**Inputs:**

- `re`: Reynolds number, based on the cylinder diameter. Must be finite and greater than 0. Good range: 1 to 1 000 000.
- `pr`: Prandtl number of the stream. Must be finite and greater than 0. Good range: 0.7 to 500.
- `pr_wall`: Prandtl number at the wall temperature. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `re`, `pr` or `pr_wall` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `zukauskas_cylinder_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 1.0 to 1e6; `pr` from 0.7 to 500.0. Jumps (the output is unavailable, with the reason): `re` near 40.0; `re` near 1000.0; `re` near 200000.0; `pr` near 10.0.

**Method:** Multiplies a constant, a power of the Reynolds number and a power of the Prandtl number, taken from a table for the flow range, and a factor for `pr` over `pr_wall`.

**Sources:** Žukauskas (1972), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/cylinder_sphere.md#zukauskas_cylinder_nusselt).

### whitaker_sphere_nusselt

**In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

**More detail:** The still-fluid contribution is joined by two flow terms, and the viscosity ratio adjusts for the difference between stream and wall conditions. The [Whitaker sphere method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/cylinder_sphere.rs#L206) uses the Whitaker formula: 2 plus a sum of two powers of the Reynolds number, times a power of the Prandtl number and a power of the viscosity ratio. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Use [churchill_sphere_natural_nusselt](#churchill_sphere_natural_nusselt) for a sphere when temperature differences drive the flow.

**Inputs:**

- `re`: Reynolds number, based on the sphere diameter. Must be finite and greater than 0. Good range: 3.5 to 76 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.71 to 380.
- `viscosity_ratio`: viscosity of the stream divided by viscosity at the wall. Must be finite and greater than 0. Good range: 1 to 3.2.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `whitaker_sphere_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 3.5 to 7.6e4; `pr` from 0.71 to 380.0; `viscosity_ratio` from 1.0 to 3.2. No corner and no jump.

**Method:** Uses the Whitaker formula: 2 plus a sum of two powers of the Reynolds number, times a power of the Prandtl number and a power of the viscosity ratio.

**Sources:** Whitaker (1972), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/cylinder_sphere.md#whitaker_sphere_nusselt).

## Forced convection over a bank of tubes

### zukauskas_tube_bank_nusselt

**In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

**More detail:** The arrangement of the tubes selects the constants, and the Reynolds number must use the fastest flow between the tubes. The [Zukauskas tube bank method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/tube_bank.rs#L134) multiplies a constant and a power of the Reynolds number, taken from a table for the layout, by a power of the Prandtl number and a factor for `pr` over `pr_wall`. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** First use [tube_bank_max_velocity_ratio](#tube_bank_max_velocity_ratio) for the gap speed, then apply [zukauskas_row_correction](#zukauskas_row_correction) for a short bank.

**Inputs:**

- `layout`: `TubeLayout::Aligned` (tubes in straight lines) or `TubeLayout::Staggered` (tubes in a zigzag).
- `re`: Reynolds number, based on the tube diameter and the largest velocity in the bank. Must be finite and greater than 0. Good range: 10 to 2 000 000.
- `pr`: Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 500.
- `pr_wall`: Prandtl number at the wall. Must be finite and greater than 0.
- `st_over_sl`: the pitch across the flow divided by the pitch along the flow. Must be finite and greater than 0. For aligned tubes, 0.7 or more.

**Result:** An Estimate with the mean Nusselt number for a bank of 20 rows or more.

**It fails when:** `re`, `pr`, `pr_wall` or `st_over_sl` is not finite or is not greater than 0, or when the result is not a finite positive number.

**Uncertain form:** `zukauskas_tube_bank_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 10.0 to 2e6; `pr` from 0.7 to 500.0; `st_over_sl` of 0.7 or more. Jumps (the output is unavailable, with the reason): `re` near 100.0; `re` near 1000.0; `re` near 200000.0; `re` near 100.0; `re` near 1000.0; `re` near 200000.0; `st_over_sl` near 2.0.

**Method:** Multiplies a constant and a power of the Reynolds number, taken from a table for the layout, by a power of the Prandtl number and a factor for `pr` over `pr_wall`.

**Sources:** Lienhard and Lienhard (2024), eqs. (7.72), p. 393, and (7.73a-h), p. 395 (read directly); Žukauskas (1972), missing (not read). Status: not complete: the book differs below Re 1e3 (0.52, 0.71 Re^0.5; crate 0.51) and above 2e5 (0.033, 0.031 (pitch ratio)^0.2 Re^0.8; crate 0.021, 0.022 Re^0.84). [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/tube_bank.md#zukauskas_tube_bank_nusselt).

### zukauskas_row_correction

**In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

**More detail:** Upstream rows change the flow seen by downstream rows, so a short bank needs a multiplier below the long-bank value. The [Zukauskas row correction method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/tube_bank.rs#L213) reads the factor from a table of row counts and interpolates in a straight line between the table points. At 20 rows and above the multiplier is one.

**How it fits:** Multiply this factor by the result of [zukauskas_tube_bank_nusselt](#zukauskas_tube_bank_nusselt).

**Inputs:**

- `layout`: `TubeLayout::Aligned` or `TubeLayout::Staggered`.
- `rows`: the number of tube rows along the flow. A whole number from 1 to 4 294 967 295 (the `u32` limit); no unit. With 20 or more, the factor is 1.

**Result:** An Estimate with the factor (dimensionless, 1 or less). It has no range flag.

**It fails when:** `rows` is 0.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Reads the factor from a table of row counts and interpolates in a straight line between the table points.

**Sources:** Žukauskas (1972), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/tube_bank.md#zukauskas_row_correction).

### tube_bank_max_velocity_ratio

**In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

**More detail:** Fluid accelerates through the free space between tubes, and the narrowest path controls the speed ratio. The [tube bank max velocity ratio method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/tube_bank.rs#L282) divides the pitch across the flow by the free gap, and for a staggered bank uses the smaller diagonal gap if it is the narrowest one. Overlapping tubes are invalid geometry, rather than an extrapolation of the speed formula.

**How it fits:** Multiply the approach speed by this ratio before forming `re` for [zukauskas_tube_bank_nusselt](#zukauskas_tube_bank_nusselt).

**Inputs:**

- `layout`: `TubeLayout::Aligned` or `TubeLayout::Staggered`.
- `st_over_d`: the pitch across the flow divided by the tube diameter. Must be finite and greater than 1.
- `sl_over_d`: the pitch along the flow divided by the tube diameter. Must be finite and greater than 0. For a staggered bank, the diagonal pitch must also be greater than 1 tube diameter.

**Result:** An Estimate with the ratio of the largest speed to the approach speed (dimensionless). It has no range flag.

**It fails when:** `st_over_d` is not finite or is 1 or less, when `sl_over_d` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `tube_bank_max_velocity_ratio_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. Corners (the result comes with a warning and the larger spread): `longitudinal_pitch` near 1.224744871.

**Method:** Divides the pitch across the flow by the free gap, and for a staggered bank uses the smaller diagonal gap if it is the narrowest one.

**Sources:** no source read. Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/tube_bank.md#tube_bank_max_velocity_ratio).

## Natural convection on plates, cylinders and spheres

### churchill_chu_vertical_plate_nusselt

**In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

**More detail:** The Rayleigh number measures how strongly temperature differences drive flow up or down a wall, and the formula joins low and high flow strengths. The [Churchill-Chu vertical plate method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/natural_external.rs#L66) uses the Churchill and Chu formula, one curve for the whole range of Rayleigh numbers. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Compare [churchill_chu_vertical_plate_laminar_nusselt](#churchill_chu_vertical_plate_laminar_nusselt) when the wall flow stays laminar.

**Inputs:**

- `ra`: Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 000 (10^12) or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `churchill_chu_vertical_plate_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** Uses the Churchill and Chu formula, one curve for the whole range of Rayleigh numbers.

**Sources:** Churchill and Chu (1975), eq. (8.13b), p. 420 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read); Lienhard and Lienhard (2024), eq. (8.13b), p. 420 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#churchill_chu_vertical_plate_nusselt).

### churchill_chu_vertical_plate_laminar_nusselt

**In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

**More detail:** The fourth-root flow term adds heat transfer above the zero-Rayleigh limit, with a Prandtl correction for fluid properties. The [Churchill-Chu vertical plate laminar method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/natural_external.rs#L106) uses the laminar form of the Churchill and Chu formula. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Use [churchill_chu_vertical_plate_nusselt](#churchill_chu_vertical_plate_nusselt) for the form that also covers turbulent flow.

**Inputs:**

- `ra`: Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 (10^9) or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `churchill_chu_vertical_plate_laminar_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** Uses the laminar form of the Churchill and Chu formula.

**Sources:** Churchill and Chu (1975), eq. (8.13a), p. 419 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read); Lienhard and Lienhard (2024), eq. (8.13a), p. 419 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#churchill_chu_vertical_plate_laminar_nusselt).

### churchill_chu_horizontal_cylinder_nusselt

**In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

**More detail:** The formula adds a flow contribution to a low-Rayleigh contribution and squares their sum for a horizontal curved surface. The [Churchill-Chu horizontal cylinder method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/natural_external.rs#L148) uses the Churchill and Chu formula for a horizontal cylinder. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Use [churchill_bernstein_cylinder_nusselt](#churchill_bernstein_cylinder_nusselt) when an outside stream drives the flow instead.

**Inputs:**

- `ra`: Rayleigh number, based on the cylinder diameter and the film temperature. Must be finite and 0 or more. Good range: 10^12 or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `churchill_chu_horizontal_cylinder_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** Uses the Churchill and Chu formula for a horizontal cylinder.

**Sources:** Churchill and Chu (1975), eq. (8.29), p. 430 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read); Lienhard and Lienhard (2024), eq. (8.29), p. 430 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#churchill_chu_horizontal_cylinder_nusselt).

### churchill_sphere_natural_nusselt

**In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

**More detail:** The formula adds a buoyancy contribution to the sphere's still-fluid value, using the diameter as its length scale. The [Churchill sphere method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/natural_external.rs#L191) uses the Churchill formula for a sphere: 2 plus a term in the Rayleigh number and the Prandtl number. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Compare [whitaker_sphere_nusselt](#whitaker_sphere_nusselt) when a moving stream passes the sphere.

**Inputs:**

- `ra`: Rayleigh number, based on the sphere diameter and the film temperature. Must be finite and 0 or more. Good range: 10^11 or less.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.7 or more.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `churchill_sphere_natural_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pr` of 0.7 or more. No corner and no jump.

**Method:** Uses the Churchill formula for a sphere: 2 plus a term in the Rayleigh number and the Prandtl number.

**Sources:** Lienhard and Lienhard (2024), eq. (8.33), p. 433 (read directly). Status: not complete: differs from the source: the book has 0.492 (eq. 8.33, p. 433); the crate has 0.469. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#churchill_sphere_natural_nusselt).

## Natural convection on a horizontal plate

### horizontal_plate_upper_hot_nusselt

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

**More detail:** A hot upper face lets warm fluid rise away, and the formula switches powers when the Rayleigh number crosses its transition. The [horizontal plate upper hot method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/horizontal_plate.rs#L80) uses power laws of the Rayleigh number, one for the smooth range and one for the rough range. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Use [horizontal_plate_lower_hot_nusselt](#horizontal_plate_lower_hot_nusselt) for the reversed hot-face orientation.

**Inputs:**

- `ra`: Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 10 000 to 10^11.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `horizontal_plate_upper_hot_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `ra` from 1e4 to 1e11. Jumps (the output is unavailable, with the reason): `ra` near 10000000.0.

**Method:** Uses power laws of the Rayleigh number, one for the smooth range and one for the rough range.

**Sources:** Lloyd and Moran (1974), missing (not read). Status: not complete: no source with a locator was read (Lloyd and Moran 1974 was not read). [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/horizontal_plate.md#horizontal_plate_upper_hot_nusselt).

### horizontal_plate_lower_hot_nusselt

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

**More detail:** Warm fluid remains near a hot downward face, so this estimate uses a smaller coefficient than the hot-up form. The [horizontal plate lower hot method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/horizontal_plate.rs#L126) multiplies 0.27 and the fourth root of the Rayleigh number. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Compare [horizontal_plate_upper_hot_nusselt](#horizontal_plate_upper_hot_nusselt) when warm fluid can rise freely from the surface.

**Inputs:**

- `ra`: Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 100 000 to 10^10.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `horizontal_plate_lower_hot_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `ra` from 1e5 to 1e10. No corner and no jump.

**Method:** Multiplies 0.27 and the fourth root of the Rayleigh number.

**Sources:** Lloyd and Moran (1974), missing (not read). Status: not complete: no source with a locator was read (Lloyd and Moran 1974 was not read). [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/horizontal_plate.md#horizontal_plate_lower_hot_nusselt).

## Natural convection in a closed box

### hollands_horizontal_enclosure_nusselt

**In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

**More detail:** The formula starts with conduction across the gap and adds flow terms only once their thresholds are reached. The [Hollands horizontal enclosure method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/enclosure.rs#L92) uses the Hollands formula, a sum of terms in the Rayleigh number. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Compare [globe_dropkin_horizontal_enclosure_nusselt](#globe_dropkin_horizontal_enclosure_nusselt) for stronger flow in a heated layer.

**Inputs:**

- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 100 000 or less. Below about 1 708 the result is 1 (heat moves only by conduction).

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `hollands_horizontal_enclosure_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. Corners (the result comes with a warning and the larger spread): `ra` near 1708.0; `ra` near 5830.0.

**Method:** Uses the Hollands formula, a sum of terms in the Rayleigh number.

**Sources:** Hollands et al. (1976), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/enclosure.md#hollands_horizontal_enclosure_nusselt).

### globe_dropkin_horizontal_enclosure_nusselt

**In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

**More detail:** The cube root of the Rayleigh number sets most of the variation, while a small Prandtl power accounts for the fluid. The [Globe-Dropkin horizontal enclosure method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/enclosure.rs#L139) multiplies 0.069, the cube root of the Rayleigh number and the Prandtl number to the power 0.074. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Use [hollands_horizontal_enclosure_nusselt](#hollands_horizontal_enclosure_nusselt) when the layer is near the onset of circulation.

**Inputs:**

- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 300 000 to 7 000 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0, or when `ra` is 0. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `globe_dropkin_horizontal_enclosure_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `ra` from 3e5 to 7e9. No corner and no jump.

**Method:** Multiplies 0.069, the cube root of the Rayleigh number and the Prandtl number to the power 0.074.

**Sources:** Globe and Dropkin (1959), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/enclosure.md#globe_dropkin_horizontal_enclosure_nusselt).

### catton_vertical_enclosure_nusselt

**In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

**More detail:** The height-to-gap ratio selects one of two power laws, and the Prandtl number adjusts the Rayleigh number for fluid properties. The [Catton vertical enclosure method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/enclosure.rs#L186) uses the Catton formula, which joins a low-flow and a high-flow form. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Compare [macgregor_emery_vertical_enclosure_nusselt](#macgregor_emery_vertical_enclosure_nusselt) for a tall narrow cavity.

**Inputs:**

- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: `ra` at most 10^10 and `ra * pr / (0.2 + pr)` at least 1 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.001 to 100 000.
- `h_over_l`: height of the layer divided by the gap. Must be finite and greater than 0. Good range: 1 to 10.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `catton_vertical_enclosure_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `ra` of 1e3 or more; `pr` from 1e-3 to 1e5; `h_over_l` from 1.0 to 10.0. Jumps (the output is unavailable, with the reason): `h_over_l` near 2.0.

**Method:** Uses the Catton formula, which joins a low-flow and a high-flow form.

**Sources:** Catton (1978), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/enclosure.md#catton_vertical_enclosure_nusselt).

### macgregor_emery_vertical_enclosure_nusselt

**In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

**More detail:** The height-to-gap ratio changes how easily circulation carries heat between the two upright walls. The [MacGregor-Emery vertical enclosure method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/enclosure.rs#L241) multiplies a constant, a power of the Rayleigh number, a power of the Prandtl number and a power of the height over gap. The good ranges below describe intended use; an input outside them can still produce a flagged estimate.

**How it fits:** Compare [catton_vertical_enclosure_nusselt](#catton_vertical_enclosure_nusselt) when the enclosure has a smaller height-to-gap ratio.

**Inputs:**

- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 10 000 to 10 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 1 to 20 000.
- `h_over_l`: height of the layer divided by the gap. Must be finite and greater than 0. Good range: 10 to 40.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `macgregor_emery_vertical_enclosure_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `ra` from 1e4 to 1e7; `pr` from 1.0 to 2e4; `h_over_l` from 10.0 to 40.0. No corner and no jump.

**Method:** Multiplies a constant, a power of the Rayleigh number, a power of the Prandtl number and a power of the height over gap.

**Sources:** `MacGregor` and Emery (1969), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/enclosure.md#macgregor_emery_vertical_enclosure_nusselt).

## Natural convection between round shells

### concentric_cylinders_conductivity_ratio

**In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

**More detail:** The diameter ratio changes the effective Rayleigh number to account for a curved gap, and the answer multiplies fluid conductivity rather than giving a Nusselt number. The [concentric cylinders conductivity ratio method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/annulus.rs#L91) uses the Raithby-Hollands cylinder formula with an effective Rayleigh number. The range flag checks the effective Rayleigh number, and the computed ratio can be less than one.

**How it fits:** Use [concentric_spheres_conductivity_ratio](#concentric_spheres_conductivity_ratio) for nested spheres instead of cylinders.

**Inputs:**

- `ra`: Rayleigh number, based on the gap width. Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_c`, not this input directly; see below.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `diameter_ratio`: outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).

**It fails when:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `concentric_cylinders_conductivity_ratio_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `ra` from 1e2 to 1e7. No corner and no jump.

**Method:** Uses the Raithby-Hollands cylinder formula with an effective Rayleigh number.

With `r = diameter_ratio`, `x = (r - 1) / 2`, and `s = 1 + r^(-3/5)`,
`Ra_c = ln(r)^4 * ra / (x^3 * s^5)`.
The validity range is 100 to 10^7 for `Ra_c`; the flag names `ra`.

**Sources:** Raithby and Hollands (1975), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/annulus.md#concentric_cylinders_conductivity_ratio).

### concentric_spheres_conductivity_ratio

**In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

**More detail:** The geometry changes the effective Rayleigh number because heat spreads through spherical layers, and the result is relative to conduction through the same gap. The [concentric spheres conductivity ratio method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/annulus.rs#L153) uses the Raithby-Hollands sphere formula with an effective Rayleigh number. The range flag checks the effective Rayleigh number rather than the gap-based input directly.

**How it fits:** Compare [concentric_cylinders_conductivity_ratio](#concentric_cylinders_conductivity_ratio) for a gap between long pipes.

**Inputs:**

- `ra`: Rayleigh number, based on the gap width. Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_s`, not this input directly; see below.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `diameter_ratio`: outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).

**It fails when:** `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero.

**Uncertain form:** `concentric_spheres_conductivity_ratio_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `ra` from 1e2 to 1e4. No corner and no jump.

**Method:** Uses the Raithby-Hollands sphere formula with an effective Rayleigh number.

With `r = diameter_ratio`, `x = (r - 1) / 2`, and `s = 1 + r^(-7/5)`,
`Ra_s = x * ra / (r^4 * s^5)`.
The validity range is 100 to 10^4 for `Ra_s`; the flag names `ra`.

**Sources:** Raithby and Hollands (1975), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/annulus.md#concentric_spheres_conductivity_ratio).

## More tube flow functions

These functions are available through their module paths, such as `internal_turbulent::colebrook_friction_factor`.

### haaland_friction_factor

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**More detail:** Roughness and Reynolds number enter a direct formula, so the friction estimate needs no repeated solving steps. The [Haaland friction factor method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_turbulent.rs#L210) uses the explicit Haaland formula. The validity limits below set range warnings separately from the checks for invalid inputs.

**How it fits:** Compare [colebrook_friction_factor](#colebrook_friction_factor) when you want to solve the implicit rough-pipe equation.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `haaland_friction_factor_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 4000.0 to 1e8; `rel_roughness` from 0.0 to 0.05. No corner and no jump.

**Method:** Uses the explicit Haaland formula.

**Sources:** Lienhard and Lienhard (2024), eq. (7.50), p. 373 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_turbulent.md#haaland_friction_factor).

### swamee_jain_friction_factor

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**More detail:** This direct rough-pipe estimate combines the roughness contribution and the flow contribution inside a logarithm. The [Swamee-Jain friction factor method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_turbulent.rs#L250) uses the explicit Swamee-Jain formula. The validity limits below set range warnings separately from the checks for invalid inputs.

**How it fits:** Compare [haaland_friction_factor](#haaland_friction_factor), another explicit approximation to [colebrook_friction_factor](#colebrook_friction_factor).

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 5 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0.000001 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `swamee_jain_friction_factor_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 5000.0 to 1e8; `rel_roughness` from 1e-6 to 0.05. No corner and no jump.

**Method:** Uses the explicit Swamee-Jain formula.

**Sources:** Lienhard and Lienhard (2024), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_turbulent.md#swamee_jain_friction_factor).

### colebrook_friction_factor

**In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

**More detail:** The unknown friction factor also occurs inside the equation, so repeated corrections are needed to find a consistent answer. The [Colebrook friction factor method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_turbulent.rs#L293) solves the Colebrook equation by Newton steps, starting from the Haaland estimate. The validity limits below set range warnings separately from the checks for invalid inputs.

**How it fits:** Use [haaland_friction_factor](#haaland_friction_factor) for a direct estimate, which also supplies this solver's starting value.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity range: 4 000 to 10^8.
- `rel_roughness`: wall roughness height divided by inner diameter; finite and at least zero. Validity range: 0 to 0.05.

**Result:** An Estimate with the Darcy friction factor (no unit).

**It fails when:** An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the solver does not converge within 50 steps. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `colebrook_friction_factor_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 4000.0 to 1e8; `rel_roughness` from 0.0 to 0.05. No corner and no jump.

**Method:** Solves the Colebrook equation by Newton steps, starting from the Haaland estimate.

**Sources:** Lienhard and Lienhard (2024), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_turbulent.md#colebrook_friction_factor).

### vdi_laminar_mean_nusselt_t

**In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

**More detail:** Several entry contributions combine to describe a tube in which both speed and temperature patterns are forming. The [VDI laminar mean t method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_laminar.rs#L176) uses the VDI entry formula for a wall at a fixed temperature. The validity limits below set range warnings separately from the checks for invalid inputs.

**How it fits:** Compare [hausen_nusselt](#hausen_nusselt) after the velocity pattern has settled.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 0.1 to 1 000.
- `d_over_l`: inner diameter divided by tube length; finite and at least zero.

**Result:** An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `vdi_laminar_mean_nusselt_t_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pr` from 0.1 to 1000.0. No corner and no jump.

**Method:** Uses the VDI entry formula for a wall at a fixed temperature.

**Sources:** Lienhard and Lienhard (2024), missing (not read). Status: not complete: only a paid standard; closed by the owner's decision of 2026-12-25. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_laminar.md#vdi_laminar_mean_nusselt_t).

### shah_entry_mean_nusselt_t

**In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

**More detail:** The inverse Graetz number chooses among entrance and long-tube expressions, and the pieces have small jumps at their joins. The [Shah entry mean t method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_laminar.rs#L223) uses the three Shah entry formulas, selected by the inverse of the Graetz number. The validity limits below set range warnings separately from the checks for invalid inputs.

**How it fits:** Compare [vdi_laminar_mean_nusselt_t](#vdi_laminar_mean_nusselt_t) if the velocity pattern is also developing.

**Inputs:**

- `re`: Reynolds number on the inner diameter; finite and greater than zero. Validity limit: at most 2 300.
- `pr`: Prandtl number; finite and greater than zero.
- `d_over_l`: inner diameter divided by tube length; finite and at least zero.

**Result:** An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657.

**It fails when:** An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `shah_entry_mean_nusselt_t_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. Jumps (the output is unavailable, with the reason): `gz` near 200.0; `gz` near 33.33333333.

**Method:** Uses the three Shah entry formulas, selected by the inverse of the Graetz number.

**Sources:** Lienhard and Lienhard (2024), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_laminar.md#shah_entry_mean_nusselt_t).

### shah_london_rectangular_nusselt_t

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

**More detail:** The ratio of the short side to the long side determines the fully developed heat transfer for a wall held at one temperature. The [Shah-London rectangular t method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_laminar.rs#L269) uses the Shah-London polynomial for this wall condition. The allowed aspect ratio includes zero as a limiting geometry, but the flow must already be fully developed.

**How it fits:** Use [rectangular_hydraulic_diameter](#rectangular_hydraulic_diameter) for the length scale, or [shah_london_rectangular_nusselt_h1](#shah_london_rectangular_nusselt_h1) for the other wall condition.

**Inputs:**

- `aspect`: shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `shah_london_rectangular_nusselt_t_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** Uses the Shah-London polynomial for this wall condition.

**Sources:** Lienhard and Lienhard (2024), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_laminar.md#shah_london_rectangular_nusselt_t).

### shah_london_rectangular_nusselt_h1

**In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

**More detail:** The duct shape sets the heat transfer when heat input along the duct is constant and each wall cross section has one temperature. The [Shah-London rectangular h1 method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_laminar.rs#L312) uses the Shah-London polynomial for this wall condition. The allowed aspect ratio includes zero as a limiting geometry, but the flow must already be fully developed.

**How it fits:** Compare [shah_london_rectangular_nusselt_t](#shah_london_rectangular_nusselt_t) when the wall temperature stays fixed along the duct.

**Inputs:**

- `aspect`: shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates.

**Result:** An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

**It fails when:** The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `shah_london_rectangular_nusselt_h1_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** Uses the Shah-London polynomial for this wall condition.

**Sources:** Lienhard and Lienhard (2024), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_laminar.md#shah_london_rectangular_nusselt_h1).

### rectangular_hydraulic_diameter

**In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

**More detail:** The flow area and wetted perimeter define an equivalent length for a noncircular passage, using the same length unit as its sides. The [rectangular hydraulic diameter method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_laminar.rs#L357) divides twice the width times the height by their sum.

**How it fits:** Use this length to interpret the Nusselt number from [shah_london_rectangular_nusselt_t](#shah_london_rectangular_nusselt_t).

**Inputs:**

- `width`: duct width; finite and greater than zero.
- `height`: duct height; finite and greater than zero.
- Use the same length unit for both inputs, such as metres.

**Result:** The hydraulic diameter in the same unit as the inputs, without an Estimate wrapper.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `rectangular_hydraulic_diameter_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** Divides twice the width times the height by their sum.

**Sources:** no source read. Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_laminar.md#rectangular_hydraulic_diameter).

## Heat transfer in liquid metals

These functions are in `internal_classic`. Use them for turbulent flow in a smooth circular tube.

### seban_shimazaki_nusselt

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

**More detail:** The Péclet number combines flow strength and heat spreading, which is useful when liquid metals have very small Prandtl numbers. The [Seban-Shimazaki method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_classic.rs#L194) uses the Seban-Shimazaki formula, 5 plus 0.025 times Pe to the power 0.8. The validity limits below set range warnings separately from the checks for invalid inputs.

**How it fits:** Compare [skupinski_nusselt](#skupinski_nusselt) for a tube with fixed heat input per unit area.

**Inputs:**

- `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `seban_shimazaki_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pe` from 100.0 to 1e4. No corner and no jump.

**Method:** Uses the Seban-Shimazaki formula, 5 plus 0.025 times Pe to the power 0.8.

**Sources:** Seban and Shimazaki (1951), eq. (7.54), p. 377 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read); Lienhard and Lienhard (2024), eq. (7.54), p. 377 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_classic.md#seban_shimazaki_nusselt).

### skupinski_nusselt

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**More detail:** The Péclet power adds a flow contribution to a constant term for a liquid metal under uniform wall heat input. The [Skupinski method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_classic.rs#L227) uses the Skupinski formula, 4.82 plus 0.0185 times Pe to the power 0.827. The validity limits below set range warnings separately from the checks for invalid inputs.

**How it fits:** Compare [lyon_nusselt](#lyon_nusselt) for the same wall condition within their respective ranges.

**Inputs:**

- `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `skupinski_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pe` from 100.0 to 1e4. No corner and no jump.

**Method:** Uses the Skupinski formula, 4.82 plus 0.0185 times Pe to the power 0.827.

**Sources:** Skupinski et al. (1965), eq. (7.55), p. 378 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read); Lienhard and Lienhard (2024), eq. (7.55), p. 378 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_classic.md#skupinski_nusselt).

### lyon_nusselt

**In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

**More detail:** A constant term and a Péclet power describe heat transfer for a fluid that conducts heat quickly compared with the spread of motion. The [Lyon method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/internal_classic.rs#L260) uses the Lyon formula, 7 plus 0.025 times Pe to the power 0.8. The validity limits below set range warnings separately from the checks for invalid inputs.

**How it fits:** Compare [seban_shimazaki_nusselt](#seban_shimazaki_nusselt) when the wall has a fixed temperature.

**Inputs:**

- `pe`: Péclet number on the inner diameter; finite and at least zero. Validity range: 100 to 10 000.

**Result:** An Estimate with the Nusselt number (no unit).

**It fails when:** `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `lyon_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pe` from 100.0 to 1e4. No corner and no jump.

**Method:** Uses the Lyon formula, 7 plus 0.025 times Pe to the power 0.8.

**Sources:** Lienhard and Lienhard (2024), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/internal_classic.md#lyon_nusselt).

## More flat plate functions

These functions are in `flat_plate`. Heat flux means heat per unit area per unit time.

### flat_plate_laminar_heat_flux_local_nusselt

**In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

**More detail:** Holding heat input per area fixed changes the coefficient from the fixed-temperature plate form, even at the same Reynolds and Prandtl numbers. The [flat plate laminar heat flux local method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/flat_plate.rs#L326) multiplies 0.453 by the square root of Re and the cube root of Pr. The validity limits below set range warnings separately from the checks for invalid inputs.

**How it fits:** Compare [flat_plate_laminar_local_nusselt](#flat_plate_laminar_local_nusselt) for a wall at fixed temperature.

**Inputs:**

- `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, less than 500 000; for `pr`, at least 0.6.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `flat_plate_laminar_heat_flux_local_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pr` of 0.6 or more. No corner and no jump.

**Method:** Multiplies 0.453 by the square root of Re and the cube root of Pr.

**Sources:** Lienhard and Lienhard (2024), eq. (6.71) (read directly). Status: not complete: the book has 0.4587 (eq. 6.71); the crate has 0.453. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#flat_plate_laminar_heat_flux_local_nusselt).

### flat_plate_turbulent_heat_flux_local_nusselt

**In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

**More detail:** This local turbulent estimate uses the fixed-heat-input coefficient rather than the fixed-temperature coefficient. The [flat plate turbulent heat flux local method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/flat_plate.rs#L370) multiplies 0.0308 by Re to the power 0.8 and the cube root of Pr. The validity limits below set range warnings separately from the checks for invalid inputs.

**How it fits:** Use [flat_plate_laminar_heat_flux_local_nusselt](#flat_plate_laminar_heat_flux_local_nusselt) before transition to turbulent flow.

**Inputs:**

- `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, 500 000 to 10^8; for `pr`, 0.6 to 60.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `flat_plate_turbulent_heat_flux_local_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 5e5 to 1e8; `pr` from 0.6 to 60.0. No corner and no jump.

**Method:** Multiplies 0.0308 by Re to the power 0.8 and the cube root of Pr.

**Sources:** Lienhard and Lienhard (2024), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#flat_plate_turbulent_heat_flux_local_nusselt).

### churchill_ozoe_heat_flux_local_nusselt

**In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

**More detail:** A Prandtl-dependent denominator joins low and high Prandtl behavior for an evenly heated plate. The [Churchill-Ozoe heat flux local method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/flat_plate.rs#L413) uses the Churchill-Ozoe formula for a fixed heat flux. The validity limits below set range warnings separately from the checks for invalid inputs.

**How it fits:** Compare [flat_plate_laminar_heat_flux_local_nusselt](#flat_plate_laminar_heat_flux_local_nusselt) within its narrower Prandtl range.

**Inputs:**

- `re`: Reynolds number on the distance from the front edge to the spot; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.
- Validity limits: For `re`, at most 500 000; the product `re * pr` must be at least 100.

**Result:** An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `churchill_ozoe_heat_flux_local_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pe` of 100.0 or more. No corner and no jump.

**Method:** Uses the Churchill-Ozoe formula for a fixed heat flux.

**Sources:** Churchill and Ozoe (1973), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#churchill_ozoe_heat_flux_local_nusselt).

### unheated_start_laminar_factor

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**More detail:** Heating starts with a thinner temperature layer than it would have had from the front edge, so this factor raises the local estimate. The [unheated start laminar factor method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/flat_plate.rs#L452) uses the laminar unheated-start power correction.

**How it fits:** Multiply it by [flat_plate_laminar_local_nusselt](#flat_plate_laminar_local_nusselt) for the corresponding laminar wall condition.

**Inputs:**

- `xi_over_x`: unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `unheated_start_laminar_factor_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** Uses the laminar unheated-start power correction.

**Sources:** Lienhard and Lienhard (2024), eq. (6.64), p. 308 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#unheated_start_laminar_factor).

### unheated_start_turbulent_factor

**In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

**More detail:** The unheated length changes the thermal development downstream, and the correction grows as the chosen point approaches the start of heating. The [unheated start turbulent factor method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/flat_plate.rs#L481) uses the turbulent unheated-start power correction.

**How it fits:** Use this multiplier with [flat_plate_turbulent_local_nusselt](#flat_plate_turbulent_local_nusselt) for turbulent flow.

**Inputs:**

- `xi_over_x`: unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit.

**Result:** A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

**It fails when:** `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `unheated_start_turbulent_factor_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** Uses the turbulent unheated-start power correction.

**Sources:** Lienhard and Lienhard (2024), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/flat_plate.md#unheated_start_turbulent_factor).

## More cylinder functions

The forced flow functions are in `cylinder_sphere`. The natural flow functions are in `natural_external`.

### fand_cylinder_nusselt

**In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

**More detail:** Two Reynolds powers describe the flow contribution around a cylinder, with a Prandtl power for the fluid. The [Fand cylinder method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/cylinder_sphere.rs#L241) uses the Fand cylinder formula. The validity limits below set range warnings separately from the checks for invalid inputs.

**How it fits:** Compare [churchill_bernstein_cylinder_nusselt](#churchill_bernstein_cylinder_nusselt) within the ranges of both methods.

**Inputs:**

- `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 0.1 to 100 000.
- `pr`: Prandtl number; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `fand_cylinder_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 0.1 to 1e5. No corner and no jump.

**Method:** Uses the Fand cylinder formula.

**Sources:** Fand (1965), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/cylinder_sphere.md#fand_cylinder_nusselt).

### perkins_leppert_cylinder_nusselt

**In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

**More detail:** A sum of Reynolds powers describes the flow, and a viscosity ratio corrects for the difference between the main stream and the wall. The [Perkins-Leppert cylinder method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/cylinder_sphere.rs#L268) uses the Perkins-Leppert formula with the free-stream to wall viscosity ratio. The validity limits below set range warnings separately from the checks for invalid inputs.

**How it fits:** Compare [zukauskas_cylinder_nusselt](#zukauskas_cylinder_nusselt), which uses wall Prandtl number instead of a viscosity ratio.

**Inputs:**

- `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 120 000.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 1 to 7.
- `viscosity_ratio`: viscosity in the main flow divided by viscosity at the wall; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `perkins_leppert_cylinder_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 2e3 to 1.2e5; `pr` from 1.0 to 7.0. No corner and no jump.

**Method:** Uses the Perkins-Leppert formula with the free-stream to wall viscosity ratio.

**Sources:** Perkins and Leppert (1964), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/cylinder_sphere.md#perkins_leppert_cylinder_nusselt).

### sanitjai_goldstein_cylinder_nusselt

**In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

**More detail:** The formula combines flow contributions while evaluating its exponential term in a form that avoids unnecessarily large intermediate values. The [Sanitjai-Goldstein cylinder method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/cylinder_sphere.rs#L302) uses the Sanitjai-Goldstein formula with a stable exponential term. The validity limits below set range warnings separately from the checks for invalid inputs.

**How it fits:** Compare [fand_cylinder_nusselt](#fand_cylinder_nusselt) for another cross-flow cylinder estimate.

**Inputs:**

- `re`: Reynolds number on the cylinder diameter; finite and greater than zero. Validity range: 2 000 to 90 000.
- `pr`: Prandtl number; finite and greater than zero. Validity range: 0.7 to 176.

**Result:** An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `sanitjai_goldstein_cylinder_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `re` from 2e3 to 9e4; `pr` from 0.7 to 176.0. No corner and no jump.

**Method:** Uses the Sanitjai-Goldstein formula with a stable exponential term.

**Sources:** Sanitjai and Goldstein (2004), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/cylinder_sphere.md#sanitjai_goldstein_cylinder_nusselt).

### popiel_churchill_vertical_cylinder_nusselt

**In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

**More detail:** Curvature raises the vertical-plate estimate through a factor that depends on the height-to-diameter ratio and the fluid properties. The [Popiel-Churchill vertical cylinder method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/natural_external.rs#L328) multiplies the Churchill-Chu vertical plate value by the Popiel-Churchill curvature correction. The validity limits below set range warnings separately from the checks for invalid inputs.

**How it fits:** The base calculation is [churchill_chu_vertical_plate_nusselt](#churchill_chu_vertical_plate_nusselt).

**Inputs:**

- `ra`: Rayleigh number on the cylinder height; finite and greater than zero. Validity limit: at most 10^12.
- `pr`: Prandtl number at the film temperature; finite and greater than zero. Validity range: 0.01 to 100.
- `l_over_d`: cylinder height divided by diameter; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It uses cylinder height as its length.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `popiel_churchill_vertical_cylinder_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `pr` from 0.01 to 100.0. No corner and no jump.

**Method:** Multiplies the Churchill-Chu vertical plate value by the Popiel-Churchill curvature correction.

**Sources:** Popiel et al. (2007), missing (not read). Status: not complete: no source with a locator was read (Popiel et al. 2007 was not read). [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#popiel_churchill_vertical_cylinder_nusselt).

### kuehn_goldstein_horizontal_cylinder_nusselt

**In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

**More detail:** A scaled sum joins two flow contributions before a logarithm gives the result, avoiding overflow from large intermediate powers. The [Kuehn-Goldstein horizontal cylinder method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/natural_external.rs#L378) uses the Kuehn-Goldstein formula with a scaled power sum to avoid overflow. The implementation applies no empirical range flag, which does not establish accuracy for every physical condition.

**How it fits:** Compare [churchill_chu_horizontal_cylinder_nusselt](#churchill_chu_horizontal_cylinder_nusselt) for the same orientation.

**Inputs:**

- `ra`: Rayleigh number on the cylinder diameter; finite and greater than zero.
- `pr`: Prandtl number at the film temperature; finite and greater than zero.

**Result:** An Estimate with the Nusselt number (no unit). It uses diameter as its length and has no range flag.

**It fails when:** An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `kuehn_goldstein_horizontal_cylinder_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** Uses the Kuehn-Goldstein formula with a scaled power sum to avoid overflow.

**Sources:** Kuehn and Goldstein (1976), missing (not read). Status: not complete: no source with a locator was read (Kuehn and Goldstein 1976 was not read). [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#kuehn_goldstein_horizontal_cylinder_nusselt).

## Combined natural and forced flow

These functions are in `natural_external`.

### mixed_convection_nusselt

**In plain words:** Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.

**More detail:** Flow in the same direction adds the two powered heat-transfer estimates, while opposing flow subtracts them before taking the root. The [mixed convection method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/natural_external.rs#L231) combines the Nusselt numbers with a power sum for assisting flow or a power difference for opposing flow. The validity limits below set range warnings separately from the checks for invalid inputs.

**How it fits:** Use [richardson_number](#richardson_number) first to judge whether both causes of flow matter.

**Inputs:**

- `nu_forced`: Nusselt number from forced flow; finite and at least zero.
- `nu_natural`: Nusselt number from natural flow; finite and at least zero. Use the same surface and length scale for both numbers.
- `exponent`: combination power; finite and greater than zero. Validity range: 3 to 4.
- `assisting`: true if natural flow helps forced flow, false if it opposes it; no unit.

**Result:** An Estimate with the Nusselt number (no unit). If `nu_forced` is zero, it returns the natural value for either direction.

**It fails when:** A number is not finite, either Nusselt number is negative, or the exponent is not greater than zero. With positive forced flow and opposing flow, it fails when the natural term is at least the forced term. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `mixed_convection_nusselt_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range: `exponent` from 3.0 to 4.0; `exponent` from 3.0 to 4.0. Corners (the result comes with a warning and the larger spread): `nu_forced` near 1.0e-30.

**Method:** Combines the Nusselt numbers with a power sum for assisting flow or a power difference for opposing flow.

**Sources:** Lienhard and Lienhard (2024), missing (not read). Status: not complete: no source with a locator was read. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#mixed_convection_nusselt).

### richardson_number

**In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

**More detail:** Dividing buoyancy strength by the square of forced-flow strength shows whether the two effects are comparable. The [Richardson number method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/natural_external.rs#L289) divides the Grashof number by the square of the Reynolds number. The result range from 0.1 to 10 marks comparable flow strengths, rather than input-domain limits.

**How it fits:** Use it to decide whether to call [mixed_convection_nusselt](#mixed_convection_nusselt).

**Inputs:**

- `gr`: Grashof number; finite and at least zero.
- `re`: Reynolds number; finite and greater than zero. Use the same length scale and fluid properties for both.

**Result:** An Estimate with the Richardson number (no unit). The validity range for the result is 0.1 to 10.

**It fails when:** An input is not finite, `gr` is negative, or `re` is not greater than zero. A zero `gr` gives NoValue. It also fails if the result is not finite and greater than zero.

**Uncertain form:** `richardson_number_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** Divides the Grashof number by the square of the Reynolds number.

**Sources:** Lienhard and Lienhard (2024), eq. (8.45), p. 440 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/natural_external.md#richardson_number).

## Batch functions

These functions are in the Rust library only.

### batch_kernel

**In plain words:** Tells you which kernel runs the batch lanes. Today the answer is scalar.

**More detail:** The returned name describes the arithmetic routine, not a heat-transfer value or a measurement of execution speed. The [batch kernel method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/batch.rs#L38) returns a fixed name.

**How it fits:** Use [flat_plate_laminar_local_nusselt_batch](#flat_plate_laminar_local_nusselt_batch) to run many independent input sets.

**Inputs:** None.

**Result:** The text `scalar`.

**It fails when:** It does not fail.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Returns a fixed name.

**Sources:** no source read. Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/batch.md#batch_kernel).

### flat_plate_laminar_local_nusselt_batch

**In plain words:** Runs the laminar flat plate local Nusselt number for many inputs in one call. Each result is the same as the single call.

**More detail:** Each matching pair of inputs forms one lane, and each lane keeps its own value or error. The [flat plate laminar local batch method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/batch.rs#L95) calls the single function for each lane, in chunks of 64 lanes.

**How it fits:** Its single-input counterpart is [flat_plate_laminar_local_nusselt](#flat_plate_laminar_local_nusselt).

**Inputs:**

- One slice for each input of the single function, all of the same length.
- `out`: a slice of results, of the same length.

**Result:** One result in `out` for each lane. The same bits or the same error as `flat_plate_laminar_local_nusselt`.

**It fails when:** A slice has a different length. The call then returns a length error and writes nothing.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Calls the single function for each lane, in chunks of 64 lanes.

### richardson_number_batch

**In plain words:** Runs the Richardson number for many inputs in one call. Each result is the same as the single call.

**More detail:** Each pair of Grashof and Reynolds inputs is evaluated independently, preserving the single-call range warning or error. The [Richardson number batch method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/batch.rs#L130) calls the single function for each lane, in chunks of 64 lanes.

**How it fits:** Use [richardson_number](#richardson_number) for one pair of inputs.

**Inputs:**

- One slice for each input of the single function, all of the same length.
- `out`: a slice of results, of the same length.

**Result:** One result in `out` for each lane. The same bits or the same error as `richardson_number`.

**It fails when:** A slice has a different length. The call then returns a length error and writes nothing.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Calls the single function for each lane, in chunks of 64 lanes.

### petukhov_nusselt_batch

**In plain words:** Runs the Petukhov Nusselt number for many inputs in one call. Each result is the same as the single call.

**More detail:** Each lane combines its Reynolds number, Prandtl number and friction factor without sharing a result with other lanes. The [petukhov batch method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/batch.rs#L164) calls the single function for each lane, in chunks of 64 lanes.

**How it fits:** Use [petukhov_nusselt](#petukhov_nusselt) for a single estimate.

**Inputs:**

- One slice for each input of the single function, all of the same length.
- `out`: a slice of results, of the same length.

**Result:** One result in `out` for each lane. The same bits or the same error as `petukhov_nusselt`.

**It fails when:** A slice has a different length. The call then returns a length error and writes nothing.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Calls the single function for each lane, in chunks of 64 lanes.

## Check an Estimate

These methods belong to `Estimate`.

### in_range

**In plain words:** Tells you whether the formula was used within its stated input range. Use it before you rely on an estimate.

**More detail:** This is a test of the stored warning, so it does not recompute the formula or establish how accurate the physical model is. The [in range method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/estimate.rs#L50) checks whether `out_of_range` is absent.

**How it fits:** Use [checked](#checked) when an out-of-range result must become an error.

**Inputs:**

- `self`: a reference to an Estimate; no unit or numeric restriction.

**Result:** True if there is no range flag; false otherwise.

**It fails when:** It does not return an error.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Checks whether `out_of_range` is absent.

### checked

**In plain words:** Gives you the value only when the estimate has no range warning. Use it when your program must stop on a value outside the stated range.

**More detail:** The range warning becomes an error carrying the input name, while an unflagged estimate yields its stored number. The [checked method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/estimate.rs#L84) reads the range flag and returns either the stored value or an error.

**How it fits:** Use [in_range](#in_range) when you want to inspect the warning without consuming the estimate.

**Inputs:**

- `self`: an Estimate, passed by value; the value keeps its original unit.

**Result:** The stored value when no range flag is set.

**It fails when:** A range flag is set; the error is OutOfRange with the input name.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Reads the range flag and returns either the stored value or an error.

## Number operations

These methods belong to the `Float` trait, the shared number interface for `f32` and `f64`.
They return numbers or true/false values directly, without an Estimate or Error.
NaN means that a number is undefined. Infinity means that its magnitude has no finite bound.
The number e is the base of natural logarithms, about 2.71828.

### from_f64

**In plain words:** Converts a number to the number type your calculation uses. Use it to give the same constant to code that supports either number type.

**More detail:** Choosing the narrower type can lose digits because fewer distinct numbers can be represented. The [from f64 method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/float.rs#L51) uses a numeric conversion to f32 or keeps the f64 value.

**How it fits:** Use [to_f64](#to_f64) to widen a stored value again, although widening cannot recover lost digits.

**Inputs:**

- `v`: any f64 number, including infinity and NaN; its unit is kept.

**Result:** The nearest value in the selected type; a value too large for f32 becomes infinity.

**It fails when:** It returns no error; NaN remains NaN.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Uses a numeric conversion to f32 or keeps the f64 value.

### to_f64

**In plain words:** Converts a number to the wider number type. Use it to read either supported number type as f64.

**More detail:** Every stored f32 value has an exact f64 representation, so widening does not introduce a new rounding error. The [to f64 method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/float.rs#L53) widens f32 exactly or keeps f64.

**How it fits:** Compare [from_f64](#from_f64), whose conversion to f32 can lose precision.

**Inputs:**

- `self`: any f32 or f64 number; its unit is kept.

**Result:** The same value as f64, with no rounding loss.

**It fails when:** It returns no error; infinity and NaN are kept.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Widens f32 exactly or keeps f64.

### abs

**In plain words:** Gives the size of a number without its sign. Use it to compare how far a difference is from zero.

**More detail:** Removing a sign gives distance from zero, which is useful for comparing a numerical error with a tolerance. The [absolute-value method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/float.rs#L56) uses the libm absolute value function.

**How it fits:** Use [is_finite](#is_finite) to check that the magnitude is a usable finite number.

**Inputs:**

- `self`: any number; its unit is kept.

**Result:** The absolute value.

**It fails when:** It returns no error; NaN gives NaN.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Uses the libm absolute value function.

### sqrt

**In plain words:** Finds the number which gives your input when multiplied by itself. Use it when a calculation needs a square root.

**More detail:** The result reverses squaring on nonnegative real inputs, while a negative real input has no real square root. The [square-root method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/float.rs#L59) uses the libm square root function.

**How it fits:** Use [cbrt](#cbrt) when the formula needs a real root that also accepts negative values.

**Inputs:**

- `self`: a number at least zero; use no unit or account for the square root of its unit.

**Result:** The square root.

**It fails when:** It returns no error; negative numbers give NaN.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Uses the libm square root function.

### cbrt

**In plain words:** Finds the number which gives your input when multiplied by itself three times. Use it when a calculation needs a cube root.

**More detail:** The cube root keeps the sign of the input, unlike a square root, which has no real value for a negative input. The [cube-root method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/float.rs#L62) uses the libm cube root function.

**How it fits:** Compare [sqrt](#sqrt) for second roots and [powf](#powf) for general powers.

**Inputs:**

- `self`: any number; use no unit or account for the cube root of its unit.

**Result:** The real cube root; negative inputs give negative roots.

**It fails when:** It returns no error; NaN gives NaN.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Uses the libm cube root function.

### powf

**In plain words:** Raises a number to a chosen power. Use it when a formula calls for a power that is not a whole number.

**More detail:** A fractional power can describe a root or an empirical scaling law, but a negative base may have no real result. The [powf method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/float.rs#L65) uses the libm power function.

**How it fits:** Use [sqrt](#sqrt) or [cbrt](#cbrt) when the required root has a dedicated operation.

**Inputs:**

- `self`: the base, with no unit.
- `p`: the power, with no unit; a negative base requires a whole-number power for a real result.

**Result:** The base raised to the power.

**It fails when:** It returns no error; undefined real powers give NaN and results too large can become infinity.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Uses the libm power function.

### exp

**In plain words:** Finds how much a quantity grows under a natural exponential rule. Use it for formulas that describe growth or decay.

**More detail:** The exponential turns addition in its input into multiplication in its output and can overflow for large positive inputs. The [exp method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/float.rs#L68) uses the libm exponential function.

**How it fits:** Use [exp_m1](#exp_m1) when you need only the small change from one.

**Inputs:**

- `self`: any number with no unit.

**Result:** e raised to the input.

**It fails when:** It returns no error; large positive inputs can give infinity and large negative inputs can round to zero.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Uses the libm exponential function.

### exp_m1

**In plain words:** Finds the change from one in an exponential value. Use it when the input is close to zero and small changes matter.

**More detail:** Subtracting one after an ordinary exponential can erase a small result, so this operation computes that difference directly. The [exp m1 method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/float.rs#L71) uses libm expm1 to retain accuracy near zero.

**How it fits:** Compare [exp](#exp) for the full exponential value.

**Inputs:**

- `self`: any number with no unit.

**Result:** e raised to the input, minus one.

**It fails when:** It returns no error; large positive inputs can give infinity and NaN gives NaN.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Uses libm expm1 to retain accuracy near zero.

### ln

**In plain words:** Finds the natural logarithm of a number. This is the power of e that would give that number.

**More detail:** The natural logarithm reverses the exponential for positive inputs and turns multiplication into addition. The [ln method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/float.rs#L74) uses the libm natural logarithm function.

**How it fits:** Use [ln_1p](#ln_1p) when the argument would be formed by adding a small value to one.

**Inputs:**

- `self`: a positive number with no unit.

**Result:** The natural logarithm.

**It fails when:** It returns no error; zero gives negative infinity, and negative inputs give NaN.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Uses the libm natural logarithm function.

### ln_1p

**In plain words:** Finds the natural logarithm after adding one to a number. Use it when the input is close to zero and adding one would lose detail.

**More detail:** Adding a very small value to one can round away that value before an ordinary logarithm sees it. The [ln 1p method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/float.rs#L77) uses libm log1p to retain accuracy near zero.

**How it fits:** Compare [ln](#ln) for an argument that is already available directly.

**Inputs:**

- `self`: a number greater than minus one, with no unit.

**Result:** The natural logarithm of one plus the input.

**It fails when:** It returns no error; minus one gives negative infinity, and smaller values give NaN.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Uses libm log1p to retain accuracy near zero.

### is_nan

**In plain words:** Tells you whether a number is the undefined-number marker. Use it to detect an undefined calculation.

**More detail:** An undefined-number marker propagates through many calculations, and this test detects the marker without treating infinity as undefined. The [is nan method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/float.rs#L79) uses the number type test for NaN.

**How it fits:** Use [is_finite](#is_finite) to reject both infinity and NaN.

**Inputs:**

- `self`: any number; no unit restriction.

**Result:** True for NaN; false for all other values.

**It fails when:** It does not return an error.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Uses the number type test for NaN.

### is_finite

**In plain words:** Tells you whether a number has a finite value. Use it to reject infinity and undefined results.

**More detail:** A finite-value check rejects both infinity and undefined-number markers before a physical formula uses them. The [is finite method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/float.rs#L81) uses the number type test for a finite value.

**How it fits:** Use [is_nan](#is_nan) when you need to distinguish an undefined value from infinity.

**Inputs:**

- `self`: any number; no unit restriction.

**Result:** True for a finite number; false for infinity and NaN.

**It fails when:** It does not return an error.

**Uncertain form:** None. This function takes plain numbers only.

**Method:** Uses the number type test for a finite value.
## Fin efficiencies

![Two straight fins lose heat from their sides; the insulated-tip model has no end heat loss, while the convective-tip model also loses heat from the end.](../images/fin-tip-models.svg)

The arrows compare tip assumptions; illustration, not to scale. Both models let heat leave the sides. Only the convective-tip model includes heat leaving the end.

### straight_fin_efficiency_adiabatic_tip

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**More detail:** The temperature falls along a fin, so its heat loss is smaller than if the entire fin stayed at the base temperature. The [straight fin efficiency adiabatic tip method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/fin.rs#L87) solves the one-dimensional constant-section fin equation. Zero length gives unit efficiency, and no empirical range flag is applied.

**How it fits:** Pass the efficiency to [overall_surface_efficiency](#overall_surface_efficiency) using the matching fin area.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Uncertain form:** `straight_fin_efficiency_adiabatic_tip_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** The one-dimensional constant-section fin equation.

```rust
let value = ricemath_ht_conv::straight_fin_efficiency_adiabatic_tip(1.0_f64).unwrap();
assert!(value.in_range());
```

**Sources:** Lienhard and Lienhard (2024), eq. (4.53), p. 174 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/fin.md#straight_fin_efficiency_adiabatic_tip).

### straight_fin_efficiency_convective_tip

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**More detail:** The model includes heat leaving the tip as well as the sides, with each area weighted by its own heat transfer coefficient. The [straight fin efficiency convective tip method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/fin.rs#L119) solves the one-dimensional constant-section fin equation. Zero length gives unit efficiency, and no empirical range flag is applied.

**How it fits:** Compare [straight_fin_efficiency_adiabatic_tip](#straight_fin_efficiency_adiabatic_tip) when tip heat loss is neglected.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Uncertain form:** `straight_fin_efficiency_convective_tip_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. Corners (the result comes with a warning and the larger spread): `tip_parameter` near 1.2; `ml` near 1.0e-30.

**Method:** The one-dimensional constant-section fin equation.

```rust
let value = ricemath_ht_conv::straight_fin_efficiency_convective_tip(1.0_f64, 0.1).unwrap();
assert!(value.in_range());
```

**Sources:** Lienhard and Lienhard (2024), eq. (4.49), p. 171 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/fin.md#straight_fin_efficiency_convective_tip).

### pin_fin_efficiency_adiabatic_tip

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**More detail:** The pin uses the same axial fin equation as a straight fin, but its circular section changes how you form the length parameter. The [pin fin efficiency adiabatic tip method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/fin.rs#L151) solves the one-dimensional constant-section fin equation. Zero length gives unit efficiency, and no empirical range flag is applied.

**How it fits:** Compare [pin_fin_efficiency_convective_tip](#pin_fin_efficiency_convective_tip) if the circular tip also loses heat.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Uncertain form:** `pin_fin_efficiency_adiabatic_tip_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** The one-dimensional constant-section fin equation.

```rust
let value = ricemath_ht_conv::pin_fin_efficiency_adiabatic_tip(1.0_f64).unwrap();
assert!(value.in_range());
```

**Sources:** Lienhard and Lienhard (2024), eq. (4.53), p. 174 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/fin.md#pin_fin_efficiency_adiabatic_tip).

### pin_fin_efficiency_convective_tip

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**More detail:** The tip parameter describes heat loss from the circular end, and the denominator includes both side and tip heat rates. The [pin fin efficiency convective tip method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/fin.rs#L181) solves the one-dimensional constant-section fin equation. Zero length gives unit efficiency, and no empirical range flag is applied.

**How it fits:** Use [overall_surface_efficiency](#overall_surface_efficiency) to combine identical pins with the exposed base when all film coefficients match.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Uncertain form:** `pin_fin_efficiency_convective_tip_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** The one-dimensional constant-section fin equation.

```rust
let value = ricemath_ht_conv::pin_fin_efficiency_convective_tip(1.0_f64, 0.1).unwrap();
assert!(value.in_range());
```

**Sources:** Lienhard and Lienhard (2024), eq. (4.49), p. 171 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/fin.md#pin_fin_efficiency_convective_tip).

### corrected_fin_length

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**More detail:** Adding an equivalent length replaces tip heat loss by extra side area, which approximates a tip with the same heat transfer coefficient as the sides. The [corrected fin length method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/fin.rs#L215) adds tip area divided by perimeter to the physical length. For a thin plate the correction is thickness/2; for a pin it is diameter/4.

**How it fits:** Use the corrected length in [straight_fin_efficiency_adiabatic_tip](#straight_fin_efficiency_adiabatic_tip), rather than adding it to an exact tip model.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m).

**Result:** Corrected length in the input length unit, including zero.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Uncertain form:** `corrected_fin_length_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** Add tip area divided by perimeter to the physical length. For a thin plate the correction is thickness/2; for a pin it is diameter/4.

```rust
let value = ricemath_ht_conv::corrected_fin_length(0.02_f64, 0.001).unwrap();
assert!(value.in_range());
```

**Sources:** no source read. Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/fin.md#corrected_fin_length).

### overall_surface_efficiency

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**More detail:** The exposed base contributes at full efficiency and the fins contribute at their own efficiency, with weights set by their areas. The [overall surface efficiency method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/fin.rs#L264) add the heat rates of the exposed base and all fins: 1 - (fin_area/total_area)(1 - fin_efficiency).

**How it fits:** Supply a compatible result from [straight_fin_efficiency_convective_tip](#straight_fin_efficiency_convective_tip) or another fin function.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient.

**Result:** Dimensionless surface efficiency in [0,1].

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Uncertain form:** `overall_surface_efficiency_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** Add the heat rates of the exposed base and all fins: 1 - (fin_area/total_area)(1 - fin_efficiency).

```rust
let value = ricemath_ht_conv::overall_surface_efficiency(0.8_f64, 0.75, 1.0).unwrap();
assert!(value.in_range());
```

**Sources:** no source read. Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/fin.md#overall_surface_efficiency).

### annular_fin_efficiency_adiabatic_tip

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**More detail:** Heat spreads radially through a ring, so its available conducting area changes with radius instead of staying constant. The [annular fin efficiency adiabatic tip method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/fin.rs#L313) solves the radial fin equation with modified Bessel functions. Equal radii give unit efficiency; the model excludes heat from the outer rim.

**How it fits:** Compare [annular_fin_efficiency_convective_tip](#annular_fin_efficiency_convective_tip) if heat also leaves the outer rim.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Uncertain form:** `annular_fin_efficiency_adiabatic_tip_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** The radial fin equation with modified Bessel functions.

```rust
let value = ricemath_ht_conv::annular_fin_efficiency_adiabatic_tip(1.0_f64, 2.0).unwrap();
assert!(value.in_range());
```

**Sources:** no source read. Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/fin.md#annular_fin_efficiency_adiabatic_tip).

### annular_fin_efficiency_convective_tip

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**More detail:** The model combines heat leaving both flat faces and the outer rim, weighted by their heat transfer coefficients. The [annular fin efficiency convective tip method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/fin.rs#L347) solves the radial fin equation with modified Bessel functions. The calculation uses f64 internally for either number type, and equal radii give unit efficiency.

**How it fits:** Use [annular_fin_efficiency_adiabatic_tip](#annular_fin_efficiency_adiabatic_tip) when the outer rim is insulated.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Uncertain form:** `annular_fin_efficiency_convective_tip_u` takes one measured number for each input, in the order of the plain function. Warning `near_limit` when the value plus or minus two standard deviations of an input leaves its good range. No corner and no jump.

**Method:** The radial fin equation with modified Bessel functions.

```rust
let value = ricemath_ht_conv::annular_fin_efficiency_convective_tip(1.0_f64, 2.0, 0.1).unwrap();
assert!(value.in_range());
```

**Sources:** no source read. Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/fin.md#annular_fin_efficiency_convective_tip).

## Boiling and film condensation

These functions are in the module `phase_change`. They are not re-exported at the crate root. Languages that have them now: C, Python, C#, Java, Perl, MATLAB and Octave, R, Fortran, COBOL, Go, JavaScript, Ada and the Excel add-in. The constant `zuber_large_plate_constant` is available in R and as `HTCONV.ZUBER_LARGE_PLATE_CONSTANT()` in the XLL. The JavaScript and Excel add-in wasm dispatcher has no entry point for this constant. The XLL has all ten phase change functions. All units are SI, and the caller gives the fluid properties; no property table is built in.

### rohsenow_heat_flux

**Uncertain form:** [`rohsenow_heat_flux_u`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.rohsenow_heat_flux_u.html) takes measured inputs and returns a value with its standard deviation. Use `Saturation<Measured<T>>` for the fluid properties. Inputs are independent; the nominal value has the plain result bits. The Rust documentation has a complete example.

**Correlated form:** [`rohsenow_heat_flux_propagate`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.rohsenow_heat_flux_propagate.html) takes arrays of values and standard deviations plus an optional correlation matrix, and returns the output uncertainty and full gradient. For formulas with saturation properties, those fields precede scalar arguments, in their declaration order.

**In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

**More detail:** The [rohsenow heat flux method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/phase_change.rs#L122) is written new from the equations of the task. Bubbles form on the hot surface and stir the liquid. The Rohsenow correlation gives the heat flux as the cube of the excess temperature. The constant Csf depends on the pair of liquid and surface, and the error in the heat flux can be 100 percent.

**How it fits:** Use [rohsenow_excess_temperature](#rohsenow_excess_temperature) for the inverse, and compare with [zuber_critical_heat_flux](#zuber_critical_heat_flux) as the upper limit.

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the constant Csf (dimensionless, for water on copper 0.013, on nickel 0.006, on polished stainless steel 0.0132); the exponent n (1.0 for water, 1.7 for other fluids as a rule); and the excess temperature |Tw - Tsat| [K].

**Result:** Heat flux [W/m²]; it is 8 times larger when the excess temperature doubles.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

**Method:** The Rohsenow correlation q = ml hfg sqrt(g (rl - rv)/st) (cpl dT/(Csf hfg Prl^n))^3.

```rust
let water = ricemath_ht_conv::phase_change::Saturation {
    liquid_density: 958.0_f64, vapour_density: 0.6, liquid_viscosity: 2.8e-4,
    liquid_conductivity: 0.68, liquid_heat_capacity: 4216.0, latent_heat: 2.257e6,
    surface_tension: 0.059,
};
let value = ricemath_ht_conv::phase_change::rohsenow_heat_flux(&water, 9.81, 0.013, 1.0, 10.0).unwrap();
assert!(value.in_range());
```

**Sources:** Lienhard and Lienhard (2024), eq. (9.4), p. 482 (read directly). Status: not complete: the book has the exponent 0.33 (eq. 9.4); the crate has 3. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#rohsenow_heat_flux).

### rohsenow_excess_temperature

**Uncertain form:** [`rohsenow_excess_temperature_u`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.rohsenow_excess_temperature_u.html) takes measured inputs and returns a value with its standard deviation. Use `Saturation<Measured<T>>` for the fluid properties. Inputs are independent; the nominal value has the plain result bits. The Rust documentation has a complete example.

**Correlated form:** [`rohsenow_excess_temperature_propagate`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.rohsenow_excess_temperature_propagate.html) takes arrays of values and standard deviations plus an optional correlation matrix, and returns the output uncertainty and full gradient. For formulas with saturation properties, those fields precede scalar arguments, in their declaration order.

**In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

**More detail:** The [rohsenow excess temperature method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/phase_change.rs#L164) is written new from the equations of the task. It is the inverse of the Rohsenow heat flux, written with a cube root. The same error of up to 100 percent in heat flux applies.

**How it fits:** It reverses [rohsenow_heat_flux](#rohsenow_heat_flux).

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; Csf; n; and the heat flux q [W/m²].

**Result:** Excess temperature [K].

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

**Method:** The cube root of the Rohsenow correlation.

```rust
let water = ricemath_ht_conv::phase_change::Saturation {
    liquid_density: 958.0_f64, vapour_density: 0.6, liquid_viscosity: 2.8e-4,
    liquid_conductivity: 0.68, liquid_heat_capacity: 4216.0, latent_heat: 2.257e6,
    surface_tension: 0.059,
};
let value = ricemath_ht_conv::phase_change::rohsenow_excess_temperature(&water, 9.81, 0.013, 1.0, 5.0e5).unwrap();
assert!(value.in_range());
```

**Sources:** Lienhard and Lienhard (2024), eq. (9.4), p. 482 (read directly). Status: not complete: the book has the exponent 0.33 (eq. 9.4); the crate has 1/3. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#rohsenow_excess_temperature).

### zuber_large_plate_constant

**In plain words:** Gives the number pi/24, about 0.1309, of the critical heat flux theory for a large flat plate.

**More detail:** The [zuber large plate constant method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/phase_change.rs#L198) is written new from the equations of the task. The theory of the critical heat flux for a large flat plate has this constant. A caller may use another constant for another shape.

**How it fits:** Give the result to [zuber_critical_heat_flux](#zuber_critical_heat_flux).

**Inputs:** None.

**Result:** The constant, dimensionless.

**It fails when:** It does not fail.

**Method:** The value pi/24.

```rust
let water = ricemath_ht_conv::phase_change::Saturation {
    liquid_density: 958.0_f64, vapour_density: 0.6, liquid_viscosity: 2.8e-4,
    liquid_conductivity: 0.68, liquid_heat_capacity: 4216.0, latent_heat: 2.257e6,
    surface_tension: 0.059,
};
let value = ricemath_ht_conv::phase_change::zuber_large_plate_constant::<f64>();
let value = ricemath_ht_conv::Estimate { value, out_of_range: None };
assert!(value.in_range());
```

**Sources:** Lienhard and Lienhard (2024), p. 495 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#zuber_large_plate_constant).

### zuber_critical_heat_flux

**Uncertain form:** [`zuber_critical_heat_flux_u`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.zuber_critical_heat_flux_u.html) takes measured inputs and returns a value with its standard deviation. Use `Saturation<Measured<T>>` for the fluid properties. Inputs are independent; the nominal value has the plain result bits. The Rust documentation has a complete example.

**Correlated form:** [`zuber_critical_heat_flux_propagate`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.zuber_critical_heat_flux_propagate.html) takes arrays of values and standard deviations plus an optional correlation matrix, and returns the output uncertainty and full gradient. For formulas with saturation properties, those fields precede scalar arguments, in their declaration order.

**In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

**More detail:** The [zuber critical heat flux method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/phase_change.rs#L232) is written new from the equations of the task. Above this flux the surface can overheat quickly. The Zuber form depends on the latent heat, the vapour density and the fourth root of surface tension, gravity and the density difference.

**How it fits:** It limits [rohsenow_heat_flux](#rohsenow_heat_flux); give it the constant from [zuber_large_plate_constant](#zuber_large_plate_constant).

**Inputs:** The `Saturation` value (rl, rv, hfg and st are used), gravity g [m/s²] and the constant C (dimensionless, above 0).

**Result:** Critical heat flux [W/m²].

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

**Method:** q = C hfg sqrt(rv) (st g (rl - rv))^(1/4), with C = pi/24 for a large flat plate.

```rust
let water = ricemath_ht_conv::phase_change::Saturation {
    liquid_density: 958.0_f64, vapour_density: 0.6, liquid_viscosity: 2.8e-4,
    liquid_conductivity: 0.68, liquid_heat_capacity: 4216.0, latent_heat: 2.257e6,
    surface_tension: 0.059,
};
let value = ricemath_ht_conv::phase_change::zuber_critical_heat_flux(&water, 9.81, 0.1309).unwrap();
assert!(value.in_range());
```

**Sources:** Lienhard and Lienhard (2024), eq. (9.12), p. 495 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#zuber_critical_heat_flux).

### inclined_plate_gravity

**Uncertain form:** [`inclined_plate_gravity_u`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.inclined_plate_gravity_u.html) takes measured inputs and returns a value with its standard deviation. Inputs are independent; the nominal value has the plain result bits. The Rust documentation has a complete example.

**Correlated form:** [`inclined_plate_gravity_propagate`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.inclined_plate_gravity_propagate.html) takes arrays of values and standard deviations plus an optional correlation matrix, and returns the output uncertainty and full gradient. For formulas with saturation properties, those fields precede scalar arguments, in their declaration order.

**In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

**More detail:** The [inclined plate gravity method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/phase_change.rs#L269) is written new from the equations of the task. A condensate film on an inclined plate flows under g cos(angle), where the angle is measured from the vertical. The cosine is computed in f64 with libm.

**How it fits:** Give the result as g to [nusselt_film_condensation_plate](#nusselt_film_condensation_plate).

**Inputs:** Gravity g [m/s²] above 0 and the angle from the vertical in radians, from 0 up to but not including pi/2.

**Result:** Effective gravity [m/s²].

**It fails when:** The angle is outside its range or g is not above 0.

**Method:** g cos(angle).

```rust
let water = ricemath_ht_conv::phase_change::Saturation {
    liquid_density: 958.0_f64, vapour_density: 0.6, liquid_viscosity: 2.8e-4,
    liquid_conductivity: 0.68, liquid_heat_capacity: 4216.0, latent_heat: 2.257e6,
    surface_tension: 0.059,
};
let value = ricemath_ht_conv::phase_change::inclined_plate_gravity(9.81_f64, 0.5).unwrap();
assert!(value.in_range());
```

**Sources:** no source read. Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#inclined_plate_gravity).

### nusselt_film_thickness

**Uncertain form:** [`nusselt_film_thickness_u`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.nusselt_film_thickness_u.html) takes measured inputs and returns a value with its standard deviation. Use `Saturation<Measured<T>>` for the fluid properties. Inputs are independent; the nominal value has the plain result bits. The Rust documentation has a complete example.

**Correlated form:** [`nusselt_film_thickness_propagate`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.nusselt_film_thickness_propagate.html) takes arrays of values and standard deviations plus an optional correlation matrix, and returns the output uncertainty and full gradient. For formulas with saturation properties, those fields precede scalar arguments, in their declaration order.

**In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

**More detail:** The [nusselt film thickness method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/phase_change.rs#L326) is written new from the equations of the task. The weight of the film balances the shear in it, and the heat from the vapour crosses the film by conduction. The film grows as the fourth root of the distance.

**How it fits:** Divide the conductivity by it to get [nusselt_film_local_coefficient](#nusselt_film_local_coefficient).

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; the distance x [m]; and the excess temperature [K].

**Result:** Film thickness [m].

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

**Method:** d = (4 ml kl dT x/(g rl (rl - rv) hfg))^(1/4).

```rust
let water = ricemath_ht_conv::phase_change::Saturation {
    liquid_density: 958.0_f64, vapour_density: 0.6, liquid_viscosity: 2.8e-4,
    liquid_conductivity: 0.68, liquid_heat_capacity: 4216.0, latent_heat: 2.257e6,
    surface_tension: 0.059,
};
let value = ricemath_ht_conv::phase_change::nusselt_film_thickness(&water, 9.81, 0.5, 10.0).unwrap();
assert!(value.in_range());
```

**Sources:** Lienhard and Lienhard (2024), eq. (8.56), p. 445 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#nusselt_film_thickness).

### nusselt_film_local_coefficient

**Uncertain form:** [`nusselt_film_local_coefficient_u`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.nusselt_film_local_coefficient_u.html) takes measured inputs and returns a value with its standard deviation. Use `Saturation<Measured<T>>` for the fluid properties. Inputs are independent; the nominal value has the plain result bits. The Rust documentation has a complete example.

**Correlated form:** [`nusselt_film_local_coefficient_propagate`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.nusselt_film_local_coefficient_propagate.html) takes arrays of values and standard deviations plus an optional correlation matrix, and returns the output uncertainty and full gradient. For formulas with saturation properties, those fields precede scalar arguments, in their declaration order.

**In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

**More detail:** The [nusselt film local coefficient method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/phase_change.rs#L365) is written new from the equations of the task. The coefficient is the conductivity of the liquid divided by the film thickness, so it falls down the plate. It is infinite at the top, so the distance must be above 0.

**How it fits:** The mean over the plate is given by [nusselt_film_condensation_plate](#nusselt_film_condensation_plate).

**Inputs:** The same arguments as the film thickness.

**Result:** Local coefficient [W/(m² K)].

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

**Method:** h = kl/d with the Nusselt film thickness.

```rust
let water = ricemath_ht_conv::phase_change::Saturation {
    liquid_density: 958.0_f64, vapour_density: 0.6, liquid_viscosity: 2.8e-4,
    liquid_conductivity: 0.68, liquid_heat_capacity: 4216.0, latent_heat: 2.257e6,
    surface_tension: 0.059,
};
let value = ricemath_ht_conv::phase_change::nusselt_film_local_coefficient(&water, 9.81, 0.5, 10.0).unwrap();
assert!(value.in_range());
```

**Sources:** Lienhard and Lienhard (2024), eq. (8.57), p. 445 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#nusselt_film_local_coefficient).

### nusselt_film_condensation_plate

**Uncertain form:** [`nusselt_film_condensation_plate_u`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.nusselt_film_condensation_plate_u.html) takes measured inputs and returns a value with its standard deviation. Use `Saturation<Measured<T>>` for the fluid properties. Inputs are independent; the nominal value has the plain result bits. The Rust documentation has a complete example.

**Correlated form:** [`nusselt_film_condensation_plate_propagate`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.nusselt_film_condensation_plate_propagate.html) takes arrays of values and standard deviations plus an optional correlation matrix, and returns the output uncertainty and full gradient. For formulas with saturation properties, those fields precede scalar arguments, in their declaration order.

**In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

**More detail:** The [nusselt film condensation plate method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/phase_change.rs#L407) is written new from the equations of the task. The film is laminar and the vapour is still. The mean coefficient is 4/3 of the local value at the bottom, about 0.9428 times the group in the formula. Above a film Reynolds number of 30, waves begin and the result is low; the range flag then names film_reynolds_number.

**How it fits:** Use [condensate_flow_per_width](#condensate_flow_per_width) for the condensate flow; for an inclined plate give g from [inclined_plate_gravity](#inclined_plate_gravity).

**Inputs:** Liquid density rl [kg/m³], vapour density rv [kg/m³] (below rl), viscosity ml [Pa s], conductivity kl [W/(m K)], heat capacity cpl [J/(kg K)], latent heat hfg [J/kg] and surface tension st [N/m], all finite and above 0, in a `Saturation` value; gravity g [m/s²]; plate length L [m]; and the excess temperature [K].

**Result:** Mean coefficient [W/(m² K)], with a range flag above film Reynolds number 30.

**It fails when:** An argument is not finite and above 0, the liquid density is not above the vapour density, or the result cannot be computed.

**Method:** h = (4/3) kl/d(L) = 0.9428 (g rl (rl - rv) hfg kl^3/(ml L dT))^(1/4).

```rust
let water = ricemath_ht_conv::phase_change::Saturation {
    liquid_density: 958.0_f64, vapour_density: 0.6, liquid_viscosity: 2.8e-4,
    liquid_conductivity: 0.68, liquid_heat_capacity: 4216.0, latent_heat: 2.257e6,
    surface_tension: 0.059,
};
let value = ricemath_ht_conv::phase_change::nusselt_film_condensation_plate(&water, 9.81, 0.2, 5.0).unwrap();
assert!(value.in_range());
```

**Sources:** Lienhard and Lienhard (2024), eq. (8.62a), p. 448 (read directly). Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#nusselt_film_condensation_plate).

### condensate_flow_per_width

**Uncertain form:** [`condensate_flow_per_width_u`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.condensate_flow_per_width_u.html) takes measured inputs and returns a value with its standard deviation. Inputs are independent; the nominal value has the plain result bits. The Rust documentation has a complete example.

**Correlated form:** [`condensate_flow_per_width_propagate`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.condensate_flow_per_width_propagate.html) takes arrays of values and standard deviations plus an optional correlation matrix, and returns the output uncertainty and full gradient. For formulas with saturation properties, those fields precede scalar arguments, in their declaration order.

**In plain words:** Tells how much liquid runs off one metre of plate width.

**More detail:** The [condensate flow per width method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/phase_change.rs#L448) is written new from the equations of the task. The heat given by the plate is the latent heat of the condensate. The flow is the mean heat flux times the length divided by the latent heat.

**How it fits:** Give the result to [film_reynolds_number](#film_reynolds_number).

**Inputs:** The mean coefficient [W/(m² K)], the excess temperature [K], the length [m] and the latent heat [J/kg], all above 0.

**Result:** Flow [kg/(s m)].

**It fails when:** An argument is not finite and above 0.

**Method:** flow = h dT L/hfg.

```rust
let water = ricemath_ht_conv::phase_change::Saturation {
    liquid_density: 958.0_f64, vapour_density: 0.6, liquid_viscosity: 2.8e-4,
    liquid_conductivity: 0.68, liquid_heat_capacity: 4216.0, latent_heat: 2.257e6,
    surface_tension: 0.059,
};
let value = ricemath_ht_conv::phase_change::condensate_flow_per_width(6000.0_f64, 5.0, 0.2, 2.257e6).unwrap();
assert!(value.in_range());
```

**Sources:** no source read. Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#condensate_flow_per_width).

### film_reynolds_number

**Uncertain form:** [`film_reynolds_number_u`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.film_reynolds_number_u.html) takes measured inputs and returns a value with its standard deviation. Inputs are independent; the nominal value has the plain result bits. The Rust documentation has a complete example.

**Correlated form:** [`film_reynolds_number_propagate`](https://docs.rs/ricemath-ht-conv/latest/ricemath_ht_conv/phase_change/fn.film_reynolds_number_propagate.html) takes arrays of values and standard deviations plus an optional correlation matrix, and returns the output uncertainty and full gradient. For formulas with saturation properties, those fields precede scalar arguments, in their declaration order.

**In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

**More detail:** The [film reynolds number method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/phase_change.rs#L486) is written new from the equations of the task. The film Reynolds number is 4 times the flow per metre of width divided by the viscosity. The range flag names film_reynolds_number above 30, where waves begin.

**How it fits:** It checks the assumption of [nusselt_film_condensation_plate](#nusselt_film_condensation_plate).

**Inputs:** The flow per metre of width [kg/(s m)] and the liquid viscosity [Pa s], both above 0.

**Result:** Reynolds number, dimensionless, with a range flag above 30.

**It fails when:** An argument is not finite and above 0.

**Method:** Re = 4 flow/ml.

```rust
let water = ricemath_ht_conv::phase_change::Saturation {
    liquid_density: 958.0_f64, vapour_density: 0.6, liquid_viscosity: 2.8e-4,
    liquid_conductivity: 0.68, liquid_heat_capacity: 4216.0, latent_heat: 2.257e6,
    surface_tension: 0.059,
};
let value = ricemath_ht_conv::phase_change::film_reynolds_number(0.001_f64, 2.8e-4).unwrap();
assert!(value.in_range());
```

**Sources:** no source read. Status: complete. [Method](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#film_reynolds_number).

## Numbers with an uncertainty

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use it, a worked example and what a warning looks like.

Each function with the ending `_u` takes one measured number for each input, in the order of the plain function, and gives the value with its spread. The value has the same bits as the plain result. A warning `near_limit` names the input when the value plus or minus two spreads leaves the range of the correlation, or lies near a place where the formula changes by a small step. Where the formula changes by a large step (a jump), `zukauskas_cylinder_nusselt_u` (at `re` of 40, 1000 and 2e5 and `pr` of 10) and `catton_vertical_enclosure_nusselt_u` (at `h_over_l` of 2) give an error that says the output is unavailable. The ending `_propagate` takes arrays of values and spreads, an optional correlation matrix, and gives the full gradient too.

The `_u` forms are in the modules of the plain functions: `concentric_cylinders_conductivity_ratio_u`, `concentric_spheres_conductivity_ratio_u`, `churchill_bernstein_cylinder_nusselt_u`, `zukauskas_cylinder_nusselt_u`, `whitaker_sphere_nusselt_u`, `fand_cylinder_nusselt_u`, `perkins_leppert_cylinder_nusselt_u`, `sanitjai_goldstein_cylinder_nusselt_u`, `hollands_horizontal_enclosure_nusselt_u`, `globe_dropkin_horizontal_enclosure_nusselt_u`, `catton_vertical_enclosure_nusselt_u`, `macgregor_emery_vertical_enclosure_nusselt_u`, `straight_fin_efficiency_adiabatic_tip_u`, `straight_fin_efficiency_convective_tip_u`, `pin_fin_efficiency_adiabatic_tip_u` and `pin_fin_efficiency_convective_tip_u`. Corners that give a warning: `hollands_horizontal_enclosure_nusselt_u` at `ra` of 1708 and 5830, and the fin forms where `tip_parameter` equals `ml`.

More `_u` forms: `corrected_fin_length_u`, `overall_surface_efficiency_u`, `annular_fin_efficiency_adiabatic_tip_u`, `annular_fin_efficiency_convective_tip_u`, `flat_plate_laminar_local_nusselt_u`, `flat_plate_laminar_average_nusselt_u`, `flat_plate_turbulent_local_nusselt_u`, `flat_plate_mixed_average_nusselt_u`, `churchill_ozoe_flat_plate_local_nusselt_u`, `flat_plate_laminar_heat_flux_local_nusselt_u`, `flat_plate_turbulent_heat_flux_local_nusselt_u`, `churchill_ozoe_heat_flux_local_nusselt_u`, `unheated_start_laminar_factor_u`, `unheated_start_turbulent_factor_u`, `horizontal_plate_upper_hot_nusselt_u` and `horizontal_plate_lower_hot_nusselt_u`. Each has a `_propagate` form. Limits that give a warning: the range of each input, for example `re` of 5e5 and `pr` of 0.6 for the laminar flat plate. Corner: the annular fin forms where the rim-to-root distance is 0.01 (the series form and the Bessel form give the same value). Jump: `horizontal_plate_upper_hot_nusselt_u` at `ra` of 1e7 gives an error that says the output is unavailable. No slope: `unheated_start_laminar_factor_u` and `unheated_start_turbulent_factor_u` at `xi_over_x` of 0, and the annular fin forms with equal radii, give an error that names the input when that input has a spread.

### new

**In plain words:** Makes a measured number from a value and its standard deviation. The standard deviation says how far the value may be off.

**More detail:** A measured number is one value with one spread. The spread must be zero or greater. The [new method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/uncertain.rs#L54) refuses a spread that is negative, infinite or not a number.

**How it fits:** Use [exact](#exact) for a number with no spread.

**Inputs:**

- `value`: the number, in the unit of the input it is used for.
- `std_dev`: the spread, in the same unit, zero or greater.

**Result:** A measured number.

**It fails when:** The spread is negative, infinite or not a number; the error names std_dev.

**Uncertain form:** This function is part of the uncertain form: it makes the measured number that the `_u` forms take.

**Method:** Stores the two numbers and checks the spread.

### exact

**In plain words:** Makes a measured number that has no spread. Use it for an input that you know exactly.

**More detail:** An exact input adds nothing to the spread of the result. Its derivative is still in the full gradient. The [exact method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/uncertain.rs#L79) stores a spread of zero.

**How it fits:** Use [new](#new) when the input has a spread.

**Inputs:**

- `value`: the number, in the unit of the input it is used for.

**Result:** A measured number with a spread of zero.

**It fails when:** It returns no error.

**Uncertain form:** This function is part of the uncertain form: it makes the measured number with no spread that the `_u` forms take.

**Method:** Stores the value and a spread of zero.

### value

**In plain words:** Reads the number from a measured number.

**More detail:** The value of an uncertain result has the same bits as the plain result. This method reads the stored number. The [value method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/uncertain.rs#L103) changes nothing.

**How it fits:** Use [std_dev](#std_dev) to read the spread.

**Inputs:**

- `self`: a measured number.

**Result:** The value.

**It fails when:** It returns no error.

**Uncertain form:** This function is part of the uncertain form: it reads the number of a measured number or of an uncertain result.

**Method:** Returns the stored value.

### std_dev

**In plain words:** Reads the spread from a measured number.

**More detail:** The spread has the unit of the value. For a temperature it is a difference. The [std dev method](https://github.com/ricemath/ricemath-ht-conv/blob/main/src/uncertain.rs#L124) reads the stored spread.

**How it fits:** Use [value](#value) to read the number.

**Inputs:**

- `self`: a measured number.

**Result:** The spread.

**It fails when:** It returns no error.

**Uncertain form:** This function is part of the uncertain form: it reads the spread of a measured number or of an uncertain result.

**Method:** Returns the stored spread.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

More `_u` forms (internal tube flow): `sieder_tate_turbulent_nusselt_u`, `colburn_nusselt_u`, `petukhov_nusselt_u`, `seban_shimazaki_nusselt_u`, `skupinski_nusselt_u`, `lyon_nusselt_u`, `hausen_nusselt_u`, `sieder_tate_laminar_nusselt_u`, `vdi_laminar_mean_nusselt_t_u`, `shah_entry_mean_nusselt_t_u`, `shah_london_rectangular_nusselt_t_u`, `shah_london_rectangular_nusselt_h1_u`, `rectangular_hydraulic_diameter_u`, `dittus_boelter_nusselt_u`, `gnielinski_nusselt_u`, `petukhov_friction_factor_u`. Each also has a `_propagate` form (`dittus_boelter_nusselt_u` takes the plain `heat_flow` last). `near_limit` warns when nominal +/- 2 standard deviations leaves a range of validity, for example `re`, `pr` or `pe`, or `aspect` above 1. `shah_entry_mean_nusselt_t_u` has two jumps, at `d_over_l * re * pr` = 200 and 33.3: within 2 standard deviations of `gz` its only output is unavailable and the call is an error.

More `_u` forms (friction factors, natural convection outside, tube banks): `haaland_friction_factor_u`, `swamee_jain_friction_factor_u`, `colebrook_friction_factor_u`, `churchill_chu_vertical_plate_nusselt_u`, `churchill_chu_vertical_plate_laminar_nusselt_u`, `churchill_chu_horizontal_cylinder_nusselt_u`, `churchill_sphere_natural_nusselt_u`, `mixed_convection_nusselt_u`, `richardson_number_u`, `popiel_churchill_vertical_cylinder_nusselt_u`, `kuehn_goldstein_horizontal_cylinder_nusselt_u`, `zukauskas_tube_bank_nusselt_u`, `tube_bank_max_velocity_ratio_u`. Each also has a `_propagate` form (`mixed_convection_nusselt_u` takes the plain `assisting` flag last; the two tube bank functions take the plain `layout` first). `near_limit` warns when nominal +/- 2 standard deviations leaves a range of validity, for example `re`, `ra`, `pr`, `rel_roughness` or `exponent`. `colebrook_friction_factor_u` uses the implicit derivative of the equation that the Newton loop solves. Corners (the warning, with the step added to the spread): `mixed_convection_nusselt_u` at `nu_forced` = 0 for assisting flow, and `tube_bank_max_velocity_ratio_u` of a staggered bank where the diagonal gap equals the transverse gap. Jumps (the output is unavailable and the call is an error): `zukauskas_tube_bank_nusselt_u` within 2 standard deviations of `re` = 100, 1000 and 200000, and of `st_over_sl` = 2 for a staggered bank; `mixed_convection_nusselt_u` for opposing flow near `nu_forced` = 0.

## Python names of the 19 added functions

The Python package has these 19 functions, each with the C name, an `_f32` twin and a form for uncertain inputs. The Python user page `python/README.md` has one section for each, with units, errors and an example: `churchill_ozoe_heat_flux_local_nusselt`, `flat_plate_laminar_heat_flux_local_nusselt`, `flat_plate_turbulent_heat_flux_local_nusselt`, `unheated_start_laminar_factor`, `unheated_start_turbulent_factor`, `fand_cylinder_nusselt`, `perkins_leppert_cylinder_nusselt`, `sanitjai_goldstein_cylinder_nusselt`, `colebrook_friction_factor`, `haaland_friction_factor`, `swamee_jain_friction_factor`, `lyon_nusselt`, `seban_shimazaki_nusselt`, `skupinski_nusselt`, `vdi_laminar_mean_nusselt_t`, `shah_entry_mean_nusselt_t`, `shah_london_rectangular_nusselt_t`, `shah_london_rectangular_nusselt_h1`, `rectangular_hydraulic_diameter`. Every function returns an `Estimate`. For `unheated_start_laminar_factor`, `unheated_start_turbulent_factor` and `rectangular_hydraulic_diameter` the Rust function returns a bare number, and the Python `Estimate` has the range flag `None`.

```python
import pyrmathhtconv as ht

print(ht.lyon_nusselt(1000.0))
print(ht.rectangular_hydraulic_diameter(2.0, 3.0))
```

Output:

```text
Estimate(value=13.279716078773951, out_of_range=None)
Estimate(value=2.4, out_of_range=None)
```
