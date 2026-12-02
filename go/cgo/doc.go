// Package htconvcgo provides Rust correlation results through the optional C library.
// The pure Go package htconv is the default and covers the complete API.
// This package requires cgo, a C compiler, and a previously built static library:
// target/release/libricemath_ht_conv_capi.a. Without cgo it contains documentation only.
//
// The 31 C correlations are available in float64 and with an F32 suffix in float32.
// Functions use htconv.Estimate, htconv.HeatFlow, htconv.TubeLayout and htconv error types.
// Arguments, units, validity ranges and methods follow the corresponding htconv functions.
// Each call owns its error record, so concurrent calls share no error state.
//
// These functions have no C export and remain available only in htconv:
// ChurchillOzoeHeatFluxLocalNusselt;
// ColebrookFrictionFactor;
// FandCylinderNusselt;
// FlatPlateLaminarHeatFluxLocalNusselt;
// FlatPlateTurbulentHeatFluxLocalNusselt;
// HaalandFrictionFactor;
// KuehnGoldsteinHorizontalCylinderNusselt;
// LyonNusselt;
// MixedConvectionNusselt;
// PerkinsLeppertCylinderNusselt;
// PopielChurchillVerticalCylinderNusselt;
// RectangularHydraulicDiameter;
// RichardsonNumber;
// SanitjaiGoldsteinCylinderNusselt;
// SebanShimazakiNusselt;
// ShahEntryMeanNusseltT;
// ShahLondonRectangularNusseltH1;
// ShahLondonRectangularNusseltT;
// SkupinskiNusselt;
// SwameeJainFrictionFactor;
// UnheatedStartLaminarFactor;
// UnheatedStartTurbulentFactor;
// VdiLaminarMeanNusseltT;
// abs;
// cbrt;
// checkAnnulus;
// checkCrossFlow;
// checkEnclosure;
// checkInput;
// checkLaminar;
// checkNatural;
// checkPlate;
// checkRoughness;
// epsilon;
// exp;
// expM1;
// fromF64;
// haalandY;
// is32;
// isFinite;
// isNaN;
// liquidMetal;
// ln;
// ln1p;
// naturalPsi;
// powf;
// rectangularNusselt;
// sqrt;
// toF64;
// tubeBankCoefficients;
// unheatedFactor;
package htconvcgo
