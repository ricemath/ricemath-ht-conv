export declare const KIND: Readonly<{ OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; OUT_OF_RANGE: 3; NULL_POINTER: 4; PANIC: 5; UNKNOWN_ERROR: 6; BAD_CALL: 100 }>;
export declare const HEAT_FLOW: Readonly<{ TO_FLUID: 0; FROM_FLUID: 1 }>;
export declare const TUBE_LAYOUT: Readonly<{ ALIGNED: 0; STAGGERED: 1 }>;
export declare class HtconvError extends Error {
    name: string;
    status: number;
    kind: number;
    kindName: string;
    position: number;
    input: string;
    reason: string;
    constructor(status: number, kindName: string, input?: string, reason?: string);
}
export interface Estimate {
    value: number;
    outOfRange: string | null;
}
/** A measured input: a value and its standard deviation (independent of the other inputs). */
export interface Measured {
    value: number;
    stdDev: number;
}
/** A near-limit warning: the named input, moved by two standard deviations, leaves its range or reaches a corner. */
export interface Warning {
    kind: "near_limit";
    input: string;
}
/** The result of a call with measured inputs. `gradient` has one entry per measured-capable input, in argument order. */
export interface MeasuredEstimate {
    value: number;
    stdDev: number;
    gradient: number[];
    outOfRange: string | null;
    warnings: Warning[];
    unavailable: Record<string, string>;
}
export interface Functions {
    call(name: string, args: number[]): Estimate;
    dittusBoelterNusselt(re: number, pr: number, heatFlow: number): Estimate;
    dittusBoelterNusselt(re: number | Measured, pr: number | Measured, heatFlow: number): MeasuredEstimate;
    gnielinskiNusselt(re: number, pr: number, fd: number): Estimate;
    gnielinskiNusselt(re: number | Measured, pr: number | Measured, fd: number | Measured): MeasuredEstimate;
    petukhovFrictionFactor(re: number): Estimate;
    petukhovFrictionFactor(re: number | Measured): MeasuredEstimate;
    siederTateTurbulentNusselt(re: number, pr: number, viscosityRatio: number): Estimate;
    siederTateTurbulentNusselt(re: number | Measured, pr: number | Measured, viscosityRatio: number | Measured): MeasuredEstimate;
    colburnNusselt(re: number, pr: number): Estimate;
    colburnNusselt(re: number | Measured, pr: number | Measured): MeasuredEstimate;
    petukhovNusselt(re: number, pr: number, fd: number): Estimate;
    petukhovNusselt(re: number | Measured, pr: number | Measured, fd: number | Measured): MeasuredEstimate;
    hausenNusselt(re: number, pr: number, dOverL: number): Estimate;
    hausenNusselt(re: number | Measured, pr: number | Measured, dOverL: number | Measured): MeasuredEstimate;
    siederTateLaminarNusselt(re: number, pr: number, dOverL: number, viscosityRatio: number): Estimate;
    siederTateLaminarNusselt(re: number | Measured, pr: number | Measured, dOverL: number | Measured, viscosityRatio: number | Measured): MeasuredEstimate;
    flatPlateLaminarLocalNusselt(re: number, pr: number): Estimate;
    flatPlateLaminarLocalNusselt(re: number | Measured, pr: number | Measured): MeasuredEstimate;
    flatPlateLaminarAverageNusselt(re: number, pr: number): Estimate;
    flatPlateLaminarAverageNusselt(re: number | Measured, pr: number | Measured): MeasuredEstimate;
    flatPlateTurbulentLocalNusselt(re: number, pr: number): Estimate;
    flatPlateTurbulentLocalNusselt(re: number | Measured, pr: number | Measured): MeasuredEstimate;
    flatPlateMixedAverageNusselt(re: number, pr: number, reC: number): Estimate;
    flatPlateMixedAverageNusselt(re: number | Measured, pr: number | Measured, reC: number | Measured): MeasuredEstimate;
    churchillOzoeFlatPlateLocalNusselt(re: number, pr: number): Estimate;
    churchillOzoeFlatPlateLocalNusselt(re: number | Measured, pr: number | Measured): MeasuredEstimate;
    churchillBernsteinCylinderNusselt(re: number, pr: number): Estimate;
    churchillBernsteinCylinderNusselt(re: number | Measured, pr: number | Measured): MeasuredEstimate;
    zukauskasCylinderNusselt(re: number, pr: number, prWall: number): Estimate;
    zukauskasCylinderNusselt(re: number | Measured, pr: number | Measured, prWall: number | Measured): MeasuredEstimate;
    whitakerSphereNusselt(re: number, pr: number, viscosityRatio: number): Estimate;
    whitakerSphereNusselt(re: number | Measured, pr: number | Measured, viscosityRatio: number | Measured): MeasuredEstimate;
    churchillChuVerticalPlateNusselt(ra: number, pr: number): Estimate;
    churchillChuVerticalPlateNusselt(ra: number | Measured, pr: number | Measured): MeasuredEstimate;
    churchillChuVerticalPlateLaminarNusselt(ra: number, pr: number): Estimate;
    churchillChuVerticalPlateLaminarNusselt(ra: number | Measured, pr: number | Measured): MeasuredEstimate;
    churchillChuHorizontalCylinderNusselt(ra: number, pr: number): Estimate;
    churchillChuHorizontalCylinderNusselt(ra: number | Measured, pr: number | Measured): MeasuredEstimate;
    churchillSphereNaturalNusselt(ra: number, pr: number): Estimate;
    churchillSphereNaturalNusselt(ra: number | Measured, pr: number | Measured): MeasuredEstimate;
    horizontalPlateUpperHotNusselt(ra: number): Estimate;
    horizontalPlateUpperHotNusselt(ra: number | Measured): MeasuredEstimate;
    horizontalPlateLowerHotNusselt(ra: number): Estimate;
    horizontalPlateLowerHotNusselt(ra: number | Measured): MeasuredEstimate;
    hollandsHorizontalEnclosureNusselt(ra: number): Estimate;
    hollandsHorizontalEnclosureNusselt(ra: number | Measured): MeasuredEstimate;
    globeDropkinHorizontalEnclosureNusselt(ra: number, pr: number): Estimate;
    globeDropkinHorizontalEnclosureNusselt(ra: number | Measured, pr: number | Measured): MeasuredEstimate;
    cattonVerticalEnclosureNusselt(ra: number, pr: number, hOverL: number): Estimate;
    cattonVerticalEnclosureNusselt(ra: number | Measured, pr: number | Measured, hOverL: number | Measured): MeasuredEstimate;
    macgregorEmeryVerticalEnclosureNusselt(ra: number, pr: number, hOverL: number): Estimate;
    macgregorEmeryVerticalEnclosureNusselt(ra: number | Measured, pr: number | Measured, hOverL: number | Measured): MeasuredEstimate;
    concentricCylindersConductivityRatio(ra: number, pr: number, diameterRatio: number): Estimate;
    concentricCylindersConductivityRatio(ra: number | Measured, pr: number | Measured, diameterRatio: number | Measured): MeasuredEstimate;
    concentricSpheresConductivityRatio(ra: number, pr: number, diameterRatio: number): Estimate;
    concentricSpheresConductivityRatio(ra: number | Measured, pr: number | Measured, diameterRatio: number | Measured): MeasuredEstimate;
    zukauskasTubeBankNusselt(layout: number, re: number, pr: number, prWall: number, stOverSl: number): Estimate;
    zukauskasTubeBankNusselt(layout: number, re: number | Measured, pr: number | Measured, prWall: number | Measured, stOverSl: number | Measured): MeasuredEstimate;
    zukauskasRowCorrection(layout: number, rows: number): Estimate;
    tubeBankMaxVelocityRatio(layout: number, stOverD: number, slOverD: number): Estimate;
    tubeBankMaxVelocityRatio(layout: number, stOverD: number | Measured, slOverD: number | Measured): MeasuredEstimate;
    fandCylinderNusselt(re: number, pr: number): Estimate;
    fandCylinderNusselt(re: number | Measured, pr: number | Measured): MeasuredEstimate;
    perkinsLeppertCylinderNusselt(re: number, pr: number, viscosity_ratio: number): Estimate;
    perkinsLeppertCylinderNusselt(re: number | Measured, pr: number | Measured, viscosity_ratio: number | Measured): MeasuredEstimate;
    sanitjaiGoldsteinCylinderNusselt(re: number, pr: number): Estimate;
    sanitjaiGoldsteinCylinderNusselt(re: number | Measured, pr: number | Measured): MeasuredEstimate;
    flatPlateLaminarHeatFluxLocalNusselt(re: number, pr: number): Estimate;
    flatPlateLaminarHeatFluxLocalNusselt(re: number | Measured, pr: number | Measured): MeasuredEstimate;
    flatPlateTurbulentHeatFluxLocalNusselt(re: number, pr: number): Estimate;
    flatPlateTurbulentHeatFluxLocalNusselt(re: number | Measured, pr: number | Measured): MeasuredEstimate;
    churchillOzoeHeatFluxLocalNusselt(re: number, pr: number): Estimate;
    churchillOzoeHeatFluxLocalNusselt(re: number | Measured, pr: number | Measured): MeasuredEstimate;
    unheatedStartLaminarFactor(xi_over_x: number): Estimate;
    unheatedStartLaminarFactor(xi_over_x: number | Measured): MeasuredEstimate;
    unheatedStartTurbulentFactor(xi_over_x: number): Estimate;
    unheatedStartTurbulentFactor(xi_over_x: number | Measured): MeasuredEstimate;
    sebanShimazakiNusselt(pe: number): Estimate;
    sebanShimazakiNusselt(pe: number | Measured): MeasuredEstimate;
    skupinskiNusselt(pe: number): Estimate;
    skupinskiNusselt(pe: number | Measured): MeasuredEstimate;
    lyonNusselt(pe: number): Estimate;
    lyonNusselt(pe: number | Measured): MeasuredEstimate;
    vdiLaminarMeanNusseltT(re: number, pr: number, d_over_l: number): Estimate;
    vdiLaminarMeanNusseltT(re: number | Measured, pr: number | Measured, d_over_l: number | Measured): MeasuredEstimate;
    shahEntryMeanNusseltT(re: number, pr: number, d_over_l: number): Estimate;
    shahEntryMeanNusseltT(re: number | Measured, pr: number | Measured, d_over_l: number | Measured): MeasuredEstimate;
    shahLondonRectangularNusseltT(aspect: number): Estimate;
    shahLondonRectangularNusseltT(aspect: number | Measured): MeasuredEstimate;
    shahLondonRectangularNusseltH1(aspect: number): Estimate;
    shahLondonRectangularNusseltH1(aspect: number | Measured): MeasuredEstimate;
    rectangularHydraulicDiameter(width: number, height: number): Estimate;
    rectangularHydraulicDiameter(width: number | Measured, height: number | Measured): MeasuredEstimate;
    haalandFrictionFactor(re: number, rel_roughness: number): Estimate;
    haalandFrictionFactor(re: number | Measured, rel_roughness: number | Measured): MeasuredEstimate;
    swameeJainFrictionFactor(re: number, rel_roughness: number): Estimate;
    swameeJainFrictionFactor(re: number | Measured, rel_roughness: number | Measured): MeasuredEstimate;
    colebrookFrictionFactor(re: number, rel_roughness: number): Estimate;
    colebrookFrictionFactor(re: number | Measured, rel_roughness: number | Measured): MeasuredEstimate;
    mixedConvectionNusselt(nu_forced: number, nu_natural: number, exponent: number, assisting: number): Estimate;
    mixedConvectionNusselt(nu_forced: number | Measured, nu_natural: number | Measured, exponent: number | Measured, assisting: number): MeasuredEstimate;
    richardsonNumber(gr: number, re: number): Estimate;
    richardsonNumber(gr: number | Measured, re: number | Measured): MeasuredEstimate;
    popielChurchillVerticalCylinderNusselt(ra: number, pr: number, l_over_d: number): Estimate;
    popielChurchillVerticalCylinderNusselt(ra: number | Measured, pr: number | Measured, l_over_d: number | Measured): MeasuredEstimate;
    kuehnGoldsteinHorizontalCylinderNusselt(ra: number, pr: number): Estimate;
    kuehnGoldsteinHorizontalCylinderNusselt(ra: number | Measured, pr: number | Measured): MeasuredEstimate;
    straightFinEfficiencyAdiabaticTip(ml: number): Estimate;
    straightFinEfficiencyAdiabaticTip(ml: number | Measured): MeasuredEstimate;
    straightFinEfficiencyConvectiveTip(ml: number, tip_parameter: number): Estimate;
    straightFinEfficiencyConvectiveTip(ml: number | Measured, tip_parameter: number | Measured): MeasuredEstimate;
    pinFinEfficiencyAdiabaticTip(ml: number): Estimate;
    pinFinEfficiencyAdiabaticTip(ml: number | Measured): MeasuredEstimate;
    pinFinEfficiencyConvectiveTip(ml: number, tip_parameter: number): Estimate;
    pinFinEfficiencyConvectiveTip(ml: number | Measured, tip_parameter: number | Measured): MeasuredEstimate;
    correctedFinLength(length: number, area_over_perimeter: number): Estimate;
    correctedFinLength(length: number | Measured, area_over_perimeter: number | Measured): MeasuredEstimate;
    overallSurfaceEfficiency(fin_efficiency: number, fin_area: number, total_area: number): Estimate;
    overallSurfaceEfficiency(fin_efficiency: number | Measured, fin_area: number | Measured, total_area: number | Measured): MeasuredEstimate;
    annularFinEfficiencyAdiabaticTip(inner_mr: number, outer_mr: number): Estimate;
    annularFinEfficiencyAdiabaticTip(inner_mr: number | Measured, outer_mr: number | Measured): MeasuredEstimate;
    annularFinEfficiencyConvectiveTip(inner_mr: number, outer_mr: number, tip_parameter: number): Estimate;
    annularFinEfficiencyConvectiveTip(inner_mr: number | Measured, outer_mr: number | Measured, tip_parameter: number | Measured): MeasuredEstimate;
    rohsenowHeatFlux(rl: number, rv: number, ml: number, kl: number, cpl: number, hfg: number, st: number, g: number, csf: number, n: number, delta_t: number): Estimate;
    rohsenowExcessTemperature(rl: number, rv: number, ml: number, kl: number, cpl: number, hfg: number, st: number, g: number, csf: number, n: number, heat_flux: number): Estimate;
    zuberCriticalHeatFlux(rl: number, rv: number, ml: number, kl: number, cpl: number, hfg: number, st: number, g: number, constant: number): Estimate;
    nusseltFilmThickness(rl: number, rv: number, ml: number, kl: number, cpl: number, hfg: number, st: number, g: number, x: number, delta_t: number): Estimate;
    nusseltFilmLocalCoefficient(rl: number, rv: number, ml: number, kl: number, cpl: number, hfg: number, st: number, g: number, x: number, delta_t: number): Estimate;
    nusseltFilmCondensationPlate(rl: number, rv: number, ml: number, kl: number, cpl: number, hfg: number, st: number, g: number, length: number, delta_t: number): Estimate;
    condensateFlowPerWidth(mean_coefficient: number, delta_t: number, length: number, latent_heat: number): Estimate;
    filmReynoldsNumber(flow: number, liquid_viscosity: number): Estimate;
    inclinedPlateGravity(g: number, angle: number): Estimate;
    zuberLargePlateConstant(): Estimate;
}
export interface Htconv {
    version: string;
    exports: WebAssembly.Exports & { memory: WebAssembly.Memory };
    functionNames: readonly string[];
    f64: Functions;
    f32: Functions;
}
/** With no argument, load the htconv.wasm file packaged next to htconv.js. */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<Htconv>;
