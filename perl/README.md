# Math::RiceMath::HtConv

Calculate convection Nusselt numbers, friction factors, and geometry ratios. Requires Perl 5.20 and FFI::Platypus 2.00. Get a native C archive from https://github.com/ricemath/ricemath-ht-conv/releases. After the owner publishes the module, run `cpanm Math::RiceMath::HtConv`. Set `RICEMATH_HTCONV_LIB` to the full path of the native library. Use `.so` on Linux, `.dylib` on macOS, or `.dll` on Windows.

```perl
use v5.20;
use warnings;
use Math::RiceMath::HtConv qw(hausen_nusselt);
my $result = hausen_nusselt(1000, 1, 0.008);
printf "Nu = %.6f, range = %d\n", $result->{value}, $result->{out_of_range};
```

Read the API guide at https://github.com/ricemath/ricemath-ht-conv/blob/HEAD/docs/perl.md. The license is MIT OR Apache-2.0. See LICENSE.

## Fin efficiencies

Lengths use one common length unit. Areas use its square. Other inputs and efficiencies have no unit.
The result holds a value and a range flag, except the XLL, which returns the value.
Invalid inputs report InvalidInput; an unusable result reports NoValue. The XLL gives #NUM!.

### straight_fin_efficiency_adiabatic_tip

`straight_fin_efficiency_adiabatic_tip(0)->{value}` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The one-dimensional constant-section fin equation.

Use the `_f32` function for single precision.

### straight_fin_efficiency_convective_tip

`straight_fin_efficiency_convective_tip(0, 0)->{value}` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The one-dimensional constant-section fin equation.

Use the `_f32` function for single precision.

### pin_fin_efficiency_adiabatic_tip

`pin_fin_efficiency_adiabatic_tip(0)->{value}` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The one-dimensional constant-section fin equation.

Use the `_f32` function for single precision.

### pin_fin_efficiency_convective_tip

`pin_fin_efficiency_convective_tip(0, 0)->{value}` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The one-dimensional constant-section fin equation.

Use the `_f32` function for single precision.

### corrected_fin_length

`corrected_fin_length(1, 1)->{value}` gives `2`.

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m).

**Result:** Corrected length in the input length unit, including zero.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** Add tip area divided by perimeter to the physical length. For a thin plate the correction is thickness/2; for a pin it is diameter/4.

Use the `_f32` function for single precision.

### overall_surface_efficiency

`overall_surface_efficiency(0.5, 1, 2)->{value}` gives `0.75`.

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient.

**Result:** Dimensionless surface efficiency in [0,1].

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** Add the heat rates of the exposed base and all fins: 1 - (fin_area/total_area)(1 - fin_efficiency).

Use the `_f32` function for single precision.

### annular_fin_efficiency_adiabatic_tip

`annular_fin_efficiency_adiabatic_tip(1, 1)->{value}` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The radial fin equation with modified Bessel functions.

Use the `_f32` function for single precision.

### annular_fin_efficiency_convective_tip

`annular_fin_efficiency_convective_tip(1, 1, 1)->{value}` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The radial fin equation with modified Bessel functions.

Use the `_f32` function for single precision.

