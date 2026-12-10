// Package htconvcgo provides Rust correlation results through the optional C library.
// The pure Go package htconv is the default and covers the complete API.
// This package requires cgo, a C compiler, and a previously built static library:
// target/release/libricemath_ht_conv_capi.a. Without cgo it contains documentation only.
//
// It is for tests in a clone of this repository. Build the C library first
// (cargo build --release of the capi crate, as tools/gate.sh does).
// Then run go test -tags ricemath_capi ./cgo/... in the folder go/.
// It does not work from the module cache.
//
// The 31 C correlations are available in float64 and with an F32 suffix in float32.
// Functions use htconv.Estimate, htconv.HeatFlow, htconv.TubeLayout and htconv error types.
// Arguments, units, validity ranges and methods follow the corresponding htconv functions.
// Each call owns its error record, so concurrent calls share no error state.
//
// These functions have no C export and remain available only in htconv:
// ChurchillOzoeHeatFluxLocalNusselt, ColebrookFrictionFactor, FandCylinderNusselt, FlatPlateLaminarHeatFluxLocalNusselt,
// FlatPlateTurbulentHeatFluxLocalNusselt, HaalandFrictionFactor, KuehnGoldsteinHorizontalCylinderNusselt, LyonNusselt,
// MixedConvectionNusselt, PerkinsLeppertCylinderNusselt, PopielChurchillVerticalCylinderNusselt, RectangularHydraulicDiameter,
// RichardsonNumber, SanitjaiGoldsteinCylinderNusselt, SebanShimazakiNusselt, ShahEntryMeanNusseltT,
// ShahLondonRectangularNusseltH1, ShahLondonRectangularNusseltT, SkupinskiNusselt, SwameeJainFrictionFactor,
// UnheatedStartLaminarFactor, UnheatedStartTurbulentFactor, VdiLaminarMeanNusseltT,
package htconvcgo
