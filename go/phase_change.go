package htconv

import "math"

// Saturation holds the properties of a saturated liquid and its vapor, in SI units.
type Saturation[T Float] struct {
	LiquidDensity      T // kg/m3, must exceed VapourDensity
	VapourDensity      T // kg/m3
	LiquidViscosity    T // Pa s
	LiquidConductivity T // W/(m K)
	LiquidHeatCapacity T // J/(kg K)
	LatentHeat         T // J/kg
	SurfaceTension     T // N/m
}

const waveReynolds = 30.0

func (f Saturation[T]) densityDifference() (T, error) {
	if err := checkInput("liquid_density", f.LiquidDensity, false); err != nil {
		return 0, err
	}
	if err := checkInput("vapour_density", f.VapourDensity, false); err != nil {
		return 0, err
	}
	if f.LiquidDensity <= f.VapourDensity {
		return 0, &InvalidInputError{Name: "liquid_density", Reason: "must be greater than the vapour density"}
	}
	return f.LiquidDensity - f.VapourDensity, nil
}

func checkAll[T Float](names []string, values []T) error {
	for i, n := range names {
		if err := checkInput(n, values[i], false); err != nil {
			return err
		}
	}
	return nil
}

func rohsenowFactor[T Float](f Saturation[T], g, csf, n T) (factor, scale T, err error) {
	drho, err := f.densityDifference()
	if err != nil {
		return 0, 0, err
	}
	if err := checkAll([]string{"liquid_viscosity", "liquid_conductivity", "liquid_heat_capacity", "latent_heat", "surface_tension", "g", "csf", "n"},
		[]T{f.LiquidViscosity, f.LiquidConductivity, f.LiquidHeatCapacity, f.LatentHeat, f.SurfaceTension, g, csf, n}); err != nil {
		return 0, 0, err
	}
	factor = f.LiquidViscosity * f.LatentHeat * sqrt(g*drho/f.SurfaceTension)
	prl := f.LiquidHeatCapacity * f.LiquidViscosity / f.LiquidConductivity
	scale = f.LiquidHeatCapacity / (csf * f.LatentHeat * powf(prl, n))
	return factor, scale, nil
}

// RohsenowHeatFlux returns the nucleate boiling heat flux q [W/m2] for the excess temperature deltaT [K].
// The error of the correlation can be 100 percent. Non-positive or nonfinite inputs give InvalidInputError.
func RohsenowHeatFlux[T Float](fluid Saturation[T], g, csf, n, deltaT T) (Estimate[T], error) {
	factor, scale, err := rohsenowFactor(fluid, g, csf, n)
	if err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("delta_t", deltaT, false); err != nil {
		return Estimate[T]{}, err
	}
	x := scale * deltaT
	return rangeCheck[T]{}.value(factor * x * x * x)
}

// RohsenowExcessTemperature returns the excess temperature [K] that gives the heat flux heatFlux [W/m2].
func RohsenowExcessTemperature[T Float](fluid Saturation[T], g, csf, n, heatFlux T) (Estimate[T], error) {
	factor, scale, err := rohsenowFactor(fluid, g, csf, n)
	if err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("heat_flux", heatFlux, false); err != nil {
		return Estimate[T]{}, err
	}
	return rangeCheck[T]{}.value(cbrt(heatFlux/factor) / scale)
}

// ZuberLargePlateConstant returns pi/24, the constant of a large flat plate.
func ZuberLargePlateConstant[T Float]() T { return fromF64[T](math.Pi / 24.0) }

// ZuberCriticalHeatFlux returns the critical heat flux [W/m2]; constant is 0.1309 for a large flat plate.
func ZuberCriticalHeatFlux[T Float](fluid Saturation[T], g, constant T) (Estimate[T], error) {
	drho, err := fluid.densityDifference()
	if err != nil {
		return Estimate[T]{}, err
	}
	if err := checkAll([]string{"liquid_viscosity", "liquid_conductivity", "liquid_heat_capacity", "latent_heat", "surface_tension", "g", "constant"},
		[]T{fluid.LiquidViscosity, fluid.LiquidConductivity, fluid.LiquidHeatCapacity, fluid.LatentHeat, fluid.SurfaceTension, g, constant}); err != nil {
		return Estimate[T]{}, err
	}
	root := sqrt(sqrt(fluid.SurfaceTension * g * drho))
	return rangeCheck[T]{}.value(constant * fluid.LatentHeat * sqrt(fluid.VapourDensity) * root)
}

// InclinedPlateGravity returns g cos(angle) [m/s2]; angle [rad] is measured from the vertical and must be below pi/2.
func InclinedPlateGravity[T Float](g, angle T) (Estimate[T], error) {
	if err := checkInput("g", g, false); err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("angle", angle, true); err != nil {
		return Estimate[T]{}, err
	}
	c := math.Cos(toF64(angle))
	if c <= 1.0e-12 {
		return Estimate[T]{}, &InvalidInputError{Name: "angle", Reason: "must be below pi/2 (measured from the vertical)"}
	}
	return rangeCheck[T]{}.value(g * fromF64[T](c))
}

func filmScale[T Float](f Saturation[T], g, deltaT T) (T, error) {
	drho, err := f.densityDifference()
	if err != nil {
		return 0, err
	}
	if err := checkAll([]string{"liquid_viscosity", "liquid_conductivity", "liquid_heat_capacity", "surface_tension", "latent_heat", "g", "delta_t"},
		[]T{f.LiquidViscosity, f.LiquidConductivity, f.LiquidHeatCapacity, f.SurfaceTension, f.LatentHeat, g, deltaT}); err != nil {
		return 0, err
	}
	return 4 * f.LiquidViscosity * f.LiquidConductivity * deltaT / (g * f.LiquidDensity * drho * f.LatentHeat), nil
}

// NusseltFilmThickness returns the condensate film thickness [m] at the distance x [m] from the top.
func NusseltFilmThickness[T Float](fluid Saturation[T], g, x, deltaT T) (Estimate[T], error) {
	scale, err := filmScale(fluid, g, deltaT)
	if err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("x", x, false); err != nil {
		return Estimate[T]{}, err
	}
	return rangeCheck[T]{}.value(sqrt(sqrt(scale * x)))
}

// NusseltFilmLocalCoefficient returns the local heat transfer coefficient [W/(m2 K)] at the distance x [m].
func NusseltFilmLocalCoefficient[T Float](fluid Saturation[T], g, x, deltaT T) (Estimate[T], error) {
	d, err := NusseltFilmThickness(fluid, g, x, deltaT)
	if err != nil {
		return Estimate[T]{}, err
	}
	return rangeCheck[T]{}.value(fluid.LiquidConductivity / d.Value)
}

// NusseltFilmCondensationPlate returns the mean coefficient [W/(m2 K)] over a plate of height length [m].
// OutOfRange is "film_reynolds_number" when the film Reynolds number is above 30.
func NusseltFilmCondensationPlate[T Float](fluid Saturation[T], g, length, deltaT T) (Estimate[T], error) {
	scale, err := filmScale(fluid, g, deltaT)
	if err != nil {
		return Estimate[T]{}, err
	}
	if err := checkInput("length", length, false); err != nil {
		return Estimate[T]{}, err
	}
	hEnd := fluid.LiquidConductivity / sqrt(sqrt(scale*length))
	hMean := fromF64[T](4.0/3.0) * hEnd
	flow := hMean * deltaT * length / fluid.LatentHeat
	re := 4 * flow / fluid.LiquidViscosity
	return rangeCheck[T]{}.atMost("film_reynolds_number", re, waveReynolds).value(hMean)
}

// CondensateFlowPerWidth returns the condensate flow per meter of width [kg/(m s)].
func CondensateFlowPerWidth[T Float](meanCoefficient, deltaT, length, latentHeat T) (Estimate[T], error) {
	if err := checkAll([]string{"mean_coefficient", "delta_t", "length", "latent_heat"},
		[]T{meanCoefficient, deltaT, length, latentHeat}); err != nil {
		return Estimate[T]{}, err
	}
	return rangeCheck[T]{}.value(meanCoefficient * deltaT * length / latentHeat)
}

// FilmReynoldsNumber returns 4 flow / liquidViscosity. OutOfRange is "film_reynolds_number" above 30.
func FilmReynoldsNumber[T Float](flow, liquidViscosity T) (Estimate[T], error) {
	if err := checkAll([]string{"flow", "liquid_viscosity"}, []T{flow, liquidViscosity}); err != nil {
		return Estimate[T]{}, err
	}
	re := 4 * flow / liquidViscosity
	return rangeCheck[T]{}.atMost("film_reynolds_number", re, waveReynolds).value(re)
}
