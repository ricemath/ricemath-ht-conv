package htconv

import (
	"math"
	"testing"
)

// numericCase is one numerical-gradient function with its plain and Propagate forms.
type numericCase struct {
	name  string
	vals  []float64
	plain func([]float64) (Estimate[float64], error)
	prop  func(v, s []float64, c [][]float64) (Uncertain[float64], error)
}

// numericCases0 lists part 1 of the numerical-gradient cases.
func numericCases0() []numericCase {
	return []numericCase{
		{
			"ConcentricCylindersConductivityRatio",
			[]float64{100000.0, 0.7, 2.0},
			func(x []float64) (Estimate[float64], error) {
				return ConcentricCylindersConductivityRatio(x[0], x[1], x[2])
			},
			ConcentricCylindersConductivityRatioPropagate[float64],
		},
		{
			"ConcentricSpheresConductivityRatio",
			[]float64{100000.0, 0.7, 2.0},
			func(x []float64) (Estimate[float64], error) {
				return ConcentricSpheresConductivityRatio(x[0], x[1], x[2])
			},
			ConcentricSpheresConductivityRatioPropagate[float64],
		},
		{
			"ChurchillBernsteinCylinderNusselt",
			[]float64{5000.0, 0.7},
			func(x []float64) (Estimate[float64], error) { return ChurchillBernsteinCylinderNusselt(x[0], x[1]) },
			ChurchillBernsteinCylinderNusseltPropagate[float64],
		},
		{
			"ZukauskasCylinderNusselt",
			[]float64{5000.0, 0.7, 0.8},
			func(x []float64) (Estimate[float64], error) { return ZukauskasCylinderNusselt(x[0], x[1], x[2]) },
			ZukauskasCylinderNusseltPropagate[float64],
		},
		{
			"WhitakerSphereNusselt",
			[]float64{5000.0, 0.7, 1.1},
			func(x []float64) (Estimate[float64], error) { return WhitakerSphereNusselt(x[0], x[1], x[2]) },
			WhitakerSphereNusseltPropagate[float64],
		},
		{
			"FandCylinderNusselt",
			[]float64{5000.0, 0.7},
			func(x []float64) (Estimate[float64], error) { return FandCylinderNusselt(x[0], x[1]) },
			FandCylinderNusseltPropagate[float64],
		},
	}
}

// numericCases1 lists part 2 of the numerical-gradient cases.
func numericCases1() []numericCase {
	return []numericCase{
		{
			"PerkinsLeppertCylinderNusselt",
			[]float64{5000.0, 0.7, 1.1},
			func(x []float64) (Estimate[float64], error) { return PerkinsLeppertCylinderNusselt(x[0], x[1], x[2]) },
			PerkinsLeppertCylinderNusseltPropagate[float64],
		},
		{
			"SanitjaiGoldsteinCylinderNusselt",
			[]float64{5000.0, 0.7},
			func(x []float64) (Estimate[float64], error) { return SanitjaiGoldsteinCylinderNusselt(x[0], x[1]) },
			SanitjaiGoldsteinCylinderNusseltPropagate[float64],
		},
		{
			"HollandsHorizontalEnclosureNusselt",
			[]float64{100000.0},
			func(x []float64) (Estimate[float64], error) { return HollandsHorizontalEnclosureNusselt(x[0]) },
			HollandsHorizontalEnclosureNusseltPropagate[float64],
		},
		{
			"GlobeDropkinHorizontalEnclosureNusselt",
			[]float64{100000.0, 0.7},
			func(x []float64) (Estimate[float64], error) {
				return GlobeDropkinHorizontalEnclosureNusselt(x[0], x[1])
			},
			GlobeDropkinHorizontalEnclosureNusseltPropagate[float64],
		},
		{
			"CattonVerticalEnclosureNusselt",
			[]float64{100000.0, 0.7, 10.0},
			func(x []float64) (Estimate[float64], error) { return CattonVerticalEnclosureNusselt(x[0], x[1], x[2]) },
			CattonVerticalEnclosureNusseltPropagate[float64],
		},
		{
			"MacgregorEmeryVerticalEnclosureNusselt",
			[]float64{100000.0, 0.7, 10.0},
			func(x []float64) (Estimate[float64], error) {
				return MacgregorEmeryVerticalEnclosureNusselt(x[0], x[1], x[2])
			},
			MacgregorEmeryVerticalEnclosureNusseltPropagate[float64],
		},
	}
}

// numericCases2 lists part 3 of the numerical-gradient cases.
func numericCases2() []numericCase {
	return []numericCase{
		{
			"StraightFinEfficiencyAdiabaticTip",
			[]float64{1.2},
			func(x []float64) (Estimate[float64], error) { return StraightFinEfficiencyAdiabaticTip(x[0]) },
			StraightFinEfficiencyAdiabaticTipPropagate[float64],
		},
		{
			"StraightFinEfficiencyConvectiveTip",
			[]float64{1.2, 0.3},
			func(x []float64) (Estimate[float64], error) { return StraightFinEfficiencyConvectiveTip(x[0], x[1]) },
			StraightFinEfficiencyConvectiveTipPropagate[float64],
		},
		{
			"PinFinEfficiencyAdiabaticTip",
			[]float64{1.2},
			func(x []float64) (Estimate[float64], error) { return PinFinEfficiencyAdiabaticTip(x[0]) },
			PinFinEfficiencyAdiabaticTipPropagate[float64],
		},
		{
			"PinFinEfficiencyConvectiveTip",
			[]float64{1.2, 0.3},
			func(x []float64) (Estimate[float64], error) { return PinFinEfficiencyConvectiveTip(x[0], x[1]) },
			PinFinEfficiencyConvectiveTipPropagate[float64],
		},
		{
			"CorrectedFinLength",
			[]float64{0.05, 0.002},
			func(x []float64) (Estimate[float64], error) { return CorrectedFinLength(x[0], x[1]) },
			CorrectedFinLengthPropagate[float64],
		},
		{
			"OverallSurfaceEfficiency",
			[]float64{0.8, 0.5, 0.6},
			func(x []float64) (Estimate[float64], error) { return OverallSurfaceEfficiency(x[0], x[1], x[2]) },
			OverallSurfaceEfficiencyPropagate[float64],
		},
	}
}

// numericCases3 lists part 4 of the numerical-gradient cases.
func numericCases3() []numericCase {
	return []numericCase{
		{
			"AnnularFinEfficiencyAdiabaticTip",
			[]float64{0.5, 1.5},
			func(x []float64) (Estimate[float64], error) { return AnnularFinEfficiencyAdiabaticTip(x[0], x[1]) },
			AnnularFinEfficiencyAdiabaticTipPropagate[float64],
		},
		{
			"AnnularFinEfficiencyConvectiveTip",
			[]float64{0.5, 1.5, 0.3},
			func(x []float64) (Estimate[float64], error) {
				return AnnularFinEfficiencyConvectiveTip(x[0], x[1], x[2])
			},
			AnnularFinEfficiencyConvectiveTipPropagate[float64],
		},
		{
			"HorizontalPlateUpperHotNusselt",
			[]float64{100000.0},
			func(x []float64) (Estimate[float64], error) { return HorizontalPlateUpperHotNusselt(x[0]) },
			HorizontalPlateUpperHotNusseltPropagate[float64],
		},
		{
			"HorizontalPlateLowerHotNusselt",
			[]float64{100000.0},
			func(x []float64) (Estimate[float64], error) { return HorizontalPlateLowerHotNusselt(x[0]) },
			HorizontalPlateLowerHotNusseltPropagate[float64],
		},
		{
			"SiederTateTurbulentNusselt",
			[]float64{5000.0, 0.7, 1.1},
			func(x []float64) (Estimate[float64], error) { return SiederTateTurbulentNusselt(x[0], x[1], x[2]) },
			SiederTateTurbulentNusseltPropagate[float64],
		},
		{
			"ColburnNusselt",
			[]float64{5000.0, 0.7},
			func(x []float64) (Estimate[float64], error) { return ColburnNusselt(x[0], x[1]) },
			ColburnNusseltPropagate[float64],
		},
	}
}

// numericCases4 lists part 5 of the numerical-gradient cases.
func numericCases4() []numericCase {
	return []numericCase{
		{
			"PetukhovNusselt",
			[]float64{5000.0, 0.7, 0.03},
			func(x []float64) (Estimate[float64], error) { return PetukhovNusselt(x[0], x[1], x[2]) },
			PetukhovNusseltPropagate[float64],
		},
		{
			"SebanShimazakiNusselt",
			[]float64{50.0},
			func(x []float64) (Estimate[float64], error) { return SebanShimazakiNusselt(x[0]) },
			SebanShimazakiNusseltPropagate[float64],
		},
		{
			"SkupinskiNusselt",
			[]float64{50.0},
			func(x []float64) (Estimate[float64], error) { return SkupinskiNusselt(x[0]) },
			SkupinskiNusseltPropagate[float64],
		},
		{
			"LyonNusselt",
			[]float64{50.0},
			func(x []float64) (Estimate[float64], error) { return LyonNusselt(x[0]) },
			LyonNusseltPropagate[float64],
		},
		{
			"HausenNusselt",
			[]float64{5000.0, 0.7, 0.05},
			func(x []float64) (Estimate[float64], error) { return HausenNusselt(x[0], x[1], x[2]) },
			HausenNusseltPropagate[float64],
		},
		{
			"SiederTateLaminarNusselt",
			[]float64{5000.0, 0.7, 0.05, 1.1},
			func(x []float64) (Estimate[float64], error) { return SiederTateLaminarNusselt(x[0], x[1], x[2], x[3]) },
			SiederTateLaminarNusseltPropagate[float64],
		},
	}
}

// numericCases5 lists part 6 of the numerical-gradient cases.
func numericCases5() []numericCase {
	return []numericCase{
		{
			"VdiLaminarMeanNusseltT",
			[]float64{5000.0, 0.7, 0.05},
			func(x []float64) (Estimate[float64], error) { return VdiLaminarMeanNusseltT(x[0], x[1], x[2]) },
			VdiLaminarMeanNusseltTPropagate[float64],
		},
		{
			"ShahEntryMeanNusseltT",
			[]float64{5000.0, 0.7, 0.05},
			func(x []float64) (Estimate[float64], error) { return ShahEntryMeanNusseltT(x[0], x[1], x[2]) },
			ShahEntryMeanNusseltTPropagate[float64],
		},
		{
			"ShahLondonRectangularNusseltT",
			[]float64{0.5},
			func(x []float64) (Estimate[float64], error) { return ShahLondonRectangularNusseltT(x[0]) },
			ShahLondonRectangularNusseltTPropagate[float64],
		},
		{
			"ShahLondonRectangularNusseltH1",
			[]float64{0.5},
			func(x []float64) (Estimate[float64], error) { return ShahLondonRectangularNusseltH1(x[0]) },
			ShahLondonRectangularNusseltH1Propagate[float64],
		},
		{
			"RectangularHydraulicDiameter",
			[]float64{0.02, 0.01},
			func(x []float64) (Estimate[float64], error) { return toEst(RectangularHydraulicDiameter(x[0], x[1])) },
			RectangularHydraulicDiameterPropagate[float64],
		},
		{
			"DittusBoelterNusselt",
			[]float64{5000.0, 0.7},
			func(x []float64) (Estimate[float64], error) { return DittusBoelterNusselt(x[0], x[1], HeatFlowToFluid) },
			func(v, s []float64, c [][]float64) (Uncertain[float64], error) {
				return DittusBoelterNusseltPropagate(v, s, c, HeatFlowToFluid)
			},
		},
	}
}

// numericCases6 lists part 7 of the numerical-gradient cases.
func numericCases6() []numericCase {
	return []numericCase{
		{
			"GnielinskiNusselt",
			[]float64{5000.0, 0.7, 0.03},
			func(x []float64) (Estimate[float64], error) { return GnielinskiNusselt(x[0], x[1], x[2]) },
			GnielinskiNusseltPropagate[float64],
		},
		{
			"PetukhovFrictionFactor",
			[]float64{5000.0},
			func(x []float64) (Estimate[float64], error) { return PetukhovFrictionFactor(x[0]) },
			PetukhovFrictionFactorPropagate[float64],
		},
		{
			"HaalandFrictionFactor",
			[]float64{5000.0, 0.001},
			func(x []float64) (Estimate[float64], error) { return HaalandFrictionFactor(x[0], x[1]) },
			HaalandFrictionFactorPropagate[float64],
		},
		{
			"SwameeJainFrictionFactor",
			[]float64{5000.0, 0.001},
			func(x []float64) (Estimate[float64], error) { return SwameeJainFrictionFactor(x[0], x[1]) },
			SwameeJainFrictionFactorPropagate[float64],
		},
		{
			"ColebrookFrictionFactor",
			[]float64{5000.0, 0.001},
			func(x []float64) (Estimate[float64], error) { return ColebrookFrictionFactor(x[0], x[1]) },
			ColebrookFrictionFactorPropagate[float64],
		},
		{
			"ChurchillChuVerticalPlateNusselt",
			[]float64{100000.0, 0.7},
			func(x []float64) (Estimate[float64], error) { return ChurchillChuVerticalPlateNusselt(x[0], x[1]) },
			ChurchillChuVerticalPlateNusseltPropagate[float64],
		},
	}
}

// numericCases7 lists part 8 of the numerical-gradient cases.
func numericCases7() []numericCase {
	return []numericCase{
		{
			"ChurchillChuVerticalPlateLaminarNusselt",
			[]float64{100000.0, 0.7},
			func(x []float64) (Estimate[float64], error) {
				return ChurchillChuVerticalPlateLaminarNusselt(x[0], x[1])
			},
			ChurchillChuVerticalPlateLaminarNusseltPropagate[float64],
		},
		{
			"ChurchillChuHorizontalCylinderNusselt",
			[]float64{100000.0, 0.7},
			func(x []float64) (Estimate[float64], error) { return ChurchillChuHorizontalCylinderNusselt(x[0], x[1]) },
			ChurchillChuHorizontalCylinderNusseltPropagate[float64],
		},
		{
			"ChurchillSphereNaturalNusselt",
			[]float64{100000.0, 0.7},
			func(x []float64) (Estimate[float64], error) { return ChurchillSphereNaturalNusselt(x[0], x[1]) },
			ChurchillSphereNaturalNusseltPropagate[float64],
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
			RichardsonNumberPropagate[float64],
		},
		{
			"PopielChurchillVerticalCylinderNusselt",
			[]float64{100000.0, 0.7, 1.0},
			func(x []float64) (Estimate[float64], error) {
				return PopielChurchillVerticalCylinderNusselt(x[0], x[1], x[2])
			},
			PopielChurchillVerticalCylinderNusseltPropagate[float64],
		},
	}
}

// numericCases8 lists part 9 of the numerical-gradient cases.
func numericCases8() []numericCase {
	return []numericCase{
		{
			"KuehnGoldsteinHorizontalCylinderNusselt",
			[]float64{100000.0, 0.7},
			func(x []float64) (Estimate[float64], error) {
				return KuehnGoldsteinHorizontalCylinderNusselt(x[0], x[1])
			},
			KuehnGoldsteinHorizontalCylinderNusseltPropagate[float64],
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
}

// Given valid inputs for each numerical-gradient function, when the plain, U and Propagate forms run, then nominal bits agree, omitted and identity correlation agree and exact inputs give zero standard deviation.
func TestNumericUncertainForms(t *testing.T) {
	var cases []numericCase
	cases = append(cases, numericCases0()...)
	cases = append(cases, numericCases1()...)
	cases = append(cases, numericCases2()...)
	cases = append(cases, numericCases3()...)
	cases = append(cases, numericCases4()...)
	cases = append(cases, numericCases5()...)
	cases = append(cases, numericCases6()...)
	cases = append(cases, numericCases7()...)
	cases = append(cases, numericCases8()...)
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

// Given a smooth function with a known derivative, when numGrad runs, then each slope agrees to 1e-9.
func TestNumGradKnownSlopes(t *testing.T) {
	f := func(x []float64) (Estimate[float64], error) {
		return Estimate[float64]{Value: x[0] * x[0] * math.Sin(x[1])}, nil
	}
	g := numGrad([]float64{3, 0.7}, f)
	for i, w := range []float64{6 * math.Sin(0.7), 9 * math.Cos(0.7)} {
		if math.Abs(g[i]-w) > 1e-9*math.Abs(w) {
			t.Errorf("slope %d = %v, want %v", i, g[i], w)
		}
	}
}
