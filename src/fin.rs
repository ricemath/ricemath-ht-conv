//! Efficiencies from the one-dimensional constant-section fin equation.
//!
//! Derivation (no source text read): energy balance on dx gives
//! `k A theta'' - h P theta = 0`. Write `m = sqrt(h P/(k A))`,
//! `x = m L`, and `b = h_tip/(m k)`. With theta(0)=1 and
//! theta'(L)=-m b theta(L), the base heat rate divided by k A m is
//! `(tanh(x)+b)/(1+b tanh(x))`. Divide by the isothermal heat rate
//! `k A m (x+b)` to obtain efficiency, including the tip area for
//! the convective model. For an adiabatic tip b=0 and eta=tanh(x)/x.
//! Straight fins assume negligible edge area; cylindrical pins use their
//! full lateral perimeter. Their dimensionless equations are identical.
//!
//! Operation order: evaluate tanh via exp_m1 to retain small x and avoid
//! growing exponentials. For a convective tip, divide numerator and area
//! factor by the larger of x and b before forming the quotient. Both
//! zero-length limits are defined as 1. There are no fitted constants.
//!
//! The corrected-length approximation replaces a convective tip by an
//! equal lateral area: P (Lc-L)=A_tip, hence Lc=L+A_tip/P. Surface heat
//! rates add, so eta_surface=1-(Af/At)(1-eta_fin). The latter can be 0.
//! No empirical validity bounds apply to these mathematical models.

use crate::error::check_input;
use crate::estimate::Range;
use crate::{Error, Estimate, Float};

fn tangent<T: Float>(ml: T) -> T {
    let e = (-(T::TWO * ml)).exp_m1();
    -e / (T::TWO + e)
}

fn efficiency<T: Float>(ml: T, tip_parameter: T) -> Result<Estimate<T>, Error> {
    check_input("ml", ml, true)?;
    check_input("tip_parameter", tip_parameter, true)?;
    if ml == T::ZERO {
        return Range::new().value(T::ONE);
    }
    let t = tangent(ml);
    let value = if tip_parameter == T::ZERO {
        t / ml
    } else if tip_parameter >= ml {
        ((T::ONE + t / tip_parameter) / (T::ONE + ml / tip_parameter))
            / (T::ONE + tip_parameter * t)
    } else {
        ((t / ml + tip_parameter / ml) / (T::ONE + tip_parameter / ml))
            / (T::ONE + tip_parameter * t)
    };
    Range::new().value(value)
}

/// Efficiency of a constant-thickness straight fin with an adiabatic tip.
///
/// # Usage
///
/// Supply dimensionless `ml = L sqrt(h P/(k A))`, finite and >= 0.
/// Here L is length [m], h is film coefficient [W/(m² K)], k is
/// conductivity [W/(m K)], P is exposed perimeter [m], and A is section
/// area [m²]. For a wide thin plate, P/A=2/thickness. Result: dimensionless
/// efficiency in (0,1], relative to the lateral area; length 0 gives 1.
/// Common mistake: including tip area in the adiabatic model.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `ml`; [`Error::NoValue`] if the
/// efficiency cannot be represented as a finite positive value.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::fin::straight_fin_efficiency_adiabatic_tip;
/// let eta = straight_fin_efficiency_adiabatic_tip(1.0_f64).unwrap();
/// assert!(eta.value > 0.76 && eta.value < 0.77);
/// ```
///
/// # See also
///
/// [`straight_fin_efficiency_convective_tip`], [`corrected_fin_length`].
pub fn straight_fin_efficiency_adiabatic_tip<T: Float>(ml: T) -> Result<Estimate<T>, Error> {
    efficiency(ml, T::ZERO)
}

/// Efficiency of a constant-thickness straight fin with a convective tip.
///
/// # Usage
///
/// Supply dimensionless `ml = m L` and `tip_parameter = h_tip/(m k)`,
/// each finite and >= 0; m=sqrt(h P/(k A)) [1/m], L [m], k [W/(m K)],
/// h and h_tip [W/(m² K)]. The tip area equals the section area A [m²].
/// The result includes lateral and tip isothermal heat rates, weighted
/// by their respective film coefficients. For equal coefficients this
/// is efficiency relative to total fin area. Length 0 gives 1.
/// Common mistake: using the lateral-area denominator with this model.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid arguments, checked in order;
/// [`Error::NoValue`] if a finite positive result cannot be represented.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::fin::straight_fin_efficiency_convective_tip;
/// let eta = straight_fin_efficiency_convective_tip(1.0_f64, 0.1).unwrap();
/// assert!(eta.value > 0.72 && eta.value < 0.74);
/// ```
///
/// # See also
///
/// [`straight_fin_efficiency_adiabatic_tip`], [`overall_surface_efficiency`].
pub fn straight_fin_efficiency_convective_tip<T: Float>(
    ml: T,
    tip_parameter: T,
) -> Result<Estimate<T>, Error> {
    efficiency(ml, tip_parameter)
}

/// Efficiency of a cylindrical pin fin with an adiabatic tip.
///
/// # Usage
///
/// Supply dimensionless `ml = L sqrt(4 h/(k diameter))`, finite and >= 0,
/// with L and diameter [m], h [W/(m² K)], and k [W/(m K)]. The result is
/// dimensionless, in (0,1], relative to lateral area. Length 0 gives 1.
/// Common mistake: using the radius in place of the diameter.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `ml`; [`Error::NoValue`] if a
/// finite positive efficiency cannot be represented.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::fin::pin_fin_efficiency_adiabatic_tip;
/// let eta = pin_fin_efficiency_adiabatic_tip(1.0_f32).unwrap();
/// assert!(eta.value > 0.76 && eta.value < 0.77);
/// ```
///
/// # See also
///
/// [`pin_fin_efficiency_convective_tip`], [`corrected_fin_length`].
pub fn pin_fin_efficiency_adiabatic_tip<T: Float>(ml: T) -> Result<Estimate<T>, Error> {
    efficiency(ml, T::ZERO)
}

/// Efficiency of a cylindrical pin fin with a convective tip.
///
/// # Usage
///
/// Supply dimensionless `ml = m L` and `tip_parameter = h_tip/(m k)`,
/// both finite and >= 0; m=sqrt(4 h/(k diameter)) [1/m], L and diameter
/// [m], h and h_tip [W/(m² K)], k [W/(m K)]. The result includes the
/// circular tip area and is dimensionless; length 0 gives 1.
/// Common mistake: treating the convective tip as an insulated tip.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid arguments, checked in order;
/// [`Error::NoValue`] if a finite positive result cannot be represented.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::fin::pin_fin_efficiency_convective_tip;
/// let eta = pin_fin_efficiency_convective_tip(1.0_f64, 0.1).unwrap();
/// assert!(eta.value > 0.72 && eta.value < 0.74);
/// ```
///
/// # See also
///
/// [`pin_fin_efficiency_adiabatic_tip`], [`overall_surface_efficiency`].
pub fn pin_fin_efficiency_convective_tip<T: Float>(
    ml: T,
    tip_parameter: T,
) -> Result<Estimate<T>, Error> {
    efficiency(ml, tip_parameter)
}

/// Corrected length for an equal-area adiabatic-tip approximation.
///
/// # Usage
///
/// Supply `length` and `area_over_perimeter = A_tip/P` in the same length
/// unit (for example m), both finite and >= 0. The result uses that unit.
/// For a wide thin straight fin A/P=thickness/2; for a pin A/P=diameter/4.
/// This is an approximation to a convective tip with equal film
/// coefficients, not an exact tip boundary condition.
/// Common mistake: applying a corrected length to an exact convective model.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid arguments, checked in order;
/// [`Error::NoValue`] if the sum overflows. A zero result is valid.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::fin::corrected_fin_length;
/// let length = corrected_fin_length(0.02_f64, 0.001).unwrap();
/// assert!((length.value - 0.021).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`straight_fin_efficiency_adiabatic_tip`], [`pin_fin_efficiency_adiabatic_tip`].
pub fn corrected_fin_length<T: Float>(
    length: T,
    area_over_perimeter: T,
) -> Result<Estimate<T>, Error> {
    check_input("length", length, true)?;
    check_input("area_over_perimeter", area_over_perimeter, true)?;
    nonnegative(length + area_over_perimeter)
}

fn nonnegative<T: Float>(value: T) -> Result<Estimate<T>, Error> {
    if value.is_finite() && value >= T::ZERO {
        Ok(Estimate {
            value,
            out_of_range: None,
        })
    } else {
        Err(Error::NoValue {
            reason: "the result is not finite and nonnegative",
        })
    }
}

/// Overall efficiency of a surface carrying identical fins.
///
/// # Usage
///
/// Supply dimensionless `fin_efficiency` in [0,1], total `fin_area` >= 0,
/// and `total_area` > 0, each finite. Areas use the same squared-length
/// unit (for example m²); total_area includes exposed base and all fins,
/// and fin_area must not exceed it. Result: dimensionless efficiency in
/// [0,1]. All surfaces must have the same film coefficient.
/// Common mistake: counting base area covered by fin roots as exposed.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid arguments, checked in order;
/// [`Error::NoValue`] if the result is not finite and nonnegative.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::fin::overall_surface_efficiency;
/// let eta = overall_surface_efficiency(0.8_f64, 0.75, 1.0).unwrap();
/// assert!((eta.value - 0.85).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`straight_fin_efficiency_convective_tip`], [`pin_fin_efficiency_convective_tip`].
pub fn overall_surface_efficiency<T: Float>(
    fin_efficiency: T,
    fin_area: T,
    total_area: T,
) -> Result<Estimate<T>, Error> {
    check_input("fin_efficiency", fin_efficiency, true)?;
    if fin_efficiency > T::ONE {
        return Err(Error::InvalidInput {
            name: "fin_efficiency",
            reason: "must be at most 1",
        });
    }
    check_input("fin_area", fin_area, true)?;
    if total_area.is_finite() && total_area > T::ZERO && fin_area > total_area {
        return Err(Error::InvalidInput {
            name: "fin_area",
            reason: "must not exceed total_area",
        });
    }
    check_input("total_area", total_area, false)?;
    nonnegative(T::ONE - (fin_area / total_area) * (T::ONE - fin_efficiency))
}
