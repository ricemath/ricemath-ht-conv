# Choose a convection heat-transfer function

Find a Nusselt-number correlation, Darcy friction factor or effective conductivity ratio for forced or natural convection; all crate inputs and outputs are dimensionless.
The groups below follow [README task order](../../README.md#what-you-can-compute).

## Compute forced convection inside a tube

- [Nusselt number for turbulent tube flow](nusselt-number-turbulent-tube-flow.md): Compute Dittus-Boelter, Gnielinski, Sieder-Tate, Colburn or Petukhov Nu and the Petukhov Darcy friction factor.
- [Nusselt number for laminar tube flow](nusselt-number-laminar-tube-flow.md): Compute Hausen or Sieder-Tate mean Nu for thermal entry at constant wall temperature.

## Compute forced convection outside a body

- [Nusselt number for a flat plate](nusselt-number-flat-plate.md): Compute local or mean Nu for laminar, turbulent or mixed boundary layers, including Churchill-Ozoe.
- [Nusselt number for a cylinder or sphere in cross flow](nusselt-number-cylinder-sphere-cross-flow.md): Compute Churchill-Bernstein or Zukauskas cylinder Nu, or Whitaker sphere Nu.
- [Nusselt number for a tube bank](nusselt-number-tube-bank.md): Compute Zukauskas bank Nu, maximum velocity ratio and row correction for aligned or staggered tubes.

## Compute natural convection

- [Natural convection on plates, cylinders and spheres](natural-convection-nusselt-number-external.md): Compute Churchill-Chu, Churchill or McAdams external-body Nu by geometry and orientation.
- [Natural convection in enclosures](natural-convection-enclosure-nusselt-number.md): Compute Hollands or Globe-Dropkin horizontal-layer Nu, or Catton or MacGregor-Emery vertical-cavity Nu.
- [Natural convection between concentric cylinders and spheres](natural-convection-concentric-cylinders-spheres.md): Compute the Raithby-Hollands effective conductivity ratio for a concentric gap.

## Numbers with an uncertainty

- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): Give each input a value and a `std_dev` and get the result with its `std_dev`. The plain calls above do not change.

## Which function do I need?

| Question or search terms | Function and guide |
|---|---|
| Smooth pipe, turbulent internal flow, heating or cooling? | `dittus_boelter_nusselt`; [turbulent tube](nusselt-number-turbulent-tube-flow.md) |
| Have a Darcy friction factor, or need one for Gnielinski? | `petukhov_friction_factor`, `gnielinski_nusselt`, `petukhov_nusselt`; [turbulent tube](nusselt-number-turbulent-tube-flow.md) |
| Viscosity correction in a turbulent tube, or Colburn? | `sieder_tate_turbulent_nusselt`, `colburn_nusselt`; [turbulent tube](nusselt-number-turbulent-tube-flow.md) |
| Thermal entrance region, Graetz number, laminar pipe? | `hausen_nusselt`, `sieder_tate_laminar_nusselt`; [laminar tube](nusselt-number-laminar-tube-flow.md) |
| Local coefficient versus average over a flat plate? Low Pr or transition? | Laminar local/average, turbulent local, mixed average, Churchill-Ozoe; [flat plate](nusselt-number-flat-plate.md) |
| Forced crossflow over one tube, cylinder, ball or sphere? | Churchill-Bernstein, Zukauskas, Whitaker; [cross flow](nusselt-number-cylinder-sphere-cross-flow.md) |
| Tube bundle, inline or staggered array, few rows, maximum gap velocity? | `zukauskas_tube_bank_nusselt`, row and velocity helpers; [tube bank](nusselt-number-tube-bank.md) |
| Free convection on a vertical wall, horizontal cylinder or sphere? | Churchill-Chu or Churchill; [external natural convection](natural-convection-nusselt-number-external.md) |
| Hot horizontal surface facing up or down? | `horizontal_plate_upper_hot_nusselt`, `horizontal_plate_lower_hot_nusselt`; [external natural convection](natural-convection-nusselt-number-external.md) |
| Air layer heated below, conduction threshold, vertical cavity or gap? | Hollands, Globe-Dropkin, Catton, MacGregor-Emery; [enclosures](natural-convection-enclosure-nusselt-number.md) |
| Annulus, concentric shells, equivalent conductivity, k_eff/k? | `concentric_cylinders_conductivity_ratio`, `concentric_spheres_conductivity_ratio`; [concentric gaps](natural-convection-concentric-cylinders-spheres.md) |

Check each page's input ranges and errors before choosing a method. Numerical validation is in the [validation report](../validation-report.json).
Every README task group has a page; no pages remain to write for these groups.
