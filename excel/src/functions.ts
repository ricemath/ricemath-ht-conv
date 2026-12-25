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
 * @param pr Dimensionless Prandtl number; finite > 0; 0.71 to 380.
 * @param viscosity_ratio Dimensionless free-stream/wall viscosity ratio; finite > 0; 1 to 3.2.
 * @returns Dimensionless Nusselt number.
 */
export function whitaker_sphere_nusselt(re: number, pr: number, viscosity_ratio: number): number {
  return call(() => engine().f64.whitakerSphereNusselt(re, pr, viscosity_ratio).value);
}

/** Fand mean cylinder Nusselt number.
 * @customfunction FAND_CYLINDER_NUSSELT
 * @param re Dimensionless diameter Reynolds number; finite > 0; 0.1 to 1e5.
 * @param pr Dimensionless Prandtl number; finite > 0.
 * @returns Dimensionless Nusselt number.
 */
export function fand_cylinder_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.fandCylinderNusselt(re, pr).value);
}

/** Perkins-Leppert mean cylinder Nusselt number.
 * @customfunction PERKINS_LEPPERT_CYLINDER_NUSSELT
 * @param re Dimensionless diameter Reynolds number; finite > 0; 2e3 to 1.2e5.
 * @param pr Dimensionless Prandtl number; finite > 0; 1 to 7.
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
 * @param pr Dimensionless Prandtl number; finite > 0; 0.7 to 176.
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
 * @param pr Dimensionless Prandtl number; finite > 0.
 * @returns Dimensionless Nusselt number.
 */
export function globe_dropkin_horizontal_enclosure_nusselt(ra: number, pr: number): number {
  return call(() => engine().f64.globeDropkinHorizontalEnclosureNusselt(ra, pr).value);
}

/** Catton vertical enclosure Nusselt number.
 * @customfunction CATTON_VERTICAL_ENCLOSURE_NUSSELT
 * @param ra Dimensionless gap Rayleigh number; finite >= 0; <= 1e10; g = pr*ra/(0.2+pr) >= 1e3.
 * @param pr Dimensionless Prandtl number; finite > 0; 1e-3 to 1e5.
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
 * @param pr Dimensionless Prandtl number; finite > 0; 1 to 2e4.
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
 * @param re Dimensionless Reynolds number on distance from leading edge; finite > 0; <= 5e5.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6.
 * @returns Dimensionless Nusselt number.
 */
export function flat_plate_laminar_local_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.flatPlateLaminarLocalNusselt(re, pr).value);
}

/** Laminar mean isothermal plate Nusselt number.
 * @customfunction FLAT_PLATE_LAMINAR_AVERAGE_NUSSELT
 * @param re Dimensionless Reynolds number on plate length; finite > 0; <= 5e5.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6.
 * @returns Dimensionless Nusselt number.
 */
export function flat_plate_laminar_average_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.flatPlateLaminarAverageNusselt(re, pr).value);
}

/** Turbulent local isothermal plate Nusselt number.
 * @customfunction FLAT_PLATE_TURBULENT_LOCAL_NUSSELT
 * @param re Dimensionless Reynolds number on distance from leading edge; finite > 0; 5e5 to 1e8.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60.
 * @returns Dimensionless Nusselt number.
 */
export function flat_plate_turbulent_local_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.flatPlateTurbulentLocalNusselt(re, pr).value);
}

/** Mixed mean isothermal plate Nusselt number.
 * @customfunction FLAT_PLATE_MIXED_AVERAGE_NUSSELT
 * @param re Dimensionless Reynolds number on plate length; finite > 0; re_c to 1e8.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60.
 * @param re_c Dimensionless transition Reynolds number; finite > 0; 1e5 to 3e6.
 * @returns Dimensionless Nusselt number.
 */
export function flat_plate_mixed_average_nusselt(re: number, pr: number, re_c: number): number {
  return call(() => engine().f64.flatPlateMixedAverageNusselt(re, pr, re_c).value);
}

/** Churchill-Ozoe local isothermal plate Nusselt number.
 * @customfunction CHURCHILL_OZOE_FLAT_PLATE_LOCAL_NUSSELT
 * @param re Dimensionless Reynolds number on distance from leading edge; finite > 0; <= 5e5; re*pr >= 100.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; re*pr >= 100.
 * @returns Dimensionless Nusselt number.
 */
export function churchill_ozoe_flat_plate_local_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.churchillOzoeFlatPlateLocalNusselt(re, pr).value);
}

/** Laminar local uniform heat flux plate Nusselt number.
 * @customfunction FLAT_PLATE_LAMINAR_HEAT_FLUX_LOCAL_NUSSELT
 * @param re Dimensionless Reynolds number on distance from leading edge; finite > 0; < 5e5.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6.
 * @returns Dimensionless Nusselt number.
 */
export function flat_plate_laminar_heat_flux_local_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.flatPlateLaminarHeatFluxLocalNusselt(re, pr).value);
}

/** Turbulent local uniform heat flux plate Nusselt number.
 * @customfunction FLAT_PLATE_TURBULENT_HEAT_FLUX_LOCAL_NUSSELT
 * @param re Dimensionless Reynolds number on distance from leading edge; finite > 0; 5e5 to 1e8.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60.
 * @returns Dimensionless Nusselt number.
 */
export function flat_plate_turbulent_heat_flux_local_nusselt(re: number, pr: number): number {
  return call(() => engine().f64.flatPlateTurbulentHeatFluxLocalNusselt(re, pr).value);
}

/** Churchill-Ozoe local uniform heat flux plate Nusselt number.
 * @customfunction CHURCHILL_OZOE_HEAT_FLUX_LOCAL_NUSSELT
 * @param re Dimensionless Reynolds number on distance from leading edge; finite > 0; <= 5e5; re*pr >= 100.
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
 * @param ra Dimensionless Rayleigh number on area/perimeter; finite >= 0; 1e4 to 1e11.
 * @returns Dimensionless Nusselt number.
 */
export function horizontal_plate_upper_hot_nusselt(ra: number): number {
  return call(() => engine().f64.horizontalPlateUpperHotNusselt(ra).value);
}

/** Mean horizontal plate Nusselt number with hot surface facing down.
 * @customfunction HORIZONTAL_PLATE_LOWER_HOT_NUSSELT
 * @param ra Dimensionless Rayleigh number on area/perimeter; finite >= 0; 1e5 to 1e10.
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
 * @param fd Dimensionless Darcy friction factor; finite > 0.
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

/** Lyon liquid-metal tube Nusselt number.
 * @customfunction LYON_NUSSELT
 * @param pe Dimensionless bulk Peclet number; finite >= 0; 100 to 1e4.
 * @returns Dimensionless Nusselt number. */
export function lyon_nusselt(pe: number): number {
  return call(() => engine().f64.lyonNusselt(pe).value);
}

/** Hausen mean Nusselt number for laminar thermal entry flow.
 * @customfunction HAUSEN_NUSSELT
 * @param re Dimensionless diameter Reynolds number; finite > 0; <= 2300.
 * @param pr Dimensionless Prandtl number; finite > 0.
 * @param d_over_l Dimensionless inner diameter/length; finite >= 0.
 * @returns Dimensionless Nusselt number. */
export function hausen_nusselt(re: number, pr: number, d_over_l: number): number {
  return call(() => engine().f64.hausenNusselt(re, pr, d_over_l).value);
}

/** Sieder-Tate mean laminar tube Nusselt number with wall viscosity correction.
 * @customfunction SIEDER_TATE_LAMINAR_NUSSELT
 * @param re Dimensionless diameter Reynolds number; finite > 0; <= 2300.
 * @param pr Dimensionless Prandtl number; finite > 0; 0.48 to 16700.
 * @param d_over_l Dimensionless D/L; finite >= 0; cbrt(Gz)*viscosity_ratio^0.14 >= 2.
 * @param viscosity_ratio Dimensionless bulk/wall viscosity; finite > 0; 0.0044 to 9.75.
 * @returns Dimensionless Nusselt number. */
export function sieder_tate_laminar_nusselt(
  re: number,
  pr: number,
  d_over_l: number,
  viscosity_ratio: number,
): number {
  return call(() => engine().f64.siederTateLaminarNusselt(re, pr, d_over_l, viscosity_ratio).value);
}

/** VDI mean laminar tube Nusselt number at constant wall temperature.
 * @customfunction VDI_LAMINAR_MEAN_NUSSELT_T
 * @param re Dimensionless diameter Reynolds number; finite > 0; <= 2300.
 * @param pr Dimensionless Prandtl number; finite > 0; 0.1 to 1000.
 * @param d_over_l Dimensionless inner diameter/length; finite >= 0.
 * @returns Dimensionless Nusselt number. */
export function vdi_laminar_mean_nusselt_t(re: number, pr: number, d_over_l: number): number {
  return call(() => engine().f64.vdiLaminarMeanNusseltT(re, pr, d_over_l).value);
}

/** Shah mean thermal entry Nusselt number at constant wall temperature.
 * @customfunction SHAH_ENTRY_MEAN_NUSSELT_T
 * @param re Dimensionless diameter Reynolds number; finite > 0; <= 2300.
 * @param pr Dimensionless Prandtl number; finite > 0.
 * @param d_over_l Dimensionless inner diameter/length; finite >= 0.
 * @returns Dimensionless Nusselt number. */
export function shah_entry_mean_nusselt_t(re: number, pr: number, d_over_l: number): number {
  return call(() => engine().f64.shahEntryMeanNusseltT(re, pr, d_over_l).value);
}

/** Shah-London rectangular Nusselt number at constant wall temperature.
 * @customfunction SHAH_LONDON_RECTANGULAR_NUSSELT_T
 * @param aspect Dimensionless short/long side ratio; finite 0 to 1.
 * @returns Dimensionless Nusselt number. */
export function shah_london_rectangular_nusselt_t(aspect: number): number {
  return call(() => engine().f64.shahLondonRectangularNusseltT(aspect).value);
}

/** Shah-London rectangular Nusselt number at constant axial heat flux.
 * @customfunction SHAH_LONDON_RECTANGULAR_NUSSELT_H1
 * @param aspect Dimensionless short/long side ratio; finite 0 to 1.
 * @returns Dimensionless Nusselt number. */
export function shah_london_rectangular_nusselt_h1(aspect: number): number {
  return call(() => engine().f64.shahLondonRectangularNusseltH1(aspect).value);
}

/** Rectangular hydraulic diameter.
 * @customfunction RECTANGULAR_HYDRAULIC_DIAMETER
 * @param width Length in the same unit as height; finite > 0.
 * @param height Length in the same unit as width; finite > 0.
 * @returns Hydraulic diameter in the input length unit. */
export function rectangular_hydraulic_diameter(width: number, height: number): number {
  return call(() => engine().f64.rectangularHydraulicDiameter(width, height).value);
}

/** Dittus-Boelter mean turbulent tube Nusselt number.
 * @customfunction DITTUS_BOELTER_NUSSELT
 * @param re Dimensionless diameter Reynolds number; finite > 0; >= 1e4; L/D >= 10.
 * @param pr Dimensionless bulk Prandtl number; finite > 0; 0.6 to 160.
 * @param heat_flow Dimensionless enum: 0 TO_FLUID, 1 FROM_FLUID; whole and finite.
 * @returns Dimensionless Nusselt number. */
export function dittus_boelter_nusselt(re: number, pr: number, heat_flow: number): number {
  return call(() => engine().f64.dittusBoelterNusselt(re, pr, heat_flow).value);
}

/** Gnielinski mean turbulent tube Nusselt number.
 * @customfunction GNIELINSKI_NUSSELT
 * @param re Dimensionless diameter Reynolds number; finite > 0; 3000 to 5e6.
 * @param pr Dimensionless Prandtl number; finite > 0; 0.5 to 2000.
 * @param fd Dimensionless Darcy friction factor; finite > 0.
 * @returns Dimensionless Nusselt number. */
export function gnielinski_nusselt(re: number, pr: number, fd: number): number {
  return call(() => engine().f64.gnielinskiNusselt(re, pr, fd).value);
}

/** Petukhov friction factor.
 * @customfunction PETUKHOV_FRICTION_FACTOR
 * @param re Dimensionless diameter Reynolds number; finite > 0; 3000 to 5e6.
 * @returns Dimensionless Darcy friction factor. */
export function petukhov_friction_factor(re: number): number {
  return call(() => engine().f64.petukhovFrictionFactor(re).value);
}

/** Haaland friction factor.
 * @customfunction HAALAND_FRICTION_FACTOR
 * @param re Dimensionless Reynolds number; finite > 0; 4000 to 1e8.
 * @param rel_roughness Dimensionless roughness/diameter; finite >= 0; 0 to 0.05.
 * @returns Dimensionless Darcy friction factor. */
export function haaland_friction_factor(re: number, rel_roughness: number): number {
  return call(() => engine().f64.haalandFrictionFactor(re, rel_roughness).value);
}

/** Swamee-Jain Darcy friction factor for a rough circular tube.
 * @customfunction SWAMEE_JAIN_FRICTION_FACTOR
 * @param re Dimensionless Reynolds number; finite > 0; 5000 to 1e8.
 * @param rel_roughness Dimensionless roughness/diameter; finite >= 0; 1e-6 to 0.05.
 * @returns Dimensionless Darcy friction factor. */
export function swamee_jain_friction_factor(re: number, rel_roughness: number): number {
  return call(() => engine().f64.swameeJainFrictionFactor(re, rel_roughness).value);
}

/** Colebrook friction factor.
 * @customfunction COLEBROOK_FRICTION_FACTOR
 * @param re Dimensionless Reynolds number; finite > 0; 4000 to 1e8.
 * @param rel_roughness Dimensionless roughness/diameter; finite >= 0; 0 to 0.05.
 * @returns Dimensionless Darcy friction factor. */
export function colebrook_friction_factor(re: number, rel_roughness: number): number {
  return call(() => engine().f64.colebrookFrictionFactor(re, rel_roughness).value);
}

/** Churchill-Chu mean vertical plate Nusselt number.
 * @customfunction CHURCHILL_CHU_VERTICAL_PLATE_NUSSELT
 * @param ra Dimensionless Rayleigh number; finite >= 0; <= 1e12.
 * @param pr Dimensionless film Prandtl number; finite > 0.
 * @returns Dimensionless Nusselt number. */
export function churchill_chu_vertical_plate_nusselt(ra: number, pr: number): number {
  return call(() => engine().f64.churchillChuVerticalPlateNusselt(ra, pr).value);
}

/** Churchill-Chu mean laminar vertical plate Nusselt number.
 * @customfunction CHURCHILL_CHU_VERTICAL_PLATE_LAMINAR_NUSSELT
 * @param ra Dimensionless Rayleigh number; finite >= 0; <= 1e9.
 * @param pr Dimensionless film Prandtl number; finite > 0.
 * @returns Dimensionless Nusselt number. */
export function churchill_chu_vertical_plate_laminar_nusselt(ra: number, pr: number): number {
  return call(() => engine().f64.churchillChuVerticalPlateLaminarNusselt(ra, pr).value);
}

/** Churchill-Chu mean horizontal cylinder Nusselt number.
 * @customfunction CHURCHILL_CHU_HORIZONTAL_CYLINDER_NUSSELT
 * @param ra Dimensionless Rayleigh number; finite >= 0; <= 1e12.
 * @param pr Dimensionless film Prandtl number; finite > 0.
 * @returns Dimensionless Nusselt number. */
export function churchill_chu_horizontal_cylinder_nusselt(ra: number, pr: number): number {
  return call(() => engine().f64.churchillChuHorizontalCylinderNusselt(ra, pr).value);
}

/** Churchill mean sphere Nusselt number for natural convection.
 * @customfunction CHURCHILL_SPHERE_NATURAL_NUSSELT
 * @param ra Dimensionless Rayleigh number; finite >= 0; <= 1e11.
 * @param pr Dimensionless film Prandtl number; finite > 0. Range >= 0.7.
 * @returns Dimensionless Nusselt number. */
export function churchill_sphere_natural_nusselt(ra: number, pr: number): number {
  return call(() => engine().f64.churchillSphereNaturalNusselt(ra, pr).value);
}

/** Mixed convection Nusselt number for assisting or opposing buoyancy.
 * @customfunction MIXED_CONVECTION_NUSSELT
 * @param nu_forced Dimensionless forced Nusselt number; finite >= 0.
 * @param nu_natural Dimensionless natural Nusselt number; finite >= 0; same length scale.
 * @param exponent Dimensionless mixing exponent; finite > 0; 3 to 4.
 * @param assisting Dimensionless flag: 0 opposing, 1 assisting; whole and finite.
 * @returns Dimensionless Nusselt number. */
export function mixed_convection_nusselt(
  nu_forced: number,
  nu_natural: number,
  exponent: number,
  assisting: number,
): number {
  return call(
    () => engine().f64.mixedConvectionNusselt(nu_forced, nu_natural, exponent, assisting).value,
  );
}

/** Richardson number.
 * @customfunction RICHARDSON_NUMBER
 * @param gr Dimensionless Grashof number; finite >= 0; Ri = Gr/Re^2: 0.1 to 10.
 * @param re Dimensionless Reynolds number; finite > 0; same length scale as Gr.
 * @returns Dimensionless Richardson number. */
export function richardson_number(gr: number, re: number): number {
  return call(() => engine().f64.richardsonNumber(gr, re).value);
}

/** Popiel-Churchill mean isothermal vertical cylinder Nusselt number.
 * @customfunction POPIEL_CHURCHILL_VERTICAL_CYLINDER_NUSSELT
 * @param ra Dimensionless height Rayleigh number; finite > 0; <= 1e12.
 * @param pr Dimensionless film Prandtl number; finite > 0; 0.01 to 100.
 * @param l_over_d Dimensionless height/diameter ratio; finite > 0.
 * @returns Dimensionless Nusselt number. */
export function popiel_churchill_vertical_cylinder_nusselt(
  ra: number,
  pr: number,
  l_over_d: number,
): number {
  return call(() => engine().f64.popielChurchillVerticalCylinderNusselt(ra, pr, l_over_d).value);
}

/** Kuehn-Goldstein mean isothermal horizontal cylinder Nusselt number.
 * @customfunction KUEHN_GOLDSTEIN_HORIZONTAL_CYLINDER_NUSSELT
 * @param ra Dimensionless diameter Rayleigh number; finite > 0.
 * @param pr Dimensionless film Prandtl number; finite > 0.
 * @returns Dimensionless Nusselt number. */
export function kuehn_goldstein_horizontal_cylinder_nusselt(ra: number, pr: number): number {
  return call(() => engine().f64.kuehnGoldsteinHorizontalCylinderNusselt(ra, pr).value);
}

/** Zukauskas mean tube bank Nusselt number for at least 20 rows.
 * @customfunction ZUKAUSKAS_TUBE_BANK_NUSSELT
 * @param layout Dimensionless enum: 0 ALIGNED, 1 STAGGERED; whole and finite.
 * @param re Dimensionless diameter Reynolds number at maximum velocity; finite > 0; 10 to 2e6.
 * @param pr Dimensionless bulk Prandtl number; finite > 0; 0.7 to 500.
 * @param pr_wall Dimensionless wall Prandtl number; finite > 0.
 * @param st_over_sl Dimensionless transverse/longitudinal pitch; finite > 0; aligned >= 0.7.
 * @returns Dimensionless Nusselt number. */
export function zukauskas_tube_bank_nusselt(
  layout: number,
  re: number,
  pr: number,
  pr_wall: number,
  st_over_sl: number,
): number {
  return call(
    () => engine().f64.zukauskasTubeBankNusselt(layout, re, pr, pr_wall, st_over_sl).value,
  );
}

/** Zukauskas row correction.
 * @customfunction ZUKAUSKAS_ROW_CORRECTION
 * @param layout Dimensionless enum: 0 ALIGNED, 1 STAGGERED; whole and finite.
 * @param rows Dimensionless row count; finite integer 1 to 4294967295; factor 1 at >= 20.
 * @returns Dimensionless row correction multiplier. */
export function zukauskas_row_correction(layout: number, rows: number): number {
  return call(() => engine().f64.zukauskasRowCorrection(layout, rows).value);
}

/** Tube bank max velocity ratio.
 * @customfunction TUBE_BANK_MAX_VELOCITY_RATIO
 * @param layout Dimensionless enum: 0 ALIGNED, 1 STAGGERED; whole and finite.
 * @param st_over_d Dimensionless transverse pitch/diameter; finite > 1.
 * @param longitudinal_pitch Dimensionless longitudinal pitch/diameter; finite > 0; staggered diagonal/D > 1.
 * @returns Dimensionless maximum/approach velocity ratio. */
export function tube_bank_max_velocity_ratio(
  layout: number,
  st_over_d: number,
  longitudinal_pitch: number,
): number {
  return call(
    () => engine().f64.tubeBankMaxVelocityRatio(layout, st_over_d, longitudinal_pitch).value,
  );
}

/** straight fin efficiency adiabatic tip.
 * @customfunction STRAIGHT_FIN_EFFICIENCY_ADIABATIC_TIP
 * @param ml Dimensionless m*L, finite and nonnegative; zero gives efficiency 1.
 * @returns Dimensionless efficiency.
 */
export function straight_fin_efficiency_adiabatic_tip(ml: number): number {
  return call(() => engine().f64.straightFinEfficiencyAdiabaticTip(ml).value);
}

/** straight fin efficiency convective tip.
 * @customfunction STRAIGHT_FIN_EFFICIENCY_CONVECTIVE_TIP
 * @param ml Dimensionless m*L, finite and nonnegative; zero gives efficiency 1.
 * @param tip_parameter Dimensionless h_tip/(m*k), finite and nonnegative.
 * @returns Dimensionless efficiency.
 */
export function straight_fin_efficiency_convective_tip(ml: number, tip_parameter: number): number {
  return call(() => engine().f64.straightFinEfficiencyConvectiveTip(ml, tip_parameter).value);
}

/** pin fin efficiency adiabatic tip.
 * @customfunction PIN_FIN_EFFICIENCY_ADIABATIC_TIP
 * @param ml Dimensionless m*L, finite and nonnegative; zero gives efficiency 1.
 * @returns Dimensionless efficiency.
 */
export function pin_fin_efficiency_adiabatic_tip(ml: number): number {
  return call(() => engine().f64.pinFinEfficiencyAdiabaticTip(ml).value);
}

/** pin fin efficiency convective tip.
 * @customfunction PIN_FIN_EFFICIENCY_CONVECTIVE_TIP
 * @param ml Dimensionless m*L, finite and nonnegative; zero gives efficiency 1.
 * @param tip_parameter Dimensionless h_tip/(m*k), finite and nonnegative.
 * @returns Dimensionless efficiency.
 */
export function pin_fin_efficiency_convective_tip(ml: number, tip_parameter: number): number {
  return call(() => engine().f64.pinFinEfficiencyConvectiveTip(ml, tip_parameter).value);
}

/** corrected fin length.
 * @customfunction CORRECTED_FIN_LENGTH
 * @param length Fin length in a common length unit, finite and nonnegative.
 * @param area_over_perimeter Tip area divided by perimeter, in the common length unit; finite and nonnegative.
 * @returns Corrected length in the input unit.
 */
export function corrected_fin_length(length: number, area_over_perimeter: number): number {
  return call(() => engine().f64.correctedFinLength(length, area_over_perimeter).value);
}

/** overall surface efficiency.
 * @customfunction OVERALL_SURFACE_EFFICIENCY
 * @param fin_efficiency Dimensionless fin efficiency, finite and between zero and one.
 * @param fin_area Total fin area in a common area unit, finite and between zero and total_area.
 * @param total_area Total exposed area in the same area unit, finite and greater than zero.
 * @returns Dimensionless efficiency.
 */
export function overall_surface_efficiency(
  fin_efficiency: number,
  fin_area: number,
  total_area: number,
): number {
  return call(
    () => engine().f64.overallSurfaceEfficiency(fin_efficiency, fin_area, total_area).value,
  );
}

/** annular fin efficiency adiabatic tip.
 * @customfunction ANNULAR_FIN_EFFICIENCY_ADIABATIC_TIP
 * @param inner_mr Dimensionless m*r_inner, finite and greater than zero.
 * @param outer_mr Dimensionless m*r_outer, finite and at least inner_mr.
 * @returns Dimensionless efficiency.
 */
export function annular_fin_efficiency_adiabatic_tip(inner_mr: number, outer_mr: number): number {
  return call(() => engine().f64.annularFinEfficiencyAdiabaticTip(inner_mr, outer_mr).value);
}

/** annular fin efficiency convective tip.
 * @customfunction ANNULAR_FIN_EFFICIENCY_CONVECTIVE_TIP
 * @param inner_mr Dimensionless m*r_inner, finite and greater than zero.
 * @param outer_mr Dimensionless m*r_outer, finite and at least inner_mr.
 * @param tip_parameter Dimensionless h_tip/(m*k), finite and nonnegative.
 * @returns Dimensionless efficiency.
 */
export function annular_fin_efficiency_convective_tip(
  inner_mr: number,
  outer_mr: number,
  tip_parameter: number,
): number {
  return call(
    () => engine().f64.annularFinEfficiencyConvectiveTip(inner_mr, outer_mr, tip_parameter).value,
  );
}

/**
 * Rohsenow nucleate boiling heat flux; the error can be 100 percent.
 * @customfunction ROHSENOW_HEAT_FLUX
 * @param rl Liquid density in kg/m3, finite and > 0, above the vapour density.
 * @param rv Vapour density in kg/m3, finite and > 0.
 * @param ml Liquid viscosity in Pa s, finite and > 0.
 * @param kl Liquid conductivity in W/(m K), finite and > 0.
 * @param cpl Liquid heat capacity in J/(kg K), finite and > 0.
 * @param hfg Latent heat in J/kg, finite and > 0.
 * @param st Surface tension in N/m, finite and > 0.
 * @param g Gravity in m/s2, finite and > 0.
 * @param csf Surface-liquid constant Csf, finite and > 0.
 * @param n Prandtl exponent n, finite and > 0 (1.0 for water).
 * @param delta_t Excess temperature in K, finite and > 0.
 * @returns Heat flux in W/m2.
 */
export function rohsenow_heat_flux(
  rl: number,
  rv: number,
  ml: number,
  kl: number,
  cpl: number,
  hfg: number,
  st: number,
  g: number,
  csf: number,
  n: number,
  delta_t: number,
): number {
  return call(
    () => engine().f64.rohsenowHeatFlux(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, delta_t).value,
  );
}

/**
 * Rohsenow excess temperature for a required heat flux.
 * @customfunction ROHSENOW_EXCESS_TEMPERATURE
 * @param rl Liquid density in kg/m3, finite and > 0, above the vapour density.
 * @param rv Vapour density in kg/m3, finite and > 0.
 * @param ml Liquid viscosity in Pa s, finite and > 0.
 * @param kl Liquid conductivity in W/(m K), finite and > 0.
 * @param cpl Liquid heat capacity in J/(kg K), finite and > 0.
 * @param hfg Latent heat in J/kg, finite and > 0.
 * @param st Surface tension in N/m, finite and > 0.
 * @param g Gravity in m/s2, finite and > 0.
 * @param csf Surface-liquid constant Csf, finite and > 0.
 * @param n Prandtl exponent n, finite and > 0 (1.0 for water).
 * @param heat_flux Heat flux in W/m2, finite and > 0.
 * @returns Excess temperature in K.
 */
export function rohsenow_excess_temperature(
  rl: number,
  rv: number,
  ml: number,
  kl: number,
  cpl: number,
  hfg: number,
  st: number,
  g: number,
  csf: number,
  n: number,
  heat_flux: number,
): number {
  return call(
    () =>
      engine().f64.rohsenowExcessTemperature(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heat_flux)
        .value,
  );
}

/**
 * Zuber critical heat flux of nucleate boiling.
 * @customfunction ZUBER_CRITICAL_HEAT_FLUX
 * @param rl Liquid density in kg/m3, finite and > 0, above the vapour density.
 * @param rv Vapour density in kg/m3, finite and > 0.
 * @param ml Liquid viscosity in Pa s, finite and > 0.
 * @param kl Liquid conductivity in W/(m K), finite and > 0.
 * @param cpl Liquid heat capacity in J/(kg K), finite and > 0.
 * @param hfg Latent heat in J/kg, finite and > 0.
 * @param st Surface tension in N/m, finite and > 0.
 * @param g Gravity in m/s2, finite and > 0.
 * @param constant Zuber constant, finite and > 0 (0.1309 for a large flat plate).
 * @returns Critical heat flux in W/m2.
 */
export function zuber_critical_heat_flux(
  rl: number,
  rv: number,
  ml: number,
  kl: number,
  cpl: number,
  hfg: number,
  st: number,
  g: number,
  constant: number,
): number {
  return call(
    () => engine().f64.zuberCriticalHeatFlux(rl, rv, ml, kl, cpl, hfg, st, g, constant).value,
  );
}

/**
 * Nusselt condensate film thickness at a distance from the top.
 * @customfunction NUSSELT_FILM_THICKNESS
 * @param rl Liquid density in kg/m3, finite and > 0, above the vapour density.
 * @param rv Vapour density in kg/m3, finite and > 0.
 * @param ml Liquid viscosity in Pa s, finite and > 0.
 * @param kl Liquid conductivity in W/(m K), finite and > 0.
 * @param cpl Liquid heat capacity in J/(kg K), finite and > 0.
 * @param hfg Latent heat in J/kg, finite and > 0.
 * @param st Surface tension in N/m, finite and > 0.
 * @param g Gravity in m/s2, finite and > 0.
 * @param x Distance from the top in m, finite and > 0.
 * @param delta_t Temperature difference in K, finite and > 0.
 * @returns Film thickness in m.
 */
export function nusselt_film_thickness(
  rl: number,
  rv: number,
  ml: number,
  kl: number,
  cpl: number,
  hfg: number,
  st: number,
  g: number,
  x: number,
  delta_t: number,
): number {
  return call(
    () => engine().f64.nusseltFilmThickness(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t).value,
  );
}

/**
 * Nusselt local film condensation coefficient.
 * @customfunction NUSSELT_FILM_LOCAL_COEFFICIENT
 * @param rl Liquid density in kg/m3, finite and > 0, above the vapour density.
 * @param rv Vapour density in kg/m3, finite and > 0.
 * @param ml Liquid viscosity in Pa s, finite and > 0.
 * @param kl Liquid conductivity in W/(m K), finite and > 0.
 * @param cpl Liquid heat capacity in J/(kg K), finite and > 0.
 * @param hfg Latent heat in J/kg, finite and > 0.
 * @param st Surface tension in N/m, finite and > 0.
 * @param g Gravity in m/s2, finite and > 0.
 * @param x Distance from the top in m, finite and > 0.
 * @param delta_t Temperature difference in K, finite and > 0.
 * @returns Local coefficient in W/(m2 K).
 */
export function nusselt_film_local_coefficient(
  rl: number,
  rv: number,
  ml: number,
  kl: number,
  cpl: number,
  hfg: number,
  st: number,
  g: number,
  x: number,
  delta_t: number,
): number {
  return call(
    () =>
      engine().f64.nusseltFilmLocalCoefficient(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t).value,
  );
}

/**
 * Nusselt mean film condensation coefficient of a vertical plate; a film Reynolds number above 30 is not flagged in a cell.
 * @customfunction NUSSELT_FILM_CONDENSATION_PLATE
 * @param rl Liquid density in kg/m3, finite and > 0, above the vapour density.
 * @param rv Vapour density in kg/m3, finite and > 0.
 * @param ml Liquid viscosity in Pa s, finite and > 0.
 * @param kl Liquid conductivity in W/(m K), finite and > 0.
 * @param cpl Liquid heat capacity in J/(kg K), finite and > 0.
 * @param hfg Latent heat in J/kg, finite and > 0.
 * @param st Surface tension in N/m, finite and > 0.
 * @param g Gravity in m/s2, finite and > 0.
 * @param length Plate height in m, finite and > 0.
 * @param delta_t Temperature difference in K, finite and > 0.
 * @returns Mean coefficient in W/(m2 K).
 */
export function nusselt_film_condensation_plate(
  rl: number,
  rv: number,
  ml: number,
  kl: number,
  cpl: number,
  hfg: number,
  st: number,
  g: number,
  length: number,
  delta_t: number,
): number {
  return call(
    () =>
      engine().f64.nusseltFilmCondensationPlate(rl, rv, ml, kl, cpl, hfg, st, g, length, delta_t)
        .value,
  );
}

/**
 * Condensate flow per metre of plate width.
 * @customfunction CONDENSATE_FLOW_PER_WIDTH
 * @param mean_coefficient Mean coefficient in W/(m2 K), finite and > 0.
 * @param delta_t Temperature difference in K, finite and > 0.
 * @param length Plate height in m, finite and > 0.
 * @param latent_heat Latent heat in J/kg, finite and > 0.
 * @returns Flow per width in kg/(m s).
 */
export function condensate_flow_per_width(
  mean_coefficient: number,
  delta_t: number,
  length: number,
  latent_heat: number,
): number {
  return call(
    () => engine().f64.condensateFlowPerWidth(mean_coefficient, delta_t, length, latent_heat).value,
  );
}

/**
 * Film Reynolds number of a condensate flow.
 * @customfunction FILM_REYNOLDS_NUMBER
 * @param flow Flow per width in kg/(m s), finite and > 0.
 * @param liquid_viscosity Liquid viscosity in Pa s, finite and > 0.
 * @returns Dimensionless film Reynolds number, 4 flow / viscosity.
 */
export function film_reynolds_number(flow: number, liquid_viscosity: number): number {
  return call(() => engine().f64.filmReynoldsNumber(flow, liquid_viscosity).value);
}

/**
 * Gravity along an inclined plate, g cos(angle).
 * @customfunction INCLINED_PLATE_GRAVITY
 * @param g Gravity in m/s2, finite and > 0.
 * @param angle Angle from the vertical in rad, finite, from 0 up to but not including pi/2.
 * @returns Effective gravity in m/s2.
 */
export function inclined_plate_gravity(g: number, angle: number): number {
  return call(() => engine().f64.inclinedPlateGravity(g, angle).value);
}
