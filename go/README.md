# htconv

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/ht-conv.svg)](https://pkg.go.dev/ricemath.com/ht-conv)

`htconv` calculates convection heat-transfer correlations: internal flow, flat plates, cylinders and spheres, natural convection, enclosures, annuli and tube banks. It is a port of the Rust crate `ricemath-ht-conv` of this repository. It is pure Go and uses the standard library only.

## Install

```sh
go get ricemath.com/ht-conv@latest
```

Use the Go version of the `go` line in [go.mod](go.mod) (Go 1.24 or later). The package needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	htconv "ricemath.com/ht-conv"
)

func main() {
	estimate, err := htconv.ConcentricCylindersConductivityRatio(100.0, 0.01, 1.0000000000000002)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("conductivity ratio: %.10g; in range: %t; flag: %s\n", estimate.Value, estimate.InRange(), estimate.OutOfRange)
}
```

```text
conductivity ratio: 3.44887794e-05; in range: false; flag: ra
```

## Functions

| Function or type | Description |
|---|---|
| `ConcentricCylindersConductivityRatio` | Port of the Rust function `concentric_cylinders_conductivity_ratio`. |
| `ConcentricSpheresConductivityRatio` | Port of the Rust function `concentric_spheres_conductivity_ratio`. |
| `ChurchillBernsteinCylinderNusselt` | Port of the Rust function `churchill_bernstein_cylinder_nusselt`. |
| `ZukauskasCylinderNusselt` | Port of the Rust function `zukauskas_cylinder_nusselt`. |
| `WhitakerSphereNusselt` | Port of the Rust function `whitaker_sphere_nusselt`. |
| `FandCylinderNusselt` | Port of the Rust function `fand_cylinder_nusselt`. |
| `PerkinsLeppertCylinderNusselt` | Port of the Rust function `perkins_leppert_cylinder_nusselt`. |
| `SanitjaiGoldsteinCylinderNusselt` | Port of the Rust function `sanitjai_goldstein_cylinder_nusselt`. |
| `HollandsHorizontalEnclosureNusselt` | Port of the Rust function `hollands_horizontal_enclosure_nusselt`. |
| `GlobeDropkinHorizontalEnclosureNusselt` | Port of the Rust function `globe_dropkin_horizontal_enclosure_nusselt`. |
| `CattonVerticalEnclosureNusselt` | Port of the Rust function `catton_vertical_enclosure_nusselt`. |
| `MacgregorEmeryVerticalEnclosureNusselt` | Port of the Rust function `macgregor_emery_vertical_enclosure_nusselt`. |
| `FlatPlateLaminarLocalNusselt` | Port of the Rust function `flat_plate_laminar_local_nusselt`. |
| `FlatPlateLaminarAverageNusselt` | Port of the Rust function `flat_plate_laminar_average_nusselt`. |
| `FlatPlateTurbulentLocalNusselt` | Port of the Rust function `flat_plate_turbulent_local_nusselt`. |
| `FlatPlateMixedAverageNusselt` | Port of the Rust function `flat_plate_mixed_average_nusselt`. |
| `ChurchillOzoeFlatPlateLocalNusselt` | Port of the Rust function `churchill_ozoe_flat_plate_local_nusselt`. |
| `FlatPlateLaminarHeatFluxLocalNusselt` | Port of the Rust function `flat_plate_laminar_heat_flux_local_nusselt`. |
| `FlatPlateTurbulentHeatFluxLocalNusselt` | Port of the Rust function `flat_plate_turbulent_heat_flux_local_nusselt`. |
| `ChurchillOzoeHeatFluxLocalNusselt` | Port of the Rust function `churchill_ozoe_heat_flux_local_nusselt`. |
| `UnheatedStartLaminarFactor` | Port of the Rust function `unheated_start_laminar_factor`. |
| `UnheatedStartTurbulentFactor` | Port of the Rust function `unheated_start_turbulent_factor`. |
| `HorizontalPlateUpperHotNusselt` | Port of the Rust function `horizontal_plate_upper_hot_nusselt`. |
| `HorizontalPlateLowerHotNusselt` | Port of the Rust function `horizontal_plate_lower_hot_nusselt`. |
| `SiederTateTurbulentNusselt` | Port of the Rust function `sieder_tate_turbulent_nusselt`. |
| `ColburnNusselt` | Port of the Rust function `colburn_nusselt`. |
| `PetukhovNusselt` | Port of the Rust function `petukhov_nusselt`. |
| `SebanShimazakiNusselt` | Port of the Rust function `seban_shimazaki_nusselt`. |
| `SkupinskiNusselt` | Port of the Rust function `skupinski_nusselt`. |
| `LyonNusselt` | Port of the Rust function `lyon_nusselt`. |
| `HausenNusselt` | Port of the Rust function `hausen_nusselt`. |
| `SiederTateLaminarNusselt` | Port of the Rust function `sieder_tate_laminar_nusselt`. |
| `VdiLaminarMeanNusseltT` | Port of the Rust function `vdi_laminar_mean_nusselt_t`. |
| `ShahEntryMeanNusseltT` | Port of the Rust function `shah_entry_mean_nusselt_t`. |
| `ShahLondonRectangularNusseltT` | Port of the Rust function `shah_london_rectangular_nusselt_t`. |
| `ShahLondonRectangularNusseltH1` | Port of the Rust function `shah_london_rectangular_nusselt_h1`. |
| `RectangularHydraulicDiameter` | Port of the Rust function `rectangular_hydraulic_diameter`. |
| `DittusBoelterNusselt` | Port of the Rust function `dittus_boelter_nusselt`. |
| `GnielinskiNusselt` | Port of the Rust function `gnielinski_nusselt`. |
| `PetukhovFrictionFactor` | Port of the Rust function `petukhov_friction_factor`. |
| `HaalandFrictionFactor` | Port of the Rust function `haaland_friction_factor`. |
| `SwameeJainFrictionFactor` | Port of the Rust function `swamee_jain_friction_factor`. |
| `ColebrookFrictionFactor` | Port of the Rust function `colebrook_friction_factor`. |
| `ChurchillChuVerticalPlateNusselt` | Port of the Rust function `churchill_chu_vertical_plate_nusselt`. |
| `ChurchillChuVerticalPlateLaminarNusselt` | Port of the Rust function `churchill_chu_vertical_plate_laminar_nusselt`. |
| `ChurchillChuHorizontalCylinderNusselt` | Port of the Rust function `churchill_chu_horizontal_cylinder_nusselt`. |
| `ChurchillSphereNaturalNusselt` | Port of the Rust function `churchill_sphere_natural_nusselt`. |
| `MixedConvectionNusselt` | Port of the Rust function `mixed_convection_nusselt`. |
| `RichardsonNumber` | Port of the Rust function `richardson_number`. |
| `PopielChurchillVerticalCylinderNusselt` | Port of the Rust function `popiel_churchill_vertical_cylinder_nusselt`. |
| `KuehnGoldsteinHorizontalCylinderNusselt` | Port of the Rust function `kuehn_goldstein_horizontal_cylinder_nusselt`. |
| `ZukauskasTubeBankNusselt` | Port of the Rust function `zukauskas_tube_bank_nusselt`. |
| `ZukauskasRowCorrection` | Port of the Rust function `zukauskas_row_correction`. |
| `TubeBankMaxVelocityRatio` | Port of the Rust function `tube_bank_max_velocity_ratio`. |
| `Float` | Generic floating-point width: float32 or float64. |
| `Estimate[T]` | A value with an applicability flag. Methods: `InRange`, `Checked`. |
| `HeatFlow` | Dittus-Boelter heat direction: `HeatFlowToFluid`, `HeatFlowFromFluid`. |
| `TubeLayout` | Tube-bank geometry: `TubeLayoutAligned`, `TubeLayoutStaggered`. |
| `Version` | The version of the Rust crate. |

## Errors

Invalid inputs fail before evaluation. A valid input with no finite positive result returns `ErrNoValue`. Use `errors.Is` with `ErrInvalidInput`, `ErrNoValue` or `ErrOutOfRange`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*OutOfRangeError` to read the fields. An extrapolated result returns a value, and `OutOfRange` names the first failed check. `Checked()` returns an error for such a result.

## Accuracy

The Go functions take the steps of the Rust code. The `math` functions of Go differ from the `libm` of Rust. A `float32` transcendental operation is computed in `float64` before rounding. Results can differ in the last bits and are not bit-identical to Rust. The tests hold every result within the tolerance of each fixture row.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.1`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/ht-conv
- https://github.com/ricemath/ricemath-ht-conv/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
