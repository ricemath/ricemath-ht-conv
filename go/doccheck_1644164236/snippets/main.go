package main

import (
	"errors"
	"fmt"

	htconv "ricemath.com/ht-conv"
)

var _ = errors.Is

func ex0() {
water := htconv.Saturation[float64]{LiquidDensity: 960, VapourDensity: 0.5, LiquidViscosity: 0.000244140625,
	LiquidConductivity: 0.625, LiquidHeatCapacity: 4224, LatentHeat: 2257000, SurfaceTension: 0.0625}
q, err := htconv.RohsenowHeatFlux(water, 9.81, 0.013, 1.0, 10.0)
fmt.Printf("%.12g %v\n", q.Value, err)
}

func ex1() {
estimate, err := htconv.ConcentricCylindersConductivityRatio(100000.0, 0.7, 2.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex2() {
estimate, err := htconv.ConcentricSpheresConductivityRatio(100000.0, 0.7, 2.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex3() {
estimate, err := htconv.ChurchillBernsteinCylinderNusselt(10000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex4() {
estimate, err := htconv.ZukauskasCylinderNusselt(10000.0, 0.7, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex5() {
estimate, err := htconv.WhitakerSphereNusselt(10000.0, 0.7, 1.1)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex6() {
estimate, err := htconv.FandCylinderNusselt(1000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex7() {
estimate, err := htconv.PerkinsLeppertCylinderNusselt(10000.0, 0.7, 1.1)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex8() {
estimate, err := htconv.SanitjaiGoldsteinCylinderNusselt(10000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex9() {
estimate, err := htconv.HollandsHorizontalEnclosureNusselt(100000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex10() {
estimate, err := htconv.GlobeDropkinHorizontalEnclosureNusselt(100000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex11() {
estimate, err := htconv.CattonVerticalEnclosureNusselt(100000.0, 0.7, 10.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex12() {
estimate, err := htconv.MacgregorEmeryVerticalEnclosureNusselt(100000.0, 0.7, 10.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex13() {
estimate, err := htconv.FlatPlateLaminarLocalNusselt(50000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex14() {
estimate, err := htconv.FlatPlateLaminarAverageNusselt(50000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex15() {
estimate, err := htconv.FlatPlateTurbulentLocalNusselt(1000000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex16() {
estimate, err := htconv.FlatPlateMixedAverageNusselt(1000000.0, 0.7, 500000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex17() {
estimate, err := htconv.ChurchillOzoeFlatPlateLocalNusselt(100000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex18() {
estimate, err := htconv.FlatPlateLaminarHeatFluxLocalNusselt(50000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex19() {
estimate, err := htconv.FlatPlateTurbulentHeatFluxLocalNusselt(1000000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex20() {
estimate, err := htconv.ChurchillOzoeHeatFluxLocalNusselt(100000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex21() {
value, err := htconv.UnheatedStartLaminarFactor(0.5)
fmt.Println(value, err)
}

func ex22() {
value, err := htconv.UnheatedStartTurbulentFactor(0.5)
fmt.Println(value, err)
}

func ex23() {
estimate, err := htconv.HorizontalPlateUpperHotNusselt(1000000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex24() {
estimate, err := htconv.HorizontalPlateLowerHotNusselt(1000000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex25() {
estimate, err := htconv.SiederTateTurbulentNusselt(50000.0, 5.0, 1.1)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex26() {
estimate, err := htconv.ColburnNusselt(50000.0, 5.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex27() {
estimate, err := htconv.PetukhovNusselt(50000.0, 5.0, 0.021)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex28() {
estimate, err := htconv.SebanShimazakiNusselt(1000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex29() {
estimate, err := htconv.SkupinskiNusselt(1000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex30() {
estimate, err := htconv.LyonNusselt(1000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex31() {
estimate, err := htconv.HausenNusselt(1000.0, 5.0, 0.01)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex32() {
estimate, err := htconv.SiederTateLaminarNusselt(1000.0, 5.0, 0.01, 1.1)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex33() {
estimate, err := htconv.VdiLaminarMeanNusseltT(1000.0, 5.0, 0.01)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex34() {
estimate, err := htconv.ShahEntryMeanNusseltT(1000.0, 5.0, 0.01)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex35() {
estimate, err := htconv.ShahLondonRectangularNusseltT(0.5)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex36() {
estimate, err := htconv.ShahLondonRectangularNusseltH1(0.5)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex37() {
value, err := htconv.RectangularHydraulicDiameter(0.2, 0.1)
fmt.Println(value, err)
}

func ex38() {
estimate, err := htconv.DittusBoelterNusselt(50000.0, 0.7, htconv.HeatFlowToFluid)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex39() {
estimate, err := htconv.GnielinskiNusselt(10000.0, 5.0, 0.03)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex40() {
estimate, err := htconv.PetukhovFrictionFactor(50000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex41() {
estimate, err := htconv.HaalandFrictionFactor(50000.0, 0.001)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex42() {
estimate, err := htconv.SwameeJainFrictionFactor(50000.0, 0.001)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex43() {
estimate, err := htconv.ColebrookFrictionFactor(50000.0, 0.001)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex44() {
estimate, err := htconv.ChurchillChuVerticalPlateNusselt(1000000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex45() {
estimate, err := htconv.ChurchillChuVerticalPlateLaminarNusselt(1000000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex46() {
estimate, err := htconv.ChurchillChuHorizontalCylinderNusselt(1000000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex47() {
estimate, err := htconv.ChurchillSphereNaturalNusselt(1000000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex48() {
estimate, err := htconv.MixedConvectionNusselt(20.0, 10.0, 3.0, true)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex49() {
estimate, err := htconv.RichardsonNumber(1000000.0, 1000.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex50() {
estimate, err := htconv.PopielChurchillVerticalCylinderNusselt(1000000.0, 0.7, 5.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex51() {
estimate, err := htconv.KuehnGoldsteinHorizontalCylinderNusselt(1000000.0, 0.7)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex52() {
estimate, err := htconv.ZukauskasTubeBankNusselt(htconv.TubeLayoutStaggered, 10000.0, 0.7, 0.7, 1.0)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex53() {
estimate, err := htconv.ZukauskasRowCorrection[float64](htconv.TubeLayoutStaggered, 10)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex54() {
estimate, err := htconv.TubeBankMaxVelocityRatio(htconv.TubeLayoutStaggered, 1.5, 1.2)
fmt.Printf("%.10g %q %v\n", estimate.Value, estimate.OutOfRange, err)
}

func ex55() {
estimate, _ := htconv.HorizontalPlateUpperHotNusselt(1.0)
fmt.Println(estimate.InRange())
}

func ex56() {
estimate, _ := htconv.HorizontalPlateUpperHotNusselt(1.0)
value, err := estimate.Checked()
fmt.Println(value, err, errors.Is(err, htconv.ErrOutOfRange))
}

func ex57() {
value, err := htconv.StraightFinEfficiencyAdiabaticTip(1.0)
fmt.Printf("%.12g %v\n", value.Value, err)
}

func ex58() {
value, err := htconv.StraightFinEfficiencyConvectiveTip(1.0, 0.125)
fmt.Printf("%.12g %v\n", value.Value, err)
}

func ex59() {
value, err := htconv.PinFinEfficiencyAdiabaticTip(1.0)
fmt.Printf("%.12g %v\n", value.Value, err)
}

func ex60() {
value, err := htconv.PinFinEfficiencyConvectiveTip(1.0, 0.125)
fmt.Printf("%.12g %v\n", value.Value, err)
}

func ex61() {
value, err := htconv.CorrectedFinLength(0.02, 0.001)
fmt.Printf("%.12g %v\n", value.Value, err)
}

func ex62() {
value, err := htconv.OverallSurfaceEfficiency(0.8, 0.75, 1.0)
fmt.Printf("%.12g %v\n", value.Value, err)
}

func ex63() {
value, err := htconv.AnnularFinEfficiencyAdiabaticTip(1.0, 2.0)
fmt.Printf("%.12g %v\n", value.Value, err)
}

func ex64() {
value, err := htconv.AnnularFinEfficiencyConvectiveTip(1.0, 2.0, 0.125)
fmt.Printf("%.12g %v\n", value.Value, err)
}

func main() {
	fmt.Println("=== 0")
	ex0()
	fmt.Println("=== 1")
	ex1()
	fmt.Println("=== 2")
	ex2()
	fmt.Println("=== 3")
	ex3()
	fmt.Println("=== 4")
	ex4()
	fmt.Println("=== 5")
	ex5()
	fmt.Println("=== 6")
	ex6()
	fmt.Println("=== 7")
	ex7()
	fmt.Println("=== 8")
	ex8()
	fmt.Println("=== 9")
	ex9()
	fmt.Println("=== 10")
	ex10()
	fmt.Println("=== 11")
	ex11()
	fmt.Println("=== 12")
	ex12()
	fmt.Println("=== 13")
	ex13()
	fmt.Println("=== 14")
	ex14()
	fmt.Println("=== 15")
	ex15()
	fmt.Println("=== 16")
	ex16()
	fmt.Println("=== 17")
	ex17()
	fmt.Println("=== 18")
	ex18()
	fmt.Println("=== 19")
	ex19()
	fmt.Println("=== 20")
	ex20()
	fmt.Println("=== 21")
	ex21()
	fmt.Println("=== 22")
	ex22()
	fmt.Println("=== 23")
	ex23()
	fmt.Println("=== 24")
	ex24()
	fmt.Println("=== 25")
	ex25()
	fmt.Println("=== 26")
	ex26()
	fmt.Println("=== 27")
	ex27()
	fmt.Println("=== 28")
	ex28()
	fmt.Println("=== 29")
	ex29()
	fmt.Println("=== 30")
	ex30()
	fmt.Println("=== 31")
	ex31()
	fmt.Println("=== 32")
	ex32()
	fmt.Println("=== 33")
	ex33()
	fmt.Println("=== 34")
	ex34()
	fmt.Println("=== 35")
	ex35()
	fmt.Println("=== 36")
	ex36()
	fmt.Println("=== 37")
	ex37()
	fmt.Println("=== 38")
	ex38()
	fmt.Println("=== 39")
	ex39()
	fmt.Println("=== 40")
	ex40()
	fmt.Println("=== 41")
	ex41()
	fmt.Println("=== 42")
	ex42()
	fmt.Println("=== 43")
	ex43()
	fmt.Println("=== 44")
	ex44()
	fmt.Println("=== 45")
	ex45()
	fmt.Println("=== 46")
	ex46()
	fmt.Println("=== 47")
	ex47()
	fmt.Println("=== 48")
	ex48()
	fmt.Println("=== 49")
	ex49()
	fmt.Println("=== 50")
	ex50()
	fmt.Println("=== 51")
	ex51()
	fmt.Println("=== 52")
	ex52()
	fmt.Println("=== 53")
	ex53()
	fmt.Println("=== 54")
	ex54()
	fmt.Println("=== 55")
	ex55()
	fmt.Println("=== 56")
	ex56()
	fmt.Println("=== 57")
	ex57()
	fmt.Println("=== 58")
	ex58()
	fmt.Println("=== 59")
	ex59()
	fmt.Println("=== 60")
	ex60()
	fmt.Println("=== 61")
	ex61()
	fmt.Println("=== 62")
	ex62()
	fmt.Println("=== 63")
	ex63()
	fmt.Println("=== 64")
	ex64()
}
