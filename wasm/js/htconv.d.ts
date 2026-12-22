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
export interface Functions {
    call(name: string, args: number[]): Estimate;
    dittusBoelterNusselt(re: number, pr: number, heatFlow: number): Estimate;
    gnielinskiNusselt(re: number, pr: number, fd: number): Estimate;
    petukhovFrictionFactor(re: number): Estimate;
    siederTateTurbulentNusselt(re: number, pr: number, viscosityRatio: number): Estimate;
    colburnNusselt(re: number, pr: number): Estimate;
    petukhovNusselt(re: number, pr: number, fd: number): Estimate;
    hausenNusselt(re: number, pr: number, dOverL: number): Estimate;
    siederTateLaminarNusselt(re: number, pr: number, dOverL: number, viscosityRatio: number): Estimate;
    flatPlateLaminarLocalNusselt(re: number, pr: number): Estimate;
    flatPlateLaminarAverageNusselt(re: number, pr: number): Estimate;
    flatPlateTurbulentLocalNusselt(re: number, pr: number): Estimate;
    flatPlateMixedAverageNusselt(re: number, pr: number, reC: number): Estimate;
    churchillOzoeFlatPlateLocalNusselt(re: number, pr: number): Estimate;
    churchillBernsteinCylinderNusselt(re: number, pr: number): Estimate;
    zukauskasCylinderNusselt(re: number, pr: number, prWall: number): Estimate;
    whitakerSphereNusselt(re: number, pr: number, viscosityRatio: number): Estimate;
    churchillChuVerticalPlateNusselt(ra: number, pr: number): Estimate;
    churchillChuVerticalPlateLaminarNusselt(ra: number, pr: number): Estimate;
    churchillChuHorizontalCylinderNusselt(ra: number, pr: number): Estimate;
    churchillSphereNaturalNusselt(ra: number, pr: number): Estimate;
    horizontalPlateUpperHotNusselt(ra: number): Estimate;
    horizontalPlateLowerHotNusselt(ra: number): Estimate;
    hollandsHorizontalEnclosureNusselt(ra: number): Estimate;
    globeDropkinHorizontalEnclosureNusselt(ra: number, pr: number): Estimate;
    cattonVerticalEnclosureNusselt(ra: number, pr: number, hOverL: number): Estimate;
    macgregorEmeryVerticalEnclosureNusselt(ra: number, pr: number, hOverL: number): Estimate;
    concentricCylindersConductivityRatio(ra: number, pr: number, diameterRatio: number): Estimate;
    concentricSpheresConductivityRatio(ra: number, pr: number, diameterRatio: number): Estimate;
    zukauskasTubeBankNusselt(layout: number, re: number, pr: number, prWall: number, stOverSl: number): Estimate;
    zukauskasRowCorrection(layout: number, rows: number): Estimate;
    tubeBankMaxVelocityRatio(layout: number, stOverD: number, slOverD: number): Estimate;
    fandCylinderNusselt(re: number, pr: number): Estimate;
    perkinsLeppertCylinderNusselt(re: number, pr: number, viscosity_ratio: number): Estimate;
    sanitjaiGoldsteinCylinderNusselt(re: number, pr: number): Estimate;
    flatPlateLaminarHeatFluxLocalNusselt(re: number, pr: number): Estimate;
    flatPlateTurbulentHeatFluxLocalNusselt(re: number, pr: number): Estimate;
    churchillOzoeHeatFluxLocalNusselt(re: number, pr: number): Estimate;
    unheatedStartLaminarFactor(xi_over_x: number): Estimate;
    unheatedStartTurbulentFactor(xi_over_x: number): Estimate;
    sebanShimazakiNusselt(pe: number): Estimate;
    skupinskiNusselt(pe: number): Estimate;
    lyonNusselt(pe: number): Estimate;
    vdiLaminarMeanNusseltT(re: number, pr: number, d_over_l: number): Estimate;
    shahEntryMeanNusseltT(re: number, pr: number, d_over_l: number): Estimate;
    shahLondonRectangularNusseltT(aspect: number): Estimate;
    shahLondonRectangularNusseltH1(aspect: number): Estimate;
    rectangularHydraulicDiameter(width: number, height: number): Estimate;
    haalandFrictionFactor(re: number, rel_roughness: number): Estimate;
    swameeJainFrictionFactor(re: number, rel_roughness: number): Estimate;
    colebrookFrictionFactor(re: number, rel_roughness: number): Estimate;
    mixedConvectionNusselt(nu_forced: number, nu_natural: number, exponent: number, assisting: number): Estimate;
    richardsonNumber(gr: number, re: number): Estimate;
    popielChurchillVerticalCylinderNusselt(ra: number, pr: number, l_over_d: number): Estimate;
    kuehnGoldsteinHorizontalCylinderNusselt(ra: number, pr: number): Estimate;
    straightFinEfficiencyAdiabaticTip(ml: number): Estimate;
    straightFinEfficiencyConvectiveTip(ml: number, tip_parameter: number): Estimate;
    pinFinEfficiencyAdiabaticTip(ml: number): Estimate;
    pinFinEfficiencyConvectiveTip(ml: number, tip_parameter: number): Estimate;
    correctedFinLength(length: number, area_over_perimeter: number): Estimate;
    overallSurfaceEfficiency(fin_efficiency: number, fin_area: number, total_area: number): Estimate;
    annularFinEfficiencyAdiabaticTip(inner_mr: number, outer_mr: number): Estimate;
    annularFinEfficiencyConvectiveTip(inner_mr: number, outer_mr: number, tip_parameter: number): Estimate;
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
