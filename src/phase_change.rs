//! Nucleate boiling, the critical heat flux and laminar film condensation.
//!
//! Units are SI. `rl` and `rv` are the densities of liquid and vapour `[kg/m³]`, `ml` the liquid
//! dynamic viscosity `[Pa s]`, `kl` the liquid conductivity `[W/(m K)]`, `cpl` the liquid heat
//! capacity `[J/(kg K)]`, `hfg` the latent heat `[J/kg]`, `st` the surface tension `[N/m]`, `g`
//! gravity `[m/s²]` and `dT = |Tw - Tsat|` `[K]`. They are the fields of [`Saturation`].
//!
//! Sources (equations as given in the task text; no source code of another library was read):
//! the article "Nucleate boiling" of Wikipedia (not read, as recorded in the spec); the
//! theory of the critical heat flux of a large flat plate with the constant pi/24; the Nusselt
//! film theory, which is derived here.
//!
//! Rohsenow: `q = ml hfg sqrt(g (rl - rv)/st) (cpl dT/(Csf hfg Prl^n))^3`, `Prl = cpl ml/kl`.
//! The caller gives `Csf` and `n` from a suitable surface-fluid source. The error of this
//! correlation can be 100 percent in `q`, as recorded in the spec.
//!
//! Zuber: `q = C hfg sqrt(rv) (st g (rl - rv))^(1/4)`, with `C = pi/24 = 0.1309` for a large flat
//! plate; the caller may give another constant.
//!
//! Nusselt film: the weight of the film balances the shear, so the condensate flow per metre of
//! width is `G = g rl (rl - rv) d^3/(3 ml)`, and the heat balance `dG/dx = kl dT/(hfg d)` gives
//! `d^4 = 4 ml kl dT x/(g rl (rl - rv) hfg)`. Local `h = kl/d`; the mean over height `L` is
//! `(4/3) h(L) = 0.9428 (g rl (rl - rv) hfg kl^3/(ml L dT))^(1/4)`. The flow per metre of width
//! is `h_mean dT L/hfg` and the film Reynolds number is `4 flow/ml`; above 30 waves begin and the
//! result carries the range flag `film_reynolds_number`. An inclined plate uses `g cos(angle)`,
//! see [`inclined_plate_gravity`].
//!
//! Left out: the latent heat with subcooling `hfg (1 + 0.68 cpl dT/hfg)`. The factor 0.68 is the
//! result of a second-order film analysis that was not read and not derived in this work, so it
//! is not written from memory.

use crate::error::check_input;
use crate::estimate::Range;
use crate::{Error, Estimate, Float};

/// Properties of a saturated liquid and its vapour, in SI units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Saturation<T> {
    /// Liquid density `rl` `[kg/m³]`.
    pub liquid_density: T,
    /// Vapour density `rv` `[kg/m³]`; it must be below the liquid density.
    pub vapour_density: T,
    /// Liquid dynamic viscosity `ml` `[Pa s]`.
    pub liquid_viscosity: T,
    /// Liquid conductivity `kl` `[W/(m K)]`.
    pub liquid_conductivity: T,
    /// Liquid heat capacity `cpl` `[J/(kg K)]`.
    pub liquid_heat_capacity: T,
    /// Latent heat of evaporation `hfg` `[J/kg]`.
    pub latent_heat: T,
    /// Surface tension `st` `[N/m]`.
    pub surface_tension: T,
}

/// The film Reynolds number above which waves begin.
const WAVE_REYNOLDS: f64 = 30.0;

/// Checks the densities and returns `rl - rv`.
fn density_difference<T: Float>(f: &Saturation<T>) -> Result<T, Error> {
    check_input("liquid_density", f.liquid_density, false)?;
    check_input("vapour_density", f.vapour_density, false)?;
    if f.liquid_density <= f.vapour_density {
        return Err(Error::InvalidInput {
            name: "liquid_density",
            reason: "must be greater than the vapour density",
        });
    }
    Ok(f.liquid_density - f.vapour_density)
}

/// `ml hfg sqrt(g (rl - rv)/st)`, the factor of the Rohsenow equation, with its checks.
fn rohsenow_factor<T: Float>(f: &Saturation<T>, g: T, csf: T, n: T) -> Result<(T, T), Error> {
    let drho = density_difference(f)?;
    check_input("liquid_viscosity", f.liquid_viscosity, false)?;
    check_input("liquid_conductivity", f.liquid_conductivity, false)?;
    check_input("liquid_heat_capacity", f.liquid_heat_capacity, false)?;
    check_input("latent_heat", f.latent_heat, false)?;
    check_input("surface_tension", f.surface_tension, false)?;
    check_input("g", g, false)?;
    check_input("csf", csf, false)?;
    check_input("n", n, false)?;
    let factor = f.liquid_viscosity * f.latent_heat * (g * drho / f.surface_tension).sqrt();
    let prl = f.liquid_heat_capacity * f.liquid_viscosity / f.liquid_conductivity;
    let scale = f.liquid_heat_capacity / (csf * f.latent_heat * prl.powf(n));
    Ok((factor, scale))
}

/// Nucleate boiling heat flux from the Rohsenow correlation.
///
/// # Usage
///
/// Supply the [`Saturation`] properties, gravity `g` `[m/s²]`, the surface-fluid constant `csf`
/// (dimensionless, for water on copper 0.013), the exponent `n` (1.0 for water, 1.7 for other
/// fluids as a rule) and the excess temperature `delta_t = |Tw - Tsat|` `[K]`, greater than 0.
/// Result: heat flux `[W/m²]`. The error of the correlation can be 100 percent in `q`.
/// Common mistake: a `csf` for another surface.
/// Precision: coefficient expressions are formed in `f64` and converted to the caller type `T`
/// before formula arithmetic. Powers and other formula operations run in `T`; an `f32` call
/// is evaluated in `f32` and is not the rounded `f64` result.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-positive or non-finite argument, in the order of the
/// arguments, and for `liquid_density <= vapour_density`; [`Error::NoValue`] for an
/// unrepresentable result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::phase_change::{Saturation, rohsenow_heat_flux};
/// let water = Saturation {
///     liquid_density: 958.0_f64, vapour_density: 0.6, liquid_viscosity: 2.8e-4,
///     liquid_conductivity: 0.68, liquid_heat_capacity: 4216.0, latent_heat: 2.257e6,
///     surface_tension: 0.059,
/// };
/// let q = rohsenow_heat_flux(&water, 9.81, 0.013, 1.0, 10.0).unwrap();
/// assert!(q.value > 1.0e5 && q.value < 1.0e7);
/// println!("{:?}", q);
/// ```
///
/// # See also
///
/// [`rohsenow_excess_temperature`], [`zuber_critical_heat_flux`].
/// - Reading aid, not a source: [Nucleate boiling](https://en.wikipedia.org/wiki/Nucleate_boiling) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (9.4), p. 482 (read directly).
/// - Method inside the function: [docs/methods/phase_change.md#rohsenow_heat_flux](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#rohsenow_heat_flux).
/// - Status: not complete: the book has the exponent 0.33 (eq. 9.4); the crate has 3.
pub fn rohsenow_heat_flux<T: Float>(
    fluid: &Saturation<T>,
    g: T,
    csf: T,
    n: T,
    delta_t: T,
) -> Result<Estimate<T>, Error> {
    let (factor, scale) = rohsenow_factor(fluid, g, csf, n)?;
    check_input("delta_t", delta_t, false)?;
    let x = scale * delta_t;
    Range::new().value(factor * x * x * x)
}

/// Excess temperature for a given heat flux, the inverse of [`rohsenow_heat_flux`].
///
/// # Usage
///
/// `fluid` contains saturation properties as in the forward function; `g` is gravity [m/s²],
/// `csf` and `n` are dimensionless surface-fluid parameters, and `heat_flux` is [W/m²].
/// Same arguments as [`rohsenow_heat_flux`], with the heat flux `q` `[W/m²]`, greater than 0,
/// in place of `delta_t`. Result: `dT = |Tw - Tsat|` `[K]`.
/// Common mistake: using the same `csf` for a different surface.
/// Precision: coefficient expressions are formed in `f64` and converted to the caller type `T`
/// before formula arithmetic. Powers and other formula operations run in `T`; an `f32` call
/// is evaluated in `f32` and is not the rounded `f64` result.
///
/// # Errors
///
/// [`Error::InvalidInput`] as for [`rohsenow_heat_flux`]; [`Error::NoValue`] for an
/// unrepresentable result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::phase_change::{Saturation, rohsenow_excess_temperature};
/// let water = Saturation {
///     liquid_density: 958.0_f64, vapour_density: 0.6, liquid_viscosity: 2.8e-4,
///     liquid_conductivity: 0.68, liquid_heat_capacity: 4216.0, latent_heat: 2.257e6,
///     surface_tension: 0.059,
/// };
/// let dt = rohsenow_excess_temperature(&water, 9.81, 0.013, 1.0, 5.0e5).unwrap();
/// assert!(dt.value > 1.0 && dt.value < 50.0);
/// println!("{:?}", dt);
/// ```
///
/// # See also
///
/// [`rohsenow_heat_flux`].
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (9.4), p. 482 (read directly).
/// - Method inside the function: [docs/methods/phase_change.md#rohsenow_excess_temperature](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#rohsenow_excess_temperature).
/// - Status: not complete: the book has the exponent 0.33 (eq. 9.4); the crate has 1/3.
pub fn rohsenow_excess_temperature<T: Float>(
    fluid: &Saturation<T>,
    g: T,
    csf: T,
    n: T,
    heat_flux: T,
) -> Result<Estimate<T>, Error> {
    let (factor, scale) = rohsenow_factor(fluid, g, csf, n)?;
    check_input("heat_flux", heat_flux, false)?;
    Range::new().value((heat_flux / factor).cbrt() / scale)
}

/// The constant `pi/24 = 0.1309` of the critical heat flux theory for a large flat plate.
///
/// # Usage
///
/// No argument. Result: the dimensionless constant, to be given to
/// [`zuber_critical_heat_flux`].
/// Precision: the constant `pi/24` is evaluated in `f64` and rounded once to the caller type.
///
/// # Errors
///
/// None; the function never fails.
///
/// # Examples
///
/// ```
/// let c = ricemath_ht_conv::phase_change::zuber_large_plate_constant::<f64>();
/// assert!((c - 0.1309).abs() < 1.0e-4);
/// println!("{:?}", c);
/// ```
///
/// # See also
///
/// [`zuber_critical_heat_flux`].
///
/// # References
///
/// - Lienhard and Lienhard (2024), p. 495 (read directly).
/// - Method inside the function: [docs/methods/phase_change.md#zuber_large_plate_constant](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#zuber_large_plate_constant).
/// - Status: complete.
#[must_use]
pub fn zuber_large_plate_constant<T: Float>() -> T {
    T::from_f64(core::f64::consts::PI / 24.0)
}

/// Critical heat flux of pool boiling (Zuber form).
///
/// # Usage
///
/// `fluid` supplies the saturation properties.
/// Supply the [`Saturation`] properties (only densities, latent heat and surface tension are
/// used), gravity `g` `[m/s²]` and the `constant`, dimensionless and greater than 0;
/// [`zuber_large_plate_constant`] gives pi/24 for a large flat plate. Result: heat flux
/// `[W/m²]`. Common mistake: using the constant of a large plate for a small heater.
/// Precision: coefficient expressions are formed in `f64` and converted to the caller type `T`
/// before formula arithmetic. Powers and other formula operations run in `T`; an `f32` call
/// is evaluated in `f32` and is not the rounded `f64` result.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-positive or non-finite argument and for
/// `liquid_density <= vapour_density`; [`Error::NoValue`] for an unrepresentable result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::phase_change::{Saturation, zuber_critical_heat_flux, zuber_large_plate_constant};
/// let water = Saturation {
///     liquid_density: 958.0_f64, vapour_density: 0.6, liquid_viscosity: 2.8e-4,
///     liquid_conductivity: 0.68, liquid_heat_capacity: 4216.0, latent_heat: 2.257e6,
///     surface_tension: 0.059,
/// };
/// let q = zuber_critical_heat_flux(&water, 9.81, zuber_large_plate_constant()).unwrap();
/// assert!(q.value > 5.0e5 && q.value < 5.0e6);
/// println!("{:?}", q);
/// ```
///
/// # See also
///
/// [`rohsenow_heat_flux`].
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (9.12), p. 495 (read directly).
/// - Method inside the function: [docs/methods/phase_change.md#zuber_critical_heat_flux](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#zuber_critical_heat_flux).
/// - Status: complete.
pub fn zuber_critical_heat_flux<T: Float>(
    fluid: &Saturation<T>,
    g: T,
    constant: T,
) -> Result<Estimate<T>, Error> {
    let drho = density_difference(fluid)?;
    check_input("liquid_viscosity", fluid.liquid_viscosity, false)?;
    check_input("liquid_conductivity", fluid.liquid_conductivity, false)?;
    check_input("liquid_heat_capacity", fluid.liquid_heat_capacity, false)?;
    check_input("latent_heat", fluid.latent_heat, false)?;
    check_input("surface_tension", fluid.surface_tension, false)?;
    check_input("g", g, false)?;
    check_input("constant", constant, false)?;
    let root = (fluid.surface_tension * g * drho).sqrt().sqrt();
    Range::new().value(constant * fluid.latent_heat * fluid.vapour_density.sqrt() * root)
}

/// Gravity component along a plate that is inclined from the vertical: `g cos(angle)`.
///
/// # Usage
///
/// Supply gravity `g` `[m/s²]`, greater than 0, and `angle` from the vertical in radians, in
/// `[0, pi/2)`. Result: the effective gravity `[m/s²]` for the film functions. The cosine is
/// computed in `f64` through `libm`. Common mistake: an angle in degrees.
/// Precision: the cosine is evaluated in `f64` and rounded to the caller type; the product with `g`
/// is one operation in the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad `g` or an angle outside `[0, pi/2)`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::phase_change::inclined_plate_gravity;
/// let g = inclined_plate_gravity(9.81_f64, 0.0).unwrap();
/// assert_eq!(g.value, 9.81);
/// println!("{:?}", g);
/// ```
///
/// # See also
///
/// [`nusselt_film_condensation_plate`].
///
/// # References
///
/// - Method inside the function: [docs/methods/phase_change.md#inclined_plate_gravity](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#inclined_plate_gravity).
/// - Status: complete.
pub fn inclined_plate_gravity<T: Float>(g: T, angle: T) -> Result<Estimate<T>, Error> {
    check_input("g", g, false)?;
    check_input("angle", angle, true)?;
    let c = libm::cos(angle.to_f64());
    if c <= 1.0e-12 {
        return Err(Error::InvalidInput {
            name: "angle",
            reason: "must be below pi/2 (measured from the vertical)",
        });
    }
    Range::new().value(g * T::from_f64(c))
}

/// Checks the arguments of the film functions and returns `4 ml kl dT/(g rl (rl - rv) hfg)`.
fn film_scale<T: Float>(
    f: &Saturation<T>,
    g: T,
    distance: T,
    distance_name: &'static str,
    delta_t: T,
) -> Result<T, Error> {
    let drho = density_difference(f)?;
    check_input("liquid_viscosity", f.liquid_viscosity, false)?;
    check_input("liquid_conductivity", f.liquid_conductivity, false)?;
    check_input("liquid_heat_capacity", f.liquid_heat_capacity, false)?;
    check_input("surface_tension", f.surface_tension, false)?;
    check_input("latent_heat", f.latent_heat, false)?;
    check_input("g", g, false)?;
    check_input(distance_name, distance, false)?;
    check_input("delta_t", delta_t, false)?;
    let four = T::TWO * T::TWO;
    Ok(four * f.liquid_viscosity * f.liquid_conductivity * delta_t
        / (g * f.liquid_density * drho * f.latent_heat))
}

/// Thickness of the laminar condensate film at the distance `x` from the top of a vertical plate.
///
/// # Usage
///
/// `fluid` supplies the saturation properties in SI units.
/// Supply the [`Saturation`] properties, gravity `g` `[m/s²]` (use
/// [`inclined_plate_gravity`] for an inclined plate), `x` `[m]` greater than 0 and
/// `delta_t = |Tw - Tsat|` `[K]` greater than 0. Result: thickness
/// `(4 ml kl dT x/(g rl (rl - rv) hfg))^(1/4)` `[m]`.
/// Common mistake: using the thickness at `x` as the mean thickness.
/// Precision: coefficient expressions are formed in `f64` and converted to the caller type `T`
/// before formula arithmetic. Powers and other formula operations run in `T`; an `f32` call
/// is evaluated in `f32` and is not the rounded `f64` result.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-positive or non-finite argument and for
/// `liquid_density <= vapour_density`; [`Error::NoValue`] for an unrepresentable result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::phase_change::{Saturation, nusselt_film_thickness};
/// let water = Saturation {
///     liquid_density: 958.0_f64, vapour_density: 0.6, liquid_viscosity: 2.8e-4,
///     liquid_conductivity: 0.68, liquid_heat_capacity: 4216.0, latent_heat: 2.257e6,
///     surface_tension: 0.059,
/// };
/// let d = nusselt_film_thickness(&water, 9.81, 0.5, 10.0).unwrap();
/// assert!(d.value > 1.0e-5 && d.value < 1.0e-3);
/// println!("{:?}", d);
/// ```
///
/// # See also
///
/// [`nusselt_film_local_coefficient`], [`nusselt_film_condensation_plate`].
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (8.56), p. 445 (read directly).
/// - Method inside the function: [docs/methods/phase_change.md#nusselt_film_thickness](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#nusselt_film_thickness).
/// - Status: complete.
pub fn nusselt_film_thickness<T: Float>(
    fluid: &Saturation<T>,
    g: T,
    x: T,
    delta_t: T,
) -> Result<Estimate<T>, Error> {
    let scale = film_scale(fluid, g, x, "x", delta_t)?;
    Range::new().value((scale * x).sqrt().sqrt())
}

/// Local film coefficient `kl/thickness` of laminar film condensation.
///
/// # Usage
///
/// `fluid` supplies the saturation properties in SI units.
/// `g` is gravity [m/s²], `x` is distance [m] from the plate top, and `delta_t` is [K].
/// The arguments are those of [`nusselt_film_thickness`]. Result: the local coefficient
/// `[W/(m² K)]` at `x`. It is infinite at the top (`x = 0`), so `x` must be greater than 0.
/// Common mistake: using it as the mean value for the plate.
/// Precision: coefficient expressions are formed in `f64` and converted to the caller type `T`
/// before formula arithmetic. Powers and other formula operations run in `T`; an `f32` call
/// is evaluated in `f32` and is not the rounded `f64` result.
///
/// # Errors
///
/// As [`nusselt_film_thickness`].
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::phase_change::{Saturation, nusselt_film_local_coefficient};
/// let water = Saturation {
///     liquid_density: 958.0_f64, vapour_density: 0.6, liquid_viscosity: 2.8e-4,
///     liquid_conductivity: 0.68, liquid_heat_capacity: 4216.0, latent_heat: 2.257e6,
///     surface_tension: 0.059,
/// };
/// let h = nusselt_film_local_coefficient(&water, 9.81, 0.5, 10.0).unwrap();
/// assert!(h.value > 1.0e3 && h.value < 1.0e5);
/// println!("{:?}", h);
/// ```
///
/// # See also
///
/// [`nusselt_film_condensation_plate`].
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (8.57), p. 445 (read directly).
/// - Method inside the function: [docs/methods/phase_change.md#nusselt_film_local_coefficient](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#nusselt_film_local_coefficient).
/// - Status: complete.
pub fn nusselt_film_local_coefficient<T: Float>(
    fluid: &Saturation<T>,
    g: T,
    x: T,
    delta_t: T,
) -> Result<Estimate<T>, Error> {
    let d = nusselt_film_thickness(fluid, g, x, delta_t)?;
    Range::new().value(fluid.liquid_conductivity / d.value)
}

/// Mean heat transfer coefficient of laminar film condensation on a vertical plate.
///
/// # Usage
///
/// `fluid` supplies the saturation properties in SI units.
/// Supply the [`Saturation`] properties, gravity `g` `[m/s²]` (for an inclined plate use
/// [`inclined_plate_gravity`]), plate length along the film `length` `[m]` and
/// `delta_t = |Tw - Tsat|` `[K]`, each greater than 0. Result: the mean coefficient
/// `0.9428 (g rl (rl - rv) hfg kl^3/(ml L dT))^(1/4)` `[W/(m² K)]`, that is 4/3 of the local value
/// at `L`. The range flag is `film_reynolds_number` when the film Reynolds number is above 30,
/// where waves begin and the result is low. Common mistake: using it for a turbulent film.
/// Precision: coefficient expressions are formed in `f64` and converted to the caller type `T`
/// before formula arithmetic. Powers and other formula operations run in `T`; an `f32` call
/// is evaluated in `f32` and is not the rounded `f64` result.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-positive or non-finite argument and for
/// `liquid_density <= vapour_density`; [`Error::NoValue`] for an unrepresentable result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::phase_change::{Saturation, nusselt_film_condensation_plate};
/// let water = Saturation {
///     liquid_density: 958.0_f64, vapour_density: 0.6, liquid_viscosity: 2.8e-4,
///     liquid_conductivity: 0.68, liquid_heat_capacity: 4216.0, latent_heat: 2.257e6,
///     surface_tension: 0.059,
/// };
/// let h = nusselt_film_condensation_plate(&water, 9.81, 0.2, 5.0).unwrap();
/// assert!(h.value > 3.0e3 && h.value < 2.0e4);
/// println!("{:?}", h);
/// ```
///
/// # See also
///
/// [`condensate_flow_per_width`], [`film_reynolds_number`].
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (8.62a), p. 448 (read directly).
/// - Method inside the function: [docs/methods/phase_change.md#nusselt_film_condensation_plate](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#nusselt_film_condensation_plate).
/// - Status: complete.
pub fn nusselt_film_condensation_plate<T: Float>(
    fluid: &Saturation<T>,
    g: T,
    length: T,
    delta_t: T,
) -> Result<Estimate<T>, Error> {
    let scale = film_scale(fluid, g, length, "length", delta_t)?;
    let h_end = fluid.liquid_conductivity / (scale * length).sqrt().sqrt();
    let h_mean = T::from_f64(4.0 / 3.0) * h_end;
    let flow = h_mean * delta_t * length / fluid.latent_heat;
    let re = T::TWO * T::TWO * flow / fluid.liquid_viscosity;
    Range::new()
        .at_most("film_reynolds_number", re, WAVE_REYNOLDS)
        .value(h_mean)
}

/// Condensate flow for one metre of plate width: `q L/hfg` with `q = h dT`.
///
/// # Usage
///
/// `mean_coefficient` is [W/(m² K)] and `latent_heat` is [J/kg].
/// Supply the mean coefficient `h` `[W/(m² K)]`, `delta_t` `[K]`, plate length `length` `[m]`
/// and latent heat `hfg` `[J/kg]`, each greater than 0. Result: the flow `[kg/(s m)]`.
/// Common mistake: giving the local coefficient instead of the mean.
/// Precision: coefficient expressions are formed in `f64` and converted to the caller type `T`
/// before formula arithmetic. Powers and other formula operations run in `T`; an `f32` call
/// is evaluated in `f32` and is not the rounded `f64` result.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-positive or non-finite argument; [`Error::NoValue`] for an
/// unrepresentable result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::phase_change::condensate_flow_per_width;
/// let f = condensate_flow_per_width(6000.0_f64, 5.0, 0.2, 2.257e6).unwrap();
/// assert!(f.value > 1.0e-3 && f.value < 1.0e-2);
/// println!("{:?}", f);
/// ```
///
/// # See also
///
/// [`film_reynolds_number`].
///
/// # References
///
/// - Method inside the function: [docs/methods/phase_change.md#condensate_flow_per_width](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#condensate_flow_per_width).
/// - Status: complete.
pub fn condensate_flow_per_width<T: Float>(
    mean_coefficient: T,
    delta_t: T,
    length: T,
    latent_heat: T,
) -> Result<Estimate<T>, Error> {
    check_input("mean_coefficient", mean_coefficient, false)?;
    check_input("delta_t", delta_t, false)?;
    check_input("length", length, false)?;
    check_input("latent_heat", latent_heat, false)?;
    Range::new().value(mean_coefficient * delta_t * length / latent_heat)
}

/// Film Reynolds number `4 flow/ml` of a condensate film.
///
/// # Usage
///
/// `liquid_viscosity` is the liquid dynamic viscosity [Pa s] at film temperature.
/// Supply the flow per metre of width `[kg/(s m)]` and the liquid viscosity `ml` `[Pa s]`,
/// each greater than 0. Result: the dimensionless Reynolds number. The range flag
/// `film_reynolds_number` is set above 30, where waves begin and the laminar model is low.
/// Common mistake: using the flow of the whole plate.
/// Precision: coefficient expressions are formed in `f64` and converted to the caller type `T`
/// before formula arithmetic. Powers and other formula operations run in `T`; an `f32` call
/// is evaluated in `f32` and is not the rounded `f64` result.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-positive or non-finite argument; [`Error::NoValue`] for an
/// unrepresentable result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::phase_change::film_reynolds_number;
/// let re = film_reynolds_number(0.005_f64, 2.8e-4).unwrap();
/// assert!(re.value > 70.0 && !re.in_range());
/// println!("{:?}", re);
/// ```
///
/// # See also
///
/// [`condensate_flow_per_width`].
///
/// # References
///
/// - Method inside the function: [docs/methods/phase_change.md#film_reynolds_number](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/phase_change.md#film_reynolds_number).
/// - Status: complete.
pub fn film_reynolds_number<T: Float>(flow: T, liquid_viscosity: T) -> Result<Estimate<T>, Error> {
    check_input("flow", flow, false)?;
    check_input("liquid_viscosity", liquid_viscosity, false)?;
    let re = T::TWO * T::TWO * flow / liquid_viscosity;
    Range::new()
        .at_most("film_reynolds_number", re, WAVE_REYNOLDS)
        .value(re)
}

#[rustfmt::skip]
#[path = "generated/phase_change.rs"]
mod forms;
pub use forms::*;
