// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
import CRiceMathHtConv

/// Annular fin efficiency adiabatic tip; see fin input units and limits.
public func annularFinEfficiencyAdiabaticTip(innerMr: Float, outerMr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_annular_fin_efficiency_adiabatic_tip_f32(innerMr, outerMr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Annular fin efficiency adiabatic tip; see fin input units and limits.
public func annularFinEfficiencyAdiabaticTip(innerMr: Double, outerMr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_annular_fin_efficiency_adiabatic_tip(innerMr, outerMr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Annular fin efficiency convective tip; see fin input units and limits.
public func annularFinEfficiencyConvectiveTip(innerMr: Float, outerMr: Float, tipParameter: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_annular_fin_efficiency_convective_tip_f32(innerMr, outerMr, tipParameter, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Annular fin efficiency convective tip; see fin input units and limits.
public func annularFinEfficiencyConvectiveTip(innerMr: Double, outerMr: Double, tipParameter: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_annular_fin_efficiency_convective_tip(innerMr, outerMr, tipParameter, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Catton's vertical cavity Nusselt number, with `g = (Pr/(0.2 + Pr)) Ra`:
public func cattonVerticalEnclosureNusselt(ra: Float, pr: Float, hOverL: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_catton_vertical_enclosure_nusselt_f32(ra, pr, hOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Catton's vertical cavity Nusselt number, with `g = (Pr/(0.2 + Pr)) Ra`:
public func cattonVerticalEnclosureNusselt(ra: Double, pr: Double, hOverL: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_catton_vertical_enclosure_nusselt(ra, pr, hOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Churchill-Bernstein cylinder Nusselt number
public func churchillBernsteinCylinderNusselt(re: Float, pr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_churchill_bernstein_cylinder_nusselt_f32(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Churchill-Bernstein cylinder Nusselt number
public func churchillBernsteinCylinderNusselt(re: Double, pr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_churchill_bernstein_cylinder_nusselt(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Nusselt number of natural convection on an isothermal horizontal cylinder
public func churchillChuHorizontalCylinderNusselt(ra: Float, pr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32(ra, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Nusselt number of natural convection on an isothermal horizontal cylinder
public func churchillChuHorizontalCylinderNusselt(ra: Double, pr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_churchill_chu_horizontal_cylinder_nusselt(ra, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Nusselt number of laminar natural convection on an isothermal vertical plate
public func churchillChuVerticalPlateLaminarNusselt(ra: Float, pr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32(ra, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Nusselt number of laminar natural convection on an isothermal vertical plate
public func churchillChuVerticalPlateLaminarNusselt(ra: Double, pr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_churchill_chu_vertical_plate_laminar_nusselt(ra, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Nusselt number of natural convection on an isothermal vertical plate
public func churchillChuVerticalPlateNusselt(ra: Float, pr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_churchill_chu_vertical_plate_nusselt_f32(ra, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Nusselt number of natural convection on an isothermal vertical plate
public func churchillChuVerticalPlateNusselt(ra: Double, pr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_churchill_chu_vertical_plate_nusselt(ra, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The Churchill-Ozoe laminar local Nusselt number
public func churchillOzoeFlatPlateLocalNusselt(re: Float, pr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The Churchill-Ozoe laminar local Nusselt number
public func churchillOzoeFlatPlateLocalNusselt(re: Double, pr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_churchill_ozoe_flat_plate_local_nusselt(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// churchill ozoe heat flux local nusselt; Re below 5e5.
public func churchillOzoeHeatFluxLocalNusselt(re: Float, pr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_churchill_ozoe_heat_flux_local_nusselt_f32(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// churchill ozoe heat flux local nusselt; Re below 5e5.
public func churchillOzoeHeatFluxLocalNusselt(re: Double, pr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_churchill_ozoe_heat_flux_local_nusselt(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Nusselt number of natural convection on an isothermal sphere
public func churchillSphereNaturalNusselt(ra: Float, pr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_churchill_sphere_natural_nusselt_f32(ra, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Nusselt number of natural convection on an isothermal sphere
public func churchillSphereNaturalNusselt(ra: Double, pr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_churchill_sphere_natural_nusselt(ra, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Colburn Nusselt number.
public func colburnNusselt(re: Float, pr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_colburn_nusselt_f32(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Colburn Nusselt number.
public func colburnNusselt(re: Double, pr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_colburn_nusselt(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Colebrook friction factor for a rough tube.
public func colebrookFrictionFactor(re: Float, relRoughness: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_colebrook_friction_factor_f32(re, relRoughness, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Colebrook friction factor for a rough tube.
public func colebrookFrictionFactor(re: Double, relRoughness: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_colebrook_friction_factor(re, relRoughness, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The effective conductivity ratio `k_eff / k` between concentric cylinders
public func concentricCylindersConductivityRatio(ra: Float, pr: Float, diameterRatio: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_concentric_cylinders_conductivity_ratio_f32(ra, pr, diameterRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The effective conductivity ratio `k_eff / k` between concentric cylinders
public func concentricCylindersConductivityRatio(ra: Double, pr: Double, diameterRatio: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_concentric_cylinders_conductivity_ratio(ra, pr, diameterRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The effective conductivity ratio `k_eff / k` between concentric spheres
public func concentricSpheresConductivityRatio(ra: Float, pr: Float, diameterRatio: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_concentric_spheres_conductivity_ratio_f32(ra, pr, diameterRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The effective conductivity ratio `k_eff / k` between concentric spheres
public func concentricSpheresConductivityRatio(ra: Double, pr: Double, diameterRatio: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_concentric_spheres_conductivity_ratio(ra, pr, diameterRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Condensate mass flow per unit width of a plate.
public func condensateFlowPerWidth(meanCoefficient: Float, deltaT: Float, length: Float, latentHeat: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_condensate_flow_per_width_f32(meanCoefficient, deltaT, length, latentHeat, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Condensate mass flow per unit width of a plate.
public func condensateFlowPerWidth(meanCoefficient: Double, deltaT: Double, length: Double, latentHeat: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_condensate_flow_per_width(meanCoefficient, deltaT, length, latentHeat, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Corrected fin length; see fin input units and limits.
public func correctedFinLength(length: Float, areaOverPerimeter: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_corrected_fin_length_f32(length, areaOverPerimeter, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Corrected fin length; see fin input units and limits.
public func correctedFinLength(length: Double, areaOverPerimeter: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_corrected_fin_length(length, areaOverPerimeter, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Dittus-Boelter Nusselt number; `heat_flow` is 0 (to fluid) or 1 (from fluid).
public func dittusBoelterNusselt(re: Float, pr: Float, heatFlow: Int32) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_dittus_boelter_nusselt_f32(re, pr, heatFlow, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Dittus-Boelter Nusselt number; `heat_flow` is 0 (to fluid) or 1 (from fluid).
public func dittusBoelterNusselt(re: Double, pr: Double, heatFlow: Int32) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_dittus_boelter_nusselt(re, pr, heatFlow, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// fand cylinder nusselt; Re from 0.1 to 1e5.
public func fandCylinderNusselt(re: Float, pr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_fand_cylinder_nusselt_f32(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// fand cylinder nusselt; Re from 0.1 to 1e5.
public func fandCylinderNusselt(re: Double, pr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_fand_cylinder_nusselt(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Film Reynolds number of a condensate flow per unit width.
public func filmReynoldsNumber(flow: Float, liquidViscosity: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_film_reynolds_number_f32(flow, liquidViscosity, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Film Reynolds number of a condensate flow per unit width.
public func filmReynoldsNumber(flow: Double, liquidViscosity: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_film_reynolds_number(flow, liquidViscosity, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The laminar mean Nusselt number, `Nu_L = 0.664 Re_L^(1/2) Pr^(1/3)`.
public func flatPlateLaminarAverageNusselt(re: Float, pr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_flat_plate_laminar_average_nusselt_f32(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The laminar mean Nusselt number, `Nu_L = 0.664 Re_L^(1/2) Pr^(1/3)`.
public func flatPlateLaminarAverageNusselt(re: Double, pr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_flat_plate_laminar_average_nusselt(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// flat plate laminar heat flux local nusselt; Re below 5e5; Pr at least 0.6.
public func flatPlateLaminarHeatFluxLocalNusselt(re: Float, pr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_flat_plate_laminar_heat_flux_local_nusselt_f32(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// flat plate laminar heat flux local nusselt; Re below 5e5; Pr at least 0.6.
public func flatPlateLaminarHeatFluxLocalNusselt(re: Double, pr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_flat_plate_laminar_heat_flux_local_nusselt(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The laminar local Nusselt number, `Nu_x = 0.332 Re_x^(1/2) Pr^(1/3)`.
public func flatPlateLaminarLocalNusselt(re: Float, pr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_flat_plate_laminar_local_nusselt_f32(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The laminar local Nusselt number, `Nu_x = 0.332 Re_x^(1/2) Pr^(1/3)`.
public func flatPlateLaminarLocalNusselt(re: Double, pr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_flat_plate_laminar_local_nusselt(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The mixed mean Nusselt number, `Nu_L = (0.037 Re_L^0.8 - A) Pr^(1/3)`
public func flatPlateMixedAverageNusselt(re: Float, pr: Float, reC: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_flat_plate_mixed_average_nusselt_f32(re, pr, reC, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The mixed mean Nusselt number, `Nu_L = (0.037 Re_L^0.8 - A) Pr^(1/3)`
public func flatPlateMixedAverageNusselt(re: Double, pr: Double, reC: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_flat_plate_mixed_average_nusselt(re, pr, reC, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// flat plate turbulent heat flux local nusselt; Re from 5e5 to 1e8; Pr from 0.6 to 60.
public func flatPlateTurbulentHeatFluxLocalNusselt(re: Float, pr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt_f32(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// flat plate turbulent heat flux local nusselt; Re from 5e5 to 1e8; Pr from 0.6 to 60.
public func flatPlateTurbulentHeatFluxLocalNusselt(re: Double, pr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The turbulent local Nusselt number, `Nu_x = 0.0296 Re_x^0.8 Pr^(1/3)`.
public func flatPlateTurbulentLocalNusselt(re: Float, pr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_flat_plate_turbulent_local_nusselt_f32(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The turbulent local Nusselt number, `Nu_x = 0.0296 Re_x^0.8 Pr^(1/3)`.
public func flatPlateTurbulentLocalNusselt(re: Double, pr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_flat_plate_turbulent_local_nusselt(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Globe-Dropkin's horizontal enclosure Nusselt number, `0.069 Ra^(1/3) Pr^0.074`.
public func globeDropkinHorizontalEnclosureNusselt(ra: Float, pr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32(ra, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Globe-Dropkin's horizontal enclosure Nusselt number, `0.069 Ra^(1/3) Pr^0.074`.
public func globeDropkinHorizontalEnclosureNusselt(ra: Double, pr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_globe_dropkin_horizontal_enclosure_nusselt(ra, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Gnielinski Nusselt number for a Darcy friction factor `fd`.
public func gnielinskiNusselt(re: Float, pr: Float, fd: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_gnielinski_nusselt_f32(re, pr, fd, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Gnielinski Nusselt number for a Darcy friction factor `fd`.
public func gnielinskiNusselt(re: Double, pr: Double, fd: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_gnielinski_nusselt(re, pr, fd, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Haaland friction factor for a rough tube.
public func haalandFrictionFactor(re: Float, relRoughness: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_haaland_friction_factor_f32(re, relRoughness, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Haaland friction factor for a rough tube.
public func haalandFrictionFactor(re: Double, relRoughness: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_haaland_friction_factor(re, relRoughness, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Hausen Nusselt number for laminar thermal entry flow.
public func hausenNusselt(re: Float, pr: Float, dOverL: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_hausen_nusselt_f32(re, pr, dOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Hausen Nusselt number for laminar thermal entry flow.
public func hausenNusselt(re: Double, pr: Double, dOverL: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_hausen_nusselt(re, pr, dOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Hollands' horizontal air-layer Nusselt number
public func hollandsHorizontalEnclosureNusselt(ra: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_hollands_horizontal_enclosure_nusselt_f32(ra, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Hollands' horizontal air-layer Nusselt number
public func hollandsHorizontalEnclosureNusselt(ra: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_hollands_horizontal_enclosure_nusselt(ra, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Nusselt number for a hot horizontal surface facing down (or a cold surface up).
public func horizontalPlateLowerHotNusselt(ra: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_horizontal_plate_lower_hot_nusselt_f32(ra, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Nusselt number for a hot horizontal surface facing down (or a cold surface up).
public func horizontalPlateLowerHotNusselt(ra: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_horizontal_plate_lower_hot_nusselt(ra, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Nusselt number for a hot horizontal surface facing up (or a cold surface down).
public func horizontalPlateUpperHotNusselt(ra: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_horizontal_plate_upper_hot_nusselt_f32(ra, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Nusselt number for a hot horizontal surface facing up (or a cold surface down).
public func horizontalPlateUpperHotNusselt(ra: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_horizontal_plate_upper_hot_nusselt(ra, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Gravity component along an inclined plate; `angle` in radian from the vertical.
public func inclinedPlateGravity(g: Float, angle: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_inclined_plate_gravity_f32(g, angle, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Gravity component along an inclined plate; `angle` in radian from the vertical.
public func inclinedPlateGravity(g: Double, angle: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_inclined_plate_gravity(g, angle, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Kuehn-Goldstein horizontal cylinder natural convection Nusselt number.
public func kuehnGoldsteinHorizontalCylinderNusselt(ra: Float, pr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt_f32(ra, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Kuehn-Goldstein horizontal cylinder natural convection Nusselt number.
public func kuehnGoldsteinHorizontalCylinderNusselt(ra: Double, pr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt(ra, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// lyon nusselt; Pe from 100 to 1e4.
public func lyonNusselt(pe: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_lyon_nusselt_f32(pe, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// lyon nusselt; Pe from 100 to 1e4.
public func lyonNusselt(pe: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_lyon_nusselt(pe, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// MacGregor-Emery's vertical cavity Nusselt number, `0.42 Ra^(1/4) Pr^0.012 / (H/L)^0.3`.
public func macgregorEmeryVerticalEnclosureNusselt(ra: Float, pr: Float, hOverL: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32(ra, pr, hOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// MacGregor-Emery's vertical cavity Nusselt number, `0.42 Ra^(1/4) Pr^0.012 / (H/L)^0.3`.
public func macgregorEmeryVerticalEnclosureNusselt(ra: Double, pr: Double, hOverL: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_macgregor_emery_vertical_enclosure_nusselt(ra, pr, hOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Mixed convection Nusselt number; `assisting` is 0 (opposing) or 1 (assisting).
public func mixedConvectionNusselt(nuForced: Float, nuNatural: Float, exponent: Float, assisting: Int32) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_mixed_convection_nusselt_f32(nuForced, nuNatural, exponent, assisting, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Mixed convection Nusselt number; `assisting` is 0 (opposing) or 1 (assisting).
public func mixedConvectionNusselt(nuForced: Double, nuNatural: Double, exponent: Double, assisting: Int32) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_mixed_convection_nusselt(nuForced, nuNatural, exponent, assisting, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Nusselt mean film condensation coefficient of a plate of height `length`.
public func nusseltFilmCondensationPlate(rl: Float, rv: Float, ml: Float, kl: Float, cpl: Float, hfg: Float, st: Float, g: Float, length: Float, deltaT: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_nusselt_film_condensation_plate_f32(rl, rv, ml, kl, cpl, hfg, st, g, length, deltaT, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Nusselt mean film condensation coefficient of a plate of height `length`.
public func nusseltFilmCondensationPlate(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, length: Double, deltaT: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_nusselt_film_condensation_plate(rl, rv, ml, kl, cpl, hfg, st, g, length, deltaT, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Nusselt local film condensation coefficient at distance `x` from the top.
public func nusseltFilmLocalCoefficient(rl: Float, rv: Float, ml: Float, kl: Float, cpl: Float, hfg: Float, st: Float, g: Float, x: Float, deltaT: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_nusselt_film_local_coefficient_f32(rl, rv, ml, kl, cpl, hfg, st, g, x, deltaT, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Nusselt local film condensation coefficient at distance `x` from the top.
public func nusseltFilmLocalCoefficient(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, x: Double, deltaT: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_nusselt_film_local_coefficient(rl, rv, ml, kl, cpl, hfg, st, g, x, deltaT, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Nusselt condensate film thickness at distance `x` from the top.
public func nusseltFilmThickness(rl: Float, rv: Float, ml: Float, kl: Float, cpl: Float, hfg: Float, st: Float, g: Float, x: Float, deltaT: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_nusselt_film_thickness_f32(rl, rv, ml, kl, cpl, hfg, st, g, x, deltaT, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Nusselt condensate film thickness at distance `x` from the top.
public func nusseltFilmThickness(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, x: Double, deltaT: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_nusselt_film_thickness(rl, rv, ml, kl, cpl, hfg, st, g, x, deltaT, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Overall surface efficiency; see fin input units and limits.
public func overallSurfaceEfficiency(finEfficiency: Float, finArea: Float, totalArea: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_overall_surface_efficiency_f32(finEfficiency, finArea, totalArea, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Overall surface efficiency; see fin input units and limits.
public func overallSurfaceEfficiency(finEfficiency: Double, finArea: Double, totalArea: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_overall_surface_efficiency(finEfficiency, finArea, totalArea, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// perkins leppert cylinder nusselt; Re from 2e3 to 1.2e5; Pr from 1 to 7.
public func perkinsLeppertCylinderNusselt(re: Float, pr: Float, viscosityRatio: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_perkins_leppert_cylinder_nusselt_f32(re, pr, viscosityRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// perkins leppert cylinder nusselt; Re from 2e3 to 1.2e5; Pr from 1 to 7.
public func perkinsLeppertCylinderNusselt(re: Double, pr: Double, viscosityRatio: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_perkins_leppert_cylinder_nusselt(re, pr, viscosityRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Petukhov friction factor of smooth tubes.
public func petukhovFrictionFactor(re: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_petukhov_friction_factor_f32(re, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Petukhov friction factor of smooth tubes.
public func petukhovFrictionFactor(re: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_petukhov_friction_factor(re, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Petukhov Nusselt number for a Darcy friction factor `fd`.
public func petukhovNusselt(re: Float, pr: Float, fd: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_petukhov_nusselt_f32(re, pr, fd, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Petukhov Nusselt number for a Darcy friction factor `fd`.
public func petukhovNusselt(re: Double, pr: Double, fd: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_petukhov_nusselt(re, pr, fd, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Pin fin efficiency adiabatic tip; see fin input units and limits.
public func pinFinEfficiencyAdiabaticTip(ml: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_pin_fin_efficiency_adiabatic_tip_f32(ml, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Pin fin efficiency adiabatic tip; see fin input units and limits.
public func pinFinEfficiencyAdiabaticTip(ml: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_pin_fin_efficiency_adiabatic_tip(ml, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Pin fin efficiency convective tip; see fin input units and limits.
public func pinFinEfficiencyConvectiveTip(ml: Float, tipParameter: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_pin_fin_efficiency_convective_tip_f32(ml, tipParameter, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Pin fin efficiency convective tip; see fin input units and limits.
public func pinFinEfficiencyConvectiveTip(ml: Double, tipParameter: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_pin_fin_efficiency_convective_tip(ml, tipParameter, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Popiel-Churchill vertical cylinder natural convection Nusselt number.
public func popielChurchillVerticalCylinderNusselt(ra: Float, pr: Float, lOverD: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_popiel_churchill_vertical_cylinder_nusselt_f32(ra, pr, lOverD, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Popiel-Churchill vertical cylinder natural convection Nusselt number.
public func popielChurchillVerticalCylinderNusselt(ra: Double, pr: Double, lOverD: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_popiel_churchill_vertical_cylinder_nusselt(ra, pr, lOverD, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Hydraulic diameter of a rectangular duct; no range flag.
public func rectangularHydraulicDiameter(width: Float, height: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_rectangular_hydraulic_diameter_f32(width, height, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Hydraulic diameter of a rectangular duct; no range flag.
public func rectangularHydraulicDiameter(width: Double, height: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_rectangular_hydraulic_diameter(width, height, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Richardson number `Gr / Re^2`.
public func richardsonNumber(gr: Float, re: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_richardson_number_f32(gr, re, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Richardson number `Gr / Re^2`.
public func richardsonNumber(gr: Double, re: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_richardson_number(gr, re, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Rohsenow wall excess temperature for a given heat flux.
public func rohsenowExcessTemperature(rl: Float, rv: Float, ml: Float, kl: Float, cpl: Float, hfg: Float, st: Float, g: Float, csf: Float, n: Float, heatFlux: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_rohsenow_excess_temperature_f32(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heatFlux, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Rohsenow wall excess temperature for a given heat flux.
public func rohsenowExcessTemperature(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, csf: Double, n: Double, heatFlux: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_rohsenow_excess_temperature(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heatFlux, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Rohsenow nucleate boiling heat flux from the wall excess temperature `delta_t`.
public func rohsenowHeatFlux(rl: Float, rv: Float, ml: Float, kl: Float, cpl: Float, hfg: Float, st: Float, g: Float, csf: Float, n: Float, deltaT: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_rohsenow_heat_flux_f32(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, deltaT, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Rohsenow nucleate boiling heat flux from the wall excess temperature `delta_t`.
public func rohsenowHeatFlux(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, csf: Double, n: Double, deltaT: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_rohsenow_heat_flux(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, deltaT, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// sanitjai goldstein cylinder nusselt; Re from 2e3 to 9e4; Pr from 0.7 to 176.
public func sanitjaiGoldsteinCylinderNusselt(re: Float, pr: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_sanitjai_goldstein_cylinder_nusselt_f32(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// sanitjai goldstein cylinder nusselt; Re from 2e3 to 9e4; Pr from 0.7 to 176.
public func sanitjaiGoldsteinCylinderNusselt(re: Double, pr: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_sanitjai_goldstein_cylinder_nusselt(re, pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// seban shimazaki nusselt; Pe from 100 to 1e4.
public func sebanShimazakiNusselt(pe: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_seban_shimazaki_nusselt_f32(pe, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// seban shimazaki nusselt; Pe from 100 to 1e4.
public func sebanShimazakiNusselt(pe: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_seban_shimazaki_nusselt(pe, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Shah entry-length mean Nusselt number at constant wall temperature.
public func shahEntryMeanNusseltT(re: Float, pr: Float, dOverL: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_shah_entry_mean_nusselt_t_f32(re, pr, dOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Shah entry-length mean Nusselt number at constant wall temperature.
public func shahEntryMeanNusseltT(re: Double, pr: Double, dOverL: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_shah_entry_mean_nusselt_t(re, pr, dOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Shah-London rectangular duct Nusselt number at constant heat flux.
public func shahLondonRectangularNusseltH1(aspect: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_shah_london_rectangular_nusselt_h1_f32(aspect, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Shah-London rectangular duct Nusselt number at constant heat flux.
public func shahLondonRectangularNusseltH1(aspect: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_shah_london_rectangular_nusselt_h1(aspect, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Shah-London rectangular duct Nusselt number at constant wall temperature.
public func shahLondonRectangularNusseltT(aspect: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_shah_london_rectangular_nusselt_t_f32(aspect, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Shah-London rectangular duct Nusselt number at constant wall temperature.
public func shahLondonRectangularNusseltT(aspect: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_shah_london_rectangular_nusselt_t(aspect, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Sieder-Tate Nusselt number for laminar thermal entry flow.
public func siederTateLaminarNusselt(re: Float, pr: Float, dOverL: Float, viscosityRatio: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_sieder_tate_laminar_nusselt_f32(re, pr, dOverL, viscosityRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Sieder-Tate Nusselt number for laminar thermal entry flow.
public func siederTateLaminarNusselt(re: Double, pr: Double, dOverL: Double, viscosityRatio: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_sieder_tate_laminar_nusselt(re, pr, dOverL, viscosityRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Sieder-Tate Nusselt number for turbulent flow.
public func siederTateTurbulentNusselt(re: Float, pr: Float, viscosityRatio: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_sieder_tate_turbulent_nusselt_f32(re, pr, viscosityRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Sieder-Tate Nusselt number for turbulent flow.
public func siederTateTurbulentNusselt(re: Double, pr: Double, viscosityRatio: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_sieder_tate_turbulent_nusselt(re, pr, viscosityRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// skupinski nusselt; Pe from 100 to 1e4.
public func skupinskiNusselt(pe: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_skupinski_nusselt_f32(pe, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// skupinski nusselt; Pe from 100 to 1e4.
public func skupinskiNusselt(pe: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_skupinski_nusselt(pe, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Straight fin efficiency adiabatic tip; see fin input units and limits.
public func straightFinEfficiencyAdiabaticTip(ml: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_straight_fin_efficiency_adiabatic_tip_f32(ml, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Straight fin efficiency adiabatic tip; see fin input units and limits.
public func straightFinEfficiencyAdiabaticTip(ml: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_straight_fin_efficiency_adiabatic_tip(ml, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Straight fin efficiency convective tip; see fin input units and limits.
public func straightFinEfficiencyConvectiveTip(ml: Float, tipParameter: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_straight_fin_efficiency_convective_tip_f32(ml, tipParameter, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Straight fin efficiency convective tip; see fin input units and limits.
public func straightFinEfficiencyConvectiveTip(ml: Double, tipParameter: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_straight_fin_efficiency_convective_tip(ml, tipParameter, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Swamee-Jain friction factor for a rough tube.
public func swameeJainFrictionFactor(re: Float, relRoughness: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_swamee_jain_friction_factor_f32(re, relRoughness, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Swamee-Jain friction factor for a rough tube.
public func swameeJainFrictionFactor(re: Double, relRoughness: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_swamee_jain_friction_factor(re, relRoughness, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The largest velocity in a tube bank over the approach velocity, `V_max / V`.
public func tubeBankMaxVelocityRatio(layout: Int32, stOverD: Float, slOverD: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_tube_bank_max_velocity_ratio_f32(layout, stOverD, slOverD, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The largest velocity in a tube bank over the approach velocity, `V_max / V`.
public func tubeBankMaxVelocityRatio(layout: Int32, stOverD: Double, slOverD: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_tube_bank_max_velocity_ratio(layout, stOverD, slOverD, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// unheated start laminar factor; No range flag; returns a multiplier; 0 <= `xi_over_x` < 1.
public func unheatedStartLaminarFactor(xiOverX: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_unheated_start_laminar_factor_f32(xiOverX, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// unheated start laminar factor; No range flag; returns a multiplier; 0 <= `xi_over_x` < 1.
public func unheatedStartLaminarFactor(xiOverX: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_unheated_start_laminar_factor(xiOverX, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// unheated start turbulent factor; No range flag; returns a multiplier; 0 <= `xi_over_x` < 1.
public func unheatedStartTurbulentFactor(xiOverX: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_unheated_start_turbulent_factor_f32(xiOverX, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// unheated start turbulent factor; No range flag; returns a multiplier; 0 <= `xi_over_x` < 1.
public func unheatedStartTurbulentFactor(xiOverX: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_unheated_start_turbulent_factor(xiOverX, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// VDI laminar mean Nusselt number at constant wall temperature.
public func vdiLaminarMeanNusseltT(re: Float, pr: Float, dOverL: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_vdi_laminar_mean_nusselt_t_f32(re, pr, dOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// VDI laminar mean Nusselt number at constant wall temperature.
public func vdiLaminarMeanNusseltT(re: Double, pr: Double, dOverL: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_vdi_laminar_mean_nusselt_t(re, pr, dOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Whitaker sphere Nusselt number
public func whitakerSphereNusselt(re: Float, pr: Float, viscosityRatio: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_whitaker_sphere_nusselt_f32(re, pr, viscosityRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Whitaker sphere Nusselt number
public func whitakerSphereNusselt(re: Double, pr: Double, viscosityRatio: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_whitaker_sphere_nusselt(re, pr, viscosityRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// Zuber critical heat flux with a given constant.
public func zuberCriticalHeatFlux(rl: Float, rv: Float, ml: Float, kl: Float, cpl: Float, hfg: Float, st: Float, g: Float, constant: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_zuber_critical_heat_flux_f32(rl, rv, ml, kl, cpl, hfg, st, g, constant, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// Zuber critical heat flux with a given constant.
public func zuberCriticalHeatFlux(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, constant: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_zuber_critical_heat_flux(rl, rv, ml, kl, cpl, hfg, st, g, constant, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Zukauskas cylinder Nusselt number, `C Re^m Pr^n (Pr/Pr_wall)^(1/4)`.
public func zukauskasCylinderNusselt(re: Float, pr: Float, prWall: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_zukauskas_cylinder_nusselt_f32(re, pr, prWall, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Zukauskas cylinder Nusselt number, `C Re^m Pr^n (Pr/Pr_wall)^(1/4)`.
public func zukauskasCylinderNusselt(re: Double, pr: Double, prWall: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_zukauskas_cylinder_nusselt(re, pr, prWall, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The Zukauskas correction for a tube bank with fewer than 20 rows; 1 from 20 rows.
public func zukauskasRowCorrectionF32(layout: Int32, rows: UInt32) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_zukauskas_row_correction_f32(layout, rows, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The Zukauskas correction for a tube bank with fewer than 20 rows; 1 from 20 rows.
public func zukauskasRowCorrection(layout: Int32, rows: UInt32) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_zukauskas_row_correction(layout, rows, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Nusselt number of a tube bank in cross flow (Zukauskas).
public func zukauskasTubeBankNusselt(layout: Int32, re: Float, pr: Float, prWall: Float, stOverSl: Float) throws -> EstimateFloat {
    var out = rm_htconv_estimate_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_zukauskas_tube_bank_nusselt_f32(layout, re, pr, prWall, stOverSl, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return EstimateFloat(value: out.value, outOfRange: out.out_of_range)
}

/// The mean Nusselt number of a tube bank in cross flow (Zukauskas).
public func zukauskasTubeBankNusselt(layout: Int32, re: Double, pr: Double, prWall: Double, stOverSl: Double) throws -> Estimate {
    var out = rm_htconv_estimate()
    var detail = rm_htconv_error_detail()
    let code = rm_htconv_zukauskas_tube_bank_nusselt(layout, re, pr, prWall, stOverSl, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Estimate(value: out.value, outOfRange: out.out_of_range)
}

/// The error kind of a code (`code & 255`).
public func errorKind(_ code: Int32) -> Int32 {
    rm_htconv_error_kind(code)
}

/// The name of the error kind of a code, as a static C string.
public func errorKindName(_ code: Int32) -> String {
    String(cString: rm_htconv_error_kind_name(code))
}

/// The version of the core crate as a static, zero-terminated C string.
public func version() -> String {
    String(cString: rm_htconv_version())
}

/// The Zuber constant of a large flat plate, `f64`.
public func zuberLargePlateConstant() -> Double {
    rm_htconv_zuber_large_plate_constant()
}

/// The Zuber constant of a large flat plate, `f32`.
public func zuberLargePlateConstantF32() -> Float {
    rm_htconv_zuber_large_plate_constant_f32()
}

/// Static text of a note; do not free.
public func noteText(_ note: Int32) -> String {
    String(cString: rm_ht_conv_note_text(note))
}

