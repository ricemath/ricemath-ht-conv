# Fin efficiency binding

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

