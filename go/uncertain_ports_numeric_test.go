package htconv

// numericPorts lists the numerical-gradient U and Propagate forms by Rust name.
// numericPorts lists the numerical-gradient U and Propagate forms by Rust name.
func numericPorts() map[string]any {
	all := map[string]any{}
	for _, part := range []map[string]any{numericPorts0(), numericPorts1(), numericPorts2(), numericPorts3()} {
		for k, v := range part {
			all[k] = v
		}
	}
	return all
}

// numericPorts0 lists part 1 of the numerical-gradient forms.
func numericPorts0() map[string]any {
	return map[string]any{
		"concentric_cylinders_conductivity_ratio_u":            ConcentricCylindersConductivityRatioU[float64],
		"concentric_cylinders_conductivity_ratio_propagate":    ConcentricCylindersConductivityRatioPropagate[float64],
		"concentric_spheres_conductivity_ratio_u":              ConcentricSpheresConductivityRatioU[float64],
		"concentric_spheres_conductivity_ratio_propagate":      ConcentricSpheresConductivityRatioPropagate[float64],
		"churchill_bernstein_cylinder_nusselt_u":               ChurchillBernsteinCylinderNusseltU[float64],
		"churchill_bernstein_cylinder_nusselt_propagate":       ChurchillBernsteinCylinderNusseltPropagate[float64],
		"zukauskas_cylinder_nusselt_u":                         ZukauskasCylinderNusseltU[float64],
		"zukauskas_cylinder_nusselt_propagate":                 ZukauskasCylinderNusseltPropagate[float64],
		"whitaker_sphere_nusselt_u":                            WhitakerSphereNusseltU[float64],
		"whitaker_sphere_nusselt_propagate":                    WhitakerSphereNusseltPropagate[float64],
		"fand_cylinder_nusselt_u":                              FandCylinderNusseltU[float64],
		"fand_cylinder_nusselt_propagate":                      FandCylinderNusseltPropagate[float64],
		"perkins_leppert_cylinder_nusselt_u":                   PerkinsLeppertCylinderNusseltU[float64],
		"perkins_leppert_cylinder_nusselt_propagate":           PerkinsLeppertCylinderNusseltPropagate[float64],
		"sanitjai_goldstein_cylinder_nusselt_u":                SanitjaiGoldsteinCylinderNusseltU[float64],
		"sanitjai_goldstein_cylinder_nusselt_propagate":        SanitjaiGoldsteinCylinderNusseltPropagate[float64],
		"hollands_horizontal_enclosure_nusselt_u":              HollandsHorizontalEnclosureNusseltU[float64],
		"hollands_horizontal_enclosure_nusselt_propagate":      HollandsHorizontalEnclosureNusseltPropagate[float64],
		"globe_dropkin_horizontal_enclosure_nusselt_u":         GlobeDropkinHorizontalEnclosureNusseltU[float64],
		"globe_dropkin_horizontal_enclosure_nusselt_propagate": GlobeDropkinHorizontalEnclosureNusseltPropagate[float64],
		"catton_vertical_enclosure_nusselt_u":                  CattonVerticalEnclosureNusseltU[float64],
		"catton_vertical_enclosure_nusselt_propagate":          CattonVerticalEnclosureNusseltPropagate[float64],
		"macgregor_emery_vertical_enclosure_nusselt_u":         MacgregorEmeryVerticalEnclosureNusseltU[float64],
		"macgregor_emery_vertical_enclosure_nusselt_propagate": MacgregorEmeryVerticalEnclosureNusseltPropagate[float64],
		"straight_fin_efficiency_adiabatic_tip_u":              StraightFinEfficiencyAdiabaticTipU[float64],
		"straight_fin_efficiency_adiabatic_tip_propagate":      StraightFinEfficiencyAdiabaticTipPropagate[float64],
		"straight_fin_efficiency_convective_tip_u":             StraightFinEfficiencyConvectiveTipU[float64],
		"straight_fin_efficiency_convective_tip_propagate":     StraightFinEfficiencyConvectiveTipPropagate[float64],
		"pin_fin_efficiency_adiabatic_tip_u":                   PinFinEfficiencyAdiabaticTipU[float64],
		"pin_fin_efficiency_adiabatic_tip_propagate":           PinFinEfficiencyAdiabaticTipPropagate[float64],
	}
}

// numericPorts1 lists part 2 of the numerical-gradient forms.
func numericPorts1() map[string]any {
	return map[string]any{
		"pin_fin_efficiency_convective_tip_u":             PinFinEfficiencyConvectiveTipU[float64],
		"pin_fin_efficiency_convective_tip_propagate":     PinFinEfficiencyConvectiveTipPropagate[float64],
		"corrected_fin_length_u":                          CorrectedFinLengthU[float64],
		"corrected_fin_length_propagate":                  CorrectedFinLengthPropagate[float64],
		"overall_surface_efficiency_u":                    OverallSurfaceEfficiencyU[float64],
		"overall_surface_efficiency_propagate":            OverallSurfaceEfficiencyPropagate[float64],
		"annular_fin_efficiency_adiabatic_tip_u":          AnnularFinEfficiencyAdiabaticTipU[float64],
		"annular_fin_efficiency_adiabatic_tip_propagate":  AnnularFinEfficiencyAdiabaticTipPropagate[float64],
		"annular_fin_efficiency_convective_tip_u":         AnnularFinEfficiencyConvectiveTipU[float64],
		"annular_fin_efficiency_convective_tip_propagate": AnnularFinEfficiencyConvectiveTipPropagate[float64],
		"horizontal_plate_upper_hot_nusselt_u":            HorizontalPlateUpperHotNusseltU[float64],
		"horizontal_plate_upper_hot_nusselt_propagate":    HorizontalPlateUpperHotNusseltPropagate[float64],
		"horizontal_plate_lower_hot_nusselt_u":            HorizontalPlateLowerHotNusseltU[float64],
		"horizontal_plate_lower_hot_nusselt_propagate":    HorizontalPlateLowerHotNusseltPropagate[float64],
		"sieder_tate_turbulent_nusselt_u":                 SiederTateTurbulentNusseltU[float64],
		"sieder_tate_turbulent_nusselt_propagate":         SiederTateTurbulentNusseltPropagate[float64],
		"colburn_nusselt_u":                               ColburnNusseltU[float64],
		"colburn_nusselt_propagate":                       ColburnNusseltPropagate[float64],
		"petukhov_nusselt_u":                              PetukhovNusseltU[float64],
		"petukhov_nusselt_propagate":                      PetukhovNusseltPropagate[float64],
		"seban_shimazaki_nusselt_u":                       SebanShimazakiNusseltU[float64],
		"seban_shimazaki_nusselt_propagate":               SebanShimazakiNusseltPropagate[float64],
		"skupinski_nusselt_u":                             SkupinskiNusseltU[float64],
		"skupinski_nusselt_propagate":                     SkupinskiNusseltPropagate[float64],
		"lyon_nusselt_u":                                  LyonNusseltU[float64],
		"lyon_nusselt_propagate":                          LyonNusseltPropagate[float64],
		"hausen_nusselt_u":                                HausenNusseltU[float64],
		"hausen_nusselt_propagate":                        HausenNusseltPropagate[float64],
		"sieder_tate_laminar_nusselt_u":                   SiederTateLaminarNusseltU[float64],
		"sieder_tate_laminar_nusselt_propagate":           SiederTateLaminarNusseltPropagate[float64],
	}
}

// numericPorts2 lists part 3 of the numerical-gradient forms.
func numericPorts2() map[string]any {
	return map[string]any{
		"vdi_laminar_mean_nusselt_t_u":                           VdiLaminarMeanNusseltTU[float64],
		"vdi_laminar_mean_nusselt_t_propagate":                   VdiLaminarMeanNusseltTPropagate[float64],
		"shah_entry_mean_nusselt_t_u":                            ShahEntryMeanNusseltTU[float64],
		"shah_entry_mean_nusselt_t_propagate":                    ShahEntryMeanNusseltTPropagate[float64],
		"shah_london_rectangular_nusselt_t_u":                    ShahLondonRectangularNusseltTU[float64],
		"shah_london_rectangular_nusselt_t_propagate":            ShahLondonRectangularNusseltTPropagate[float64],
		"shah_london_rectangular_nusselt_h1_u":                   ShahLondonRectangularNusseltH1U[float64],
		"shah_london_rectangular_nusselt_h1_propagate":           ShahLondonRectangularNusseltH1Propagate[float64],
		"rectangular_hydraulic_diameter_u":                       RectangularHydraulicDiameterU[float64],
		"rectangular_hydraulic_diameter_propagate":               RectangularHydraulicDiameterPropagate[float64],
		"dittus_boelter_nusselt_u":                               DittusBoelterNusseltU[float64],
		"dittus_boelter_nusselt_propagate":                       DittusBoelterNusseltPropagate[float64],
		"gnielinski_nusselt_u":                                   GnielinskiNusseltU[float64],
		"gnielinski_nusselt_propagate":                           GnielinskiNusseltPropagate[float64],
		"petukhov_friction_factor_u":                             PetukhovFrictionFactorU[float64],
		"petukhov_friction_factor_propagate":                     PetukhovFrictionFactorPropagate[float64],
		"haaland_friction_factor_u":                              HaalandFrictionFactorU[float64],
		"haaland_friction_factor_propagate":                      HaalandFrictionFactorPropagate[float64],
		"swamee_jain_friction_factor_u":                          SwameeJainFrictionFactorU[float64],
		"swamee_jain_friction_factor_propagate":                  SwameeJainFrictionFactorPropagate[float64],
		"colebrook_friction_factor_u":                            ColebrookFrictionFactorU[float64],
		"colebrook_friction_factor_propagate":                    ColebrookFrictionFactorPropagate[float64],
		"churchill_chu_vertical_plate_nusselt_u":                 ChurchillChuVerticalPlateNusseltU[float64],
		"churchill_chu_vertical_plate_nusselt_propagate":         ChurchillChuVerticalPlateNusseltPropagate[float64],
		"churchill_chu_vertical_plate_laminar_nusselt_u":         ChurchillChuVerticalPlateLaminarNusseltU[float64],
		"churchill_chu_vertical_plate_laminar_nusselt_propagate": ChurchillChuVerticalPlateLaminarNusseltPropagate[float64],
		"churchill_chu_horizontal_cylinder_nusselt_u":            ChurchillChuHorizontalCylinderNusseltU[float64],
		"churchill_chu_horizontal_cylinder_nusselt_propagate":    ChurchillChuHorizontalCylinderNusseltPropagate[float64],
		"churchill_sphere_natural_nusselt_u":                     ChurchillSphereNaturalNusseltU[float64],
		"churchill_sphere_natural_nusselt_propagate":             ChurchillSphereNaturalNusseltPropagate[float64],
	}
}

// numericPorts3 lists part 4 of the numerical-gradient forms.
func numericPorts3() map[string]any {
	return map[string]any{
		"mixed_convection_nusselt_u":                            MixedConvectionNusseltU[float64],
		"mixed_convection_nusselt_propagate":                    MixedConvectionNusseltPropagate[float64],
		"richardson_number_u":                                   RichardsonNumberU[float64],
		"richardson_number_propagate":                           RichardsonNumberPropagate[float64],
		"popiel_churchill_vertical_cylinder_nusselt_u":          PopielChurchillVerticalCylinderNusseltU[float64],
		"popiel_churchill_vertical_cylinder_nusselt_propagate":  PopielChurchillVerticalCylinderNusseltPropagate[float64],
		"kuehn_goldstein_horizontal_cylinder_nusselt_u":         KuehnGoldsteinHorizontalCylinderNusseltU[float64],
		"kuehn_goldstein_horizontal_cylinder_nusselt_propagate": KuehnGoldsteinHorizontalCylinderNusseltPropagate[float64],
		"zukauskas_tube_bank_nusselt_u":                         ZukauskasTubeBankNusseltU[float64],
		"zukauskas_tube_bank_nusselt_propagate":                 ZukauskasTubeBankNusseltPropagate[float64],
		"tube_bank_max_velocity_ratio_u":                        TubeBankMaxVelocityRatioU[float64],
		"tube_bank_max_velocity_ratio_propagate":                TubeBankMaxVelocityRatioPropagate[float64],
	}
}
