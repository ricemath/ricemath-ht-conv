import { call, engine } from "./engine.ts";

/**
 * Effective conductivity ratio between concentric cylinders.
 * @customfunction CONCENTRIC_CYLINDERS_CONDUCTIVITY_RATIO
 * @param ra Dimensionless gap Rayleigh number, finite and >= 0; effective Ra_c: 1e2 to 1e7.
 * @param pr Dimensionless Prandtl number, finite and > 0.
 * @param diameter_ratio Dimensionless outer/inner diameter ratio, finite and > 1.
 * @returns Dimensionless effective conductivity ratio k_eff/k.
 */
export function concentric_cylinders_conductivity_ratio(
  ra: number,
  pr: number,
  diameter_ratio: number,
): number {
  return call(
    () => engine().f64.concentricCylindersConductivityRatio(ra, pr, diameter_ratio).value,
  );
}

/**
 * Effective conductivity ratio between concentric spheres.
 * @customfunction CONCENTRIC_SPHERES_CONDUCTIVITY_RATIO
 * @param ra Dimensionless gap Rayleigh number, finite and >= 0; effective Ra_s: 1e2 to 1e4.
 * @param pr Dimensionless Prandtl number, finite and > 0.
 * @param diameter_ratio Dimensionless outer/inner diameter ratio, finite and > 1.
 * @returns Dimensionless effective conductivity ratio k_eff/k.
 */
export function concentric_spheres_conductivity_ratio(
  ra: number,
  pr: number,
  diameter_ratio: number,
): number {
  return call(() => engine().f64.concentricSpheresConductivityRatio(ra, pr, diameter_ratio).value);
}

/**
 * Mean Churchill-Bernstein Nusselt number for cylinder cross flow.
 * @customfunction CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT
 * @param re Dimensionless Reynolds number on the diameter, finite and > 0; re*pr >= 0.2.
 * @param pr Dimensionless Prandtl number, finite and > 0; re*pr >= 0.2.
 * @returns Dimensionless mean Nusselt number on the diameter.
 */
export function churchill_bernstein_cylinder_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.churchillBernsteinCylinderNusselt(re, pr).value);
}

/**
 * Mean Zukauskas Nusselt number for cylinder cross flow with wall correction.
 * @customfunction ZUKAUSKAS_CYLINDER_NUSSELT
 * @param re Dimensionless Reynolds number on the diameter, finite and > 0; range 1 to 1e6.
 * @param pr Dimensionless Prandtl number, finite and > 0; range 0.7 to 500.
 * @param pr_wall Dimensionless Prandtl number at the wall temperature, finite and > 0.
 * @returns Dimensionless mean Nusselt number on the diameter.
 */
export function zukauskas_cylinder_nusselt(re: number, pr: number, pr_wall: number): number {
  return call(() => engine().f64.zukauskasCylinderNusselt(re, pr, pr_wall).value);
}

/** Whitaker mean sphere Nusselt number.
 * @customfunction WHITAKER_SPHERE_NUSSELT
 * @param re Dimensionless diameter Reynolds number; finite > 0; 3.5 to 7.6e4.
 * @param pr Dimensionless prandtl number; finite > 0; 0.71 to 380.
 * @param viscosity_ratio Dimensionless free-stream/wall viscosity ratio; finite > 0; 1 to 3.2.
 * @returns Dimensionless Nusselt number.
 */
export function whitaker_sphere_nusselt(re: number, pr: number, viscosity_ratio: number): number {
  return call(() => engine().f64.whitakerSphereNusselt(re, pr, viscosity_ratio).value);
}

/** Fand mean cylinder Nusselt number.
 * @customfunction FAND_CYLINDER_NUSSELT
 * @param re Dimensionless diameter Reynolds number; finite > 0; 0.1 to 1e5.
 * @param pr Dimensionless prandtl number; finite > 0.
 * @returns Dimensionless Nusselt number.
 */
export function fand_cylinder_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.fandCylinderNusselt(re, pr).value);
}

/** Perkins-Leppert mean cylinder Nusselt number.
 * @customfunction PERKINS_LEPPERT_CYLINDER_NUSSELT
 * @param re Dimensionless diameter Reynolds number; finite > 0; 2e3 to 1.2e5.
 * @param pr Dimensionless prandtl number; finite > 0; 1 to 7.
 * @param viscosity_ratio Dimensionless free-stream/wall viscosity ratio; finite > 0.
 * @returns Dimensionless Nusselt number.
 */
export function perkins_leppert_cylinder_nusselt(
  re: number,
  pr: number,
  viscosity_ratio: number,
): number {
  return call(() => engine().f64.perkinsLeppertCylinderNusselt(re, pr, viscosity_ratio).value);
}

/** Sanitjai-Goldstein mean cylinder Nusselt number.
 * @customfunction SANITJAI_GOLDSTEIN_CYLINDER_NUSSELT
 * @param re Dimensionless diameter Reynolds number; finite > 0; 2e3 to 9e4.
 * @param pr Dimensionless prandtl number; finite > 0; 0.7 to 176.
 * @returns Dimensionless Nusselt number.
 */
export function sanitjai_goldstein_cylinder_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.sanitjaiGoldsteinCylinderNusselt(re, pr).value);
}

/** Hollands horizontal enclosure Nusselt number.
 * @customfunction HOLLANDS_HORIZONTAL_ENCLOSURE_NUSSELT
 * @param ra Dimensionless gap Rayleigh number; finite >= 0; <= 1e5.
 * @returns Dimensionless Nusselt number.
 */
export function hollands_horizontal_enclosure_nusselt(ra: number): number {
  return call(() => engine().f64.hollandsHorizontalEnclosureNusselt(ra).value);
}

/** Globe-Dropkin horizontal enclosure Nusselt number.
 * @customfunction GLOBE_DROPKIN_HORIZONTAL_ENCLOSURE_NUSSELT
 * @param ra Dimensionless gap Rayleigh number; finite >= 0; 3e5 to 7e9.
 * @param pr Dimensionless prandtl number; finite > 0.
 * @returns Dimensionless Nusselt number.
 */
export function globe_dropkin_horizontal_enclosure_nusselt(ra: number, pr: number): number {
  return call(() => engine().f64.globeDropkinHorizontalEnclosureNusselt(ra, pr).value);
}

/** Catton vertical enclosure Nusselt number.
 * @customfunction CATTON_VERTICAL_ENCLOSURE_NUSSELT
 * @param ra Dimensionless gap Rayleigh number; finite >= 0; <= 1e10; g = pr*ra/(0.2+pr) >= 1e3.
 * @param pr Dimensionless prandtl number; finite > 0; 1e-3 to 1e5.
 * @param h_over_l Dimensionless height/gap ratio; finite > 0; 1 to 10.
 * @returns Dimensionless Nusselt number.
 */
export function catton_vertical_enclosure_nusselt(
  ra: number,
  pr: number,
  h_over_l: number,
): number {
  return call(() => engine().f64.cattonVerticalEnclosureNusselt(ra, pr, h_over_l).value);
}

/** MacGregor-Emery vertical enclosure Nusselt number.
 * @customfunction MACGREGOR_EMERY_VERTICAL_ENCLOSURE_NUSSELT
 * @param ra Dimensionless gap Rayleigh number; finite >= 0; 1e4 to 1e7.
 * @param pr Dimensionless prandtl number; finite > 0; 1 to 2e4.
 * @param h_over_l Dimensionless height/gap ratio; finite > 0; 10 to 40.
 * @returns Dimensionless Nusselt number.
 */
export function macgregor_emery_vertical_enclosure_nusselt(
  ra: number,
  pr: number,
  h_over_l: number,
): number {
  return call(() => engine().f64.macgregorEmeryVerticalEnclosureNusselt(ra, pr, h_over_l).value);
}

/** Laminar local isothermal plate Nusselt number.
 * @customfunction FLAT_PLATE_LAMINAR_LOCAL_NUSSELT
 * @param re Dimensionless reynolds number on distance from leading edge; finite > 0; <= 5e5.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6.
 * @returns Dimensionless Nusselt number.
 */
export function flat_plate_laminar_local_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.flatPlateLaminarLocalNusselt(re, pr).value);
}

/** Laminar mean isothermal plate Nusselt number.
 * @customfunction FLAT_PLATE_LAMINAR_AVERAGE_NUSSELT
 * @param re Dimensionless reynolds number on distance from leading edge; finite > 0; <= 5e5.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6.
 * @returns Dimensionless Nusselt number.
 */
export function flat_plate_laminar_average_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.flatPlateLaminarAverageNusselt(re, pr).value);
}

/** Turbulent local isothermal plate Nusselt number.
 * @customfunction FLAT_PLATE_TURBULENT_LOCAL_NUSSELT
 * @param re Dimensionless reynolds number on distance from leading edge; finite > 0; 5e5 to 1e8.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60.
 * @returns Dimensionless Nusselt number.
 */
export function flat_plate_turbulent_local_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.flatPlateTurbulentLocalNusselt(re, pr).value);
}

/** Mixed mean isothermal plate Nusselt number.
 * @customfunction FLAT_PLATE_MIXED_AVERAGE_NUSSELT
 * @param re Dimensionless reynolds number on distance from leading edge; finite > 0; re_c to 1e8.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60.
 * @param re_c Dimensionless transition Reynolds number; finite > 0; 1e5 to 3e6.
 * @returns Dimensionless Nusselt number.
 */
export function flat_plate_mixed_average_nusselt(re: number, pr: number, re_c: number): number {
  return call(() => engine().f64.flatPlateMixedAverageNusselt(re, pr, re_c).value);
}

/** Churchill-Ozoe local isothermal plate Nusselt number.
 * @customfunction CHURCHILL_OZOE_FLAT_PLATE_LOCAL_NUSSELT
 * @param re Dimensionless reynolds number on distance from leading edge; finite > 0; <= 5e5; re*pr >= 100.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; re*pr >= 100.
 * @returns Dimensionless Nusselt number.
 */
export function churchill_ozoe_flat_plate_local_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.churchillOzoeFlatPlateLocalNusselt(re, pr).value);
}

/** Laminar local uniform heat flux plate Nusselt number.
 * @customfunction FLAT_PLATE_LAMINAR_HEAT_FLUX_LOCAL_NUSSELT
 * @param re Dimensionless reynolds number on distance from leading edge; finite > 0; < 5e5.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6.
 * @returns Dimensionless Nusselt number.
 */
export function flat_plate_laminar_heat_flux_local_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.flatPlateLaminarHeatFluxLocalNusselt(re, pr).value);
}

/** Turbulent local uniform heat flux plate Nusselt number.
 * @customfunction FLAT_PLATE_TURBULENT_HEAT_FLUX_LOCAL_NUSSELT
 * @param re Dimensionless reynolds number on distance from leading edge; finite > 0; 5e5 to 1e8.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60.
 * @returns Dimensionless Nusselt number.
 */
export function flat_plate_turbulent_heat_flux_local_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.flatPlateTurbulentHeatFluxLocalNusselt(re, pr).value);
}

/** Churchill-Ozoe local uniform heat flux plate Nusselt number.
 * @customfunction CHURCHILL_OZOE_HEAT_FLUX_LOCAL_NUSSELT
 * @param re Dimensionless reynolds number on distance from leading edge; finite > 0; <= 5e5; re*pr >= 100.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; re*pr >= 100.
 * @returns Dimensionless Nusselt number.
 */
export function churchill_ozoe_heat_flux_local_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.churchillOzoeHeatFluxLocalNusselt(re, pr).value);
}

/** Unheated start multiplier for a laminar plate.
 * @customfunction UNHEATED_START_LAMINAR_FACTOR
 * @param xi_over_x Dimensionless unheated length/distance from leading edge; finite >= 0 and < 1.
 * @returns Dimensionless heat transfer multiplier.
 */
export function unheated_start_laminar_factor(xi_over_x: number): number {
  return call(() => engine().f64.unheatedStartLaminarFactor(xi_over_x).value);
}

/** Unheated start multiplier for a turbulent plate.
 * @customfunction UNHEATED_START_TURBULENT_FACTOR
 * @param xi_over_x Dimensionless unheated length/distance from leading edge; finite >= 0 and < 1.
 * @returns Dimensionless heat transfer multiplier.
 */
export function unheated_start_turbulent_factor(xi_over_x: number): number {
  return call(() => engine().f64.unheatedStartTurbulentFactor(xi_over_x).value);
}

/** Mean horizontal plate Nusselt number with hot surface facing up.
 * @customfunction HORIZONTAL_PLATE_UPPER_HOT_NUSSELT
 * @param ra Dimensionless rayleigh number on area/perimeter; finite >= 0; 1e4 to 1e11.
 * @returns Dimensionless Nusselt number.
 */
export function horizontal_plate_upper_hot_nusselt(ra: number): number {
  return call(() => engine().f64.horizontalPlateUpperHotNusselt(ra).value);
}

/** Mean horizontal plate Nusselt number with hot surface facing down.
 * @customfunction HORIZONTAL_PLATE_LOWER_HOT_NUSSELT
 * @param ra Dimensionless rayleigh number on area/perimeter; finite >= 0; 1e5 to 1e10.
 * @returns Dimensionless Nusselt number.
 */
export function horizontal_plate_lower_hot_nusselt(ra: number): number {
  return call(() => engine().f64.horizontalPlateLowerHotNusselt(ra).value);
}

/** Sieder-Tate turbulent tube Nusselt number.
 * @customfunction SIEDER_TATE_TURBULENT_NUSSELT
 * @param re Dimensionless inner-diameter Reynolds number; finite > 0; >= 1e4.
 * @param pr Dimensionless bulk Prandtl number; finite > 0; 0.7 to 16700.
 * @param viscosity_ratio Dimensionless bulk/wall viscosity ratio; finite > 0.
 * @returns Dimensionless Nusselt number.
 */
export function sieder_tate_turbulent_nusselt(
  re: number,
  pr: number,
  viscosity_ratio: number,
): number {
  return call(() => engine().f64.siederTateTurbulentNusselt(re, pr, viscosity_ratio).value);
}

/** Colburn turbulent tube Nusselt number.
 * @customfunction COLBURN_NUSSELT
 * @param re Dimensionless inner-diameter Reynolds number; finite > 0; >= 1e4.
 * @param pr Dimensionless bulk Prandtl number; finite > 0; 0.7 to 160.
 * @returns Dimensionless Nusselt number.
 */
export function colburn_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.colburnNusselt(re, pr).value);
}

/** Petukhov turbulent tube Nusselt number.
 * @customfunction PETUKHOV_NUSSELT
 * @param re Dimensionless inner-diameter Reynolds number; finite > 0; 1e4 to 5e6.
 * @param pr Dimensionless bulk Prandtl number; finite > 0; 0.5 to 2000.
 * @param fd Dimensionless darcy friction factor; finite > 0.
 * @returns Dimensionless Nusselt number.
 */
export function petukhov_nusselt(re: number, pr: number, fd: number): number {
  return call(() => engine().f64.petukhovNusselt(re, pr, fd).value);
}

/** Seban-Shimazaki liquid-metal tube Nusselt number.
 * @customfunction SEBAN_SHIMAZAKI_NUSSELT
 * @param pe Dimensionless bulk Peclet number; finite >= 0; 100 to 1e4.
 * @returns Dimensionless Nusselt number.
 */
export function seban_shimazaki_nusselt(pe: number): number {
  return call(() => engine().f64.sebanShimazakiNusselt(pe).value);
}

/** Skupinski liquid-metal tube Nusselt number.
 * @customfunction SKUPINSKI_NUSSELT
 * @param pe Dimensionless bulk Peclet number; finite >= 0; 100 to 1e4.
 * @returns Dimensionless Nusselt number.
 */
export function skupinski_nusselt(pe: number): number {
  return call(() => engine().f64.skupinskiNusselt(pe).value);
}
