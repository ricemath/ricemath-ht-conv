import { measuredRow } from "./engine.ts";

/** Effective conductivity ratio between concentric cylinders. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction CONCENTRIC_CYLINDERS_CONDUCTIVITY_RATIO_U
 * @param ra Dimensionless gap Rayleigh number, finite and >= 0; effective Ra_c: 1e2 to 1e7.
 * @param pr Dimensionless Prandtl number, finite and > 0.
 * @param diameter_ratio Dimensionless outer/inner diameter ratio, finite and > 1.
 * @param ra_std_dev Standard deviation of ra, in the unit of ra; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @param diameter_ratio_std_dev Standard deviation of diameter_ratio, in the unit of diameter_ratio; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function concentric_cylinders_conductivity_ratio_u(
  ra: number,
  pr: number,
  diameter_ratio: number,
  ra_std_dev: number,
  pr_std_dev: number,
  diameter_ratio_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "concentricCylindersConductivityRatio",
    [ra, pr, diameter_ratio],
    [ra_std_dev, pr_std_dev, diameter_ratio_std_dev],
    -1,
  );
}

/** Effective conductivity ratio between concentric spheres. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction CONCENTRIC_SPHERES_CONDUCTIVITY_RATIO_U
 * @param ra Dimensionless gap Rayleigh number, finite and >= 0; effective Ra_s: 1e2 to 1e4.
 * @param pr Dimensionless Prandtl number, finite and > 0.
 * @param diameter_ratio Dimensionless outer/inner diameter ratio, finite and > 1.
 * @param ra_std_dev Standard deviation of ra, in the unit of ra; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @param diameter_ratio_std_dev Standard deviation of diameter_ratio, in the unit of diameter_ratio; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function concentric_spheres_conductivity_ratio_u(
  ra: number,
  pr: number,
  diameter_ratio: number,
  ra_std_dev: number,
  pr_std_dev: number,
  diameter_ratio_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "concentricSpheresConductivityRatio",
    [ra, pr, diameter_ratio],
    [ra_std_dev, pr_std_dev, diameter_ratio_std_dev],
    -1,
  );
}

/** Mean Churchill-Bernstein Nusselt number for cylinder cross flow. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT_U
 * @param re Dimensionless Reynolds number on the diameter, finite and > 0; re*pr >= 0.2.
 * @param pr Dimensionless Prandtl number, finite and > 0; re*pr >= 0.2.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function churchill_bernstein_cylinder_nusselt_u(
  re: number,
  pr: number,
  re_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow("churchillBernsteinCylinderNusselt", [re, pr], [re_std_dev, pr_std_dev], -1);
}

/** Mean Zukauskas Nusselt number for cylinder cross flow with wall correction. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction ZUKAUSKAS_CYLINDER_NUSSELT_U
 * @param re Dimensionless Reynolds number on the diameter, finite and > 0; range 1 to 1e6.
 * @param pr Dimensionless Prandtl number, finite and > 0; range 0.7 to 500.
 * @param pr_wall Dimensionless Prandtl number at the wall temperature, finite and > 0.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @param pr_wall_std_dev Standard deviation of pr_wall, in the unit of pr_wall; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function zukauskas_cylinder_nusselt_u(
  re: number,
  pr: number,
  pr_wall: number,
  re_std_dev: number,
  pr_std_dev: number,
  pr_wall_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "zukauskasCylinderNusselt",
    [re, pr, pr_wall],
    [re_std_dev, pr_std_dev, pr_wall_std_dev],
    -1,
  );
}

/** Whitaker mean sphere Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction WHITAKER_SPHERE_NUSSELT_U
 * @param re Dimensionless diameter Reynolds number; finite > 0; 3.5 to 7.6e4.
 * @param pr Dimensionless Prandtl number; finite > 0; 0.71 to 380.
 * @param viscosity_ratio Dimensionless free-stream/wall viscosity ratio; finite > 0; 1 to 3.2.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @param viscosity_ratio_std_dev Standard deviation of viscosity_ratio, in the unit of viscosity_ratio; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function whitaker_sphere_nusselt_u(
  re: number,
  pr: number,
  viscosity_ratio: number,
  re_std_dev: number,
  pr_std_dev: number,
  viscosity_ratio_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "whitakerSphereNusselt",
    [re, pr, viscosity_ratio],
    [re_std_dev, pr_std_dev, viscosity_ratio_std_dev],
    -1,
  );
}

/** Fand mean cylinder Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction FAND_CYLINDER_NUSSELT_U
 * @param re Dimensionless diameter Reynolds number; finite > 0; 0.1 to 1e5.
 * @param pr Dimensionless Prandtl number; finite > 0.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function fand_cylinder_nusselt_u(
  re: number,
  pr: number,
  re_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow("fandCylinderNusselt", [re, pr], [re_std_dev, pr_std_dev], -1);
}

/** Perkins-Leppert mean cylinder Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction PERKINS_LEPPERT_CYLINDER_NUSSELT_U
 * @param re Dimensionless diameter Reynolds number; finite > 0; 2e3 to 1.2e5.
 * @param pr Dimensionless Prandtl number; finite > 0; 1 to 7.
 * @param viscosity_ratio Dimensionless free-stream/wall viscosity ratio; finite > 0.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @param viscosity_ratio_std_dev Standard deviation of viscosity_ratio, in the unit of viscosity_ratio; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function perkins_leppert_cylinder_nusselt_u(
  re: number,
  pr: number,
  viscosity_ratio: number,
  re_std_dev: number,
  pr_std_dev: number,
  viscosity_ratio_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "perkinsLeppertCylinderNusselt",
    [re, pr, viscosity_ratio],
    [re_std_dev, pr_std_dev, viscosity_ratio_std_dev],
    -1,
  );
}

/** Sanitjai-Goldstein mean cylinder Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction SANITJAI_GOLDSTEIN_CYLINDER_NUSSELT_U
 * @param re Dimensionless diameter Reynolds number; finite > 0; 2e3 to 9e4.
 * @param pr Dimensionless Prandtl number; finite > 0; 0.7 to 176.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function sanitjai_goldstein_cylinder_nusselt_u(
  re: number,
  pr: number,
  re_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow("sanitjaiGoldsteinCylinderNusselt", [re, pr], [re_std_dev, pr_std_dev], -1);
}

/** Hollands horizontal enclosure Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction HOLLANDS_HORIZONTAL_ENCLOSURE_NUSSELT_U
 * @param ra Dimensionless gap Rayleigh number; finite >= 0; <= 1e5.
 * @param ra_std_dev Standard deviation of ra, in the unit of ra; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function hollands_horizontal_enclosure_nusselt_u(
  ra: number,
  ra_std_dev: number,
): (number | string)[][] {
  return measuredRow("hollandsHorizontalEnclosureNusselt", [ra], [ra_std_dev], -1);
}

/** Globe-Dropkin horizontal enclosure Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction GLOBE_DROPKIN_HORIZONTAL_ENCLOSURE_NUSSELT_U
 * @param ra Dimensionless gap Rayleigh number; finite >= 0; 3e5 to 7e9.
 * @param pr Dimensionless Prandtl number; finite > 0.
 * @param ra_std_dev Standard deviation of ra, in the unit of ra; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function globe_dropkin_horizontal_enclosure_nusselt_u(
  ra: number,
  pr: number,
  ra_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "globeDropkinHorizontalEnclosureNusselt",
    [ra, pr],
    [ra_std_dev, pr_std_dev],
    -1,
  );
}

/** Catton vertical enclosure Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction CATTON_VERTICAL_ENCLOSURE_NUSSELT_U
 * @param ra Dimensionless gap Rayleigh number; finite >= 0; <= 1e10; g = pr*ra/(0.2+pr) >= 1e3.
 * @param pr Dimensionless Prandtl number; finite > 0; 1e-3 to 1e5.
 * @param h_over_l Dimensionless height/gap ratio; finite > 0; 1 to 10.
 * @param ra_std_dev Standard deviation of ra, in the unit of ra; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @param h_over_l_std_dev Standard deviation of h_over_l, in the unit of h_over_l; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function catton_vertical_enclosure_nusselt_u(
  ra: number,
  pr: number,
  h_over_l: number,
  ra_std_dev: number,
  pr_std_dev: number,
  h_over_l_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "cattonVerticalEnclosureNusselt",
    [ra, pr, h_over_l],
    [ra_std_dev, pr_std_dev, h_over_l_std_dev],
    -1,
  );
}

/** MacGregor-Emery vertical enclosure Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction MACGREGOR_EMERY_VERTICAL_ENCLOSURE_NUSSELT_U
 * @param ra Dimensionless gap Rayleigh number; finite >= 0; 1e4 to 1e7.
 * @param pr Dimensionless Prandtl number; finite > 0; 1 to 2e4.
 * @param h_over_l Dimensionless height/gap ratio; finite > 0; 10 to 40.
 * @param ra_std_dev Standard deviation of ra, in the unit of ra; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @param h_over_l_std_dev Standard deviation of h_over_l, in the unit of h_over_l; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function macgregor_emery_vertical_enclosure_nusselt_u(
  ra: number,
  pr: number,
  h_over_l: number,
  ra_std_dev: number,
  pr_std_dev: number,
  h_over_l_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "macgregorEmeryVerticalEnclosureNusselt",
    [ra, pr, h_over_l],
    [ra_std_dev, pr_std_dev, h_over_l_std_dev],
    -1,
  );
}

/** Laminar local isothermal plate Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction FLAT_PLATE_LAMINAR_LOCAL_NUSSELT_U
 * @param re Dimensionless Reynolds number on distance from leading edge; finite > 0; <= 5e5.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function flat_plate_laminar_local_nusselt_u(
  re: number,
  pr: number,
  re_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow("flatPlateLaminarLocalNusselt", [re, pr], [re_std_dev, pr_std_dev], -1);
}

/** Laminar mean isothermal plate Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction FLAT_PLATE_LAMINAR_AVERAGE_NUSSELT_U
 * @param re Dimensionless Reynolds number on plate length; finite > 0; <= 5e5.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function flat_plate_laminar_average_nusselt_u(
  re: number,
  pr: number,
  re_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow("flatPlateLaminarAverageNusselt", [re, pr], [re_std_dev, pr_std_dev], -1);
}

/** Turbulent local isothermal plate Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction FLAT_PLATE_TURBULENT_LOCAL_NUSSELT_U
 * @param re Dimensionless Reynolds number on distance from leading edge; finite > 0; 5e5 to 1e8.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function flat_plate_turbulent_local_nusselt_u(
  re: number,
  pr: number,
  re_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow("flatPlateTurbulentLocalNusselt", [re, pr], [re_std_dev, pr_std_dev], -1);
}

/** Mixed mean isothermal plate Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction FLAT_PLATE_MIXED_AVERAGE_NUSSELT_U
 * @param re Dimensionless Reynolds number on plate length; finite > 0; re_c to 1e8.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60.
 * @param re_c Dimensionless transition Reynolds number; finite > 0; 1e5 to 3e6.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @param re_c_std_dev Standard deviation of re_c, in the unit of re_c; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function flat_plate_mixed_average_nusselt_u(
  re: number,
  pr: number,
  re_c: number,
  re_std_dev: number,
  pr_std_dev: number,
  re_c_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "flatPlateMixedAverageNusselt",
    [re, pr, re_c],
    [re_std_dev, pr_std_dev, re_c_std_dev],
    -1,
  );
}

/** Churchill-Ozoe local isothermal plate Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction CHURCHILL_OZOE_FLAT_PLATE_LOCAL_NUSSELT_U
 * @param re Dimensionless Reynolds number on distance from leading edge; finite > 0; <= 5e5; re*pr >= 100.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; re*pr >= 100.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function churchill_ozoe_flat_plate_local_nusselt_u(
  re: number,
  pr: number,
  re_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow("churchillOzoeFlatPlateLocalNusselt", [re, pr], [re_std_dev, pr_std_dev], -1);
}

/** Laminar local uniform heat flux plate Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction FLAT_PLATE_LAMINAR_HEAT_FLUX_LOCAL_NUSSELT_U
 * @param re Dimensionless Reynolds number on distance from leading edge; finite > 0; < 5e5.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; >= 0.6.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function flat_plate_laminar_heat_flux_local_nusselt_u(
  re: number,
  pr: number,
  re_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "flatPlateLaminarHeatFluxLocalNusselt",
    [re, pr],
    [re_std_dev, pr_std_dev],
    -1,
  );
}

/** Turbulent local uniform heat flux plate Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction FLAT_PLATE_TURBULENT_HEAT_FLUX_LOCAL_NUSSELT_U
 * @param re Dimensionless Reynolds number on distance from leading edge; finite > 0; 5e5 to 1e8.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; 0.6 to 60.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function flat_plate_turbulent_heat_flux_local_nusselt_u(
  re: number,
  pr: number,
  re_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "flatPlateTurbulentHeatFluxLocalNusselt",
    [re, pr],
    [re_std_dev, pr_std_dev],
    -1,
  );
}

/** Churchill-Ozoe local uniform heat flux plate Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction CHURCHILL_OZOE_HEAT_FLUX_LOCAL_NUSSELT_U
 * @param re Dimensionless Reynolds number on distance from leading edge; finite > 0; <= 5e5; re*pr >= 100.
 * @param pr Dimensionless film-temperature Prandtl number; finite > 0; re*pr >= 100.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function churchill_ozoe_heat_flux_local_nusselt_u(
  re: number,
  pr: number,
  re_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow("churchillOzoeHeatFluxLocalNusselt", [re, pr], [re_std_dev, pr_std_dev], -1);
}

/** Unheated start multiplier for a laminar plate. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction UNHEATED_START_LAMINAR_FACTOR_U
 * @param xi_over_x Dimensionless unheated length/distance from leading edge; finite >= 0 and < 1.
 * @param xi_over_x_std_dev Standard deviation of xi_over_x, in the unit of xi_over_x; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function unheated_start_laminar_factor_u(
  xi_over_x: number,
  xi_over_x_std_dev: number,
): (number | string)[][] {
  return measuredRow("unheatedStartLaminarFactor", [xi_over_x], [xi_over_x_std_dev], -1);
}

/** Unheated start multiplier for a turbulent plate. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction UNHEATED_START_TURBULENT_FACTOR_U
 * @param xi_over_x Dimensionless unheated length/distance from leading edge; finite >= 0 and < 1.
 * @param xi_over_x_std_dev Standard deviation of xi_over_x, in the unit of xi_over_x; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function unheated_start_turbulent_factor_u(
  xi_over_x: number,
  xi_over_x_std_dev: number,
): (number | string)[][] {
  return measuredRow("unheatedStartTurbulentFactor", [xi_over_x], [xi_over_x_std_dev], -1);
}

/** Mean horizontal plate Nusselt number with hot surface facing up. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction HORIZONTAL_PLATE_UPPER_HOT_NUSSELT_U
 * @param ra Dimensionless Rayleigh number on area/perimeter; finite >= 0; 1e4 to 1e11.
 * @param ra_std_dev Standard deviation of ra, in the unit of ra; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function horizontal_plate_upper_hot_nusselt_u(
  ra: number,
  ra_std_dev: number,
): (number | string)[][] {
  return measuredRow("horizontalPlateUpperHotNusselt", [ra], [ra_std_dev], -1);
}

/** Mean horizontal plate Nusselt number with hot surface facing down. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction HORIZONTAL_PLATE_LOWER_HOT_NUSSELT_U
 * @param ra Dimensionless Rayleigh number on area/perimeter; finite >= 0; 1e5 to 1e10.
 * @param ra_std_dev Standard deviation of ra, in the unit of ra; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function horizontal_plate_lower_hot_nusselt_u(
  ra: number,
  ra_std_dev: number,
): (number | string)[][] {
  return measuredRow("horizontalPlateLowerHotNusselt", [ra], [ra_std_dev], -1);
}

/** Sieder-Tate turbulent tube Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction SIEDER_TATE_TURBULENT_NUSSELT_U
 * @param re Dimensionless inner-diameter Reynolds number; finite > 0; >= 1e4.
 * @param pr Dimensionless bulk Prandtl number; finite > 0; 0.7 to 16700.
 * @param viscosity_ratio Dimensionless bulk/wall viscosity ratio; finite > 0.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @param viscosity_ratio_std_dev Standard deviation of viscosity_ratio, in the unit of viscosity_ratio; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function sieder_tate_turbulent_nusselt_u(
  re: number,
  pr: number,
  viscosity_ratio: number,
  re_std_dev: number,
  pr_std_dev: number,
  viscosity_ratio_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "siederTateTurbulentNusselt",
    [re, pr, viscosity_ratio],
    [re_std_dev, pr_std_dev, viscosity_ratio_std_dev],
    -1,
  );
}

/** Colburn turbulent tube Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction COLBURN_NUSSELT_U
 * @param re Dimensionless inner-diameter Reynolds number; finite > 0; >= 1e4.
 * @param pr Dimensionless bulk Prandtl number; finite > 0; 0.7 to 160.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function colburn_nusselt_u(
  re: number,
  pr: number,
  re_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow("colburnNusselt", [re, pr], [re_std_dev, pr_std_dev], -1);
}

/** Petukhov turbulent tube Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction PETUKHOV_NUSSELT_U
 * @param re Dimensionless inner-diameter Reynolds number; finite > 0; 1e4 to 5e6.
 * @param pr Dimensionless bulk Prandtl number; finite > 0; 0.5 to 2000.
 * @param fd Dimensionless Darcy friction factor; finite > 0.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @param fd_std_dev Standard deviation of fd, in the unit of fd; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function petukhov_nusselt_u(
  re: number,
  pr: number,
  fd: number,
  re_std_dev: number,
  pr_std_dev: number,
  fd_std_dev: number,
): (number | string)[][] {
  return measuredRow("petukhovNusselt", [re, pr, fd], [re_std_dev, pr_std_dev, fd_std_dev], -1);
}

/** Seban-Shimazaki liquid-metal tube Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction SEBAN_SHIMAZAKI_NUSSELT_U
 * @param pe Dimensionless bulk Peclet number; finite >= 0; 100 to 1e4.
 * @param pe_std_dev Standard deviation of pe, in the unit of pe; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function seban_shimazaki_nusselt_u(pe: number, pe_std_dev: number): (number | string)[][] {
  return measuredRow("sebanShimazakiNusselt", [pe], [pe_std_dev], -1);
}

/** Skupinski liquid-metal tube Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction SKUPINSKI_NUSSELT_U
 * @param pe Dimensionless bulk Peclet number; finite >= 0; 100 to 1e4.
 * @param pe_std_dev Standard deviation of pe, in the unit of pe; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function skupinski_nusselt_u(pe: number, pe_std_dev: number): (number | string)[][] {
  return measuredRow("skupinskiNusselt", [pe], [pe_std_dev], -1);
}

/** Lyon liquid-metal tube Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction LYON_NUSSELT_U
 * @param pe Dimensionless bulk Peclet number; finite >= 0; 100 to 1e4.
 * @param pe_std_dev Standard deviation of pe, in the unit of pe; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function lyon_nusselt_u(pe: number, pe_std_dev: number): (number | string)[][] {
  return measuredRow("lyonNusselt", [pe], [pe_std_dev], -1);
}

/** Hausen mean Nusselt number for laminar thermal entry flow. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction HAUSEN_NUSSELT_U
 * @param re Dimensionless diameter Reynolds number; finite > 0; <= 2300.
 * @param pr Dimensionless Prandtl number; finite > 0.
 * @param d_over_l Dimensionless inner diameter/length; finite >= 0.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @param d_over_l_std_dev Standard deviation of d_over_l, in the unit of d_over_l; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function hausen_nusselt_u(
  re: number,
  pr: number,
  d_over_l: number,
  re_std_dev: number,
  pr_std_dev: number,
  d_over_l_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "hausenNusselt",
    [re, pr, d_over_l],
    [re_std_dev, pr_std_dev, d_over_l_std_dev],
    -1,
  );
}

/** Sieder-Tate mean laminar tube Nusselt number with wall viscosity correction. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction SIEDER_TATE_LAMINAR_NUSSELT_U
 * @param re Dimensionless diameter Reynolds number; finite > 0; <= 2300.
 * @param pr Dimensionless Prandtl number; finite > 0; 0.48 to 16700.
 * @param d_over_l Dimensionless D/L; finite >= 0; cbrt(Gz)*viscosity_ratio^0.14 >= 2.
 * @param viscosity_ratio Dimensionless bulk/wall viscosity; finite > 0; 0.0044 to 9.75.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @param d_over_l_std_dev Standard deviation of d_over_l, in the unit of d_over_l; an empty cell counts as 0.
 * @param viscosity_ratio_std_dev Standard deviation of viscosity_ratio, in the unit of viscosity_ratio; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function sieder_tate_laminar_nusselt_u(
  re: number,
  pr: number,
  d_over_l: number,
  viscosity_ratio: number,
  re_std_dev: number,
  pr_std_dev: number,
  d_over_l_std_dev: number,
  viscosity_ratio_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "siederTateLaminarNusselt",
    [re, pr, d_over_l, viscosity_ratio],
    [re_std_dev, pr_std_dev, d_over_l_std_dev, viscosity_ratio_std_dev],
    -1,
  );
}

/** VDI mean laminar tube Nusselt number at constant wall temperature. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction VDI_LAMINAR_MEAN_NUSSELT_T_U
 * @param re Dimensionless diameter Reynolds number; finite > 0; <= 2300.
 * @param pr Dimensionless Prandtl number; finite > 0; 0.1 to 1000.
 * @param d_over_l Dimensionless inner diameter/length; finite >= 0.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @param d_over_l_std_dev Standard deviation of d_over_l, in the unit of d_over_l; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function vdi_laminar_mean_nusselt_t_u(
  re: number,
  pr: number,
  d_over_l: number,
  re_std_dev: number,
  pr_std_dev: number,
  d_over_l_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "vdiLaminarMeanNusseltT",
    [re, pr, d_over_l],
    [re_std_dev, pr_std_dev, d_over_l_std_dev],
    -1,
  );
}

/** Shah mean thermal entry Nusselt number at constant wall temperature. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction SHAH_ENTRY_MEAN_NUSSELT_T_U
 * @param re Dimensionless diameter Reynolds number; finite > 0; <= 2300.
 * @param pr Dimensionless Prandtl number; finite > 0.
 * @param d_over_l Dimensionless inner diameter/length; finite >= 0.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @param d_over_l_std_dev Standard deviation of d_over_l, in the unit of d_over_l; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function shah_entry_mean_nusselt_t_u(
  re: number,
  pr: number,
  d_over_l: number,
  re_std_dev: number,
  pr_std_dev: number,
  d_over_l_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "shahEntryMeanNusseltT",
    [re, pr, d_over_l],
    [re_std_dev, pr_std_dev, d_over_l_std_dev],
    -1,
  );
}

/** Shah-London rectangular Nusselt number at constant wall temperature. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction SHAH_LONDON_RECTANGULAR_NUSSELT_T_U
 * @param aspect Dimensionless short/long side ratio; finite 0 to 1.
 * @param aspect_std_dev Standard deviation of aspect, in the unit of aspect; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function shah_london_rectangular_nusselt_t_u(
  aspect: number,
  aspect_std_dev: number,
): (number | string)[][] {
  return measuredRow("shahLondonRectangularNusseltT", [aspect], [aspect_std_dev], -1);
}

/** Shah-London rectangular Nusselt number at constant axial heat flux. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction SHAH_LONDON_RECTANGULAR_NUSSELT_H1_U
 * @param aspect Dimensionless short/long side ratio; finite 0 to 1.
 * @param aspect_std_dev Standard deviation of aspect, in the unit of aspect; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function shah_london_rectangular_nusselt_h1_u(
  aspect: number,
  aspect_std_dev: number,
): (number | string)[][] {
  return measuredRow("shahLondonRectangularNusseltH1", [aspect], [aspect_std_dev], -1);
}

/** Rectangular hydraulic diameter. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction RECTANGULAR_HYDRAULIC_DIAMETER_U
 * @param width Length in the same unit as height; finite > 0.
 * @param height Length in the same unit as width; finite > 0.
 * @param width_std_dev Standard deviation of width, in the unit of width; an empty cell counts as 0.
 * @param height_std_dev Standard deviation of height, in the unit of height; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function rectangular_hydraulic_diameter_u(
  width: number,
  height: number,
  width_std_dev: number,
  height_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "rectangularHydraulicDiameter",
    [width, height],
    [width_std_dev, height_std_dev],
    -1,
  );
}

/** Dittus-Boelter mean turbulent tube Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction DITTUS_BOELTER_NUSSELT_U
 * @param re Dimensionless diameter Reynolds number; finite > 0; >= 1e4; L/D >= 10.
 * @param pr Dimensionless bulk Prandtl number; finite > 0; 0.6 to 160.
 * @param heat_flow Dimensionless enum: 0 TO_FLUID, 1 FROM_FLUID; whole and finite.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function dittus_boelter_nusselt_u(
  re: number,
  pr: number,
  heat_flow: number,
  re_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow("dittusBoelterNusselt", [re, pr, heat_flow], [re_std_dev, pr_std_dev], 2);
}

/** Gnielinski mean turbulent tube Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction GNIELINSKI_NUSSELT_U
 * @param re Dimensionless diameter Reynolds number; finite > 0; 3000 to 5e6.
 * @param pr Dimensionless Prandtl number; finite > 0; 0.5 to 2000.
 * @param fd Dimensionless Darcy friction factor; finite > 0.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @param fd_std_dev Standard deviation of fd, in the unit of fd; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function gnielinski_nusselt_u(
  re: number,
  pr: number,
  fd: number,
  re_std_dev: number,
  pr_std_dev: number,
  fd_std_dev: number,
): (number | string)[][] {
  return measuredRow("gnielinskiNusselt", [re, pr, fd], [re_std_dev, pr_std_dev, fd_std_dev], -1);
}

/** Petukhov friction factor. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction PETUKHOV_FRICTION_FACTOR_U
 * @param re Dimensionless diameter Reynolds number; finite > 0; 3000 to 5e6.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function petukhov_friction_factor_u(re: number, re_std_dev: number): (number | string)[][] {
  return measuredRow("petukhovFrictionFactor", [re], [re_std_dev], -1);
}

/** Haaland friction factor. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction HAALAND_FRICTION_FACTOR_U
 * @param re Dimensionless Reynolds number; finite > 0; 4000 to 1e8.
 * @param rel_roughness Dimensionless roughness/diameter; finite >= 0; 0 to 0.05.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param rel_roughness_std_dev Standard deviation of rel_roughness, in the unit of rel_roughness; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function haaland_friction_factor_u(
  re: number,
  rel_roughness: number,
  re_std_dev: number,
  rel_roughness_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "haalandFrictionFactor",
    [re, rel_roughness],
    [re_std_dev, rel_roughness_std_dev],
    -1,
  );
}

/** Swamee-Jain Darcy friction factor for a rough circular tube. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction SWAMEE_JAIN_FRICTION_FACTOR_U
 * @param re Dimensionless Reynolds number; finite > 0; 5000 to 1e8.
 * @param rel_roughness Dimensionless roughness/diameter; finite >= 0; 1e-6 to 0.05.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param rel_roughness_std_dev Standard deviation of rel_roughness, in the unit of rel_roughness; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function swamee_jain_friction_factor_u(
  re: number,
  rel_roughness: number,
  re_std_dev: number,
  rel_roughness_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "swameeJainFrictionFactor",
    [re, rel_roughness],
    [re_std_dev, rel_roughness_std_dev],
    -1,
  );
}

/** Colebrook friction factor. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction COLEBROOK_FRICTION_FACTOR_U
 * @param re Dimensionless Reynolds number; finite > 0; 4000 to 1e8.
 * @param rel_roughness Dimensionless roughness/diameter; finite >= 0; 0 to 0.05.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param rel_roughness_std_dev Standard deviation of rel_roughness, in the unit of rel_roughness; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function colebrook_friction_factor_u(
  re: number,
  rel_roughness: number,
  re_std_dev: number,
  rel_roughness_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "colebrookFrictionFactor",
    [re, rel_roughness],
    [re_std_dev, rel_roughness_std_dev],
    -1,
  );
}

/** Churchill-Chu mean vertical plate Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction CHURCHILL_CHU_VERTICAL_PLATE_NUSSELT_U
 * @param ra Dimensionless Rayleigh number; finite >= 0; <= 1e12.
 * @param pr Dimensionless film Prandtl number; finite > 0.
 * @param ra_std_dev Standard deviation of ra, in the unit of ra; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function churchill_chu_vertical_plate_nusselt_u(
  ra: number,
  pr: number,
  ra_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow("churchillChuVerticalPlateNusselt", [ra, pr], [ra_std_dev, pr_std_dev], -1);
}

/** Churchill-Chu mean laminar vertical plate Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction CHURCHILL_CHU_VERTICAL_PLATE_LAMINAR_NUSSELT_U
 * @param ra Dimensionless Rayleigh number; finite >= 0; <= 1e9.
 * @param pr Dimensionless film Prandtl number; finite > 0.
 * @param ra_std_dev Standard deviation of ra, in the unit of ra; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function churchill_chu_vertical_plate_laminar_nusselt_u(
  ra: number,
  pr: number,
  ra_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "churchillChuVerticalPlateLaminarNusselt",
    [ra, pr],
    [ra_std_dev, pr_std_dev],
    -1,
  );
}

/** Churchill-Chu mean horizontal cylinder Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction CHURCHILL_CHU_HORIZONTAL_CYLINDER_NUSSELT_U
 * @param ra Dimensionless Rayleigh number; finite >= 0; <= 1e12.
 * @param pr Dimensionless film Prandtl number; finite > 0.
 * @param ra_std_dev Standard deviation of ra, in the unit of ra; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function churchill_chu_horizontal_cylinder_nusselt_u(
  ra: number,
  pr: number,
  ra_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "churchillChuHorizontalCylinderNusselt",
    [ra, pr],
    [ra_std_dev, pr_std_dev],
    -1,
  );
}

/** Churchill mean sphere Nusselt number for natural convection. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction CHURCHILL_SPHERE_NATURAL_NUSSELT_U
 * @param ra Dimensionless Rayleigh number; finite >= 0; <= 1e11.
 * @param pr Dimensionless film Prandtl number; finite > 0. Range >= 0.7.
 * @param ra_std_dev Standard deviation of ra, in the unit of ra; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function churchill_sphere_natural_nusselt_u(
  ra: number,
  pr: number,
  ra_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow("churchillSphereNaturalNusselt", [ra, pr], [ra_std_dev, pr_std_dev], -1);
}

/** Mixed convection Nusselt number for assisting or opposing buoyancy. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction MIXED_CONVECTION_NUSSELT_U
 * @param nu_forced Dimensionless forced Nusselt number; finite >= 0.
 * @param nu_natural Dimensionless natural Nusselt number; finite >= 0; same length scale.
 * @param exponent Dimensionless mixing exponent; finite > 0; 3 to 4.
 * @param assisting Dimensionless flag: 0 opposing, 1 assisting; whole and finite.
 * @param nu_forced_std_dev Standard deviation of nu_forced, in the unit of nu_forced; an empty cell counts as 0.
 * @param nu_natural_std_dev Standard deviation of nu_natural, in the unit of nu_natural; an empty cell counts as 0.
 * @param exponent_std_dev Standard deviation of exponent, in the unit of exponent; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function mixed_convection_nusselt_u(
  nu_forced: number,
  nu_natural: number,
  exponent: number,
  assisting: number,
  nu_forced_std_dev: number,
  nu_natural_std_dev: number,
  exponent_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "mixedConvectionNusselt",
    [nu_forced, nu_natural, exponent, assisting],
    [nu_forced_std_dev, nu_natural_std_dev, exponent_std_dev],
    3,
  );
}

/** Richardson number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction RICHARDSON_NUMBER_U
 * @param gr Dimensionless Grashof number; finite >= 0; Ri = Gr/Re^2: 0.1 to 10.
 * @param re Dimensionless Reynolds number; finite > 0; same length scale as Gr.
 * @param gr_std_dev Standard deviation of gr, in the unit of gr; an empty cell counts as 0.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function richardson_number_u(
  gr: number,
  re: number,
  gr_std_dev: number,
  re_std_dev: number,
): (number | string)[][] {
  return measuredRow("richardsonNumber", [gr, re], [gr_std_dev, re_std_dev], -1);
}

/** Popiel-Churchill mean isothermal vertical cylinder Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction POPIEL_CHURCHILL_VERTICAL_CYLINDER_NUSSELT_U
 * @param ra Dimensionless height Rayleigh number; finite > 0; <= 1e12.
 * @param pr Dimensionless film Prandtl number; finite > 0; 0.01 to 100.
 * @param l_over_d Dimensionless height/diameter ratio; finite > 0.
 * @param ra_std_dev Standard deviation of ra, in the unit of ra; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @param l_over_d_std_dev Standard deviation of l_over_d, in the unit of l_over_d; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function popiel_churchill_vertical_cylinder_nusselt_u(
  ra: number,
  pr: number,
  l_over_d: number,
  ra_std_dev: number,
  pr_std_dev: number,
  l_over_d_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "popielChurchillVerticalCylinderNusselt",
    [ra, pr, l_over_d],
    [ra_std_dev, pr_std_dev, l_over_d_std_dev],
    -1,
  );
}

/** Kuehn-Goldstein mean isothermal horizontal cylinder Nusselt number. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction KUEHN_GOLDSTEIN_HORIZONTAL_CYLINDER_NUSSELT_U
 * @param ra Dimensionless diameter Rayleigh number; finite > 0.
 * @param pr Dimensionless film Prandtl number; finite > 0.
 * @param ra_std_dev Standard deviation of ra, in the unit of ra; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function kuehn_goldstein_horizontal_cylinder_nusselt_u(
  ra: number,
  pr: number,
  ra_std_dev: number,
  pr_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "kuehnGoldsteinHorizontalCylinderNusselt",
    [ra, pr],
    [ra_std_dev, pr_std_dev],
    -1,
  );
}

/** Zukauskas mean tube bank Nusselt number for at least 20 rows. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction ZUKAUSKAS_TUBE_BANK_NUSSELT_U
 * @param layout Dimensionless enum: 0 ALIGNED, 1 STAGGERED; whole and finite.
 * @param re Dimensionless diameter Reynolds number at maximum velocity; finite > 0; 10 to 2e6.
 * @param pr Dimensionless bulk Prandtl number; finite > 0; 0.7 to 500.
 * @param pr_wall Dimensionless wall Prandtl number; finite > 0.
 * @param st_over_sl Dimensionless transverse/longitudinal pitch; finite > 0; aligned >= 0.7.
 * @param re_std_dev Standard deviation of re, in the unit of re; an empty cell counts as 0.
 * @param pr_std_dev Standard deviation of pr, in the unit of pr; an empty cell counts as 0.
 * @param pr_wall_std_dev Standard deviation of pr_wall, in the unit of pr_wall; an empty cell counts as 0.
 * @param st_over_sl_std_dev Standard deviation of st_over_sl, in the unit of st_over_sl; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function zukauskas_tube_bank_nusselt_u(
  layout: number,
  re: number,
  pr: number,
  pr_wall: number,
  st_over_sl: number,
  re_std_dev: number,
  pr_std_dev: number,
  pr_wall_std_dev: number,
  st_over_sl_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "zukauskasTubeBankNusselt",
    [layout, re, pr, pr_wall, st_over_sl],
    [re_std_dev, pr_std_dev, pr_wall_std_dev, st_over_sl_std_dev],
    0,
  );
}

/** Tube bank max velocity ratio. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction TUBE_BANK_MAX_VELOCITY_RATIO_U
 * @param layout Dimensionless enum: 0 ALIGNED, 1 STAGGERED; whole and finite.
 * @param st_over_d Dimensionless transverse pitch/diameter; finite > 1.
 * @param longitudinal_pitch Dimensionless longitudinal pitch/diameter; finite > 0; staggered diagonal/D > 1.
 * @param st_over_d_std_dev Standard deviation of st_over_d, in the unit of st_over_d; an empty cell counts as 0.
 * @param longitudinal_pitch_std_dev Standard deviation of longitudinal_pitch, in the unit of longitudinal_pitch; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function tube_bank_max_velocity_ratio_u(
  layout: number,
  st_over_d: number,
  longitudinal_pitch: number,
  st_over_d_std_dev: number,
  longitudinal_pitch_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "tubeBankMaxVelocityRatio",
    [layout, st_over_d, longitudinal_pitch],
    [st_over_d_std_dev, longitudinal_pitch_std_dev],
    0,
  );
}

/** straight fin efficiency adiabatic tip. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction STRAIGHT_FIN_EFFICIENCY_ADIABATIC_TIP_U
 * @param ml Dimensionless m*L, finite and nonnegative; zero gives efficiency 1.
 * @param ml_std_dev Standard deviation of ml, in the unit of ml; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function straight_fin_efficiency_adiabatic_tip_u(
  ml: number,
  ml_std_dev: number,
): (number | string)[][] {
  return measuredRow("straightFinEfficiencyAdiabaticTip", [ml], [ml_std_dev], -1);
}

/** straight fin efficiency convective tip. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction STRAIGHT_FIN_EFFICIENCY_CONVECTIVE_TIP_U
 * @param ml Dimensionless m*L, finite and nonnegative; zero gives efficiency 1.
 * @param tip_parameter Dimensionless h_tip/(m*k), finite and nonnegative.
 * @param ml_std_dev Standard deviation of ml, in the unit of ml; an empty cell counts as 0.
 * @param tip_parameter_std_dev Standard deviation of tip_parameter, in the unit of tip_parameter; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function straight_fin_efficiency_convective_tip_u(
  ml: number,
  tip_parameter: number,
  ml_std_dev: number,
  tip_parameter_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "straightFinEfficiencyConvectiveTip",
    [ml, tip_parameter],
    [ml_std_dev, tip_parameter_std_dev],
    -1,
  );
}

/** pin fin efficiency adiabatic tip. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction PIN_FIN_EFFICIENCY_ADIABATIC_TIP_U
 * @param ml Dimensionless m*L, finite and nonnegative; zero gives efficiency 1.
 * @param ml_std_dev Standard deviation of ml, in the unit of ml; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function pin_fin_efficiency_adiabatic_tip_u(
  ml: number,
  ml_std_dev: number,
): (number | string)[][] {
  return measuredRow("pinFinEfficiencyAdiabaticTip", [ml], [ml_std_dev], -1);
}

/** pin fin efficiency convective tip. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction PIN_FIN_EFFICIENCY_CONVECTIVE_TIP_U
 * @param ml Dimensionless m*L, finite and nonnegative; zero gives efficiency 1.
 * @param tip_parameter Dimensionless h_tip/(m*k), finite and nonnegative.
 * @param ml_std_dev Standard deviation of ml, in the unit of ml; an empty cell counts as 0.
 * @param tip_parameter_std_dev Standard deviation of tip_parameter, in the unit of tip_parameter; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function pin_fin_efficiency_convective_tip_u(
  ml: number,
  tip_parameter: number,
  ml_std_dev: number,
  tip_parameter_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "pinFinEfficiencyConvectiveTip",
    [ml, tip_parameter],
    [ml_std_dev, tip_parameter_std_dev],
    -1,
  );
}

/** corrected fin length. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction CORRECTED_FIN_LENGTH_U
 * @param length Fin length in a common length unit, finite and nonnegative.
 * @param area_over_perimeter Tip area divided by perimeter, in the common length unit; finite and nonnegative.
 * @param length_std_dev Standard deviation of length, in the unit of length; an empty cell counts as 0.
 * @param area_over_perimeter_std_dev Standard deviation of area_over_perimeter, in the unit of area_over_perimeter; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function corrected_fin_length_u(
  length: number,
  area_over_perimeter: number,
  length_std_dev: number,
  area_over_perimeter_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "correctedFinLength",
    [length, area_over_perimeter],
    [length_std_dev, area_over_perimeter_std_dev],
    -1,
  );
}

/** overall surface efficiency. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction OVERALL_SURFACE_EFFICIENCY_U
 * @param fin_efficiency Dimensionless fin efficiency, finite and between zero and one.
 * @param fin_area Total fin area in a common area unit, finite and between zero and total_area.
 * @param total_area Total exposed area in the same area unit, finite and greater than zero.
 * @param fin_efficiency_std_dev Standard deviation of fin_efficiency, in the unit of fin_efficiency; an empty cell counts as 0.
 * @param fin_area_std_dev Standard deviation of fin_area, in the unit of fin_area; an empty cell counts as 0.
 * @param total_area_std_dev Standard deviation of total_area, in the unit of total_area; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function overall_surface_efficiency_u(
  fin_efficiency: number,
  fin_area: number,
  total_area: number,
  fin_efficiency_std_dev: number,
  fin_area_std_dev: number,
  total_area_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "overallSurfaceEfficiency",
    [fin_efficiency, fin_area, total_area],
    [fin_efficiency_std_dev, fin_area_std_dev, total_area_std_dev],
    -1,
  );
}

/** annular fin efficiency adiabatic tip. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction ANNULAR_FIN_EFFICIENCY_ADIABATIC_TIP_U
 * @param inner_mr Dimensionless m*r_inner, finite and greater than zero.
 * @param outer_mr Dimensionless m*r_outer, finite and at least inner_mr.
 * @param inner_mr_std_dev Standard deviation of inner_mr, in the unit of inner_mr; an empty cell counts as 0.
 * @param outer_mr_std_dev Standard deviation of outer_mr, in the unit of outer_mr; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function annular_fin_efficiency_adiabatic_tip_u(
  inner_mr: number,
  outer_mr: number,
  inner_mr_std_dev: number,
  outer_mr_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "annularFinEfficiencyAdiabaticTip",
    [inner_mr, outer_mr],
    [inner_mr_std_dev, outer_mr_std_dev],
    -1,
  );
}

/** annular fin efficiency convective tip. The inputs are measured: the result is a row of value, std_dev and note.
 * @customfunction ANNULAR_FIN_EFFICIENCY_CONVECTIVE_TIP_U
 * @param inner_mr Dimensionless m*r_inner, finite and greater than zero.
 * @param outer_mr Dimensionless m*r_outer, finite and at least inner_mr.
 * @param tip_parameter Dimensionless h_tip/(m*k), finite and nonnegative.
 * @param inner_mr_std_dev Standard deviation of inner_mr, in the unit of inner_mr; an empty cell counts as 0.
 * @param outer_mr_std_dev Standard deviation of outer_mr, in the unit of outer_mr; an empty cell counts as 0.
 * @param tip_parameter_std_dev Standard deviation of tip_parameter, in the unit of tip_parameter; an empty cell counts as 0.
 * @returns One row: value, std_dev, and a note that is empty or has the near_limit warning. */
export function annular_fin_efficiency_convective_tip_u(
  inner_mr: number,
  outer_mr: number,
  tip_parameter: number,
  inner_mr_std_dev: number,
  outer_mr_std_dev: number,
  tip_parameter_std_dev: number,
): (number | string)[][] {
  return measuredRow(
    "annularFinEfficiencyConvectiveTip",
    [inner_mr, outer_mr, tip_parameter],
    [inner_mr_std_dev, outer_mr_std_dev, tip_parameter_std_dev],
    -1,
  );
}
