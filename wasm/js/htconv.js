/** @typedef {{value: number, outOfRange: string | null}} Estimate */
/** @typedef {(name: string, args: number[]) => Estimate} Call */
/** @typedef {WebAssembly.Exports & {memory: WebAssembly.Memory,
 * rm_htconv_wasm_args: (count: number) => number,
 * rm_htconv_wasm_call: (number: number) => number,
 * rm_htconv_wasm_call_f32: (number: number) => number,
 * rm_htconv_wasm_ratio_args: (count: number) => number,
 * rm_htconv_wasm_call_ratio: (number: number) => number,
 * rm_htconv_wasm_sds: (count: number) => number,
 * rm_htconv_wasm_call_u: (number: number) => number,
 * rm_htconv_wasm_result_len: () => number,
 * rm_htconv_wasm_result_ptr: () => number,
 * rm_htconv_wasm_detail_ptr: () => number,
 * rm_htconv_wasm_function_count: () => number,
 * rm_htconv_wasm_function_name: (number: number) => number,
 * rm_htconv_wasm_kind_name: (code: number) => number,
 * rm_htconv_wasm_range_name: (code: number) => number,
 * rm_htconv_wasm_version: () => number}} ModuleExports */

/** Stable status kinds. */
export const KIND = Object.freeze({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, OUT_OF_RANGE: 3, NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100 });
/** Heat flow enum values in C argument order. */
export const HEAT_FLOW = Object.freeze({ TO_FLUID: 0, FROM_FLUID: 1 });
/** Tube layout enum values in C argument order. */
export const TUBE_LAYOUT = Object.freeze({ ALIGNED: 0, STAGGERED: 1 });

/** A module status with its input and reason text. */
export class HtconvError extends Error {
    /** @override */
    name = "HtconvError";
    /** @param {number} status @param {string} kindName @param {string} [input] @param {string} [reason] */
    constructor(status, kindName, input = "", reason = "") {
        const detail = [input, reason].filter(Boolean).join(" ");
        super(`${kindName} (status ${status})${detail ? `: ${detail}` : ""}`);
        this.status = status;
        this.kind = status & 255;
        this.kindName = kindName;
        this.position = status < 256 ? -1 : (status >> 8) - 1;
        this.input = input;
        this.reason = reason;
    }
}

// Member name, module function name, argument count. Numbers come from the module.
/** @type {ReadonlyArray<readonly [string, string, number]>} */
const members = [
    ["dittusBoelterNusselt", "dittus_boelter_nusselt", 3],
    ["gnielinskiNusselt", "gnielinski_nusselt", 3],
    ["petukhovFrictionFactor", "petukhov_friction_factor", 1],
    ["siederTateTurbulentNusselt", "sieder_tate_turbulent_nusselt", 3],
    ["colburnNusselt", "colburn_nusselt", 2],
    ["petukhovNusselt", "petukhov_nusselt", 3],
    ["hausenNusselt", "hausen_nusselt", 3],
    ["siederTateLaminarNusselt", "sieder_tate_laminar_nusselt", 4],
    ["flatPlateLaminarLocalNusselt", "flat_plate_laminar_local_nusselt", 2],
    ["flatPlateLaminarAverageNusselt", "flat_plate_laminar_average_nusselt", 2],
    ["flatPlateTurbulentLocalNusselt", "flat_plate_turbulent_local_nusselt", 2],
    ["flatPlateMixedAverageNusselt", "flat_plate_mixed_average_nusselt", 3],
    ["churchillOzoeFlatPlateLocalNusselt", "churchill_ozoe_flat_plate_local_nusselt", 2],
    ["churchillBernsteinCylinderNusselt", "churchill_bernstein_cylinder_nusselt", 2],
    ["zukauskasCylinderNusselt", "zukauskas_cylinder_nusselt", 3],
    ["whitakerSphereNusselt", "whitaker_sphere_nusselt", 3],
    ["churchillChuVerticalPlateNusselt", "churchill_chu_vertical_plate_nusselt", 2],
    ["churchillChuVerticalPlateLaminarNusselt", "churchill_chu_vertical_plate_laminar_nusselt", 2],
    ["churchillChuHorizontalCylinderNusselt", "churchill_chu_horizontal_cylinder_nusselt", 2],
    ["churchillSphereNaturalNusselt", "churchill_sphere_natural_nusselt", 2],
    ["horizontalPlateUpperHotNusselt", "horizontal_plate_upper_hot_nusselt", 1],
    ["horizontalPlateLowerHotNusselt", "horizontal_plate_lower_hot_nusselt", 1],
    ["hollandsHorizontalEnclosureNusselt", "hollands_horizontal_enclosure_nusselt", 1],
    ["globeDropkinHorizontalEnclosureNusselt", "globe_dropkin_horizontal_enclosure_nusselt", 2],
    ["cattonVerticalEnclosureNusselt", "catton_vertical_enclosure_nusselt", 3],
    ["macgregorEmeryVerticalEnclosureNusselt", "macgregor_emery_vertical_enclosure_nusselt", 3],
    ["concentricCylindersConductivityRatio", "concentric_cylinders_conductivity_ratio", 3],
    ["concentricSpheresConductivityRatio", "concentric_spheres_conductivity_ratio", 3],
    ["zukauskasTubeBankNusselt", "zukauskas_tube_bank_nusselt", 5],
    ["zukauskasRowCorrection", "zukauskas_row_correction", 2],
    ["tubeBankMaxVelocityRatio", "tube_bank_max_velocity_ratio", 3],
    ["fandCylinderNusselt", "fand_cylinder_nusselt", 2],
    ["perkinsLeppertCylinderNusselt", "perkins_leppert_cylinder_nusselt", 3],
    ["sanitjaiGoldsteinCylinderNusselt", "sanitjai_goldstein_cylinder_nusselt", 2],
    ["flatPlateLaminarHeatFluxLocalNusselt", "flat_plate_laminar_heat_flux_local_nusselt", 2],
    ["flatPlateTurbulentHeatFluxLocalNusselt", "flat_plate_turbulent_heat_flux_local_nusselt", 2],
    ["churchillOzoeHeatFluxLocalNusselt", "churchill_ozoe_heat_flux_local_nusselt", 2],
    ["unheatedStartLaminarFactor", "unheated_start_laminar_factor", 1],
    ["unheatedStartTurbulentFactor", "unheated_start_turbulent_factor", 1],
    ["sebanShimazakiNusselt", "seban_shimazaki_nusselt", 1],
    ["skupinskiNusselt", "skupinski_nusselt", 1],
    ["lyonNusselt", "lyon_nusselt", 1],
    ["vdiLaminarMeanNusseltT", "vdi_laminar_mean_nusselt_t", 3],
    ["shahEntryMeanNusseltT", "shah_entry_mean_nusselt_t", 3],
    ["shahLondonRectangularNusseltT", "shah_london_rectangular_nusselt_t", 1],
    ["shahLondonRectangularNusseltH1", "shah_london_rectangular_nusselt_h1", 1],
    ["rectangularHydraulicDiameter", "rectangular_hydraulic_diameter", 2],
    ["haalandFrictionFactor", "haaland_friction_factor", 2],
    ["swameeJainFrictionFactor", "swamee_jain_friction_factor", 2],
    ["colebrookFrictionFactor", "colebrook_friction_factor", 2],
    ["mixedConvectionNusselt", "mixed_convection_nusselt", 4],
    ["richardsonNumber", "richardson_number", 2],
    ["popielChurchillVerticalCylinderNusselt", "popiel_churchill_vertical_cylinder_nusselt", 3],
    ["kuehnGoldsteinHorizontalCylinderNusselt", "kuehn_goldstein_horizontal_cylinder_nusselt", 2],
    ["straightFinEfficiencyAdiabaticTip", "straight_fin_efficiency_adiabatic_tip", 1],
    ["straightFinEfficiencyConvectiveTip", "straight_fin_efficiency_convective_tip", 2],
    ["pinFinEfficiencyAdiabaticTip", "pin_fin_efficiency_adiabatic_tip", 1],
    ["pinFinEfficiencyConvectiveTip", "pin_fin_efficiency_convective_tip", 2],
    ["correctedFinLength", "corrected_fin_length", 2],
    ["overallSurfaceEfficiency", "overall_surface_efficiency", 3],
    ["annularFinEfficiencyAdiabaticTip", "annular_fin_efficiency_adiabatic_tip", 2],
    ["annularFinEfficiencyConvectiveTip", "annular_fin_efficiency_convective_tip", 3],
    ["rohsenowHeatFlux", "rohsenow_heat_flux", 11],
    ["rohsenowExcessTemperature", "rohsenow_excess_temperature", 11],
    ["zuberCriticalHeatFlux", "zuber_critical_heat_flux", 9],
    ["nusseltFilmThickness", "nusselt_film_thickness", 10],
    ["nusseltFilmLocalCoefficient", "nusselt_film_local_coefficient", 10],
    ["nusseltFilmCondensationPlate", "nusselt_film_condensation_plate", 10],
    ["condensateFlowPerWidth", "condensate_flow_per_width", 4],
    ["filmReynoldsNumber", "film_reynolds_number", 2],
    ["inclinedPlateGravity", "inclined_plate_gravity", 2],
];

// BEGIN number forms (tools/wasm/gen_number_forms.py)
/** Members that have the form `NameF32`. */
const f32Forms = Object.freeze(["dittusBoelterNusselt", "gnielinskiNusselt", "petukhovFrictionFactor", "siederTateTurbulentNusselt", "colburnNusselt", "petukhovNusselt", "hausenNusselt", "siederTateLaminarNusselt", "flatPlateLaminarLocalNusselt", "flatPlateLaminarAverageNusselt", "flatPlateTurbulentLocalNusselt", "flatPlateMixedAverageNusselt", "churchillOzoeFlatPlateLocalNusselt", "churchillBernsteinCylinderNusselt", "zukauskasCylinderNusselt", "whitakerSphereNusselt", "churchillChuVerticalPlateNusselt", "churchillChuVerticalPlateLaminarNusselt", "churchillChuHorizontalCylinderNusselt", "churchillSphereNaturalNusselt", "horizontalPlateUpperHotNusselt", "horizontalPlateLowerHotNusselt", "hollandsHorizontalEnclosureNusselt", "globeDropkinHorizontalEnclosureNusselt", "cattonVerticalEnclosureNusselt", "macgregorEmeryVerticalEnclosureNusselt", "concentricCylindersConductivityRatio", "concentricSpheresConductivityRatio", "zukauskasTubeBankNusselt", "zukauskasRowCorrection", "tubeBankMaxVelocityRatio", "fandCylinderNusselt", "perkinsLeppertCylinderNusselt", "sanitjaiGoldsteinCylinderNusselt", "flatPlateLaminarHeatFluxLocalNusselt", "flatPlateTurbulentHeatFluxLocalNusselt", "churchillOzoeHeatFluxLocalNusselt", "unheatedStartLaminarFactor", "unheatedStartTurbulentFactor", "sebanShimazakiNusselt", "skupinskiNusselt", "lyonNusselt", "vdiLaminarMeanNusseltT", "shahEntryMeanNusseltT", "shahLondonRectangularNusseltT", "shahLondonRectangularNusseltH1", "rectangularHydraulicDiameter", "haalandFrictionFactor", "swameeJainFrictionFactor", "colebrookFrictionFactor", "mixedConvectionNusselt", "richardsonNumber", "popielChurchillVerticalCylinderNusselt", "kuehnGoldsteinHorizontalCylinderNusselt", "straightFinEfficiencyAdiabaticTip", "straightFinEfficiencyConvectiveTip", "pinFinEfficiencyAdiabaticTip", "pinFinEfficiencyConvectiveTip", "correctedFinLength", "overallSurfaceEfficiency", "annularFinEfficiencyAdiabaticTip", "annularFinEfficiencyConvectiveTip", "rohsenowHeatFlux", "rohsenowExcessTemperature", "zuberCriticalHeatFlux", "nusseltFilmThickness", "nusseltFilmLocalCoefficient", "nusseltFilmCondensationPlate", "condensateFlowPerWidth", "filmReynoldsNumber", "inclinedPlateGravity"]);
/** Members that have the form `NameRatio`. */
const ratioForms = Object.freeze(["gnielinskiNusselt", "petukhovFrictionFactor", "siederTateTurbulentNusselt", "colburnNusselt", "petukhovNusselt", "hausenNusselt", "siederTateLaminarNusselt", "flatPlateLaminarLocalNusselt", "flatPlateLaminarAverageNusselt", "flatPlateTurbulentLocalNusselt", "flatPlateMixedAverageNusselt", "churchillOzoeFlatPlateLocalNusselt", "churchillBernsteinCylinderNusselt", "zukauskasCylinderNusselt", "whitakerSphereNusselt", "churchillChuVerticalPlateNusselt", "churchillChuVerticalPlateLaminarNusselt", "churchillChuHorizontalCylinderNusselt", "churchillSphereNaturalNusselt", "horizontalPlateUpperHotNusselt", "horizontalPlateLowerHotNusselt", "hollandsHorizontalEnclosureNusselt", "globeDropkinHorizontalEnclosureNusselt", "cattonVerticalEnclosureNusselt", "macgregorEmeryVerticalEnclosureNusselt", "concentricCylindersConductivityRatio", "concentricSpheresConductivityRatio", "fandCylinderNusselt", "perkinsLeppertCylinderNusselt", "sanitjaiGoldsteinCylinderNusselt", "flatPlateLaminarHeatFluxLocalNusselt", "flatPlateTurbulentHeatFluxLocalNusselt", "churchillOzoeHeatFluxLocalNusselt", "sebanShimazakiNusselt", "skupinskiNusselt", "lyonNusselt", "vdiLaminarMeanNusseltT", "shahEntryMeanNusseltT", "shahLondonRectangularNusseltT", "shahLondonRectangularNusseltH1", "haalandFrictionFactor", "swameeJainFrictionFactor", "colebrookFrictionFactor", "richardsonNumber", "popielChurchillVerticalCylinderNusselt", "kuehnGoldsteinHorizontalCylinderNusselt", "straightFinEfficiencyAdiabaticTip", "straightFinEfficiencyConvectiveTip", "pinFinEfficiencyAdiabaticTip", "pinFinEfficiencyConvectiveTip", "correctedFinLength", "overallSurfaceEfficiency", "annularFinEfficiencyAdiabaticTip", "annularFinEfficiencyConvectiveTip", "condensateFlowPerWidth", "filmReynoldsNumber", "inclinedPlateGravity"]);
// END number forms

// BEGIN generated by tools/wasm/gen_uncertain_table.py
/** Real input names (C names); the position of the fixed choice (-1: none). */
/** @type {Readonly<Record<string, {inputs: readonly string[], choice: number}>>} */
const measuredForms = Object.freeze({
    dittusBoelterNusselt: { inputs: ["re", "pr"], choice: 2 },
    gnielinskiNusselt: { inputs: ["re", "pr", "fd"], choice: -1 },
    petukhovFrictionFactor: { inputs: ["re"], choice: -1 },
    siederTateTurbulentNusselt: { inputs: ["re", "pr", "viscosity_ratio"], choice: -1 },
    colburnNusselt: { inputs: ["re", "pr"], choice: -1 },
    petukhovNusselt: { inputs: ["re", "pr", "fd"], choice: -1 },
    hausenNusselt: { inputs: ["re", "pr", "d_over_l"], choice: -1 },
    siederTateLaminarNusselt: { inputs: ["re", "pr", "d_over_l", "viscosity_ratio"], choice: -1 },
    flatPlateLaminarLocalNusselt: { inputs: ["re", "pr"], choice: -1 },
    flatPlateLaminarAverageNusselt: { inputs: ["re", "pr"], choice: -1 },
    flatPlateTurbulentLocalNusselt: { inputs: ["re", "pr"], choice: -1 },
    flatPlateMixedAverageNusselt: { inputs: ["re", "pr", "re_c"], choice: -1 },
    churchillOzoeFlatPlateLocalNusselt: { inputs: ["re", "pr"], choice: -1 },
    churchillBernsteinCylinderNusselt: { inputs: ["re", "pr"], choice: -1 },
    zukauskasCylinderNusselt: { inputs: ["re", "pr", "pr_wall"], choice: -1 },
    whitakerSphereNusselt: { inputs: ["re", "pr", "viscosity_ratio"], choice: -1 },
    churchillChuVerticalPlateNusselt: { inputs: ["ra", "pr"], choice: -1 },
    churchillChuVerticalPlateLaminarNusselt: { inputs: ["ra", "pr"], choice: -1 },
    churchillChuHorizontalCylinderNusselt: { inputs: ["ra", "pr"], choice: -1 },
    churchillSphereNaturalNusselt: { inputs: ["ra", "pr"], choice: -1 },
    horizontalPlateUpperHotNusselt: { inputs: ["ra"], choice: -1 },
    horizontalPlateLowerHotNusselt: { inputs: ["ra"], choice: -1 },
    hollandsHorizontalEnclosureNusselt: { inputs: ["ra"], choice: -1 },
    globeDropkinHorizontalEnclosureNusselt: { inputs: ["ra", "pr"], choice: -1 },
    cattonVerticalEnclosureNusselt: { inputs: ["ra", "pr", "h_over_l"], choice: -1 },
    macgregorEmeryVerticalEnclosureNusselt: { inputs: ["ra", "pr", "h_over_l"], choice: -1 },
    concentricCylindersConductivityRatio: { inputs: ["ra", "pr", "diameter_ratio"], choice: -1 },
    concentricSpheresConductivityRatio: { inputs: ["ra", "pr", "diameter_ratio"], choice: -1 },
    zukauskasTubeBankNusselt: { inputs: ["re", "pr", "pr_wall", "st_over_sl"], choice: 0 },
    tubeBankMaxVelocityRatio: { inputs: ["st_over_d", "sl_over_d"], choice: 0 },
    fandCylinderNusselt: { inputs: ["re", "pr"], choice: -1 },
    perkinsLeppertCylinderNusselt: { inputs: ["re", "pr", "viscosity_ratio"], choice: -1 },
    sanitjaiGoldsteinCylinderNusselt: { inputs: ["re", "pr"], choice: -1 },
    flatPlateLaminarHeatFluxLocalNusselt: { inputs: ["re", "pr"], choice: -1 },
    flatPlateTurbulentHeatFluxLocalNusselt: { inputs: ["re", "pr"], choice: -1 },
    churchillOzoeHeatFluxLocalNusselt: { inputs: ["re", "pr"], choice: -1 },
    unheatedStartLaminarFactor: { inputs: ["xi_over_x"], choice: -1 },
    unheatedStartTurbulentFactor: { inputs: ["xi_over_x"], choice: -1 },
    sebanShimazakiNusselt: { inputs: ["pe"], choice: -1 },
    skupinskiNusselt: { inputs: ["pe"], choice: -1 },
    lyonNusselt: { inputs: ["pe"], choice: -1 },
    vdiLaminarMeanNusseltT: { inputs: ["re", "pr", "d_over_l"], choice: -1 },
    shahEntryMeanNusseltT: { inputs: ["re", "pr", "d_over_l"], choice: -1 },
    shahLondonRectangularNusseltT: { inputs: ["aspect"], choice: -1 },
    shahLondonRectangularNusseltH1: { inputs: ["aspect"], choice: -1 },
    rectangularHydraulicDiameter: { inputs: ["width", "height"], choice: -1 },
    haalandFrictionFactor: { inputs: ["re", "rel_roughness"], choice: -1 },
    swameeJainFrictionFactor: { inputs: ["re", "rel_roughness"], choice: -1 },
    colebrookFrictionFactor: { inputs: ["re", "rel_roughness"], choice: -1 },
    mixedConvectionNusselt: { inputs: ["nu_forced", "nu_natural", "exponent"], choice: 3 },
    richardsonNumber: { inputs: ["gr", "re"], choice: -1 },
    popielChurchillVerticalCylinderNusselt: { inputs: ["ra", "pr", "l_over_d"], choice: -1 },
    kuehnGoldsteinHorizontalCylinderNusselt: { inputs: ["ra", "pr"], choice: -1 },
    straightFinEfficiencyAdiabaticTip: { inputs: ["ml"], choice: -1 },
    straightFinEfficiencyConvectiveTip: { inputs: ["ml", "tip_parameter"], choice: -1 },
    pinFinEfficiencyAdiabaticTip: { inputs: ["ml"], choice: -1 },
    pinFinEfficiencyConvectiveTip: { inputs: ["ml", "tip_parameter"], choice: -1 },
    correctedFinLength: { inputs: ["length", "area_over_perimeter"], choice: -1 },
    overallSurfaceEfficiency: { inputs: ["fin_efficiency", "fin_area", "total_area"], choice: -1 },
    annularFinEfficiencyAdiabaticTip: { inputs: ["inner_mr", "outer_mr"], choice: -1 },
    annularFinEfficiencyConvectiveTip: { inputs: ["inner_mr", "outer_mr", "tip_parameter"], choice: -1 },
});
// END generated

/** True for an object that looks like a RiceMath Uncertain: it has a constructor named Uncertain, or an
 * uncertainty field other than stdDev.
 * @param {any} a */
function isUncertainObject(a) {
    if (a === null || typeof a !== "object") return false;
    return a.constructor?.name === "Uncertain" || "std_dev" in a || "sd" in a || "variance" in a || "uncertainty" in a || "corr" in a;
}

/** Decode a NUL-terminated string using the current memory buffer.
 * @param {WebAssembly.Memory} memory @param {number} address @param {number} [length]
 * @returns {string}
 */
function text(memory, address, length = memory.buffer.byteLength - address) {
    const bytes = new Uint8Array(memory.buffer, address, length);
    const end = bytes.indexOf(0);
    return new TextDecoder().decode(end < 0 ? bytes : bytes.subarray(0, end));
}

/** @param {ModuleExports} exports @param {readonly string[]} names @param {boolean} single */
function makeFunctions(exports, names, single) {
    /** @param {number} status */
    const fail = (status) => {
        const detail = exports.rm_htconv_wasm_detail_ptr();
        const input = text(exports.memory, detail + 48, 32);
        const reason = text(exports.memory, detail + 80, 128);
        return new HtconvError(status, text(exports.memory, exports.rm_htconv_wasm_kind_name(status)), input, reason);
    };
    /** @param {string} reason @param {string} [input] */
    const badCall = (reason, input = "") =>
        new HtconvError(KIND.BAD_CALL, text(exports.memory, exports.rm_htconv_wasm_kind_name(KIND.BAD_CALL)), input, reason);
    /** @returns {Estimate} */
    const estimate = () => {
        const result = exports.rm_htconv_wasm_result_ptr();
        const [value, range] = new Float64Array(exports.memory.buffer, result, 2);
        return { value, outOfRange: range === 0 ? null : text(exports.memory, exports.rm_htconv_wasm_range_name(range)) };
    };
    /** @param {boolean} wide @param {string} name @param {number[]} args @returns {Estimate} */
    const callWith = (wide, name, args) => {
        const number = names.indexOf(name);
        if (number < 0) throw badCall("unknown function name");
        const address = exports.rm_htconv_wasm_args(args.length);
        new Float64Array(exports.memory.buffer, address, args.length).set(args);
        const status = wide ? exports.rm_htconv_wasm_call_f32(number) : exports.rm_htconv_wasm_call(number);
        if (status !== KIND.OK) throw fail(status);
        return estimate();
    };
    /** @type {Call} */
    const call = (name, args) => callWith(single, name, args);
    const int64Min = -(2n ** 63n), int64Max = 2n ** 63n - 1n;
    /** Read a `bigint` or `{ num, den }` into two 64-bit parts.
     * @param {unknown} a @param {string} input @returns {[bigint, bigint]} */
    const ratioParts = (a, input) => {
        const part = (/** @type {unknown} */ v) => {
            if (typeof v !== "bigint") throw badCall("a ratio input must be a bigint or { num, den } with bigint parts", input);
            if (v < int64Min || v > int64Max) throw badCall("a bigint must be in the range of a 64-bit integer", input);
            return v;
        };
        // A bare integer must be exact in f64, as in the C `_i64` form; a { num, den } ratio is rounded one time.
        if (typeof a === "bigint") {
            if (BigInt(Number(part(a))) !== a) throw badCall("an integer must be exact in f64; use { num, den } to round a ratio one time", input);
            return [a, 1n];
        }
        const pair = /** @type {{num?: unknown, den?: unknown} | null} */ (a);
        if (pair === null || typeof pair !== "object") throw badCall("a ratio input must be a bigint or { num, den } with bigint parts", input);
        return [part(pair.num), part(pair.den)];
    };
    /** @param {string} name @param {unknown[]} args @returns {Estimate} */
    const ratioCall = (name, args) => {
        const number = names.indexOf(name);
        const parts = args.flatMap((a, i) => ratioParts(a, `argument ${i + 1}`));
        const address = exports.rm_htconv_wasm_ratio_args(parts.length);
        new BigInt64Array(exports.memory.buffer, address, parts.length).set(parts);
        const status = exports.rm_htconv_wasm_call_ratio(number);
        if (status !== KIND.OK) throw fail(status);
        return estimate();
    };
    /** Run a call whose arguments include measured records. The nominal values go through the plain
     * call first, so a bad nominal value fails exactly as in a plain call.
     * @param {string} member @param {string} name @param {unknown[]} args */
    const measured = (member, name, args) => {
        const form = measuredForms[member];
        const bad = (/** @type {string} */ reason, input = "") =>
            new HtconvError(KIND.BAD_CALL, text(exports.memory, exports.rm_htconv_wasm_kind_name(KIND.BAD_CALL)), input, reason);
        if (!form) throw bad("this function has no measured form");
        const values = [], sds = [];
        let real = 0;
        for (let i = 0; i < args.length; i++) {
            const a = args[i];
            if (i === form.choice) {
                if (typeof a !== "number") throw bad("a fixed choice must be a plain number", "choice");
                values.push(a);
                continue;
            }
            const input = form.inputs[real++];
            if (typeof a === "number") {
                values.push(a);
                sds.push(0);
            } else if (isUncertainObject(a)) {
                throw bad("RiceMath Uncertain objects are not accepted: they carry correlations that this call would lose; pass { value, stdDev } records, or numbers, and use the gradient for correlated inputs", input);
            } else if (a !== null && typeof a === "object" && typeof (/** @type {{value?: unknown, stdDev?: unknown}} */ (a)).value === "number" && typeof (/** @type {{value?: unknown, stdDev?: unknown}} */ (a)).stdDev === "number") {
                const record = /** @type {{value: number, stdDev: number}} */ (a);
                values.push(record.value);
                sds.push(record.stdDev);
            } else {
                throw bad("an argument must be a number or a { value, stdDev } record of numbers", input);
            }
        }
        const plain = call(name, values);
        const number = names.indexOf(name);
        new Float64Array(exports.memory.buffer, exports.rm_htconv_wasm_args(values.length), values.length).set(values);
        new Float64Array(exports.memory.buffer, exports.rm_htconv_wasm_sds(sds.length), sds.length).set(sds);
        const status = exports.rm_htconv_wasm_call_u(number);
        const detail = exports.rm_htconv_wasm_detail_ptr();
        if (status !== KIND.OK) {
            const position = status < 256 ? -1 : (status >> 8) - 1;
            const field = text(exports.memory, detail + 48, 32);
            const reason = text(exports.memory, detail + 80, 128);
            const input = position >= 0 && position < form.inputs.length ? `${form.inputs[position]}${field === "std_dev" ? ".stdDev" : ""}` : field;
            const extra = { 7: "bad_std_dev", 8: "bad_correlation" }[status & 255];
            throw new HtconvError(status, extra ?? text(exports.memory, exports.rm_htconv_wasm_kind_name(status)), input, reason);
        }
        const out = Array.from(new Float64Array(exports.memory.buffer, exports.rm_htconv_wasm_result_ptr(), exports.rm_htconv_wasm_result_len()));
        const [value, stdDev, note] = out;
        const warnings = [];
        if ((note & 255) === 1) {
            const k = (note >> 8) - 1;
            warnings.push({ kind: "near_limit", input: form.inputs[k] ?? "" });
            console.warn(`htconv ${member}: near_limit${form.inputs[k] ? ` on input ${form.inputs[k]}` : ""}`);
        }
        return { value, stdDev, gradient: out.slice(3), outOfRange: plain.outOfRange, warnings, unavailable: {} };
    };
    /** @type {Record<string, (...args: any[]) => any>} */
    const named = {};
    for (const [member, name, count] of members) {
        named[member] = (...args) => {
            if (args.length !== count) {
                throw new HtconvError(KIND.BAD_CALL, text(exports.memory, exports.rm_htconv_wasm_kind_name(KIND.BAD_CALL)), "", "wrong argument count");
            }
            for (let i = 0; i < count; i++) {
                if (typeof args[i] !== "number") return measured(member, name, args);
            }
            return call(name, args);
        };
        if (!single && f32Forms.includes(member)) {
            named[`${member}F32`] = (...args) => {
                if (args.length !== count) throw badCall("wrong argument count");
                const rounded = args.map((a, i) => {
                    if (typeof a !== "number") throw badCall("an F32 argument must be a number", `argument ${i + 1}`);
                    return Math.fround(a);
                });
                return callWith(true, name, rounded);
            };
        }
        if (!single && ratioForms.includes(member)) {
            named[`${member}Ratio`] = (...args) => {
                if (args.length !== count) throw badCall("wrong argument count");
                return ratioCall(name, args);
            };
        }
    }
    return Object.assign({ call }, named);
}

/** Read the htconv.wasm file packaged next to this file: node:fs in Node, fetch in a browser.
 * @returns {Promise<BufferSource>}
 */
async function packagedBytes() {
    const url = new URL("htconv.wasm", import.meta.url);
    /** The Node `process` global, read through globalThis so no Node type declarations are needed. */
    const host = /** @type {{ process?: { versions?: { node?: string } } }} */ (/** @type {unknown} */ (globalThis));
    if (host.process?.versions?.node) {
        // The specifiers are variables so tsc does not look for Node type declarations.
        const fsModule = "node:fs/promises";
        const urlModule = "node:url";
        const { readFile } = await import(fsModule);
        const { fileURLToPath } = await import(urlModule);
        return readFile(fileURLToPath(url));
    }
    const response = await fetch(url);
    if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
    return response.arrayBuffer();
}

/** Instantiate caller-supplied bytes or a compiled module, without imports. With no argument,
 * load the htconv.wasm file packaged next to this file.
 * @param {BufferSource | WebAssembly.Module} [source]
 * @returns {Promise<{version: string, exports: ModuleExports, functionNames: readonly string[], f64: ReturnType<typeof makeFunctions>, f32: ReturnType<typeof makeFunctions>}>}
 */
export async function load(source) {
    source ??= await packagedBytes();
    const instance = source instanceof WebAssembly.Module
        ? await WebAssembly.instantiate(source, {})
        : (await WebAssembly.instantiate(source, {})).instance;
    const exports = /** @type {ModuleExports} */ (instance.exports);
    const functionNames = Object.freeze(Array.from({ length: exports.rm_htconv_wasm_function_count() },
        (_, number) => text(exports.memory, exports.rm_htconv_wasm_function_name(number))));
    return {
        version: text(exports.memory, exports.rm_htconv_wasm_version()),
        exports,
        functionNames,
        f64: makeFunctions(exports, functionNames, false),
        f32: makeFunctions(exports, functionNames, true),
    };
}
