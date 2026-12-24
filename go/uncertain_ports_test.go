package htconv

// uncertainPorts lists the Go U and Propagate forms by the name of the Rust function.
func uncertainPorts() map[string]any {
	return map[string]any{
		"churchill_ozoe_flat_plate_local_nusselt_u":              ChurchillOzoeFlatPlateLocalNusseltU[float64],
		"churchill_ozoe_flat_plate_local_nusselt_propagate":      ChurchillOzoeFlatPlateLocalNusseltPropagate[float64],
		"churchill_ozoe_heat_flux_local_nusselt_u":               ChurchillOzoeHeatFluxLocalNusseltU[float64],
		"churchill_ozoe_heat_flux_local_nusselt_propagate":       ChurchillOzoeHeatFluxLocalNusseltPropagate[float64],
		"flat_plate_laminar_average_nusselt_u":                   FlatPlateLaminarAverageNusseltU[float64],
		"flat_plate_laminar_average_nusselt_propagate":           FlatPlateLaminarAverageNusseltPropagate[float64],
		"flat_plate_laminar_heat_flux_local_nusselt_u":           FlatPlateLaminarHeatFluxLocalNusseltU[float64],
		"flat_plate_laminar_heat_flux_local_nusselt_propagate":   FlatPlateLaminarHeatFluxLocalNusseltPropagate[float64],
		"flat_plate_laminar_local_nusselt_u":                     FlatPlateLaminarLocalNusseltU[float64],
		"flat_plate_laminar_local_nusselt_propagate":             FlatPlateLaminarLocalNusseltPropagate[float64],
		"flat_plate_mixed_average_nusselt_u":                     FlatPlateMixedAverageNusseltU[float64],
		"flat_plate_mixed_average_nusselt_propagate":             FlatPlateMixedAverageNusseltPropagate[float64],
		"flat_plate_turbulent_heat_flux_local_nusselt_u":         FlatPlateTurbulentHeatFluxLocalNusseltU[float64],
		"flat_plate_turbulent_heat_flux_local_nusselt_propagate": FlatPlateTurbulentHeatFluxLocalNusseltPropagate[float64],
		"flat_plate_turbulent_local_nusselt_u":                   FlatPlateTurbulentLocalNusseltU[float64],
		"flat_plate_turbulent_local_nusselt_propagate":           FlatPlateTurbulentLocalNusseltPropagate[float64],
		"unheated_start_laminar_factor_u":                        UnheatedStartLaminarFactorU[float64],
		"unheated_start_laminar_factor_propagate":                UnheatedStartLaminarFactorPropagate[float64],
		"unheated_start_turbulent_factor_u":                      UnheatedStartTurbulentFactorU[float64],
		"unheated_start_turbulent_factor_propagate":              UnheatedStartTurbulentFactorPropagate[float64],
	}
}
