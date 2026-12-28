// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
import CRiceMathHtConv

public func annularFinEfficiencyAdiabaticTipPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_annular_fin_efficiency_adiabatic_tip_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func annularFinEfficiencyAdiabaticTipPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_annular_fin_efficiency_adiabatic_tip_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func annularFinEfficiencyConvectiveTipPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_annular_fin_efficiency_convective_tip_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func annularFinEfficiencyConvectiveTipPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_annular_fin_efficiency_convective_tip_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func cattonVerticalEnclosureNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_catton_vertical_enclosure_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func cattonVerticalEnclosureNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_catton_vertical_enclosure_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func churchillBernsteinCylinderNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_bernstein_cylinder_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func churchillBernsteinCylinderNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_bernstein_cylinder_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func churchillChuHorizontalCylinderNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_chu_horizontal_cylinder_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func churchillChuHorizontalCylinderNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_chu_horizontal_cylinder_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func churchillChuVerticalPlateLaminarNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_chu_vertical_plate_laminar_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func churchillChuVerticalPlateLaminarNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_chu_vertical_plate_laminar_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func churchillChuVerticalPlateNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_chu_vertical_plate_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func churchillChuVerticalPlateNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_chu_vertical_plate_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func churchillOzoeFlatPlateLocalNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_ozoe_flat_plate_local_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func churchillOzoeFlatPlateLocalNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_ozoe_flat_plate_local_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func churchillOzoeHeatFluxLocalNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_ozoe_heat_flux_local_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func churchillOzoeHeatFluxLocalNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_ozoe_heat_flux_local_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func churchillSphereNaturalNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_sphere_natural_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func churchillSphereNaturalNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_churchill_sphere_natural_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func colburnNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_colburn_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func colburnNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_colburn_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func colebrookFrictionFactorPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_colebrook_friction_factor_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func colebrookFrictionFactorPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_colebrook_friction_factor_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func concentricCylindersConductivityRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_concentric_cylinders_conductivity_ratio_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func concentricCylindersConductivityRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_concentric_cylinders_conductivity_ratio_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func concentricSpheresConductivityRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_concentric_spheres_conductivity_ratio_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func concentricSpheresConductivityRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_concentric_spheres_conductivity_ratio_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func correctedFinLengthPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_corrected_fin_length_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func correctedFinLengthPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_corrected_fin_length_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func dittusBoelterNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil, heatFlow: Int32) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_dittus_boelter_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, heatFlow, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func dittusBoelterNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil, heatFlow: Int32) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_dittus_boelter_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, heatFlow, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func fandCylinderNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_fand_cylinder_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func fandCylinderNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_fand_cylinder_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func flatPlateLaminarAverageNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_laminar_average_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func flatPlateLaminarAverageNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_laminar_average_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func flatPlateLaminarHeatFluxLocalNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_laminar_heat_flux_local_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func flatPlateLaminarHeatFluxLocalNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_laminar_heat_flux_local_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func flatPlateLaminarLocalNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_laminar_local_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func flatPlateLaminarLocalNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_laminar_local_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func flatPlateMixedAverageNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_mixed_average_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func flatPlateMixedAverageNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_mixed_average_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func flatPlateTurbulentHeatFluxLocalNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_turbulent_heat_flux_local_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func flatPlateTurbulentHeatFluxLocalNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_turbulent_heat_flux_local_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func flatPlateTurbulentLocalNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_turbulent_local_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func flatPlateTurbulentLocalNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_flat_plate_turbulent_local_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func globeDropkinHorizontalEnclosureNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_globe_dropkin_horizontal_enclosure_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func globeDropkinHorizontalEnclosureNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_globe_dropkin_horizontal_enclosure_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func gnielinskiNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_gnielinski_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func gnielinskiNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_gnielinski_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func haalandFrictionFactorPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_haaland_friction_factor_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func haalandFrictionFactorPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_haaland_friction_factor_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func hausenNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_hausen_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func hausenNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_hausen_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func hollandsHorizontalEnclosureNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_hollands_horizontal_enclosure_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func hollandsHorizontalEnclosureNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_hollands_horizontal_enclosure_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func horizontalPlateLowerHotNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_horizontal_plate_lower_hot_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func horizontalPlateLowerHotNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_horizontal_plate_lower_hot_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func horizontalPlateUpperHotNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_horizontal_plate_upper_hot_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func horizontalPlateUpperHotNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_horizontal_plate_upper_hot_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func kuehnGoldsteinHorizontalCylinderNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_kuehn_goldstein_horizontal_cylinder_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func kuehnGoldsteinHorizontalCylinderNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_kuehn_goldstein_horizontal_cylinder_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func lyonNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_lyon_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func lyonNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_lyon_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func macgregorEmeryVerticalEnclosureNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_macgregor_emery_vertical_enclosure_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func macgregorEmeryVerticalEnclosureNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_macgregor_emery_vertical_enclosure_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func mixedConvectionNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil, assisting: Int32) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_mixed_convection_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, assisting, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func mixedConvectionNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil, assisting: Int32) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_mixed_convection_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, assisting, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func overallSurfaceEfficiencyPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_overall_surface_efficiency_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func overallSurfaceEfficiencyPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_overall_surface_efficiency_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func perkinsLeppertCylinderNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_perkins_leppert_cylinder_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func perkinsLeppertCylinderNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_perkins_leppert_cylinder_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func petukhovFrictionFactorPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_petukhov_friction_factor_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func petukhovFrictionFactorPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_petukhov_friction_factor_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func petukhovNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_petukhov_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func petukhovNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_petukhov_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func pinFinEfficiencyAdiabaticTipPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_pin_fin_efficiency_adiabatic_tip_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func pinFinEfficiencyAdiabaticTipPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_pin_fin_efficiency_adiabatic_tip_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func pinFinEfficiencyConvectiveTipPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_pin_fin_efficiency_convective_tip_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func pinFinEfficiencyConvectiveTipPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_pin_fin_efficiency_convective_tip_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func popielChurchillVerticalCylinderNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_popiel_churchill_vertical_cylinder_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func popielChurchillVerticalCylinderNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_popiel_churchill_vertical_cylinder_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func rectangularHydraulicDiameterPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_rectangular_hydraulic_diameter_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func rectangularHydraulicDiameterPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_rectangular_hydraulic_diameter_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func richardsonNumberPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_richardson_number_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func richardsonNumberPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_richardson_number_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func sanitjaiGoldsteinCylinderNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_sanitjai_goldstein_cylinder_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func sanitjaiGoldsteinCylinderNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_sanitjai_goldstein_cylinder_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func sebanShimazakiNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_seban_shimazaki_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func sebanShimazakiNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_seban_shimazaki_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func shahEntryMeanNusseltTPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_shah_entry_mean_nusselt_t_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func shahEntryMeanNusseltTPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_shah_entry_mean_nusselt_t_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func shahLondonRectangularNusseltH1Propagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_shah_london_rectangular_nusselt_h1_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func shahLondonRectangularNusseltH1Propagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_shah_london_rectangular_nusselt_h1_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func shahLondonRectangularNusseltTPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_shah_london_rectangular_nusselt_t_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func shahLondonRectangularNusseltTPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_shah_london_rectangular_nusselt_t_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func siederTateLaminarNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 4, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 4)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_sieder_tate_laminar_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func siederTateLaminarNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 4, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 4)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_sieder_tate_laminar_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func siederTateTurbulentNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_sieder_tate_turbulent_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func siederTateTurbulentNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_sieder_tate_turbulent_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func skupinskiNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_skupinski_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func skupinskiNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_skupinski_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func straightFinEfficiencyAdiabaticTipPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_straight_fin_efficiency_adiabatic_tip_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func straightFinEfficiencyAdiabaticTipPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_straight_fin_efficiency_adiabatic_tip_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func straightFinEfficiencyConvectiveTipPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_straight_fin_efficiency_convective_tip_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func straightFinEfficiencyConvectiveTipPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_straight_fin_efficiency_convective_tip_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func swameeJainFrictionFactorPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_swamee_jain_friction_factor_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func swameeJainFrictionFactorPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_swamee_jain_friction_factor_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func tubeBankMaxVelocityRatioPropagate(layout: Int32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_tube_bank_max_velocity_ratio_f32_propagate(layout, values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func tubeBankMaxVelocityRatioPropagate(layout: Int32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 2, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_tube_bank_max_velocity_ratio_propagate(layout, values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func unheatedStartLaminarFactorPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_unheated_start_laminar_factor_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func unheatedStartLaminarFactorPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_unheated_start_laminar_factor_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func unheatedStartTurbulentFactorPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_unheated_start_turbulent_factor_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func unheatedStartTurbulentFactorPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 1, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 1)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_unheated_start_turbulent_factor_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func vdiLaminarMeanNusseltTPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_vdi_laminar_mean_nusselt_t_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func vdiLaminarMeanNusseltTPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_vdi_laminar_mean_nusselt_t_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func whitakerSphereNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_whitaker_sphere_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func whitakerSphereNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_whitaker_sphere_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func zukauskasCylinderNusseltPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_zukauskas_cylinder_nusselt_f32_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func zukauskasCylinderNusseltPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 3, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_zukauskas_cylinder_nusselt_propagate(values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func zukauskasTubeBankNusseltPropagate(layout: Int32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationFloat {
    try checkShape(inputs: 4, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: 4)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_zukauskas_tube_bank_nusselt_f32_propagate(layout, values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return PropagationFloat(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

public func zukauskasTubeBankNusseltPropagate(layout: Int32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try checkShape(inputs: 4, values: values.count, stdDevs: stdDevs.count,
                   correlation: correlation?.count)
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: 4)
    var detail = rm_htconv_error_detail()
    let code = rm_ht_conv_zukauskas_tube_bank_nusselt_propagate(layout, values, stdDevs, correlation, &outValue, &outStdDev, &outNote, &gradient, &detail)
    if code != 0 { throw HtConvError(code: code, detail: detail) }
    return Propagation(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),
                    gradient: gradient)
}

