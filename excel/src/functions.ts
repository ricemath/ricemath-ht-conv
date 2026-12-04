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
