package htconv

import "math"

// Each U form takes one Measured per plain input in the plain order; its standard
// deviations are in the unit of the input. Each Propagate form takes slices of
// values and standard deviations and an optional correlation matrix (nil is the
// identity), and requires a finite slope for every input, also an exact one.

// FlatPlateLaminarLocalNusseltU is FlatPlateLaminarLocalNusselt for inputs with a standard deviation.
func FlatPlateLaminarLocalNusseltU[T Float](re, pr Measured[T]) (Uncertain[T], error) {
	return FlatPlateLaminarLocalNusseltPropagate([]T{re.Value, pr.Value}, []T{re.StdDev, pr.StdDev}, nil)
}

// FlatPlateLaminarLocalNusseltPropagate is the slice form of FlatPlateLaminarLocalNusseltU.
func FlatPlateLaminarLocalNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	return plateCall(FlatPlateLaminarLocalNusselt[T], FlatPlateLaminarLocalNusselt[float64], values, stdDevs, correlation, 0.5, cst(1.0/3))
}

// FlatPlateLaminarAverageNusseltU is FlatPlateLaminarAverageNusselt for inputs with a standard deviation.
func FlatPlateLaminarAverageNusseltU[T Float](re, pr Measured[T]) (Uncertain[T], error) {
	return FlatPlateLaminarAverageNusseltPropagate([]T{re.Value, pr.Value}, []T{re.StdDev, pr.StdDev}, nil)
}

// FlatPlateLaminarAverageNusseltPropagate is the slice form of FlatPlateLaminarAverageNusseltU.
func FlatPlateLaminarAverageNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	return plateCall(FlatPlateLaminarAverageNusselt[T], FlatPlateLaminarAverageNusselt[float64], values, stdDevs, correlation, 0.5, cst(1.0/3))
}

// FlatPlateTurbulentLocalNusseltU is FlatPlateTurbulentLocalNusselt for inputs with a standard deviation.
func FlatPlateTurbulentLocalNusseltU[T Float](re, pr Measured[T]) (Uncertain[T], error) {
	return FlatPlateTurbulentLocalNusseltPropagate([]T{re.Value, pr.Value}, []T{re.StdDev, pr.StdDev}, nil)
}

// FlatPlateTurbulentLocalNusseltPropagate is the slice form of FlatPlateTurbulentLocalNusseltU.
func FlatPlateTurbulentLocalNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	return plateCall(FlatPlateTurbulentLocalNusselt[T], FlatPlateTurbulentLocalNusselt[float64], values, stdDevs, correlation, 0.8, cst(1.0/3))
}

// FlatPlateLaminarHeatFluxLocalNusseltU is FlatPlateLaminarHeatFluxLocalNusselt for inputs with a standard deviation.
func FlatPlateLaminarHeatFluxLocalNusseltU[T Float](re, pr Measured[T]) (Uncertain[T], error) {
	return FlatPlateLaminarHeatFluxLocalNusseltPropagate([]T{re.Value, pr.Value}, []T{re.StdDev, pr.StdDev}, nil)
}

// FlatPlateLaminarHeatFluxLocalNusseltPropagate is the slice form of FlatPlateLaminarHeatFluxLocalNusseltU.
func FlatPlateLaminarHeatFluxLocalNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	return plateCall(FlatPlateLaminarHeatFluxLocalNusselt[T], FlatPlateLaminarHeatFluxLocalNusselt[float64], values, stdDevs, correlation, 0.5, cst(1.0/3))
}

// FlatPlateTurbulentHeatFluxLocalNusseltU is FlatPlateTurbulentHeatFluxLocalNusselt for inputs with a standard deviation.
func FlatPlateTurbulentHeatFluxLocalNusseltU[T Float](re, pr Measured[T]) (Uncertain[T], error) {
	return FlatPlateTurbulentHeatFluxLocalNusseltPropagate([]T{re.Value, pr.Value}, []T{re.StdDev, pr.StdDev}, nil)
}

// FlatPlateTurbulentHeatFluxLocalNusseltPropagate is the slice form of FlatPlateTurbulentHeatFluxLocalNusseltU.
func FlatPlateTurbulentHeatFluxLocalNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	return plateCall(FlatPlateTurbulentHeatFluxLocalNusselt[T], FlatPlateTurbulentHeatFluxLocalNusselt[float64], values, stdDevs, correlation, 0.8, cst(1.0/3))
}

// ChurchillOzoeFlatPlateLocalNusseltU is ChurchillOzoeFlatPlateLocalNusselt for inputs with a standard deviation.
func ChurchillOzoeFlatPlateLocalNusseltU[T Float](re, pr Measured[T]) (Uncertain[T], error) {
	return ChurchillOzoeFlatPlateLocalNusseltPropagate([]T{re.Value, pr.Value}, []T{re.StdDev, pr.StdDev}, nil)
}

// ChurchillOzoeFlatPlateLocalNusseltPropagate is the slice form of ChurchillOzoeFlatPlateLocalNusseltU.
func ChurchillOzoeFlatPlateLocalNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	return plateCall(ChurchillOzoeFlatPlateLocalNusselt[T], ChurchillOzoeFlatPlateLocalNusselt[float64], values, stdDevs, correlation, 0.5, churchillExp(1.0/3, -1))
}

// ChurchillOzoeHeatFluxLocalNusseltU is ChurchillOzoeHeatFluxLocalNusselt for inputs with a standard deviation.
func ChurchillOzoeHeatFluxLocalNusseltU[T Float](re, pr Measured[T]) (Uncertain[T], error) {
	return ChurchillOzoeHeatFluxLocalNusseltPropagate([]T{re.Value, pr.Value}, []T{re.StdDev, pr.StdDev}, nil)
}

// ChurchillOzoeHeatFluxLocalNusseltPropagate is the slice form of ChurchillOzoeHeatFluxLocalNusseltU.
func ChurchillOzoeHeatFluxLocalNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	return plateCall(ChurchillOzoeHeatFluxLocalNusselt[T], ChurchillOzoeHeatFluxLocalNusselt[float64], values, stdDevs, correlation, 0.5, churchillExp(0.5, 1))
}

// FlatPlateMixedAverageNusseltU is FlatPlateMixedAverageNusselt for inputs with a standard deviation (re, pr, reC).
func FlatPlateMixedAverageNusseltU[T Float](re, pr, reC Measured[T]) (Uncertain[T], error) {
	return FlatPlateMixedAverageNusseltPropagate([]T{re.Value, pr.Value, reC.Value}, []T{re.StdDev, pr.StdDev, reC.StdDev}, nil)
}

// FlatPlateMixedAverageNusseltPropagate is the slice form of FlatPlateMixedAverageNusseltU.
func FlatPlateMixedAverageNusseltPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	if len(values) != 3 {
		return Uncertain[T]{}, errLength
	}
	return callUncertain([]string{"re", "pr", "re_c"}, values, stdDevs, correlation, true,
		func() (Estimate[T], error) { return FlatPlateMixedAverageNusselt(values[0], values[1], values[2]) },
		func(x []float64) (Estimate[float64], error) { return FlatPlateMixedAverageNusselt(x[0], x[1], x[2]) },
		func(x []float64) []float64 {
			re, pr, rc := x[0], x[1], x[2]
			c := math.Cbrt(pr)
			d := 0.037*(math.Pow(re, 0.8)-math.Pow(rc, 0.8)) + 0.664*math.Sqrt(rc)
			return []float64{
				0.037 * 0.8 * math.Pow(re, -0.2) * c, d * c / (3 * pr),
				(-0.037*0.8*math.Pow(rc, -0.2) + 0.664*0.5/math.Sqrt(rc)) * c,
			}
		})
}

func unheatedCall[T Float](f func(T) (T, error), f64 func(float64) (float64, error), v, s []T, c [][]T, p, q float64) (Uncertain[T], error) {
	if len(v) != 1 {
		return Uncertain[T]{}, errLength
	}
	return callUncertain([]string{"xi_over_x"}, v, s, c, true,
		func() (Estimate[T], error) { return toEst(f(v[0])) },
		func(x []float64) (Estimate[float64], error) { return toEst(f64(x[0])) },
		func(x []float64) []float64 {
			b := 1 - math.Pow(x[0], p)
			return []float64{q * math.Pow(b, q-1) * -p * math.Pow(x[0], p-1)}
		})
}

// UnheatedStartLaminarFactorU is UnheatedStartLaminarFactor for an input with a standard deviation.
func UnheatedStartLaminarFactorU[T Float](xiOverX Measured[T]) (Uncertain[T], error) {
	return UnheatedStartLaminarFactorPropagate([]T{xiOverX.Value}, []T{xiOverX.StdDev}, nil)
}

// UnheatedStartLaminarFactorPropagate is the slice form of UnheatedStartLaminarFactorU.
func UnheatedStartLaminarFactorPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	return unheatedCall(UnheatedStartLaminarFactor[T], UnheatedStartLaminarFactor[float64], values, stdDevs, correlation, 0.75, -1.0/3.0)
}

// UnheatedStartTurbulentFactorU is UnheatedStartTurbulentFactor for an input with a standard deviation.
func UnheatedStartTurbulentFactorU[T Float](xiOverX Measured[T]) (Uncertain[T], error) {
	return UnheatedStartTurbulentFactorPropagate([]T{xiOverX.Value}, []T{xiOverX.StdDev}, nil)
}

// UnheatedStartTurbulentFactorPropagate is the slice form of UnheatedStartTurbulentFactorU.
func UnheatedStartTurbulentFactorPropagate[T Float](values, stdDevs []T, correlation [][]T) (Uncertain[T], error) {
	return unheatedCall(UnheatedStartTurbulentFactor[T], UnheatedStartTurbulentFactor[float64], values, stdDevs, correlation, 0.9, -1.0/9.0)
}
