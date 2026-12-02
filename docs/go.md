# Pure Go package

The package `htconv` in `go/` ports all 54 public Rust functions using only the
Go standard library. It evaluates the correlations in Go and needs no C library.
Nothing is published.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, shared types, errors, fixture reader | done |
| 2 | Internal turbulent flow | done |
| 3 | Internal classic and laminar flow | done |
| 4 | Flat plates | done |
| 5 | Cylinders and spheres in cross flow | done |
| 6 | Natural convection, plates, enclosures and annuli | done |
| 7 | Tube banks and complete public function coverage | done |
| 8 | Document, checked examples and README | done |
| 9 | cgo package | planned |

## Use

Use Go 1.24 or newer. The module path is
`github.com/ricemath/ricemath-ht-conv-rust/go`; its package name is `htconv`.
There are no third-party dependencies, `require` entries or `go.sum`.

The module is not published. Clone the repository, then add these lines to your
application's `go.mod`, replacing `/path/to/clone` with its local absolute path:

```go
require github.com/ricemath/ricemath-ht-conv-rust/go v0.0.0

replace github.com/ricemath/ricemath-ht-conv-rust/go => /path/to/clone/go
```

Import the package with:

```go
import htconv "github.com/ricemath/ricemath-ht-conv-rust/go"
```

Choose `float32` or `float64` with an explicit type argument, such as
`htconv.HollandsHorizontalEnclosureNusselt[float32](0)`, or let Go infer the
width from typed arguments. Untyped floating constants infer `float64`.
The type set `Float` is `~float32 | ~float64`, so named types with either
underlying type also work.

## API

Functions keep the Rust argument order and return `(Estimate[T], error)`, except
`RectangularHydraulicDiameter`, `UnheatedStartLaminarFactor` and
`UnheatedStartTurbulentFactor`, which return `(T, error)`.
`ZukauskasRowCorrection` takes a `uint32` row count. The mixed-convection
`assisting` argument is a `bool`. Full input domains, characteristic lengths,
operation order and validity ranges are in the Go function comments and `spec/`.

Most inputs and outputs are dimensionless: Reynolds, Prandtl, Rayleigh, Peclet,
Grashof and Richardson numbers, Nusselt numbers, Darcy friction factors and
ratios. Form groups with one consistent set of units. The exception is
`RectangularHydraulicDiameter`: width and height use the same length unit, and
its result has that unit. Annulus `diameterRatio` is outer / inner diameter;
annulus Ra uses the gap. Viscosity ratios are bulk / wall; `prWall` is the wall
Prandtl number. Tube-bank Re uses tube diameter and largest bank velocity;
pitches are ratios to diameter, while `stOverSl` is transverse / longitudinal.

| Rust function | Go function |
|---|---|
| `concentric_cylinders_conductivity_ratio` | `ConcentricCylindersConductivityRatio` |
| `concentric_spheres_conductivity_ratio` | `ConcentricSpheresConductivityRatio` |
| `churchill_bernstein_cylinder_nusselt` | `ChurchillBernsteinCylinderNusselt` |
| `zukauskas_cylinder_nusselt` | `ZukauskasCylinderNusselt` |
| `whitaker_sphere_nusselt` | `WhitakerSphereNusselt` |
| `fand_cylinder_nusselt` | `FandCylinderNusselt` |
| `perkins_leppert_cylinder_nusselt` | `PerkinsLeppertCylinderNusselt` |
| `sanitjai_goldstein_cylinder_nusselt` | `SanitjaiGoldsteinCylinderNusselt` |
| `hollands_horizontal_enclosure_nusselt` | `HollandsHorizontalEnclosureNusselt` |
| `globe_dropkin_horizontal_enclosure_nusselt` | `GlobeDropkinHorizontalEnclosureNusselt` |
| `catton_vertical_enclosure_nusselt` | `CattonVerticalEnclosureNusselt` |
| `macgregor_emery_vertical_enclosure_nusselt` | `MacgregorEmeryVerticalEnclosureNusselt` |
| `flat_plate_laminar_local_nusselt` | `FlatPlateLaminarLocalNusselt` |
| `flat_plate_laminar_average_nusselt` | `FlatPlateLaminarAverageNusselt` |
| `flat_plate_turbulent_local_nusselt` | `FlatPlateTurbulentLocalNusselt` |
| `flat_plate_mixed_average_nusselt` | `FlatPlateMixedAverageNusselt` |
| `churchill_ozoe_flat_plate_local_nusselt` | `ChurchillOzoeFlatPlateLocalNusselt` |
| `flat_plate_laminar_heat_flux_local_nusselt` | `FlatPlateLaminarHeatFluxLocalNusselt` |
| `flat_plate_turbulent_heat_flux_local_nusselt` | `FlatPlateTurbulentHeatFluxLocalNusselt` |
| `churchill_ozoe_heat_flux_local_nusselt` | `ChurchillOzoeHeatFluxLocalNusselt` |
| `unheated_start_laminar_factor` | `UnheatedStartLaminarFactor` |
| `unheated_start_turbulent_factor` | `UnheatedStartTurbulentFactor` |
| `horizontal_plate_upper_hot_nusselt` | `HorizontalPlateUpperHotNusselt` |
| `horizontal_plate_lower_hot_nusselt` | `HorizontalPlateLowerHotNusselt` |
| `sieder_tate_turbulent_nusselt` | `SiederTateTurbulentNusselt` |
| `colburn_nusselt` | `ColburnNusselt` |
| `petukhov_nusselt` | `PetukhovNusselt` |
| `seban_shimazaki_nusselt` | `SebanShimazakiNusselt` |
| `skupinski_nusselt` | `SkupinskiNusselt` |
| `lyon_nusselt` | `LyonNusselt` |
| `hausen_nusselt` | `HausenNusselt` |
| `sieder_tate_laminar_nusselt` | `SiederTateLaminarNusselt` |
| `vdi_laminar_mean_nusselt_t` | `VdiLaminarMeanNusseltT` |
| `shah_entry_mean_nusselt_t` | `ShahEntryMeanNusseltT` |
| `shah_london_rectangular_nusselt_t` | `ShahLondonRectangularNusseltT` |
| `shah_london_rectangular_nusselt_h1` | `ShahLondonRectangularNusseltH1` |
| `rectangular_hydraulic_diameter` | `RectangularHydraulicDiameter` |
| `dittus_boelter_nusselt` | `DittusBoelterNusselt` |
| `gnielinski_nusselt` | `GnielinskiNusselt` |
| `petukhov_friction_factor` | `PetukhovFrictionFactor` |
| `haaland_friction_factor` | `HaalandFrictionFactor` |
| `swamee_jain_friction_factor` | `SwameeJainFrictionFactor` |
| `colebrook_friction_factor` | `ColebrookFrictionFactor` |
| `churchill_chu_vertical_plate_nusselt` | `ChurchillChuVerticalPlateNusselt` |
| `churchill_chu_vertical_plate_laminar_nusselt` | `ChurchillChuVerticalPlateLaminarNusselt` |
| `churchill_chu_horizontal_cylinder_nusselt` | `ChurchillChuHorizontalCylinderNusselt` |
| `churchill_sphere_natural_nusselt` | `ChurchillSphereNaturalNusselt` |
| `mixed_convection_nusselt` | `MixedConvectionNusselt` |
| `richardson_number` | `RichardsonNumber` |
| `popiel_churchill_vertical_cylinder_nusselt` | `PopielChurchillVerticalCylinderNusselt` |
| `kuehn_goldstein_horizontal_cylinder_nusselt` | `KuehnGoldsteinHorizontalCylinderNusselt` |
| `zukauskas_tube_bank_nusselt` | `ZukauskasTubeBankNusselt` |
| `zukauskas_row_correction` | `ZukauskasRowCorrection` |
| `tube_bank_max_velocity_ratio` | `TubeBankMaxVelocityRatio` |

| Rust type, member or variant | Go name | Meaning |
|---|---|---|
| `Float`, `f32`, `f64` | `Float`, `float32`, `float64` | Generic floating-point width |
| `Estimate<T>` | `Estimate[T]` | Value with applicability flag |
| `Estimate::value` | `Estimate.Value` | Correlation result |
| `Estimate::out_of_range` | `Estimate.OutOfRange` | First input outside validity range; empty string means none |
| `Estimate::in_range` | `Estimate.InRange` | True when no range flag is set |
| `Estimate::checked` | `Estimate.Checked` | Value or an out-of-range error |
| `HeatFlow` | `HeatFlow` | Dittus-Boelter heat direction |
| `HeatFlow::ToFluid` | `HeatFlowToFluid` | Wall heating the fluid |
| `HeatFlow::FromFluid` | `HeatFlowFromFluid` | Wall cooling the fluid |
| `TubeLayout` | `TubeLayout` | Tube-bank geometry |
| `TubeLayout::Aligned` | `TubeLayoutAligned` | Rows directly behind preceding rows |
| `TubeLayout::Staggered` | `TubeLayoutStaggered` | Offset rows |
| `Error` | `error` | Go error interface with the concrete types below |
| `Error::InvalidInput { name, reason }` | `InvalidInputError { Name, Reason }`, `ErrInvalidInput` | Domain violation |
| `Error::NoValue { reason }` | `NoValueError { Reason }`, `ErrNoValue` | No finite positive result |
| `Error::OutOfRange { name }` | `OutOfRangeError { Name }`, `ErrOutOfRange` | Applicability failure from Checked |

`HeatFlow.String` and `TubeLayout.String` give the fixture spellings (`to_fluid`,
`from_fluid`, `aligned`, `staggered`). `Version` names the corresponding crate
version.

## Errors

An invalid input returns an error before the formula is evaluated; checks follow
argument order. Valid inputs with no finite positive result return `ErrNoValue`.
A successful extrapolation returns its value and the first failed applicability
name in `OutOfRange`. Call `Checked()` to require the stated validity range;
it returns zero and an `OutOfRangeError` when the flag is set.

Use `errors.Is(err, htconv.ErrInvalidInput)`, `errors.Is(err, htconv.ErrNoValue)`
or `errors.Is(err, htconv.ErrOutOfRange)` to classify an error, including one
wrapped with `%w`. Use `errors.As` with `*htconv.InvalidInputError`,
`*htconv.NoValueError` or `*htconv.OutOfRangeError` to read its fields.
The Errors example below shows both operations.

The concrete types' `Error()` strings match the Rust `Display` texts, with the
braced fields substituted:

| Type (pointer) | Text |
|---|---|
| `InvalidInputError` | `invalid input {name}: {reason}` |
| `NoValueError` | `no value: {reason}` |
| `OutOfRangeError` | `{name} is outside the validity range of the correlation` |

## Results and bits

The Go functions take the steps of the Rust code. Go's `math` transcendental
functions use different algorithms from Rust's `libm`, and the Go wrappers
compute the `float32` transcendental operations in `float64` before rounding.
A Go result can therefore differ from Rust in the last bits: results are not
bit-identical to Rust. The Go fixture tests hold every result within the
tolerance of each fixture row, using the same bounds as the Rust tests.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion
rounds the product before addition, so an architecture cannot fuse it into an
FMA. This preserves the specified operation order for both widths.

## Tests

Run checks from a clone; the gate is `nice -n 10 tools/gate.sh` from the repository
root. Its Go steps use the local toolchain with `GOPROXY=off` and `GOWORK=off`.
It checks that no third-party module is required. Install the formatters and
linters separately if you want their checks; the gate reports missing tools as
skipped. The race detector also needs a C compiler.

These are the Go checks (run in `go/`); formatter output must be empty.
`golangci-lint` reads `go/.golangci.yml` from the repository:

```sh
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run --config .golangci.yml ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The cross builds include big-endian `linux/s390x`; they compile the package,
without executing target binaries. When no C compiler is present, the gate
runs ordinary tests with `CGO_ENABLED=0` instead of race tests.

The tests replay `tests/fixtures/values.tsv` and
`tests/fixtures/values_f32.tsv`, checking oracle tolerances, available independent
comparisons, range flags, error rows and monotonicity. They also replay the
supplemental tables in `tests/data/`: `rough_friction`, `liquid_metal`,
`laminar_entry_mean`, `shah_entry_mean`, `heat_flux_plate`, `cylinder_more`,
`mixed_convection` and `natural_cylinders`, each in `.tsv` and `_f32.tsv` form.
Those tests check their stated tolerances, errors and ranges. Property and
edge-case tests cover the correlation families. `TestEveryRustFunctionHasAGoFunction`
checks the 54-function Rust-to-Go map; `TestDocsGoNamesEveryFunction` checks that
this document names every Go function in that same map.

Run the five executable examples and two document tests with:

```sh
go test -race -run 'Example|Docs' -v ./...
```

## Example

The examples in [go/example_test.go](../go/example_test.go) use the first good
`values.tsv` row of each illustrated function. A good row can be an
extrapolation; the conductivity example reports its `ra` range flag.
`Example_errors` uses the first Dittus-Boelter `InvalidInput:re` row.
The examples print values to 10 significant digits.

Use the import above, plus `fmt`; the error example also imports `errors`.
These snippets are function bodies. `TestDocsGoHoldsTheExample` keeps the marked
code and the combined output below equal to the executable examples.

Conductivity ratio:

```go
estimate, err := htconv.ConcentricCylindersConductivityRatio(100.0, 0.01, 1.0000000000000002)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("conductivity ratio: %.10g; in range: %t; flag: %s\n", estimate.Value, estimate.InRange(), estimate.OutOfRange)
```

Errors:

```go
_, err := htconv.DittusBoelterNusselt(0.0, 0.7, htconv.HeatFlowToFluid)
fmt.Printf("invalid input: %t\n", errors.Is(err, htconv.ErrInvalidInput))
var invalid *htconv.InvalidInputError
if errors.As(err, &invalid) {
	fmt.Printf("field: %s; reason: %s\n", invalid.Name, invalid.Reason)
}
fmt.Printf("error: %v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
conductivity ratio: 3.44887794e-05; in range: false; flag: ra
invalid input: true
field: re; reason: must be finite and greater than 0
error: invalid input re: must be finite and greater than 0
```
