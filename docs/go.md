# Pure Go package

`htconv` in `go/` ports all 62 public Rust functions with the standard library only. Version 0.1.2 is on proxy.golang.org: `go get ricemath.com/ht-conv@v0.1.2`. The package can also be built from a checkout.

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
| 9 | cgo package | done |

## Use

Use Go 1.24 or newer. Module: `ricemath.com/ht-conv`; package: `htconv`. No third-party dependencies or `go.sum`.
Install from the module proxy:

```sh
go get ricemath.com/ht-conv@latest
```

See [go/README.md](../go/README.md) and [go/INSTALL.md](../go/INSTALL.md) for more.

```go
import htconv "ricemath.com/ht-conv"
```

Choose `float32` or `float64` explicitly, for example `htconv.HollandsHorizontalEnclosureNusselt[float32](0)`, or infer from typed arguments. Untyped floating constants infer `float64`. `Float` is `~float32 | ~float64`, including named types with those underlying types.

## API

Functions keep Rust argument order and return `(Estimate[T], error)`, except `RectangularHydraulicDiameter`, `UnheatedStartLaminarFactor` and `UnheatedStartTurbulentFactor`, which return `(T, error)`. `ZukauskasRowCorrection` takes a `uint32` row count; mixed-convection `assisting` is a `bool`. Domains, characteristic lengths, operation order and validity ranges are in Go comments and `spec/`.

Inputs and outputs are dimensionless groups, Nusselt numbers, Darcy friction factors and ratios. Form groups with consistent units. `RectangularHydraulicDiameter` takes lengths in the same unit and returns that unit. Annulus `diameterRatio` is outer / inner diameter; Ra uses the gap. Viscosity ratios are bulk / wall; `prWall` is wall Prandtl number. Tube-bank Re uses diameter and largest bank velocity; pitches are ratios to diameter, and `stOverSl` is transverse / longitudinal.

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

`HeatFlow.String` and `TubeLayout.String` give fixture spellings (`to_fluid`, `from_fluid`, `aligned`, `staggered`). `Version` names the corresponding crate version.

### `StraightFinEfficiencyAdiabaticTip`

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Call:** `htconv.StraightFinEfficiencyAdiabaticTip(1.0)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

```go
value, err := htconv.StraightFinEfficiencyAdiabaticTip(1.0)
fmt.Printf("%.12g %v\n", value.Value, err)
```

```text
0.761594155956 <nil>
```

### `StraightFinEfficiencyConvectiveTip`

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Call:** `htconv.StraightFinEfficiencyConvectiveTip(1.0, 0.125)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

```go
value, err := htconv.StraightFinEfficiencyConvectiveTip(1.0, 0.125)
fmt.Printf("%.12g %v\n", value.Value, err)
```

```text
0.719580186121 <nil>
```

### `PinFinEfficiencyAdiabaticTip`

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Call:** `htconv.PinFinEfficiencyAdiabaticTip(1.0)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

```go
value, err := htconv.PinFinEfficiencyAdiabaticTip(1.0)
fmt.Printf("%.12g %v\n", value.Value, err)
```

```text
0.761594155956 <nil>
```

### `PinFinEfficiencyConvectiveTip`

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Call:** `htconv.PinFinEfficiencyConvectiveTip(1.0, 0.125)`

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The one-dimensional constant-section fin equation.

**Example:**

```go
value, err := htconv.PinFinEfficiencyConvectiveTip(1.0, 0.125)
fmt.Printf("%.12g %v\n", value.Value, err)
```

```text
0.719580186121 <nil>
```

### `CorrectedFinLength`

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Call:** `htconv.CorrectedFinLength(0.02, 0.001)`

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m).

**Result:** Corrected length in the input length unit, including zero.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** Add tip area divided by perimeter to the physical length. For a thin plate the correction is thickness/2; for a pin it is diameter/4.

**Example:**

```go
value, err := htconv.CorrectedFinLength(0.02, 0.001)
fmt.Printf("%.12g %v\n", value.Value, err)
```

```text
0.021 <nil>
```

### `OverallSurfaceEfficiency`

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Call:** `htconv.OverallSurfaceEfficiency(0.8, 0.75, 1.0)`

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient.

**Result:** Dimensionless surface efficiency in [0,1].

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** Add the heat rates of the exposed base and all fins: 1 - (fin_area/total_area)(1 - fin_efficiency).

**Example:**

```go
value, err := htconv.OverallSurfaceEfficiency(0.8, 0.75, 1.0)
fmt.Printf("%.12g %v\n", value.Value, err)
```

```text
0.85 <nil>
```

### `AnnularFinEfficiencyAdiabaticTip`

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Call:** `htconv.AnnularFinEfficiencyAdiabaticTip(1.0, 2.0)`

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The radial fin equation with modified Bessel functions.

**Example:**

```go
value, err := htconv.AnnularFinEfficiencyAdiabaticTip(1.0, 2.0)
fmt.Printf("%.12g %v\n", value.Value, err)
```

```text
0.691539772136 <nil>
```

### `AnnularFinEfficiencyConvectiveTip`

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Call:** `htconv.AnnularFinEfficiencyConvectiveTip(1.0, 2.0, 0.125)`

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**Errors:** Invalid inputs fail in argument order. An unrepresentable result fails with no value.

**Method:** The radial fin equation with modified Bessel functions.

**Example:**

```go
value, err := htconv.AnnularFinEfficiencyConvectiveTip(1.0, 2.0, 0.125)
fmt.Printf("%.12g %v\n", value.Value, err)
```

```text
0.63720477601 <nil>
```

## Errors

Invalid inputs fail before evaluation, in argument order. Valid inputs with no finite positive result return `ErrNoValue`. Extrapolation returns a value and the first failed applicability name in `OutOfRange`; `Checked()` returns zero and an `OutOfRangeError` for a flagged result.

Classify errors, including `%w` wrappers, with `errors.Is(err, htconv.ErrInvalidInput)`, `errors.Is(err, htconv.ErrNoValue)` or `errors.Is(err, htconv.ErrOutOfRange)`. Read fields with `errors.As` and `*htconv.InvalidInputError`, `*htconv.NoValueError` or `*htconv.OutOfRangeError`. The example below shows both operations.

Concrete `Error()` strings match Rust `Display`, substituting the braced fields:

| Type (pointer) | Text |
|---|---|
| `InvalidInputError` | `invalid input {name}: {reason}` |
| `NoValueError` | `no value: {reason}` |
| `OutOfRangeError` | `{name} is outside the validity range of the correlation` |

## Uncertainty

Each in-scope function listed in `docs/uncertainty-scope.md` has two more forms next to the plain call. `<Name>U` takes one `Measured` (value and standard deviation) per input in plain-call order. `<Name>Propagate` takes a slice of values, a slice of standard deviations and an optional correlation matrix (`nil` means identity). Both return an `Uncertain` with the nominal value (the bits of the plain call), the standard deviation, the gradient in input order, a `Warning` and an `Err`. A standard deviation uses the unit of its input; for a temperature it is a temperature difference. A nominal range error is the plain-call error. An output with no valid standard deviation has `Err` set to an `*UnavailableError`; read it with `errors.As`. The plain calls do not change.

The plain call and the `U` call side by side. The plain call keeps its signature and result; the `U` call adds the standard deviation and the gradient. Both give the same nominal value.

```text
plain := htconv.ConcentricCylindersConductivityRatio(1e5, 0.7, 2.0)
u, err := htconv.ConcentricCylindersConductivityRatioU(
	htconv.Measured[float64]{Value: 1e5, StdDev: 1e3},
	htconv.Measured[float64]{Value: 0.7},
	htconv.Measured[float64]{Value: 2.0},
)
// u.Value equals plain.Value; u.StdDev and u.Gradient are new; plain is unchanged.
```

## Results and bits

Go functions take the steps of Rust code, but Go's `math` transcendental algorithms differ from Rust's `libm`. Go computes `float32` transcendental operations in `float64` before rounding. Results can differ in the last bits and are not bit-identical to Rust. Go tests hold every result within each fixture row's tolerance, using the same bounds as Rust tests.

Products feeding a sum use `T(x*y) + z`: the conversion rounds the product before addition and prevents architecture-dependent FMA fusion.

## Tests

Run `nice -n 10 tools/gate.sh` from the repository root. Go steps use `GOPROXY=off` and `GOWORK=off`, and reject third-party modules. Missing formatters and linters are reported as skipped; install them separately. Race tests need a C compiler; otherwise the gate runs ordinary tests with `CGO_ENABLED=0`.

Go checks run in `go/`; formatter output must be empty. Cross builds compile without running binaries, including big-endian `linux/s390x`. Linter configuration: `go/.golangci.yml`.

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

Tests replay `tests/fixtures/values.tsv` and `tests/fixtures/values_f32.tsv`: oracle tolerances, independent comparisons, range flags, errors and monotonicity. Supplemental `tests/data/` tables are `rough_friction`, `liquid_metal`, `laminar_entry_mean`, `shah_entry_mean`, `heat_flux_plate`, `cylinder_more`, `mixed_convection` and `natural_cylinders`, each as `.tsv` and `_f32.tsv`, checking tolerances, errors and ranges. Property and edge tests cover each family. `TestEveryRustFunctionHasAGoFunction` checks the 54-function map; `TestDocsGoNamesEveryFunction` checks the document against that map.

The five examples and two document tests run with `go test -race -run 'Example|Docs' -v ./...`.

## Example

[go/example_test.go](../go/example_test.go) uses each function's first good `values.tsv` row; a good row can be extrapolated. `Example_errors` uses the first Dittus-Boelter `InvalidInput:re` row. Values print to 10 significant digits.

These snippets are function bodies; add `fmt` and `errors` to the import above. `TestDocsGoHoldsTheExample` checks their code and combined output against the marked examples.

```go
estimate, err := htconv.ConcentricCylindersConductivityRatio(100.0, 0.01, 1.0000000000000002)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("conductivity ratio: %.10g; in range: %t; flag: %s\n", estimate.Value, estimate.InRange(), estimate.OutOfRange)
```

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

## cgo package

The optional package imports as:

```go
import htconvcgo "ricemath.com/ht-conv/cgo"
```

Build the Rust static library from the repository root before building a Go application with cgo:

```sh
cargo build --release -p ricemath-ht-conv-capi
cd go
CGO_ENABLED=1 go test -race ./...
```

A C compiler is required. The package links `target/release/libricemath_ht_conv_capi.a`
and the platform libraries `dl`, `pthread` and `m` using the repository's relative layout.
The documented link settings target hosted systems that supply those libraries.
It exposes all 31 correlations currently declared in the C header, each as a `float64`
function and a `float32` function with the suffix `F32`. These return the exact Rust
results through the C library, using the pure Go package's `Estimate`, enum and error types.
For example, call `htconvcgo.ColburnNusselt(1e4, 0.7)` or
`htconvcgo.ColburnNusseltF32(1e4, 0.7)`. The package documentation lists the 23 functions
that remain pure Go only. Each call owns its output and error record; concurrent callers
share no error state. `errors.As` reads the same concrete error types and Rust input names.

With `CGO_ENABLED=0`, only package documentation is built. The pure Go package remains
available on all five cross-build targets checked by the gate.

The agreement test checks all 4,026 rows per precision, including error rows, range flags,
each implementation's oracle bound and twice that bound between implementations.
In the measured run, 2,255 of 3,316 float64 values and 2,962 of 3,316 float32 values had
identical bits. Every other value satisfied the fixture bounds.

One run on CPU model **Intel(R) Xeon(R) CPU @ 2.80GHz**, using the first successful fixture
row for each correlation:

```sh
go test -run '^$' -bench . -benchtime 1x ./cgo/
```

| Benchmark | Pure Go (ns/op) | cgo (ns/op) |
|---|---:|---:|
| ZukauskasTubeBankNusselt | 7244 | 24792 |
| ConcentricCylindersConductivityRatio | 3213 | 14341 |

These single-iteration timings include startup effects and are illustrative, not stable
throughput measurements. Choose pure Go by default for the complete API, portable builds,
and no C or Rust toolchain requirement. Choose cgo when exact Rust bits are required for
a correlation covered by the C API; each call also pays the Go-to-C boundary cost.
