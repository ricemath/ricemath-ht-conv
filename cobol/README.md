# Fin efficiency binding

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-conv/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-ht-conv/blob/main/cobol/README.md)

Use COMP-2 variables for the double precision inputs and COMP-1 for single precision.
Compile with the generated `copy/htconv_abi.h` prototypes as the test runner does.

## Fin efficiencies

Lengths use one common length unit. Areas use its square. Other inputs and efficiencies have no unit.
Inputs outside the stated limits report InvalidInput; an unrepresentable result reports NoValue.
The result holds a value and a range flag. Straight and pin fins use the constant-section fin equation; annular fins use its radial form.

### straight_fin_efficiency_adiabatic_tip

`CALL STATIC "rm_htconv_straight_fin_efficiency_adiabatic_tip" USING BY VALUE ML BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS` gives `1`.

Set ML to 0 for this example.

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### straight_fin_efficiency_convective_tip

`CALL STATIC "rm_htconv_straight_fin_efficiency_convective_tip" USING BY VALUE ML BY VALUE TIP-PARAMETER BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS` gives `1`.

Set ML to 0, TIP-PARAMETER to 0 for this example.

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### pin_fin_efficiency_adiabatic_tip

`CALL STATIC "rm_htconv_pin_fin_efficiency_adiabatic_tip" USING BY VALUE ML BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS` gives `1`.

Set ML to 0 for this example.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### pin_fin_efficiency_convective_tip

`CALL STATIC "rm_htconv_pin_fin_efficiency_convective_tip" USING BY VALUE ML BY VALUE TIP-PARAMETER BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS` gives `1`.

Set ML to 0, TIP-PARAMETER to 0 for this example.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### corrected_fin_length

`CALL STATIC "rm_htconv_corrected_fin_length" USING BY VALUE LENGTH BY VALUE AREA-OVER-PERIMETER BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS` gives `2`.

Set LENGTH to 1, AREA-OVER-PERIMETER to 1 for this example.

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m). **Result:** Length plus area/perimeter, in the input length unit, including zero. The correction is thickness/2 for a thin plate and diameter/4 for a pin.

### overall_surface_efficiency

`CALL STATIC "rm_htconv_overall_surface_efficiency" USING BY VALUE FIN-EFFICIENCY BY VALUE FIN-AREA BY VALUE TOTAL-AREA BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS` gives `0.75`.

Set FIN-EFFICIENCY to 0.5, FIN-AREA to 1, TOTAL-AREA to 2 for this example.

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient. **Result:** Dimensionless surface efficiency: 1 - (fin_area/total_area)(1 - fin_efficiency), in [0,1].

### annular_fin_efficiency_adiabatic_tip

`CALL STATIC "rm_htconv_annular_fin_efficiency_adiabatic_tip" USING BY VALUE INNER-MR BY VALUE OUTER-MR BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS` gives `1`.

Set INNER-MR to 1, OUTER-MR to 1 for this example.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### annular_fin_efficiency_convective_tip

`CALL STATIC "rm_htconv_annular_fin_efficiency_convective_tip" USING BY VALUE INNER-MR BY VALUE OUTER-MR BY VALUE TIP-PARAMETER BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS` gives `1`.

Set INNER-MR to 1, OUTER-MR to 1, TIP-PARAMETER to 1 for this example.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.


## Numbers with an uncertainty (optional)

The plain calls above do not change. Their signatures, results, errors and speed stay the same, and they need no new argument.

To add a spread to a result, copy `HTCONV-U.cpy` into WORKING-STORAGE and `htconv_u_proc.cpy` into the PROCEDURE DIVISION. Each function has one paragraph with the ending `-U`, for example `DITTUS-BOELTER-NUSSELT-U`. Each paragraph calls the C `_propagate` function with arrays by reference.

Side by side for Dittus-Boelter:

- Plain: `CALL "rm_htconv_dittus_boelter_nusselt" USING BY VALUE RE BY VALUE PR BY VALUE FLOW BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL RETURNING STATUS`.
- Uncertain: set `U-VALUE(1)` to `U-VALUE(2)` in the plain order, `U-STD-DEV(1)` to `U-STD-DEV(2)`, and `U-FIXED` for a fixed choice; then `PERFORM DITTUS-BOELTER-NUSSELT-U`.

The result is in `U-OUT-VALUE`, `U-OUT-STD-DEV` and the gradient `U-GRAD(1)` to `U-GRAD(n)`. The status is `U-STATUS`; 0 is success. A bad std_dev gives status kind 7 and `DET-FIELD` names std_dev.

Correlations: set `U-USE-CORR` to 1 and fill the row-major matrix `U-CORR`. With `U-USE-CORR` at 0 the inputs are independent. An input with `U-STD-DEV` of 0 is exact.

Notes: `U-OUT-NOTE` is 0 when there is nothing to report. Else the note is kind + 256 * (position + 1): kind 1 is near_limit (the value plus or minus two spreads leaves the range, the result is still valid) and kind 2 is unavailable (value and std_dev are not numbers). `PERFORM NOTE-TEXT-U` writes the text, which names the input, in `U-NOTE-TEXT`; it ends at the first `X"00"`.

The example `examples/uncertain.cob` shows the status, a correlated call, a near-limit note and the note text. Compile it with `-include copy/htconv_u_abi.h` besides the plain header, as `tools/run_tests.sh` does. The copybooks are generated by `cobol/tools/gen_binding.py`; the `-U` paragraphs use double precision only.
