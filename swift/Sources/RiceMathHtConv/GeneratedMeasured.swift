// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
import CRiceMathHtConv

public func annularFinEfficiencyAdiabaticTip(innerMr: MeasuredFloat, outerMr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_innerMr = innerMr.cValue
    var c_outerMr = outerMr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_annular_fin_efficiency_adiabatic_tip_f32_u(&c_innerMr, &c_outerMr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func annularFinEfficiencyAdiabaticTip(innerMr: Measured, outerMr: Measured) throws -> MeasuredResult {
    var c_innerMr = innerMr.cValue
    var c_outerMr = outerMr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_annular_fin_efficiency_adiabatic_tip_u(&c_innerMr, &c_outerMr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func annularFinEfficiencyConvectiveTip(innerMr: MeasuredFloat, outerMr: MeasuredFloat, tipParameter: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_innerMr = innerMr.cValue
    var c_outerMr = outerMr.cValue
    var c_tipParameter = tipParameter.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_annular_fin_efficiency_convective_tip_f32_u(&c_innerMr, &c_outerMr, &c_tipParameter, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func annularFinEfficiencyConvectiveTip(innerMr: Measured, outerMr: Measured, tipParameter: Measured) throws -> MeasuredResult {
    var c_innerMr = innerMr.cValue
    var c_outerMr = outerMr.cValue
    var c_tipParameter = tipParameter.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_annular_fin_efficiency_convective_tip_u(&c_innerMr, &c_outerMr, &c_tipParameter, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func cattonVerticalEnclosureNusselt(ra: MeasuredFloat, pr: MeasuredFloat, hOverL: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var c_hOverL = hOverL.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_catton_vertical_enclosure_nusselt_f32_u(&c_ra, &c_pr, &c_hOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func cattonVerticalEnclosureNusselt(ra: Measured, pr: Measured, hOverL: Measured) throws -> MeasuredResult {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var c_hOverL = hOverL.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_catton_vertical_enclosure_nusselt_u(&c_ra, &c_pr, &c_hOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func churchillBernsteinCylinderNusselt(re: MeasuredFloat, pr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_bernstein_cylinder_nusselt_f32_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func churchillBernsteinCylinderNusselt(re: Measured, pr: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_bernstein_cylinder_nusselt_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func churchillChuHorizontalCylinderNusselt(ra: MeasuredFloat, pr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_chu_horizontal_cylinder_nusselt_f32_u(&c_ra, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func churchillChuHorizontalCylinderNusselt(ra: Measured, pr: Measured) throws -> MeasuredResult {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_chu_horizontal_cylinder_nusselt_u(&c_ra, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func churchillChuVerticalPlateLaminarNusselt(ra: MeasuredFloat, pr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_chu_vertical_plate_laminar_nusselt_f32_u(&c_ra, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func churchillChuVerticalPlateLaminarNusselt(ra: Measured, pr: Measured) throws -> MeasuredResult {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_chu_vertical_plate_laminar_nusselt_u(&c_ra, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func churchillChuVerticalPlateNusselt(ra: MeasuredFloat, pr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_chu_vertical_plate_nusselt_f32_u(&c_ra, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func churchillChuVerticalPlateNusselt(ra: Measured, pr: Measured) throws -> MeasuredResult {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_chu_vertical_plate_nusselt_u(&c_ra, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func churchillOzoeFlatPlateLocalNusselt(re: MeasuredFloat, pr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_ozoe_flat_plate_local_nusselt_f32_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func churchillOzoeFlatPlateLocalNusselt(re: Measured, pr: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_ozoe_flat_plate_local_nusselt_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func churchillOzoeHeatFluxLocalNusselt(re: MeasuredFloat, pr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_ozoe_heat_flux_local_nusselt_f32_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func churchillOzoeHeatFluxLocalNusselt(re: Measured, pr: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_ozoe_heat_flux_local_nusselt_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func churchillSphereNaturalNusselt(ra: MeasuredFloat, pr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_sphere_natural_nusselt_f32_u(&c_ra, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func churchillSphereNaturalNusselt(ra: Measured, pr: Measured) throws -> MeasuredResult {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_sphere_natural_nusselt_u(&c_ra, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func colburnNusselt(re: MeasuredFloat, pr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_colburn_nusselt_f32_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func colburnNusselt(re: Measured, pr: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_colburn_nusselt_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func colebrookFrictionFactor(re: MeasuredFloat, relRoughness: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_relRoughness = relRoughness.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_colebrook_friction_factor_f32_u(&c_re, &c_relRoughness, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func colebrookFrictionFactor(re: Measured, relRoughness: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_relRoughness = relRoughness.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_colebrook_friction_factor_u(&c_re, &c_relRoughness, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func concentricCylindersConductivityRatio(ra: MeasuredFloat, pr: MeasuredFloat, diameterRatio: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var c_diameterRatio = diameterRatio.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_concentric_cylinders_conductivity_ratio_f32_u(&c_ra, &c_pr, &c_diameterRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func concentricCylindersConductivityRatio(ra: Measured, pr: Measured, diameterRatio: Measured) throws -> MeasuredResult {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var c_diameterRatio = diameterRatio.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_concentric_cylinders_conductivity_ratio_u(&c_ra, &c_pr, &c_diameterRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func concentricSpheresConductivityRatio(ra: MeasuredFloat, pr: MeasuredFloat, diameterRatio: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var c_diameterRatio = diameterRatio.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_concentric_spheres_conductivity_ratio_f32_u(&c_ra, &c_pr, &c_diameterRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func concentricSpheresConductivityRatio(ra: Measured, pr: Measured, diameterRatio: Measured) throws -> MeasuredResult {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var c_diameterRatio = diameterRatio.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_concentric_spheres_conductivity_ratio_u(&c_ra, &c_pr, &c_diameterRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func correctedFinLength(length: MeasuredFloat, areaOverPerimeter: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_length = length.cValue
    var c_areaOverPerimeter = areaOverPerimeter.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_corrected_fin_length_f32_u(&c_length, &c_areaOverPerimeter, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func correctedFinLength(length: Measured, areaOverPerimeter: Measured) throws -> MeasuredResult {
    var c_length = length.cValue
    var c_areaOverPerimeter = areaOverPerimeter.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_corrected_fin_length_u(&c_length, &c_areaOverPerimeter, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func dittusBoelterNusselt(re: MeasuredFloat, pr: MeasuredFloat, heatFlow: Int32) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_dittus_boelter_nusselt_f32_u(&c_re, &c_pr, heatFlow, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func dittusBoelterNusselt(re: Measured, pr: Measured, heatFlow: Int32) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_dittus_boelter_nusselt_u(&c_re, &c_pr, heatFlow, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func fandCylinderNusselt(re: MeasuredFloat, pr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_fand_cylinder_nusselt_f32_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func fandCylinderNusselt(re: Measured, pr: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_fand_cylinder_nusselt_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func flatPlateLaminarAverageNusselt(re: MeasuredFloat, pr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_laminar_average_nusselt_f32_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func flatPlateLaminarAverageNusselt(re: Measured, pr: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_laminar_average_nusselt_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func flatPlateLaminarHeatFluxLocalNusselt(re: MeasuredFloat, pr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_laminar_heat_flux_local_nusselt_f32_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func flatPlateLaminarHeatFluxLocalNusselt(re: Measured, pr: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_laminar_heat_flux_local_nusselt_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func flatPlateLaminarLocalNusselt(re: MeasuredFloat, pr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_laminar_local_nusselt_f32_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func flatPlateLaminarLocalNusselt(re: Measured, pr: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_laminar_local_nusselt_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func flatPlateMixedAverageNusselt(re: MeasuredFloat, pr: MeasuredFloat, reC: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_reC = reC.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_mixed_average_nusselt_f32_u(&c_re, &c_pr, &c_reC, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func flatPlateMixedAverageNusselt(re: Measured, pr: Measured, reC: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_reC = reC.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_mixed_average_nusselt_u(&c_re, &c_pr, &c_reC, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func flatPlateTurbulentHeatFluxLocalNusselt(re: MeasuredFloat, pr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_turbulent_heat_flux_local_nusselt_f32_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func flatPlateTurbulentHeatFluxLocalNusselt(re: Measured, pr: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_turbulent_heat_flux_local_nusselt_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func flatPlateTurbulentLocalNusselt(re: MeasuredFloat, pr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_turbulent_local_nusselt_f32_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func flatPlateTurbulentLocalNusselt(re: Measured, pr: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_turbulent_local_nusselt_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func globeDropkinHorizontalEnclosureNusselt(ra: MeasuredFloat, pr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_globe_dropkin_horizontal_enclosure_nusselt_f32_u(&c_ra, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func globeDropkinHorizontalEnclosureNusselt(ra: Measured, pr: Measured) throws -> MeasuredResult {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_globe_dropkin_horizontal_enclosure_nusselt_u(&c_ra, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func gnielinskiNusselt(re: MeasuredFloat, pr: MeasuredFloat, fd: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_fd = fd.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_gnielinski_nusselt_f32_u(&c_re, &c_pr, &c_fd, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func gnielinskiNusselt(re: Measured, pr: Measured, fd: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_fd = fd.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_gnielinski_nusselt_u(&c_re, &c_pr, &c_fd, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func haalandFrictionFactor(re: MeasuredFloat, relRoughness: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_relRoughness = relRoughness.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_haaland_friction_factor_f32_u(&c_re, &c_relRoughness, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func haalandFrictionFactor(re: Measured, relRoughness: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_relRoughness = relRoughness.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_haaland_friction_factor_u(&c_re, &c_relRoughness, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func hausenNusselt(re: MeasuredFloat, pr: MeasuredFloat, dOverL: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_dOverL = dOverL.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_hausen_nusselt_f32_u(&c_re, &c_pr, &c_dOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func hausenNusselt(re: Measured, pr: Measured, dOverL: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_dOverL = dOverL.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_hausen_nusselt_u(&c_re, &c_pr, &c_dOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func hollandsHorizontalEnclosureNusselt(ra: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ra = ra.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_hollands_horizontal_enclosure_nusselt_f32_u(&c_ra, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func hollandsHorizontalEnclosureNusselt(ra: Measured) throws -> MeasuredResult {
    var c_ra = ra.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_hollands_horizontal_enclosure_nusselt_u(&c_ra, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func horizontalPlateLowerHotNusselt(ra: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ra = ra.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_horizontal_plate_lower_hot_nusselt_f32_u(&c_ra, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func horizontalPlateLowerHotNusselt(ra: Measured) throws -> MeasuredResult {
    var c_ra = ra.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_horizontal_plate_lower_hot_nusselt_u(&c_ra, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func horizontalPlateUpperHotNusselt(ra: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ra = ra.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_horizontal_plate_upper_hot_nusselt_f32_u(&c_ra, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func horizontalPlateUpperHotNusselt(ra: Measured) throws -> MeasuredResult {
    var c_ra = ra.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_horizontal_plate_upper_hot_nusselt_u(&c_ra, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func kuehnGoldsteinHorizontalCylinderNusselt(ra: MeasuredFloat, pr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_kuehn_goldstein_horizontal_cylinder_nusselt_f32_u(&c_ra, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func kuehnGoldsteinHorizontalCylinderNusselt(ra: Measured, pr: Measured) throws -> MeasuredResult {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_kuehn_goldstein_horizontal_cylinder_nusselt_u(&c_ra, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func lyonNusselt(pe: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_pe = pe.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_lyon_nusselt_f32_u(&c_pe, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func lyonNusselt(pe: Measured) throws -> MeasuredResult {
    var c_pe = pe.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_lyon_nusselt_u(&c_pe, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func macgregorEmeryVerticalEnclosureNusselt(ra: MeasuredFloat, pr: MeasuredFloat, hOverL: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var c_hOverL = hOverL.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_macgregor_emery_vertical_enclosure_nusselt_f32_u(&c_ra, &c_pr, &c_hOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func macgregorEmeryVerticalEnclosureNusselt(ra: Measured, pr: Measured, hOverL: Measured) throws -> MeasuredResult {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var c_hOverL = hOverL.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_macgregor_emery_vertical_enclosure_nusselt_u(&c_ra, &c_pr, &c_hOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func mixedConvectionNusselt(nuForced: MeasuredFloat, nuNatural: MeasuredFloat, exponent: MeasuredFloat, assisting: Int32) throws -> MeasuredResultFloat {
    var c_nuForced = nuForced.cValue
    var c_nuNatural = nuNatural.cValue
    var c_exponent = exponent.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_mixed_convection_nusselt_f32_u(&c_nuForced, &c_nuNatural, &c_exponent, assisting, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func mixedConvectionNusselt(nuForced: Measured, nuNatural: Measured, exponent: Measured, assisting: Int32) throws -> MeasuredResult {
    var c_nuForced = nuForced.cValue
    var c_nuNatural = nuNatural.cValue
    var c_exponent = exponent.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_mixed_convection_nusselt_u(&c_nuForced, &c_nuNatural, &c_exponent, assisting, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func overallSurfaceEfficiency(finEfficiency: MeasuredFloat, finArea: MeasuredFloat, totalArea: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_finEfficiency = finEfficiency.cValue
    var c_finArea = finArea.cValue
    var c_totalArea = totalArea.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_overall_surface_efficiency_f32_u(&c_finEfficiency, &c_finArea, &c_totalArea, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func overallSurfaceEfficiency(finEfficiency: Measured, finArea: Measured, totalArea: Measured) throws -> MeasuredResult {
    var c_finEfficiency = finEfficiency.cValue
    var c_finArea = finArea.cValue
    var c_totalArea = totalArea.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_overall_surface_efficiency_u(&c_finEfficiency, &c_finArea, &c_totalArea, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func perkinsLeppertCylinderNusselt(re: MeasuredFloat, pr: MeasuredFloat, viscosityRatio: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_viscosityRatio = viscosityRatio.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_perkins_leppert_cylinder_nusselt_f32_u(&c_re, &c_pr, &c_viscosityRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func perkinsLeppertCylinderNusselt(re: Measured, pr: Measured, viscosityRatio: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_viscosityRatio = viscosityRatio.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_perkins_leppert_cylinder_nusselt_u(&c_re, &c_pr, &c_viscosityRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func petukhovFrictionFactor(re: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_petukhov_friction_factor_f32_u(&c_re, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func petukhovFrictionFactor(re: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_petukhov_friction_factor_u(&c_re, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func petukhovNusselt(re: MeasuredFloat, pr: MeasuredFloat, fd: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_fd = fd.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_petukhov_nusselt_f32_u(&c_re, &c_pr, &c_fd, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func petukhovNusselt(re: Measured, pr: Measured, fd: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_fd = fd.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_petukhov_nusselt_u(&c_re, &c_pr, &c_fd, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func pinFinEfficiencyAdiabaticTip(ml: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ml = ml.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_pin_fin_efficiency_adiabatic_tip_f32_u(&c_ml, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func pinFinEfficiencyAdiabaticTip(ml: Measured) throws -> MeasuredResult {
    var c_ml = ml.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_pin_fin_efficiency_adiabatic_tip_u(&c_ml, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func pinFinEfficiencyConvectiveTip(ml: MeasuredFloat, tipParameter: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ml = ml.cValue
    var c_tipParameter = tipParameter.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_pin_fin_efficiency_convective_tip_f32_u(&c_ml, &c_tipParameter, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func pinFinEfficiencyConvectiveTip(ml: Measured, tipParameter: Measured) throws -> MeasuredResult {
    var c_ml = ml.cValue
    var c_tipParameter = tipParameter.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_pin_fin_efficiency_convective_tip_u(&c_ml, &c_tipParameter, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func popielChurchillVerticalCylinderNusselt(ra: MeasuredFloat, pr: MeasuredFloat, lOverD: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var c_lOverD = lOverD.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_popiel_churchill_vertical_cylinder_nusselt_f32_u(&c_ra, &c_pr, &c_lOverD, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func popielChurchillVerticalCylinderNusselt(ra: Measured, pr: Measured, lOverD: Measured) throws -> MeasuredResult {
    var c_ra = ra.cValue
    var c_pr = pr.cValue
    var c_lOverD = lOverD.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_popiel_churchill_vertical_cylinder_nusselt_u(&c_ra, &c_pr, &c_lOverD, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func rectangularHydraulicDiameter(width: MeasuredFloat, height: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_width = width.cValue
    var c_height = height.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_rectangular_hydraulic_diameter_f32_u(&c_width, &c_height, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func rectangularHydraulicDiameter(width: Measured, height: Measured) throws -> MeasuredResult {
    var c_width = width.cValue
    var c_height = height.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_rectangular_hydraulic_diameter_u(&c_width, &c_height, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func richardsonNumber(gr: MeasuredFloat, re: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_gr = gr.cValue
    var c_re = re.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_richardson_number_f32_u(&c_gr, &c_re, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func richardsonNumber(gr: Measured, re: Measured) throws -> MeasuredResult {
    var c_gr = gr.cValue
    var c_re = re.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_richardson_number_u(&c_gr, &c_re, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func sanitjaiGoldsteinCylinderNusselt(re: MeasuredFloat, pr: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_sanitjai_goldstein_cylinder_nusselt_f32_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func sanitjaiGoldsteinCylinderNusselt(re: Measured, pr: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_sanitjai_goldstein_cylinder_nusselt_u(&c_re, &c_pr, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func sebanShimazakiNusselt(pe: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_pe = pe.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_seban_shimazaki_nusselt_f32_u(&c_pe, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func sebanShimazakiNusselt(pe: Measured) throws -> MeasuredResult {
    var c_pe = pe.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_seban_shimazaki_nusselt_u(&c_pe, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func shahEntryMeanNusseltT(re: MeasuredFloat, pr: MeasuredFloat, dOverL: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_dOverL = dOverL.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_shah_entry_mean_nusselt_t_f32_u(&c_re, &c_pr, &c_dOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func shahEntryMeanNusseltT(re: Measured, pr: Measured, dOverL: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_dOverL = dOverL.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_shah_entry_mean_nusselt_t_u(&c_re, &c_pr, &c_dOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func shahLondonRectangularNusseltH1(aspect: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_aspect = aspect.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_shah_london_rectangular_nusselt_h1_f32_u(&c_aspect, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func shahLondonRectangularNusseltH1(aspect: Measured) throws -> MeasuredResult {
    var c_aspect = aspect.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_shah_london_rectangular_nusselt_h1_u(&c_aspect, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func shahLondonRectangularNusseltT(aspect: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_aspect = aspect.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_shah_london_rectangular_nusselt_t_f32_u(&c_aspect, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func shahLondonRectangularNusseltT(aspect: Measured) throws -> MeasuredResult {
    var c_aspect = aspect.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_shah_london_rectangular_nusselt_t_u(&c_aspect, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func siederTateLaminarNusselt(re: MeasuredFloat, pr: MeasuredFloat, dOverL: MeasuredFloat, viscosityRatio: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_dOverL = dOverL.cValue
    var c_viscosityRatio = viscosityRatio.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_sieder_tate_laminar_nusselt_f32_u(&c_re, &c_pr, &c_dOverL, &c_viscosityRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func siederTateLaminarNusselt(re: Measured, pr: Measured, dOverL: Measured, viscosityRatio: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_dOverL = dOverL.cValue
    var c_viscosityRatio = viscosityRatio.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_sieder_tate_laminar_nusselt_u(&c_re, &c_pr, &c_dOverL, &c_viscosityRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func siederTateTurbulentNusselt(re: MeasuredFloat, pr: MeasuredFloat, viscosityRatio: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_viscosityRatio = viscosityRatio.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_sieder_tate_turbulent_nusselt_f32_u(&c_re, &c_pr, &c_viscosityRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func siederTateTurbulentNusselt(re: Measured, pr: Measured, viscosityRatio: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_viscosityRatio = viscosityRatio.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_sieder_tate_turbulent_nusselt_u(&c_re, &c_pr, &c_viscosityRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func skupinskiNusselt(pe: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_pe = pe.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_skupinski_nusselt_f32_u(&c_pe, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func skupinskiNusselt(pe: Measured) throws -> MeasuredResult {
    var c_pe = pe.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_skupinski_nusselt_u(&c_pe, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func straightFinEfficiencyAdiabaticTip(ml: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ml = ml.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_straight_fin_efficiency_adiabatic_tip_f32_u(&c_ml, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func straightFinEfficiencyAdiabaticTip(ml: Measured) throws -> MeasuredResult {
    var c_ml = ml.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_straight_fin_efficiency_adiabatic_tip_u(&c_ml, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func straightFinEfficiencyConvectiveTip(ml: MeasuredFloat, tipParameter: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_ml = ml.cValue
    var c_tipParameter = tipParameter.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_straight_fin_efficiency_convective_tip_f32_u(&c_ml, &c_tipParameter, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func straightFinEfficiencyConvectiveTip(ml: Measured, tipParameter: Measured) throws -> MeasuredResult {
    var c_ml = ml.cValue
    var c_tipParameter = tipParameter.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_straight_fin_efficiency_convective_tip_u(&c_ml, &c_tipParameter, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func swameeJainFrictionFactor(re: MeasuredFloat, relRoughness: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_relRoughness = relRoughness.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_swamee_jain_friction_factor_f32_u(&c_re, &c_relRoughness, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func swameeJainFrictionFactor(re: Measured, relRoughness: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_relRoughness = relRoughness.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_swamee_jain_friction_factor_u(&c_re, &c_relRoughness, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func tubeBankMaxVelocityRatio(layout: Int32, stOverD: MeasuredFloat, slOverD: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_stOverD = stOverD.cValue
    var c_slOverD = slOverD.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_tube_bank_max_velocity_ratio_f32_u(layout, &c_stOverD, &c_slOverD, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func tubeBankMaxVelocityRatio(layout: Int32, stOverD: Measured, slOverD: Measured) throws -> MeasuredResult {
    var c_stOverD = stOverD.cValue
    var c_slOverD = slOverD.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_tube_bank_max_velocity_ratio_u(layout, &c_stOverD, &c_slOverD, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func unheatedStartLaminarFactor(xiOverX: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_xiOverX = xiOverX.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_unheated_start_laminar_factor_f32_u(&c_xiOverX, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func unheatedStartLaminarFactor(xiOverX: Measured) throws -> MeasuredResult {
    var c_xiOverX = xiOverX.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_unheated_start_laminar_factor_u(&c_xiOverX, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func unheatedStartTurbulentFactor(xiOverX: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_xiOverX = xiOverX.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_unheated_start_turbulent_factor_f32_u(&c_xiOverX, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func unheatedStartTurbulentFactor(xiOverX: Measured) throws -> MeasuredResult {
    var c_xiOverX = xiOverX.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_unheated_start_turbulent_factor_u(&c_xiOverX, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func vdiLaminarMeanNusseltT(re: MeasuredFloat, pr: MeasuredFloat, dOverL: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_dOverL = dOverL.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_vdi_laminar_mean_nusselt_t_f32_u(&c_re, &c_pr, &c_dOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func vdiLaminarMeanNusseltT(re: Measured, pr: Measured, dOverL: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_dOverL = dOverL.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_vdi_laminar_mean_nusselt_t_u(&c_re, &c_pr, &c_dOverL, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func whitakerSphereNusselt(re: MeasuredFloat, pr: MeasuredFloat, viscosityRatio: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_viscosityRatio = viscosityRatio.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_whitaker_sphere_nusselt_f32_u(&c_re, &c_pr, &c_viscosityRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func whitakerSphereNusselt(re: Measured, pr: Measured, viscosityRatio: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_viscosityRatio = viscosityRatio.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_whitaker_sphere_nusselt_u(&c_re, &c_pr, &c_viscosityRatio, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func zukauskasCylinderNusselt(re: MeasuredFloat, pr: MeasuredFloat, prWall: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_prWall = prWall.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_zukauskas_cylinder_nusselt_f32_u(&c_re, &c_pr, &c_prWall, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func zukauskasCylinderNusselt(re: Measured, pr: Measured, prWall: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_prWall = prWall.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_zukauskas_cylinder_nusselt_u(&c_re, &c_pr, &c_prWall, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func zukauskasTubeBankNusselt(layout: Int32, re: MeasuredFloat, pr: MeasuredFloat, prWall: MeasuredFloat, stOverSl: MeasuredFloat) throws -> MeasuredResultFloat {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_prWall = prWall.cValue
    var c_stOverSl = stOverSl.cValue
    var out = rm_measured_out_f32()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_zukauskas_tube_bank_nusselt_f32_u(layout, &c_re, &c_pr, &c_prWall, &c_stOverSl, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

public func zukauskasTubeBankNusselt(layout: Int32, re: Measured, pr: Measured, prWall: Measured, stOverSl: Measured) throws -> MeasuredResult {
    var c_re = re.cValue
    var c_pr = pr.cValue
    var c_prWall = prWall.cValue
    var c_stOverSl = stOverSl.cValue
    var out = rm_measured_out()
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_zukauskas_tube_bank_nusselt_u(layout, &c_re, &c_pr, &c_prWall, &c_stOverSl, &out, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))
}

