package htconv

// Numerical-gradient U and Propagate forms: see numCall in uncertain_calls.go.

// ConcentricCylindersConductivityRatioU is ConcentricCylindersConductivityRatio for inputs with a standard deviation.
func ConcentricCylindersConductivityRatioU[T Float](ra, pr, diameterRatio Measured[T]) (Uncertain[T], error) {
	return ConcentricCylindersConductivityRatioPropagate([]T{ra.Value, pr.Value, diameterRatio.Value}, []T{ra.StdDev, pr.StdDev, diameterRatio.StdDev}, nil)
}

// ConcentricCylindersConductivityRatioPropagate is the slice form of ConcentricCylindersConductivityRatioU.
func ConcentricCylindersConductivityRatioPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ra", "pr", "diameter_ratio"}, values, stdDevs, correlation,
		func() (Estimate[T], error) {
			return ConcentricCylindersConductivityRatio(values[0], values[1], values[2])
		},
		func(x []float64) (Estimate[float64], error) {
			return ConcentricCylindersConductivityRatio(x[0], x[1], x[2])
		})
}

// ConcentricSpheresConductivityRatioU is ConcentricSpheresConductivityRatio for inputs with a standard deviation.
func ConcentricSpheresConductivityRatioU[T Float](ra, pr, diameterRatio Measured[T]) (Uncertain[T], error) {
	return ConcentricSpheresConductivityRatioPropagate([]T{ra.Value, pr.Value, diameterRatio.Value}, []T{ra.StdDev, pr.StdDev, diameterRatio.StdDev}, nil)
}

// ConcentricSpheresConductivityRatioPropagate is the slice form of ConcentricSpheresConductivityRatioU.
func ConcentricSpheresConductivityRatioPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ra", "pr", "diameter_ratio"}, values, stdDevs, correlation,
		func() (Estimate[T], error) {
			return ConcentricSpheresConductivityRatio(values[0], values[1], values[2])
		},
		func(x []float64) (Estimate[float64], error) {
			return ConcentricSpheresConductivityRatio(x[0], x[1], x[2])
		})
}

// ChurchillBernsteinCylinderNusseltU is ChurchillBernsteinCylinderNusselt for inputs with a standard deviation.
func ChurchillBernsteinCylinderNusseltU[T Float](re, pr Measured[T]) (Uncertain[T], error) {
	return ChurchillBernsteinCylinderNusseltPropagate([]T{re.Value, pr.Value}, []T{re.StdDev, pr.StdDev}, nil)
}

// ChurchillBernsteinCylinderNusseltPropagate is the slice form of ChurchillBernsteinCylinderNusseltU.
func ChurchillBernsteinCylinderNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "pr"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return ChurchillBernsteinCylinderNusselt(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) { return ChurchillBernsteinCylinderNusselt(x[0], x[1]) })
}

// ZukauskasCylinderNusseltU is ZukauskasCylinderNusselt for inputs with a standard deviation.
func ZukauskasCylinderNusseltU[T Float](re, pr, prWall Measured[T]) (Uncertain[T], error) {
	return ZukauskasCylinderNusseltPropagate([]T{re.Value, pr.Value, prWall.Value}, []T{re.StdDev, pr.StdDev, prWall.StdDev}, nil)
}

// ZukauskasCylinderNusseltPropagate is the slice form of ZukauskasCylinderNusseltU.
func ZukauskasCylinderNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "pr", "pr_wall"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return ZukauskasCylinderNusselt(values[0], values[1], values[2]) },
		func(x []float64) (Estimate[float64], error) { return ZukauskasCylinderNusselt(x[0], x[1], x[2]) })
}

// WhitakerSphereNusseltU is WhitakerSphereNusselt for inputs with a standard deviation.
func WhitakerSphereNusseltU[T Float](re, pr, viscosityRatio Measured[T]) (Uncertain[T], error) {
	return WhitakerSphereNusseltPropagate([]T{re.Value, pr.Value, viscosityRatio.Value}, []T{re.StdDev, pr.StdDev, viscosityRatio.StdDev}, nil)
}

// WhitakerSphereNusseltPropagate is the slice form of WhitakerSphereNusseltU.
func WhitakerSphereNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "pr", "viscosity_ratio"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return WhitakerSphereNusselt(values[0], values[1], values[2]) },
		func(x []float64) (Estimate[float64], error) { return WhitakerSphereNusselt(x[0], x[1], x[2]) })
}

// FandCylinderNusseltU is FandCylinderNusselt for inputs with a standard deviation.
func FandCylinderNusseltU[T Float](re, pr Measured[T]) (Uncertain[T], error) {
	return FandCylinderNusseltPropagate([]T{re.Value, pr.Value}, []T{re.StdDev, pr.StdDev}, nil)
}

// FandCylinderNusseltPropagate is the slice form of FandCylinderNusseltU.
func FandCylinderNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "pr"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return FandCylinderNusselt(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) { return FandCylinderNusselt(x[0], x[1]) })
}

// PerkinsLeppertCylinderNusseltU is PerkinsLeppertCylinderNusselt for inputs with a standard deviation.
func PerkinsLeppertCylinderNusseltU[T Float](re, pr, viscosityRatio Measured[T]) (Uncertain[T], error) {
	return PerkinsLeppertCylinderNusseltPropagate([]T{re.Value, pr.Value, viscosityRatio.Value}, []T{re.StdDev, pr.StdDev, viscosityRatio.StdDev}, nil)
}

// PerkinsLeppertCylinderNusseltPropagate is the slice form of PerkinsLeppertCylinderNusseltU.
func PerkinsLeppertCylinderNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "pr", "viscosity_ratio"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return PerkinsLeppertCylinderNusselt(values[0], values[1], values[2]) },
		func(x []float64) (Estimate[float64], error) { return PerkinsLeppertCylinderNusselt(x[0], x[1], x[2]) })
}

// SanitjaiGoldsteinCylinderNusseltU is SanitjaiGoldsteinCylinderNusselt for inputs with a standard deviation.
func SanitjaiGoldsteinCylinderNusseltU[T Float](re, pr Measured[T]) (Uncertain[T], error) {
	return SanitjaiGoldsteinCylinderNusseltPropagate([]T{re.Value, pr.Value}, []T{re.StdDev, pr.StdDev}, nil)
}

// SanitjaiGoldsteinCylinderNusseltPropagate is the slice form of SanitjaiGoldsteinCylinderNusseltU.
func SanitjaiGoldsteinCylinderNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "pr"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return SanitjaiGoldsteinCylinderNusselt(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) { return SanitjaiGoldsteinCylinderNusselt(x[0], x[1]) })
}

// HollandsHorizontalEnclosureNusseltU is HollandsHorizontalEnclosureNusselt for inputs with a standard deviation.
func HollandsHorizontalEnclosureNusseltU[T Float](ra Measured[T]) (Uncertain[T], error) {
	return HollandsHorizontalEnclosureNusseltPropagate([]T{ra.Value}, []T{ra.StdDev}, nil)
}

// HollandsHorizontalEnclosureNusseltPropagate is the slice form of HollandsHorizontalEnclosureNusseltU.
func HollandsHorizontalEnclosureNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 1 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ra"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return HollandsHorizontalEnclosureNusselt(values[0]) },
		func(x []float64) (Estimate[float64], error) { return HollandsHorizontalEnclosureNusselt(x[0]) })
}

// GlobeDropkinHorizontalEnclosureNusseltU is GlobeDropkinHorizontalEnclosureNusselt for inputs with a standard deviation.
func GlobeDropkinHorizontalEnclosureNusseltU[T Float](ra, pr Measured[T]) (Uncertain[T], error) {
	return GlobeDropkinHorizontalEnclosureNusseltPropagate([]T{ra.Value, pr.Value}, []T{ra.StdDev, pr.StdDev}, nil)
}

// GlobeDropkinHorizontalEnclosureNusseltPropagate is the slice form of GlobeDropkinHorizontalEnclosureNusseltU.
func GlobeDropkinHorizontalEnclosureNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ra", "pr"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return GlobeDropkinHorizontalEnclosureNusselt(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) {
			return GlobeDropkinHorizontalEnclosureNusselt(x[0], x[1])
		})
}

// CattonVerticalEnclosureNusseltU is CattonVerticalEnclosureNusselt for inputs with a standard deviation.
func CattonVerticalEnclosureNusseltU[T Float](ra, pr, hOverL Measured[T]) (Uncertain[T], error) {
	return CattonVerticalEnclosureNusseltPropagate([]T{ra.Value, pr.Value, hOverL.Value}, []T{ra.StdDev, pr.StdDev, hOverL.StdDev}, nil)
}

// CattonVerticalEnclosureNusseltPropagate is the slice form of CattonVerticalEnclosureNusseltU.
func CattonVerticalEnclosureNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ra", "pr", "h_over_l"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return CattonVerticalEnclosureNusselt(values[0], values[1], values[2]) },
		func(x []float64) (Estimate[float64], error) { return CattonVerticalEnclosureNusselt(x[0], x[1], x[2]) })
}

// MacgregorEmeryVerticalEnclosureNusseltU is MacgregorEmeryVerticalEnclosureNusselt for inputs with a standard deviation.
func MacgregorEmeryVerticalEnclosureNusseltU[T Float](ra, pr, hOverL Measured[T]) (Uncertain[T], error) {
	return MacgregorEmeryVerticalEnclosureNusseltPropagate([]T{ra.Value, pr.Value, hOverL.Value}, []T{ra.StdDev, pr.StdDev, hOverL.StdDev}, nil)
}

// MacgregorEmeryVerticalEnclosureNusseltPropagate is the slice form of MacgregorEmeryVerticalEnclosureNusseltU.
func MacgregorEmeryVerticalEnclosureNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ra", "pr", "h_over_l"}, values, stdDevs, correlation,
		func() (Estimate[T], error) {
			return MacgregorEmeryVerticalEnclosureNusselt(values[0], values[1], values[2])
		},
		func(x []float64) (Estimate[float64], error) {
			return MacgregorEmeryVerticalEnclosureNusselt(x[0], x[1], x[2])
		})
}

// StraightFinEfficiencyAdiabaticTipU is StraightFinEfficiencyAdiabaticTip for inputs with a standard deviation.
func StraightFinEfficiencyAdiabaticTipU[T Float](ml Measured[T]) (Uncertain[T], error) {
	return StraightFinEfficiencyAdiabaticTipPropagate([]T{ml.Value}, []T{ml.StdDev}, nil)
}

// StraightFinEfficiencyAdiabaticTipPropagate is the slice form of StraightFinEfficiencyAdiabaticTipU.
func StraightFinEfficiencyAdiabaticTipPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 1 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ml"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return StraightFinEfficiencyAdiabaticTip(values[0]) },
		func(x []float64) (Estimate[float64], error) { return StraightFinEfficiencyAdiabaticTip(x[0]) })
}

// StraightFinEfficiencyConvectiveTipU is StraightFinEfficiencyConvectiveTip for inputs with a standard deviation.
func StraightFinEfficiencyConvectiveTipU[T Float](ml, tipParameter Measured[T]) (Uncertain[T], error) {
	return StraightFinEfficiencyConvectiveTipPropagate([]T{ml.Value, tipParameter.Value}, []T{ml.StdDev, tipParameter.StdDev}, nil)
}

// StraightFinEfficiencyConvectiveTipPropagate is the slice form of StraightFinEfficiencyConvectiveTipU.
func StraightFinEfficiencyConvectiveTipPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ml", "tip_parameter"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return StraightFinEfficiencyConvectiveTip(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) { return StraightFinEfficiencyConvectiveTip(x[0], x[1]) })
}

// PinFinEfficiencyAdiabaticTipU is PinFinEfficiencyAdiabaticTip for inputs with a standard deviation.
func PinFinEfficiencyAdiabaticTipU[T Float](ml Measured[T]) (Uncertain[T], error) {
	return PinFinEfficiencyAdiabaticTipPropagate([]T{ml.Value}, []T{ml.StdDev}, nil)
}

// PinFinEfficiencyAdiabaticTipPropagate is the slice form of PinFinEfficiencyAdiabaticTipU.
func PinFinEfficiencyAdiabaticTipPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 1 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ml"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return PinFinEfficiencyAdiabaticTip(values[0]) },
		func(x []float64) (Estimate[float64], error) { return PinFinEfficiencyAdiabaticTip(x[0]) })
}

// PinFinEfficiencyConvectiveTipU is PinFinEfficiencyConvectiveTip for inputs with a standard deviation.
func PinFinEfficiencyConvectiveTipU[T Float](ml, tipParameter Measured[T]) (Uncertain[T], error) {
	return PinFinEfficiencyConvectiveTipPropagate([]T{ml.Value, tipParameter.Value}, []T{ml.StdDev, tipParameter.StdDev}, nil)
}

// PinFinEfficiencyConvectiveTipPropagate is the slice form of PinFinEfficiencyConvectiveTipU.
func PinFinEfficiencyConvectiveTipPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ml", "tip_parameter"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return PinFinEfficiencyConvectiveTip(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) { return PinFinEfficiencyConvectiveTip(x[0], x[1]) })
}

// CorrectedFinLengthU is CorrectedFinLength for inputs with a standard deviation.
func CorrectedFinLengthU[T Float](length, areaOverPerimeter Measured[T]) (Uncertain[T], error) {
	return CorrectedFinLengthPropagate([]T{length.Value, areaOverPerimeter.Value}, []T{length.StdDev, areaOverPerimeter.StdDev}, nil)
}

// CorrectedFinLengthPropagate is the slice form of CorrectedFinLengthU.
func CorrectedFinLengthPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"length", "area_over_perimeter"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return CorrectedFinLength(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) { return CorrectedFinLength(x[0], x[1]) })
}

// OverallSurfaceEfficiencyU is OverallSurfaceEfficiency for inputs with a standard deviation.
func OverallSurfaceEfficiencyU[T Float](finEfficiency, finArea, totalArea Measured[T]) (Uncertain[T], error) {
	return OverallSurfaceEfficiencyPropagate([]T{finEfficiency.Value, finArea.Value, totalArea.Value}, []T{finEfficiency.StdDev, finArea.StdDev, totalArea.StdDev}, nil)
}

// OverallSurfaceEfficiencyPropagate is the slice form of OverallSurfaceEfficiencyU.
func OverallSurfaceEfficiencyPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"fin_efficiency", "fin_area", "total_area"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return OverallSurfaceEfficiency(values[0], values[1], values[2]) },
		func(x []float64) (Estimate[float64], error) { return OverallSurfaceEfficiency(x[0], x[1], x[2]) })
}

// AnnularFinEfficiencyAdiabaticTipU is AnnularFinEfficiencyAdiabaticTip for inputs with a standard deviation.
func AnnularFinEfficiencyAdiabaticTipU[T Float](innerMr, outerMr Measured[T]) (Uncertain[T], error) {
	return AnnularFinEfficiencyAdiabaticTipPropagate([]T{innerMr.Value, outerMr.Value}, []T{innerMr.StdDev, outerMr.StdDev}, nil)
}

// AnnularFinEfficiencyAdiabaticTipPropagate is the slice form of AnnularFinEfficiencyAdiabaticTipU.
func AnnularFinEfficiencyAdiabaticTipPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"inner_mr", "outer_mr"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return AnnularFinEfficiencyAdiabaticTip(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) { return AnnularFinEfficiencyAdiabaticTip(x[0], x[1]) })
}

// AnnularFinEfficiencyConvectiveTipU is AnnularFinEfficiencyConvectiveTip for inputs with a standard deviation.
func AnnularFinEfficiencyConvectiveTipU[T Float](innerMr, outerMr, tipParameter Measured[T]) (Uncertain[T], error) {
	return AnnularFinEfficiencyConvectiveTipPropagate([]T{innerMr.Value, outerMr.Value, tipParameter.Value}, []T{innerMr.StdDev, outerMr.StdDev, tipParameter.StdDev}, nil)
}

// AnnularFinEfficiencyConvectiveTipPropagate is the slice form of AnnularFinEfficiencyConvectiveTipU.
func AnnularFinEfficiencyConvectiveTipPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"inner_mr", "outer_mr", "tip_parameter"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return AnnularFinEfficiencyConvectiveTip(values[0], values[1], values[2]) },
		func(x []float64) (Estimate[float64], error) {
			return AnnularFinEfficiencyConvectiveTip(x[0], x[1], x[2])
		})
}

// HorizontalPlateUpperHotNusseltU is HorizontalPlateUpperHotNusselt for inputs with a standard deviation.
func HorizontalPlateUpperHotNusseltU[T Float](ra Measured[T]) (Uncertain[T], error) {
	return HorizontalPlateUpperHotNusseltPropagate([]T{ra.Value}, []T{ra.StdDev}, nil)
}

// HorizontalPlateUpperHotNusseltPropagate is the slice form of HorizontalPlateUpperHotNusseltU.
func HorizontalPlateUpperHotNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 1 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ra"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return HorizontalPlateUpperHotNusselt(values[0]) },
		func(x []float64) (Estimate[float64], error) { return HorizontalPlateUpperHotNusselt(x[0]) })
}

// HorizontalPlateLowerHotNusseltU is HorizontalPlateLowerHotNusselt for inputs with a standard deviation.
func HorizontalPlateLowerHotNusseltU[T Float](ra Measured[T]) (Uncertain[T], error) {
	return HorizontalPlateLowerHotNusseltPropagate([]T{ra.Value}, []T{ra.StdDev}, nil)
}

// HorizontalPlateLowerHotNusseltPropagate is the slice form of HorizontalPlateLowerHotNusseltU.
func HorizontalPlateLowerHotNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 1 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ra"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return HorizontalPlateLowerHotNusselt(values[0]) },
		func(x []float64) (Estimate[float64], error) { return HorizontalPlateLowerHotNusselt(x[0]) })
}

// SiederTateTurbulentNusseltU is SiederTateTurbulentNusselt for inputs with a standard deviation.
func SiederTateTurbulentNusseltU[T Float](re, pr, viscosityRatio Measured[T]) (Uncertain[T], error) {
	return SiederTateTurbulentNusseltPropagate([]T{re.Value, pr.Value, viscosityRatio.Value}, []T{re.StdDev, pr.StdDev, viscosityRatio.StdDev}, nil)
}

// SiederTateTurbulentNusseltPropagate is the slice form of SiederTateTurbulentNusseltU.
func SiederTateTurbulentNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "pr", "viscosity_ratio"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return SiederTateTurbulentNusselt(values[0], values[1], values[2]) },
		func(x []float64) (Estimate[float64], error) { return SiederTateTurbulentNusselt(x[0], x[1], x[2]) })
}

// ColburnNusseltU is ColburnNusselt for inputs with a standard deviation.
func ColburnNusseltU[T Float](re, pr Measured[T]) (Uncertain[T], error) {
	return ColburnNusseltPropagate([]T{re.Value, pr.Value}, []T{re.StdDev, pr.StdDev}, nil)
}

// ColburnNusseltPropagate is the slice form of ColburnNusseltU.
func ColburnNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "pr"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return ColburnNusselt(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) { return ColburnNusselt(x[0], x[1]) })
}

// PetukhovNusseltU is PetukhovNusselt for inputs with a standard deviation.
func PetukhovNusseltU[T Float](re, pr, fd Measured[T]) (Uncertain[T], error) {
	return PetukhovNusseltPropagate([]T{re.Value, pr.Value, fd.Value}, []T{re.StdDev, pr.StdDev, fd.StdDev}, nil)
}

// PetukhovNusseltPropagate is the slice form of PetukhovNusseltU.
func PetukhovNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "pr", "fd"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return PetukhovNusselt(values[0], values[1], values[2]) },
		func(x []float64) (Estimate[float64], error) { return PetukhovNusselt(x[0], x[1], x[2]) })
}

// SebanShimazakiNusseltU is SebanShimazakiNusselt for inputs with a standard deviation.
func SebanShimazakiNusseltU[T Float](pe Measured[T]) (Uncertain[T], error) {
	return SebanShimazakiNusseltPropagate([]T{pe.Value}, []T{pe.StdDev}, nil)
}

// SebanShimazakiNusseltPropagate is the slice form of SebanShimazakiNusseltU.
func SebanShimazakiNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 1 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"pe"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return SebanShimazakiNusselt(values[0]) },
		func(x []float64) (Estimate[float64], error) { return SebanShimazakiNusselt(x[0]) })
}

// SkupinskiNusseltU is SkupinskiNusselt for inputs with a standard deviation.
func SkupinskiNusseltU[T Float](pe Measured[T]) (Uncertain[T], error) {
	return SkupinskiNusseltPropagate([]T{pe.Value}, []T{pe.StdDev}, nil)
}

// SkupinskiNusseltPropagate is the slice form of SkupinskiNusseltU.
func SkupinskiNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 1 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"pe"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return SkupinskiNusselt(values[0]) },
		func(x []float64) (Estimate[float64], error) { return SkupinskiNusselt(x[0]) })
}

// LyonNusseltU is LyonNusselt for inputs with a standard deviation.
func LyonNusseltU[T Float](pe Measured[T]) (Uncertain[T], error) {
	return LyonNusseltPropagate([]T{pe.Value}, []T{pe.StdDev}, nil)
}

// LyonNusseltPropagate is the slice form of LyonNusseltU.
func LyonNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 1 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"pe"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return LyonNusselt(values[0]) },
		func(x []float64) (Estimate[float64], error) { return LyonNusselt(x[0]) })
}

// HausenNusseltU is HausenNusselt for inputs with a standard deviation.
func HausenNusseltU[T Float](re, pr, dOverL Measured[T]) (Uncertain[T], error) {
	return HausenNusseltPropagate([]T{re.Value, pr.Value, dOverL.Value}, []T{re.StdDev, pr.StdDev, dOverL.StdDev}, nil)
}

// HausenNusseltPropagate is the slice form of HausenNusseltU.
func HausenNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "pr", "d_over_l"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return HausenNusselt(values[0], values[1], values[2]) },
		func(x []float64) (Estimate[float64], error) { return HausenNusselt(x[0], x[1], x[2]) })
}

// SiederTateLaminarNusseltU is SiederTateLaminarNusselt for inputs with a standard deviation.
func SiederTateLaminarNusseltU[T Float](re, pr, dOverL, viscosityRatio Measured[T]) (Uncertain[T], error) {
	return SiederTateLaminarNusseltPropagate([]T{re.Value, pr.Value, dOverL.Value, viscosityRatio.Value}, []T{re.StdDev, pr.StdDev, dOverL.StdDev, viscosityRatio.StdDev}, nil)
}

// SiederTateLaminarNusseltPropagate is the slice form of SiederTateLaminarNusseltU.
func SiederTateLaminarNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 4 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "pr", "d_over_l", "viscosity_ratio"}, values, stdDevs, correlation,
		func() (Estimate[T], error) {
			return SiederTateLaminarNusselt(values[0], values[1], values[2], values[3])
		},
		func(x []float64) (Estimate[float64], error) { return SiederTateLaminarNusselt(x[0], x[1], x[2], x[3]) })
}

// VdiLaminarMeanNusseltTU is VdiLaminarMeanNusseltT for inputs with a standard deviation.
func VdiLaminarMeanNusseltTU[T Float](re, pr, dOverL Measured[T]) (Uncertain[T], error) {
	return VdiLaminarMeanNusseltTPropagate([]T{re.Value, pr.Value, dOverL.Value}, []T{re.StdDev, pr.StdDev, dOverL.StdDev}, nil)
}

// VdiLaminarMeanNusseltTPropagate is the slice form of VdiLaminarMeanNusseltTU.
func VdiLaminarMeanNusseltTPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "pr", "d_over_l"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return VdiLaminarMeanNusseltT(values[0], values[1], values[2]) },
		func(x []float64) (Estimate[float64], error) { return VdiLaminarMeanNusseltT(x[0], x[1], x[2]) })
}

// ShahEntryMeanNusseltTU is ShahEntryMeanNusseltT for inputs with a standard deviation.
func ShahEntryMeanNusseltTU[T Float](re, pr, dOverL Measured[T]) (Uncertain[T], error) {
	return ShahEntryMeanNusseltTPropagate([]T{re.Value, pr.Value, dOverL.Value}, []T{re.StdDev, pr.StdDev, dOverL.StdDev}, nil)
}

// ShahEntryMeanNusseltTPropagate is the slice form of ShahEntryMeanNusseltTU.
func ShahEntryMeanNusseltTPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "pr", "d_over_l"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return ShahEntryMeanNusseltT(values[0], values[1], values[2]) },
		func(x []float64) (Estimate[float64], error) { return ShahEntryMeanNusseltT(x[0], x[1], x[2]) })
}

// ShahLondonRectangularNusseltTU is ShahLondonRectangularNusseltT for inputs with a standard deviation.
func ShahLondonRectangularNusseltTU[T Float](aspect Measured[T]) (Uncertain[T], error) {
	return ShahLondonRectangularNusseltTPropagate([]T{aspect.Value}, []T{aspect.StdDev}, nil)
}

// ShahLondonRectangularNusseltTPropagate is the slice form of ShahLondonRectangularNusseltTU.
func ShahLondonRectangularNusseltTPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 1 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"aspect"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return ShahLondonRectangularNusseltT(values[0]) },
		func(x []float64) (Estimate[float64], error) { return ShahLondonRectangularNusseltT(x[0]) })
}

// ShahLondonRectangularNusseltH1U is ShahLondonRectangularNusseltH1 for inputs with a standard deviation.
func ShahLondonRectangularNusseltH1U[T Float](aspect Measured[T]) (Uncertain[T], error) {
	return ShahLondonRectangularNusseltH1Propagate([]T{aspect.Value}, []T{aspect.StdDev}, nil)
}

// ShahLondonRectangularNusseltH1Propagate is the slice form of ShahLondonRectangularNusseltH1U.
func ShahLondonRectangularNusseltH1Propagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 1 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"aspect"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return ShahLondonRectangularNusseltH1(values[0]) },
		func(x []float64) (Estimate[float64], error) { return ShahLondonRectangularNusseltH1(x[0]) })
}

// RectangularHydraulicDiameterU is RectangularHydraulicDiameter for inputs with a standard deviation.
func RectangularHydraulicDiameterU[T Float](width, height Measured[T]) (Uncertain[T], error) {
	return RectangularHydraulicDiameterPropagate([]T{width.Value, height.Value}, []T{width.StdDev, height.StdDev}, nil)
}

// RectangularHydraulicDiameterPropagate is the slice form of RectangularHydraulicDiameterU.
func RectangularHydraulicDiameterPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"width", "height"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return toEst(RectangularHydraulicDiameter(values[0], values[1])) },
		func(x []float64) (Estimate[float64], error) { return toEst(RectangularHydraulicDiameter(x[0], x[1])) })
}

// DittusBoelterNusseltU is DittusBoelterNusselt for inputs with a standard deviation.
func DittusBoelterNusseltU[T Float](re, pr Measured[T], heatFlow HeatFlow) (Uncertain[T], error) {
	return DittusBoelterNusseltPropagate([]T{re.Value, pr.Value}, []T{re.StdDev, pr.StdDev}, nil, heatFlow)
}

// DittusBoelterNusseltPropagate is the slice form of DittusBoelterNusseltU.
func DittusBoelterNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T, heatFlow HeatFlow) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "pr"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return DittusBoelterNusselt(values[0], values[1], heatFlow) },
		func(x []float64) (Estimate[float64], error) { return DittusBoelterNusselt(x[0], x[1], heatFlow) })
}

// GnielinskiNusseltU is GnielinskiNusselt for inputs with a standard deviation.
func GnielinskiNusseltU[T Float](re, pr, fd Measured[T]) (Uncertain[T], error) {
	return GnielinskiNusseltPropagate([]T{re.Value, pr.Value, fd.Value}, []T{re.StdDev, pr.StdDev, fd.StdDev}, nil)
}

// GnielinskiNusseltPropagate is the slice form of GnielinskiNusseltU.
func GnielinskiNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "pr", "fd"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return GnielinskiNusselt(values[0], values[1], values[2]) },
		func(x []float64) (Estimate[float64], error) { return GnielinskiNusselt(x[0], x[1], x[2]) })
}

// PetukhovFrictionFactorU is PetukhovFrictionFactor for inputs with a standard deviation.
func PetukhovFrictionFactorU[T Float](re Measured[T]) (Uncertain[T], error) {
	return PetukhovFrictionFactorPropagate([]T{re.Value}, []T{re.StdDev}, nil)
}

// PetukhovFrictionFactorPropagate is the slice form of PetukhovFrictionFactorU.
func PetukhovFrictionFactorPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 1 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return PetukhovFrictionFactor(values[0]) },
		func(x []float64) (Estimate[float64], error) { return PetukhovFrictionFactor(x[0]) })
}

// HaalandFrictionFactorU is HaalandFrictionFactor for inputs with a standard deviation.
func HaalandFrictionFactorU[T Float](re, relRoughness Measured[T]) (Uncertain[T], error) {
	return HaalandFrictionFactorPropagate([]T{re.Value, relRoughness.Value}, []T{re.StdDev, relRoughness.StdDev}, nil)
}

// HaalandFrictionFactorPropagate is the slice form of HaalandFrictionFactorU.
func HaalandFrictionFactorPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "rel_roughness"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return HaalandFrictionFactor(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) { return HaalandFrictionFactor(x[0], x[1]) })
}

// SwameeJainFrictionFactorU is SwameeJainFrictionFactor for inputs with a standard deviation.
func SwameeJainFrictionFactorU[T Float](re, relRoughness Measured[T]) (Uncertain[T], error) {
	return SwameeJainFrictionFactorPropagate([]T{re.Value, relRoughness.Value}, []T{re.StdDev, relRoughness.StdDev}, nil)
}

// SwameeJainFrictionFactorPropagate is the slice form of SwameeJainFrictionFactorU.
func SwameeJainFrictionFactorPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "rel_roughness"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return SwameeJainFrictionFactor(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) { return SwameeJainFrictionFactor(x[0], x[1]) })
}

// ColebrookFrictionFactorU is ColebrookFrictionFactor for inputs with a standard deviation.
func ColebrookFrictionFactorU[T Float](re, relRoughness Measured[T]) (Uncertain[T], error) {
	return ColebrookFrictionFactorPropagate([]T{re.Value, relRoughness.Value}, []T{re.StdDev, relRoughness.StdDev}, nil)
}

// ColebrookFrictionFactorPropagate is the slice form of ColebrookFrictionFactorU.
func ColebrookFrictionFactorPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "rel_roughness"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return ColebrookFrictionFactor(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) { return ColebrookFrictionFactor(x[0], x[1]) })
}

// ChurchillChuVerticalPlateNusseltU is ChurchillChuVerticalPlateNusselt for inputs with a standard deviation.
func ChurchillChuVerticalPlateNusseltU[T Float](ra, pr Measured[T]) (Uncertain[T], error) {
	return ChurchillChuVerticalPlateNusseltPropagate([]T{ra.Value, pr.Value}, []T{ra.StdDev, pr.StdDev}, nil)
}

// ChurchillChuVerticalPlateNusseltPropagate is the slice form of ChurchillChuVerticalPlateNusseltU.
func ChurchillChuVerticalPlateNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ra", "pr"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return ChurchillChuVerticalPlateNusselt(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) { return ChurchillChuVerticalPlateNusselt(x[0], x[1]) })
}

// ChurchillChuVerticalPlateLaminarNusseltU is ChurchillChuVerticalPlateLaminarNusselt for inputs with a standard deviation.
func ChurchillChuVerticalPlateLaminarNusseltU[T Float](ra, pr Measured[T]) (Uncertain[T], error) {
	return ChurchillChuVerticalPlateLaminarNusseltPropagate([]T{ra.Value, pr.Value}, []T{ra.StdDev, pr.StdDev}, nil)
}

// ChurchillChuVerticalPlateLaminarNusseltPropagate is the slice form of ChurchillChuVerticalPlateLaminarNusseltU.
func ChurchillChuVerticalPlateLaminarNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ra", "pr"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return ChurchillChuVerticalPlateLaminarNusselt(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) {
			return ChurchillChuVerticalPlateLaminarNusselt(x[0], x[1])
		})
}

// ChurchillChuHorizontalCylinderNusseltU is ChurchillChuHorizontalCylinderNusselt for inputs with a standard deviation.
func ChurchillChuHorizontalCylinderNusseltU[T Float](ra, pr Measured[T]) (Uncertain[T], error) {
	return ChurchillChuHorizontalCylinderNusseltPropagate([]T{ra.Value, pr.Value}, []T{ra.StdDev, pr.StdDev}, nil)
}

// ChurchillChuHorizontalCylinderNusseltPropagate is the slice form of ChurchillChuHorizontalCylinderNusseltU.
func ChurchillChuHorizontalCylinderNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ra", "pr"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return ChurchillChuHorizontalCylinderNusselt(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) { return ChurchillChuHorizontalCylinderNusselt(x[0], x[1]) })
}

// ChurchillSphereNaturalNusseltU is ChurchillSphereNaturalNusselt for inputs with a standard deviation.
func ChurchillSphereNaturalNusseltU[T Float](ra, pr Measured[T]) (Uncertain[T], error) {
	return ChurchillSphereNaturalNusseltPropagate([]T{ra.Value, pr.Value}, []T{ra.StdDev, pr.StdDev}, nil)
}

// ChurchillSphereNaturalNusseltPropagate is the slice form of ChurchillSphereNaturalNusseltU.
func ChurchillSphereNaturalNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ra", "pr"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return ChurchillSphereNaturalNusselt(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) { return ChurchillSphereNaturalNusselt(x[0], x[1]) })
}

// MixedConvectionNusseltU is MixedConvectionNusselt for inputs with a standard deviation.
func MixedConvectionNusseltU[T Float](nuForced, nuNatural, exponent Measured[T], assisting bool) (Uncertain[T], error) {
	return MixedConvectionNusseltPropagate([]T{nuForced.Value, nuNatural.Value, exponent.Value}, []T{nuForced.StdDev, nuNatural.StdDev, exponent.StdDev}, nil, assisting)
}

// MixedConvectionNusseltPropagate is the slice form of MixedConvectionNusseltU.
func MixedConvectionNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T, assisting bool) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"nu_forced", "nu_natural", "exponent"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return MixedConvectionNusselt(values[0], values[1], values[2], assisting) },
		func(x []float64) (Estimate[float64], error) {
			return MixedConvectionNusselt(x[0], x[1], x[2], assisting)
		})
}

// RichardsonNumberU is RichardsonNumber for inputs with a standard deviation.
func RichardsonNumberU[T Float](gr, re Measured[T]) (Uncertain[T], error) {
	return RichardsonNumberPropagate([]T{gr.Value, re.Value}, []T{gr.StdDev, re.StdDev}, nil)
}

// RichardsonNumberPropagate is the slice form of RichardsonNumberU.
func RichardsonNumberPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"gr", "re"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return RichardsonNumber(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) { return RichardsonNumber(x[0], x[1]) })
}

// PopielChurchillVerticalCylinderNusseltU is PopielChurchillVerticalCylinderNusselt for inputs with a standard deviation.
func PopielChurchillVerticalCylinderNusseltU[T Float](ra, pr, lOverD Measured[T]) (Uncertain[T], error) {
	return PopielChurchillVerticalCylinderNusseltPropagate([]T{ra.Value, pr.Value, lOverD.Value}, []T{ra.StdDev, pr.StdDev, lOverD.StdDev}, nil)
}

// PopielChurchillVerticalCylinderNusseltPropagate is the slice form of PopielChurchillVerticalCylinderNusseltU.
func PopielChurchillVerticalCylinderNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ra", "pr", "l_over_d"}, values, stdDevs, correlation,
		func() (Estimate[T], error) {
			return PopielChurchillVerticalCylinderNusselt(values[0], values[1], values[2])
		},
		func(x []float64) (Estimate[float64], error) {
			return PopielChurchillVerticalCylinderNusselt(x[0], x[1], x[2])
		})
}

// KuehnGoldsteinHorizontalCylinderNusseltU is KuehnGoldsteinHorizontalCylinderNusselt for inputs with a standard deviation.
func KuehnGoldsteinHorizontalCylinderNusseltU[T Float](ra, pr Measured[T]) (Uncertain[T], error) {
	return KuehnGoldsteinHorizontalCylinderNusseltPropagate([]T{ra.Value, pr.Value}, []T{ra.StdDev, pr.StdDev}, nil)
}

// KuehnGoldsteinHorizontalCylinderNusseltPropagate is the slice form of KuehnGoldsteinHorizontalCylinderNusseltU.
func KuehnGoldsteinHorizontalCylinderNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"ra", "pr"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return KuehnGoldsteinHorizontalCylinderNusselt(values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) {
			return KuehnGoldsteinHorizontalCylinderNusselt(x[0], x[1])
		})
}

// ZukauskasTubeBankNusseltU is ZukauskasTubeBankNusselt for inputs with a standard deviation.
func ZukauskasTubeBankNusseltU[T Float](re, pr, prWall, stOverSl Measured[T], layout TubeLayout) (Uncertain[T], error) {
	return ZukauskasTubeBankNusseltPropagate([]T{re.Value, pr.Value, prWall.Value, stOverSl.Value}, []T{re.StdDev, pr.StdDev, prWall.StdDev, stOverSl.StdDev}, nil, layout)
}

// ZukauskasTubeBankNusseltPropagate is the slice form of ZukauskasTubeBankNusseltU.
func ZukauskasTubeBankNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T, layout TubeLayout) (Uncertain[T], error) {
	if len(values) != 4 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"re", "pr", "pr_wall", "st_over_sl"}, values, stdDevs, correlation,
		func() (Estimate[T], error) {
			return ZukauskasTubeBankNusselt(layout, values[0], values[1], values[2], values[3])
		},
		func(x []float64) (Estimate[float64], error) {
			return ZukauskasTubeBankNusselt(layout, x[0], x[1], x[2], x[3])
		})
}

// TubeBankMaxVelocityRatioU is TubeBankMaxVelocityRatio for inputs with a standard deviation.
func TubeBankMaxVelocityRatioU[T Float](stOverD, longitudinalPitch Measured[T], layout TubeLayout) (Uncertain[T], error) {
	return TubeBankMaxVelocityRatioPropagate([]T{stOverD.Value, longitudinalPitch.Value}, []T{stOverD.StdDev, longitudinalPitch.StdDev}, nil, layout)
}

// TubeBankMaxVelocityRatioPropagate is the slice form of TubeBankMaxVelocityRatioU.
func TubeBankMaxVelocityRatioPropagate[T Float](values, stdDevs []T, correlation [][]T, layout TubeLayout) (Uncertain[T], error) {
	if len(values) != 2 {
		return Uncertain[T]{}, errLength
	}
	return numCall([]string{"st_over_d", "longitudinal_pitch"}, values, stdDevs, correlation,
		func() (Estimate[T], error) { return TubeBankMaxVelocityRatio(layout, values[0], values[1]) },
		func(x []float64) (Estimate[float64], error) { return TubeBankMaxVelocityRatio(layout, x[0], x[1]) })
}
