package htconv

import (
	"math"
	"testing"
)

// Given valid inputs for each numerical-gradient function, when the plain, U and Propagate forms run, then nominal bits agree, omitted and identity correlation agree and exact inputs give zero standard deviation.
func TestNumericUncertainForms(t *testing.T) {
	cases := []struct {
		name  string
		vals  []float64
		plain func([]float64) (Estimate[float64], error)
		prop  func(v, s []float64, c [][]float64) (Uncertain[float64], error)
	}{
		{
			"ConcentricCylindersConductivityRatio",
			[]float64{100000.0, 0.7, 2.0},
			func(x []float64) (Estimate[float64], error) {
				return ConcentricCylindersConductivityRatio(x[0], x[1], x[2])
			},
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return ConcentricCylindersConductivityRatioPropagate(v, s, c)
			},
		},
		{
			"ConcentricSpheresConductivityRatio",
			[]float64{100000.0, 0.7, 2.0},
			func(x []float64) (Estimate[float64], error) {
				return ConcentricSpheresConductivityRatio(x[0], x[1], x[2])
			},
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return ConcentricSpheresConductivityRatioPropagate(v, s, c)
			},
		},
		{
			"ChurchillBernsteinCylinderNusselt",
			[]float64{5000.0, 0.7},
			func(x []float64) (Estimate[float64], error) { return ChurchillBernsteinCylinderNusselt(x[0], x[1]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return ChurchillBernsteinCylinderNusseltPropagate(v, s, c)
			},
		},
		{
			"ZukauskasCylinderNusselt",
			[]float64{5000.0, 0.7, 0.8},
			func(x []float64) (Estimate[float64], error) { return ZukauskasCylinderNusselt(x[0], x[1], x[2]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return ZukauskasCylinderNusseltPropagate(v, s, c)
			},
		},
		{
			"WhitakerSphereNusselt",
			[]float64{5000.0, 0.7, 1.1},
			func(x []float64) (Estimate[float64], error) { return WhitakerSphereNusselt(x[0], x[1], x[2]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return WhitakerSphereNusseltPropagate(v, s, c)
			},
		},
		{
			"FandCylinderNusselt",
			[]float64{5000.0, 0.7},
			func(x []float64) (Estimate[float64], error) { return FandCylinderNusselt(x[0], x[1]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return FandCylinderNusseltPropagate(v, s, c)
			},
		},
		{
			"PerkinsLeppertCylinderNusselt",
			[]float64{5000.0, 0.7, 1.1},
			func(x []float64) (Estimate[float64], error) { return PerkinsLeppertCylinderNusselt(x[0], x[1], x[2]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return PerkinsLeppertCylinderNusseltPropagate(v, s, c)
			},
		},
		{
			"SanitjaiGoldsteinCylinderNusselt",
			[]float64{5000.0, 0.7},
			func(x []float64) (Estimate[float64], error) { return SanitjaiGoldsteinCylinderNusselt(x[0], x[1]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return SanitjaiGoldsteinCylinderNusseltPropagate(v, s, c)
			},
		},
		{
			"HollandsHorizontalEnclosureNusselt",
			[]float64{100000.0},
			func(x []float64) (Estimate[float64], error) { return HollandsHorizontalEnclosureNusselt(x[0]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return HollandsHorizontalEnclosureNusseltPropagate(v, s, c)
			},
		},
		{
			"GlobeDropkinHorizontalEnclosureNusselt",
			[]float64{100000.0, 0.7},
			func(x []float64) (Estimate[float64], error) {
				return GlobeDropkinHorizontalEnclosureNusselt(x[0], x[1])
			},
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return GlobeDropkinHorizontalEnclosureNusseltPropagate(v, s, c)
			},
		},
		{
			"CattonVerticalEnclosureNusselt",
			[]float64{100000.0, 0.7, 10.0},
			func(x []float64) (Estimate[float64], error) { return CattonVerticalEnclosureNusselt(x[0], x[1], x[2]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return CattonVerticalEnclosureNusseltPropagate(v, s, c)
			},
		},
		{
			"MacgregorEmeryVerticalEnclosureNusselt",
			[]float64{100000.0, 0.7, 10.0},
			func(x []float64) (Estimate[float64], error) {
				return MacgregorEmeryVerticalEnclosureNusselt(x[0], x[1], x[2])
			},
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return MacgregorEmeryVerticalEnclosureNusseltPropagate(v, s, c)
			},
		},
		{
			"StraightFinEfficiencyAdiabaticTip",
			[]float64{1.2},
			func(x []float64) (Estimate[float64], error) { return StraightFinEfficiencyAdiabaticTip(x[0]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return StraightFinEfficiencyAdiabaticTipPropagate(v, s, c)
			},
		},
		{
			"StraightFinEfficiencyConvectiveTip",
			[]float64{1.2, 0.3},
			func(x []float64) (Estimate[float64], error) { return StraightFinEfficiencyConvectiveTip(x[0], x[1]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return StraightFinEfficiencyConvectiveTipPropagate(v, s, c)
			},
		},
		{
			"PinFinEfficiencyAdiabaticTip",
			[]float64{1.2},
			func(x []float64) (Estimate[float64], error) { return PinFinEfficiencyAdiabaticTip(x[0]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return PinFinEfficiencyAdiabaticTipPropagate(v, s, c)
			},
		},
		{
			"PinFinEfficiencyConvectiveTip",
			[]float64{1.2, 0.3},
			func(x []float64) (Estimate[float64], error) { return PinFinEfficiencyConvectiveTip(x[0], x[1]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return PinFinEfficiencyConvectiveTipPropagate(v, s, c)
			},
		},
		{
			"CorrectedFinLength",
			[]float64{0.05, 0.002},
			func(x []float64) (Estimate[float64], error) { return CorrectedFinLength(x[0], x[1]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return CorrectedFinLengthPropagate(v, s, c)
			},
		},
		{
			"OverallSurfaceEfficiency",
			[]float64{0.8, 0.5, 0.6},
			func(x []float64) (Estimate[float64], error) { return OverallSurfaceEfficiency(x[0], x[1], x[2]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return OverallSurfaceEfficiencyPropagate(v, s, c)
			},
		},
		{
			"AnnularFinEfficiencyAdiabaticTip",
			[]float64{0.5, 1.5},
			func(x []float64) (Estimate[float64], error) { return AnnularFinEfficiencyAdiabaticTip(x[0], x[1]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return AnnularFinEfficiencyAdiabaticTipPropagate(v, s, c)
			},
		},
		{
			"AnnularFinEfficiencyConvectiveTip",
			[]float64{0.5, 1.5, 0.3},
			func(x []float64) (Estimate[float64], error) {
				return AnnularFinEfficiencyConvectiveTip(x[0], x[1], x[2])
			},
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return AnnularFinEfficiencyConvectiveTipPropagate(v, s, c)
			},
		},
		{
			"HorizontalPlateUpperHotNusselt",
			[]float64{100000.0},
			func(x []float64) (Estimate[float64], error) { return HorizontalPlateUpperHotNusselt(x[0]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return HorizontalPlateUpperHotNusseltPropagate(v, s, c)
			},
		},
		{
			"HorizontalPlateLowerHotNusselt",
			[]float64{100000.0},
			func(x []float64) (Estimate[float64], error) { return HorizontalPlateLowerHotNusselt(x[0]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return HorizontalPlateLowerHotNusseltPropagate(v, s, c)
			},
		},
		{
			"SiederTateTurbulentNusselt",
			[]float64{5000.0, 0.7, 1.1},
			func(x []float64) (Estimate[float64], error) { return SiederTateTurbulentNusselt(x[0], x[1], x[2]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return SiederTateTurbulentNusseltPropagate(v, s, c)
			},
		},
		{
			"ColburnNusselt",
			[]float64{5000.0, 0.7},
			func(x []float64) (Estimate[float64], error) { return ColburnNusselt(x[0], x[1]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return ColburnNusseltPropagate(v, s, c)
			},
		},
		{
			"PetukhovNusselt",
			[]float64{5000.0, 0.7, 0.03},
			func(x []float64) (Estimate[float64], error) { return PetukhovNusselt(x[0], x[1], x[2]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return PetukhovNusseltPropagate(v, s, c)
			},
		},
		{
			"SebanShimazakiNusselt",
			[]float64{50.0},
			func(x []float64) (Estimate[float64], error) { return SebanShimazakiNusselt(x[0]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return SebanShimazakiNusseltPropagate(v, s, c)
			},
		},
		{
			"SkupinskiNusselt",
			[]float64{50.0},
			func(x []float64) (Estimate[float64], error) { return SkupinskiNusselt(x[0]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return SkupinskiNusseltPropagate(v, s, c)
			},
		},
		{
			"LyonNusselt",
			[]float64{50.0},
			func(x []float64) (Estimate[float64], error) { return LyonNusselt(x[0]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) { return LyonNusseltPropagate(v, s, c) },
		},
		{
			"HausenNusselt",
			[]float64{5000.0, 0.7, 0.05},
			func(x []float64) (Estimate[float64], error) { return HausenNusselt(x[0], x[1], x[2]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return HausenNusseltPropagate(v, s, c)
			},
		},
		{
			"SiederTateLaminarNusselt",
			[]float64{5000.0, 0.7, 0.05, 1.1},
			func(x []float64) (Estimate[float64], error) { return SiederTateLaminarNusselt(x[0], x[1], x[2], x[3]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return SiederTateLaminarNusseltPropagate(v, s, c)
			},
		},
		{
			"VdiLaminarMeanNusseltT",
			[]float64{5000.0, 0.7, 0.05},
			func(x []float64) (Estimate[float64], error) { return VdiLaminarMeanNusseltT(x[0], x[1], x[2]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return VdiLaminarMeanNusseltTPropagate(v, s, c)
			},
		},
		{
			"ShahEntryMeanNusseltT",
			[]float64{5000.0, 0.7, 0.05},
			func(x []float64) (Estimate[float64], error) { return ShahEntryMeanNusseltT(x[0], x[1], x[2]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return ShahEntryMeanNusseltTPropagate(v, s, c)
			},
		},
		{
			"ShahLondonRectangularNusseltT",
			[]float64{0.5},
			func(x []float64) (Estimate[float64], error) { return ShahLondonRectangularNusseltT(x[0]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return ShahLondonRectangularNusseltTPropagate(v, s, c)
			},
		},
		{
			"ShahLondonRectangularNusseltH1",
			[]float64{0.5},
			func(x []float64) (Estimate[float64], error) { return ShahLondonRectangularNusseltH1(x[0]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return ShahLondonRectangularNusseltH1Propagate(v, s, c)
			},
		},
		{
			"RectangularHydraulicDiameter",
			[]float64{0.02, 0.01},
			func(x []float64) (Estimate[float64], error) { return toEst(RectangularHydraulicDiameter(x[0], x[1])) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return RectangularHydraulicDiameterPropagate(v, s, c)
			},
		},
		{
			"DittusBoelterNusselt",
			[]float64{5000.0, 0.7},
			func(x []float64) (Estimate[float64], error) { return DittusBoelterNusselt(x[0], x[1], HeatFlowToFluid) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return DittusBoelterNusseltPropagate(v, s, c, HeatFlowToFluid)
			},
		},
		{
			"GnielinskiNusselt",
			[]float64{5000.0, 0.7, 0.03},
			func(x []float64) (Estimate[float64], error) { return GnielinskiNusselt(x[0], x[1], x[2]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return GnielinskiNusseltPropagate(v, s, c)
			},
		},
		{
			"PetukhovFrictionFactor",
			[]float64{5000.0},
			func(x []float64) (Estimate[float64], error) { return PetukhovFrictionFactor(x[0]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return PetukhovFrictionFactorPropagate(v, s, c)
			},
		},
		{
			"HaalandFrictionFactor",
			[]float64{5000.0, 0.001},
			func(x []float64) (Estimate[float64], error) { return HaalandFrictionFactor(x[0], x[1]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return HaalandFrictionFactorPropagate(v, s, c)
			},
		},
		{
			"SwameeJainFrictionFactor",
			[]float64{5000.0, 0.001},
			func(x []float64) (Estimate[float64], error) { return SwameeJainFrictionFactor(x[0], x[1]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return SwameeJainFrictionFactorPropagate(v, s, c)
			},
		},
		{
			"ColebrookFrictionFactor",
			[]float64{5000.0, 0.001},
			func(x []float64) (Estimate[float64], error) { return ColebrookFrictionFactor(x[0], x[1]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return ColebrookFrictionFactorPropagate(v, s, c)
			},
		},
		{
			"ChurchillChuVerticalPlateNusselt",
			[]float64{100000.0, 0.7},
			func(x []float64) (Estimate[float64], error) { return ChurchillChuVerticalPlateNusselt(x[0], x[1]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return ChurchillChuVerticalPlateNusseltPropagate(v, s, c)
			},
		},
		{
			"ChurchillChuVerticalPlateLaminarNusselt",
			[]float64{100000.0, 0.7},
			func(x []float64) (Estimate[float64], error) {
				return ChurchillChuVerticalPlateLaminarNusselt(x[0], x[1])
			},
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return ChurchillChuVerticalPlateLaminarNusseltPropagate(v, s, c)
			},
		},
		{
			"ChurchillChuHorizontalCylinderNusselt",
			[]float64{100000.0, 0.7},
			func(x []float64) (Estimate[float64], error) { return ChurchillChuHorizontalCylinderNusselt(x[0], x[1]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return ChurchillChuHorizontalCylinderNusseltPropagate(v, s, c)
			},
		},
		{
			"ChurchillSphereNaturalNusselt",
			[]float64{100000.0, 0.7},
			func(x []float64) (Estimate[float64], error) { return ChurchillSphereNaturalNusselt(x[0], x[1]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return ChurchillSphereNaturalNusseltPropagate(v, s, c)
			},
		},
		{
			"MixedConvectionNusselt",
			[]float64{20.0, 10.0, 3.5},
			func(x []float64) (Estimate[float64], error) { return MixedConvectionNusselt(x[0], x[1], x[2], true) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return MixedConvectionNusseltPropagate(v, s, c, true)
			},
		},
		{
			"RichardsonNumber",
			[]float64{1000000.0, 5000.0},
			func(x []float64) (Estimate[float64], error) { return RichardsonNumber(x[0], x[1]) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return RichardsonNumberPropagate(v, s, c)
			},
		},
		{
			"PopielChurchillVerticalCylinderNusselt",
			[]float64{100000.0, 0.7, 1.0},
			func(x []float64) (Estimate[float64], error) {
				return PopielChurchillVerticalCylinderNusselt(x[0], x[1], x[2])
			},
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return PopielChurchillVerticalCylinderNusseltPropagate(v, s, c)
			},
		},
		{
			"KuehnGoldsteinHorizontalCylinderNusselt",
			[]float64{100000.0, 0.7},
			func(x []float64) (Estimate[float64], error) {
				return KuehnGoldsteinHorizontalCylinderNusselt(x[0], x[1])
			},
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return KuehnGoldsteinHorizontalCylinderNusseltPropagate(v, s, c)
			},
		},
		{
			"ZukauskasTubeBankNusselt",
			[]float64{5000.0, 0.7, 0.8, 1.5},
			func(x []float64) (Estimate[float64], error) {
				return ZukauskasTubeBankNusselt(TubeLayoutStaggered, x[0], x[1], x[2], x[3])
			},
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return ZukauskasTubeBankNusseltPropagate(v, s, c, TubeLayoutStaggered)
			},
		},
		{
			"TubeBankMaxVelocityRatio",
			[]float64{2.0, 1.5},
			func(x []float64) (Estimate[float64], error) {
				return TubeBankMaxVelocityRatio(TubeLayoutStaggered, x[0], x[1])
			},
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return TubeBankMaxVelocityRatioPropagate(v, s, c, TubeLayoutStaggered)
			},
		},
	}
	for _, tc := range cases {
		want, err := tc.plain(tc.vals)
		if err != nil {
			t.Fatalf("%s: plain call: %v", tc.name, err)
		}
		sds := make([]float64, len(tc.vals))
		for i, v := range tc.vals {
			sds[i] = 0.01 * v
		}
		ident := make([][]float64, len(sds))
		for i := range ident {
			ident[i] = make([]float64, len(sds))
			ident[i][i] = 1
		}
		got, err := tc.prop(tc.vals, sds, nil)
		if err != nil {
			t.Fatalf("%s: %v", tc.name, err)
		}
		if math.Float64bits(got.Value) != math.Float64bits(want.Value) {
			t.Errorf("%s: nominal bits differ", tc.name)
		}
		if !(got.StdDev > 0) || math.IsInf(got.StdDev, 0) {
			t.Errorf("%s: std dev %v", tc.name, got.StdDev)
		}
		id, err := tc.prop(tc.vals, sds, ident)
		if err != nil || id.StdDev != got.StdDev {
			t.Errorf("%s: identity correlation differs: %v %v", tc.name, err, id.StdDev)
		}
		ex, err := tc.prop(tc.vals, make([]float64, len(sds)), nil)
		if err != nil || ex.StdDev != 0 {
			t.Errorf("%s: exact inputs: %v %v", tc.name, err, ex.StdDev)
		}
		if _, err := tc.prop(tc.vals[:len(tc.vals)-1], sds, nil); err == nil {
			t.Errorf("%s: short slice accepted", tc.name)
		}
	}
}
