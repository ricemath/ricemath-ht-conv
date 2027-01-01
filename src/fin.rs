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
//! Operation order: evaluate tanh via `exp_m1` to retain small x and avoid
//! growing exponentials. For a convective tip, divide numerator and area
//! factor by the larger of x and b before forming the quotient. Both
//! zero-length limits are defined as 1. There are no fitted constants.
//!
//! The corrected-length approximation replaces a convective tip by an
//! equal lateral area: P (Lc-L)=A_tip, hence `Lc=L+A_tip/P`. Surface heat
//! rates add, so eta_surface=1-(Af/At)(1-eta_fin). The latter can be 0.
//! No empirical validity bounds apply to these mathematical models.
//!
//! For an annulus, radial energy balance gives theta''+theta'/x-theta=0,
//! x=mr. Write theta=C I0(x)+D K0(x); the rim condition theta'(xo)=-b theta(xo)
//! gives C/D=(K1(xo)-b K0(xo))/(I1(xo)+b I0(xo)). Base flux is
//! proportional to xi*(D K1(xi)-C I1(xi)), and the isothermal area factor
//! is (xo²-xi²)/2+b xo. Their quotient gives efficiency. Exponentials
//! cancel analytically before the products are formed; only exp(-2(xo-xi))
//! remains. A local convergent Taylor series avoids cancellation at short
//! lengths. Scaled Bessel derivations are in the crate-private module.

use crate::error::check_input;
use crate::estimate::Range;
use crate::uncertain::{
    Analysis, Dual, gradient_of, near, seed, std_of_sum, uncertain_fn, uncertain_smooth,
};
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
/// Here L is length `[m]`, h is film coefficient `[W/(m² K)]`, k is
/// conductivity `[W/(m K)]`, P is exposed perimeter `[m]`, and A is section
/// area `[m²]`. For a wide thin plate, P/A=2/thickness. Result: dimensionless
/// efficiency in (0,1], relative to the lateral area; length 0 gives 1.
/// Common mistake: including tip area in the adiabatic model.
/// Precision: coefficient expressions are formed in `f64` and converted to the caller type `T`
/// before formula arithmetic. Powers and other formula operations run in `T`; an `f32` call
/// is evaluated in `f32` and is not the rounded `f64` result.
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
/// println!("{:?}", eta);
/// ```
///
/// # See also
///
/// [`straight_fin_efficiency_convective_tip`], [`corrected_fin_length`].
/// - Reading aid, not a source: [fin (extended surface)](https://en.wikipedia.org/wiki/Fin_(extended_surface)) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (4.53), p. 174 (read directly).
/// - Method inside the function: [docs/methods/fin.md#straight_fin_efficiency_adiabatic_tip](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/fin.md#straight_fin_efficiency_adiabatic_tip).
/// - Status: complete.
pub fn straight_fin_efficiency_adiabatic_tip<T: Float>(ml: T) -> Result<Estimate<T>, Error> {
    efficiency(ml, T::ZERO)
}

/// Efficiency of a constant-thickness straight fin with a convective tip.
///
/// # Usage
///
/// Supply dimensionless `ml = m L` and `tip_parameter = h_tip/(m k)`,
/// each finite and >= 0; m=sqrt(h P/(k A)) `[1/m]`, L `[m]`, k `[W/(m K)]`,
/// h and `h_tip` `[W/(m² K)]`. The tip area equals the section area A `[m²]`.
/// The result includes lateral and tip isothermal heat rates, weighted
/// by their respective film coefficients. For equal coefficients this
/// is efficiency relative to total fin area. Length 0 gives 1.
/// Common mistake: using the lateral-area denominator with this model.
/// Precision: coefficient expressions are formed in `f64` and converted to the caller type `T`
/// before formula arithmetic. Powers and other formula operations run in `T`; an `f32` call
/// is evaluated in `f32` and is not the rounded `f64` result.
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
/// println!("{:?}", eta);
/// ```
///
/// # See also
///
/// [`straight_fin_efficiency_adiabatic_tip`], [`overall_surface_efficiency`].
/// - Reading aid, not a source: [fin (extended surface)](https://en.wikipedia.org/wiki/Fin_(extended_surface)) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (4.49), p. 171 (read directly).
/// - Method inside the function: [docs/methods/fin.md#straight_fin_efficiency_convective_tip](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/fin.md#straight_fin_efficiency_convective_tip).
/// - Status: complete.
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
/// with L and diameter `[m]`, h `[W/(m² K)]`, and k `[W/(m K)]`. The result is
/// dimensionless, in (0,1], relative to lateral area. Length 0 gives 1.
/// Common mistake: using the radius in place of the diameter.
/// Precision: coefficient expressions are formed in `f64` and converted to the caller type `T`
/// before formula arithmetic. Powers and other formula operations run in `T`; an `f32` call
/// is evaluated in `f32` and is not the rounded `f64` result.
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
/// println!("{:?}", eta);
/// ```
///
/// # See also
///
/// [`pin_fin_efficiency_convective_tip`], [`corrected_fin_length`].
/// - Reading aid, not a source: [fin (extended surface)](https://en.wikipedia.org/wiki/Fin_(extended_surface)) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (4.53), p. 174 (read directly).
/// - Method inside the function: [docs/methods/fin.md#pin_fin_efficiency_adiabatic_tip](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/fin.md#pin_fin_efficiency_adiabatic_tip).
/// - Status: complete.
pub fn pin_fin_efficiency_adiabatic_tip<T: Float>(ml: T) -> Result<Estimate<T>, Error> {
    efficiency(ml, T::ZERO)
}

/// Efficiency of a cylindrical pin fin with a convective tip.
///
/// # Usage
///
/// Supply dimensionless `ml = m L` and `tip_parameter = h_tip/(m k)`,
/// both finite and >= 0; m=sqrt(4 h/(k diameter)) `[1/m]`, L and diameter
/// `[m]`, h and `h_tip` `[W/(m² K)]`, k `[W/(m K)]`. The result includes the
/// circular tip area and is dimensionless; length 0 gives 1.
/// Common mistake: treating the convective tip as an insulated tip.
/// Precision: coefficient expressions are formed in `f64` and converted to the caller type `T`
/// before formula arithmetic. Powers and other formula operations run in `T`; an `f32` call
/// is evaluated in `f32` and is not the rounded `f64` result.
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
/// println!("{:?}", eta);
/// ```
///
/// # See also
///
/// [`pin_fin_efficiency_adiabatic_tip`], [`overall_surface_efficiency`].
/// - Reading aid, not a source: [fin (extended surface)](https://en.wikipedia.org/wiki/Fin_(extended_surface)) on English Wikipedia.
///
/// # References
///
/// - Lienhard and Lienhard (2024), eq. (4.49), p. 171 (read directly).
/// - Method inside the function: [docs/methods/fin.md#pin_fin_efficiency_convective_tip](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/fin.md#pin_fin_efficiency_convective_tip).
/// - Status: complete.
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
/// Precision: coefficient expressions are formed in `f64` and converted to the caller type `T`
/// before formula arithmetic. Powers and other formula operations run in `T`; an `f32` call
/// is evaluated in `f32` and is not the rounded `f64` result.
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
/// println!("{:?}", length);
/// ```
///
/// # See also
///
/// [`straight_fin_efficiency_adiabatic_tip`], [`pin_fin_efficiency_adiabatic_tip`].
/// - Reading aid, not a source: [fin (extended surface)](https://en.wikipedia.org/wiki/Fin_(extended_surface)) on English Wikipedia.
///
/// # References
///
/// - Method inside the function: [docs/methods/fin.md#corrected_fin_length](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/fin.md#corrected_fin_length).
/// - Status: complete.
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
/// Supply dimensionless `fin_efficiency` in `[0,1]`, total `fin_area` >= 0,
/// and `total_area` > 0, each finite. Areas use the same squared-length
/// unit (for example m²); `total_area` includes exposed base and all fins,
/// and `fin_area` must not exceed it. Result: dimensionless efficiency in
/// `[0,1]`. All surfaces must have the same film coefficient.
/// Common mistake: counting base area covered by fin roots as exposed.
/// Precision: coefficient expressions are formed in `f64` and converted to the caller type `T`
/// before formula arithmetic. Powers and other formula operations run in `T`; an `f32` call
/// is evaluated in `f32` and is not the rounded `f64` result.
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
/// println!("{:?}", eta);
/// ```
///
/// # See also
///
/// [`straight_fin_efficiency_convective_tip`], [`pin_fin_efficiency_convective_tip`].
/// - Reading aid, not a source: [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number) on English Wikipedia.
///
/// # References
///
/// - Method inside the function: [docs/methods/fin.md#overall_surface_efficiency](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/fin.md#overall_surface_efficiency).
/// - Status: complete.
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
    nonnegative((total_area - fin_area) / total_area + (fin_area / total_area) * fin_efficiency)
}

/// Efficiency of a constant-thickness annular fin with an adiabatic rim.
///
/// # Usage
///
/// Supply dimensionless `inner_mr = m r_inner` > 0 and `outer_mr = m r_outer`
/// at least `inner_mr`, both finite; m=sqrt(2 h/(k thickness)) `[1/m]`, radii and
/// thickness `[m]`, h `[W/(m² K)]`, k `[W/(m K)]`. The result is dimensionless
/// efficiency relative to both flat faces, excluding the insulated rim.
/// Equal radii (length 0) give 1. Common mistake: including the root area.
/// Precision: it calls the convective-tip function with a zero tip parameter, so it evaluates in
/// `f64` with one rounding to the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid arguments, checked in order;
/// [`Error::NoValue`] if a finite positive result cannot be computed.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::fin::annular_fin_efficiency_adiabatic_tip;
/// let eta = annular_fin_efficiency_adiabatic_tip(1.0_f64, 2.0).unwrap();
/// assert!(eta.value > 0.6 && eta.value < 0.8);
/// println!("{:?}", eta);
/// ```
///
/// # See also
///
/// [`annular_fin_efficiency_convective_tip`], [`overall_surface_efficiency`].
/// - Reading aid, not a source: [fin (extended surface)](https://en.wikipedia.org/wiki/Fin_(extended_surface)) on English Wikipedia.
///
/// # References
///
/// - Method inside the function: [docs/methods/fin.md#annular_fin_efficiency_adiabatic_tip](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/fin.md#annular_fin_efficiency_adiabatic_tip).
/// - Status: complete.
pub fn annular_fin_efficiency_adiabatic_tip<T: Float>(
    inner_mr: T,
    outer_mr: T,
) -> Result<Estimate<T>, Error> {
    annular_fin_efficiency_convective_tip(inner_mr, outer_mr, T::ZERO)
}

/// Efficiency of a constant-thickness annular fin with a convective rim.
///
/// # Usage
///
/// Supply dimensionless `inner_mr` > 0, `outer_mr` >= `inner_mr`, and
/// `tip_parameter = h_tip/(m k)` >= 0, all finite. Here m=sqrt(2 h/(k t))
/// `[1/m]`, t and radii `[m]`, h and `h_tip` `[W/(m² K)]`, k `[W/(m K)]`. The
/// result includes both flat faces and the rim, weighted by their film
/// coefficients. Equal radii give 1. Common mistake: using a diameter
/// in place of a radius. Computation uses f64 internally for both types.
/// Precision: the inputs are converted to `f64`, the Bessel terms and the final ratio are evaluated
/// in `f64` and rounded once to the caller type, so the `f32` result is the correctly rounded `f64`
/// value.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid arguments, checked in order;
/// [`Error::NoValue`] if a finite positive result cannot be computed.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::fin::annular_fin_efficiency_convective_tip;
/// let eta = annular_fin_efficiency_convective_tip(1.0_f64, 2.0, 0.1).unwrap();
/// assert!(eta.value > 0.5 && eta.value < 0.8);
/// println!("{:?}", eta);
/// ```
///
/// # See also
///
/// [`annular_fin_efficiency_adiabatic_tip`], [`overall_surface_efficiency`].
/// - Reading aid, not a source: [fin (extended surface)](https://en.wikipedia.org/wiki/Fin_(extended_surface)) on English Wikipedia.
///
/// # References
///
/// - Method inside the function: [docs/methods/fin.md#annular_fin_efficiency_convective_tip](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/fin.md#annular_fin_efficiency_convective_tip).
/// - Status: complete.
pub fn annular_fin_efficiency_convective_tip<T: Float>(
    inner_mr: T,
    outer_mr: T,
    tip_parameter: T,
) -> Result<Estimate<T>, Error> {
    check_input("inner_mr", inner_mr, false)?;
    check_input("outer_mr", outer_mr, false)?;
    if outer_mr < inner_mr {
        return Err(Error::InvalidInput {
            name: "outer_mr",
            reason: "must be at least inner_mr",
        });
    }
    check_input("tip_parameter", tip_parameter, true)?;
    let (xi, xo, b) = (inner_mr.to_f64(), outer_mr.to_f64(), tip_parameter.to_f64());
    if inner_mr == outer_mr {
        return Range::new().value(T::ONE);
    }
    let delta = xo - xi;
    let area = delta * (0.5 + 0.5 * (xo / xi)) + b * (xo / xi);
    let value = if delta < 0.01 && delta < 0.01 * xo {
        annular_short(xo, delta, b, area)
    } else {
        let (i0, i1, k0, k1) = crate::bessel_mod::scaled(xi);
        let (i0o, i1o, k0o, k1o) = crate::bessel_mod::scaled(xo);
        let (c, d) = if b > 1.0 {
            (k1o / b - k0o, i1o / b + i0o)
        } else {
            (k1o - b * k0o, i1o + b * i0o)
        };
        let decay = libm::exp(-2.0 * delta);
        ((d * k1 - c * i1 * decay) / (d * k0 + c * i0 * decay)) / area
    };
    Range::new().value(T::from_f64(value))
}

// At a short rim-to-root distance, differences of Bessel products lose
// precision. Expand theta''+theta'/x-theta=0 at the rim instead. With
// z=-delta/xo, weighted Taylor terms t_j=a_j z^j obey
// t_(j+2)=[delta²(t_j+z t_(j-1))-(j+1)² z t_(j+1)]/((j+2)(j+1)).
// theta(xo)=1, theta'(xo)=-b; scale both by 1/b when b>1.
fn annular_short<T: Float>(xo: T, delta: T, b: T, area: T) -> T {
    if delta * delta == T::ZERO && b == T::ZERO {
        return T::ONE;
    }
    let z = -delta / xo;
    let mut previous = T::ZERO;
    let mut current = if b > T::ONE { T::ONE / b } else { T::ONE };
    let mut next = if b > T::ONE { delta } else { b * delta };
    let mut value = current + next;
    let mut weighted = next;
    for j in 0..40 {
        let j = T::from_f64(f64::from(j));
        let term = (delta * delta * (current + z * previous)
            - (j + T::ONE) * (j + T::ONE) * z * next)
            / ((j + T::TWO) * (j + T::ONE));
        value = value + term;
        weighted = weighted + (j + T::TWO) * term;
        previous = current;
        current = next;
        next = term;
    }
    (weighted / (delta * area)) / value
}

uncertain_smooth!(
    straight_fin_efficiency_adiabatic_tip_u,
    straight_fin_efficiency_adiabatic_tip_propagate,
    straight_fin_efficiency_adiabatic_tip,
    1,
    [ml]
);
uncertain_smooth!(
    pin_fin_efficiency_adiabatic_tip_u,
    pin_fin_efficiency_adiabatic_tip_propagate,
    pin_fin_efficiency_adiabatic_tip,
    1,
    [ml]
);

/// The two algebraic forms of the efficiency: `form` 0 for `tip_parameter >= ml`, 1 else.
fn efficiency_form<T: Float>(ml: T, tip: T, form: usize) -> T {
    let t = tangent(ml);
    if form == 0 {
        ((T::ONE + t / tip) / (T::ONE + ml / tip)) / (T::ONE + tip * t)
    } else {
        ((t / ml + tip / ml) / (T::ONE + tip / ml)) / (T::ONE + tip * t)
    }
}

fn efficiency_analysis(x: &[f64; 2], cov: &[[f64; 2]; 2]) -> Analysis<2> {
    // At `ml = 0` the plain call returns 1; the slope is the limit from the right.
    let ml = if x[0] == 0.0 { 1e-300 } else { x[0] };
    let tip = x[1];
    let at = [ml, tip];
    let form0 = usize::from(!(tip >= ml && tip > 0.0));
    let sd_b = libm::sqrt((cov[0][0] + cov[1][1] - 2.0 * cov[0][1]).max(0.0));
    let mut an = Analysis::empty();
    an.push(gradient_of(&at, |d| efficiency_form(d[0], d[1], form0)));
    if tip > 0.0 && near(ml, tip, sd_b) {
        an.push(gradient_of(&at, |d| efficiency_form(d[0], d[1], 1 - form0)));
        an.step = libm::fabs(efficiency_form(ml, tip, 0) - efficiency_form(ml, tip, 1));
        an.seam = Some("tip_parameter");
    }
    an
}

uncertain_fn!(
    straight_fin_efficiency_convective_tip_u,
    straight_fin_efficiency_convective_tip_propagate,
    straight_fin_efficiency_convective_tip,
    2,
    [ml, tip_parameter],
    |x, c| Ok(efficiency_analysis(x, c))
);
uncertain_fn!(
    pin_fin_efficiency_convective_tip_u,
    pin_fin_efficiency_convective_tip_propagate,
    pin_fin_efficiency_convective_tip,
    2,
    [ml, tip_parameter],
    |x, c| Ok(efficiency_analysis(x, c))
);

uncertain_smooth!(
    corrected_fin_length_u,
    corrected_fin_length_propagate,
    corrected_fin_length,
    2,
    [length, area_over_perimeter]
);
uncertain_smooth!(
    overall_surface_efficiency_u,
    overall_surface_efficiency_propagate,
    overall_surface_efficiency,
    3,
    [fin_efficiency, fin_area, total_area]
);

/// `dual` of the function `f` with value `v` and slope `d` at the point `x`.
fn chain<const N: usize>(x: Dual<N>, v: f64, d: f64) -> Dual<N> {
    let mut g = [0.0; N];
    for (o, s) in g.iter_mut().zip(x.g) {
        *o = if s == 0.0 { 0.0 } else { d * s };
    }
    Dual { v, g }
}

/// The scaled Bessel numbers `exp(-x) I0, exp(-x) I1, exp(x) K0, exp(x) K1` with their
/// derivatives (`I0' = I1`, `I1' = I0 - I1/x`, `K0' = -K1`, `K1' = -K0 - K1/x`).
fn scaled_dual<const N: usize>(x: Dual<N>) -> [Dual<N>; 4] {
    let (i0, i1, k0, k1) = crate::bessel_mod::scaled(x.v);
    [
        chain(x, i0, i1 - i0),
        chain(x, i1, i0 - i1 / x.v - i1),
        chain(x, k0, k0 - k1),
        chain(x, k1, k1 - k0 - k1 / x.v),
    ]
}

/// One of the two forms of the annular efficiency, on derivative numbers.
fn annular_branch<const N: usize>(xi: Dual<N>, xo: Dual<N>, b: Dual<N>, short: bool) -> Dual<N> {
    let delta = xo - xi;
    let half = Dual::<N>::HALF;
    let area = delta * (half + half * (xo / xi)) + b * (xo / xi);
    if short {
        return annular_short(xo, delta, b, area);
    }
    let [i0, i1, k0, k1] = scaled_dual(xi);
    let [i0o, i1o, k0o, k1o] = scaled_dual(xo);
    let (c, d) = if b.v > 1.0 {
        (k1o / b - k0o, i1o / b + i0o)
    } else {
        (k1o - b * k0o, i1o + b * i0o)
    };
    let decay = (Dual::<N>::from_f64(-2.0) * delta).exp();
    ((d * k1 - c * i1 * decay) / (d * k0 + c * i0 * decay)) / area
}

/// The annular efficiency with 2 inputs (adiabatic rim) or 3 (convective rim). The short-gap
/// series and the Bessel form meet at `delta = min(0.01, 0.01 outer_mr)`: both are the same
/// function, so the step there is rounding only (a corner). At `delta = 0` the slope of the
/// series form is a limit that is not calculated: the gradient is NaN, so an input with a
/// standard deviation makes the output unavailable.
fn annular_analysis<const N: usize>(x: &[f64; N], cov: &[[f64; N]; N]) -> Analysis<N> {
    let (xi, xo) = (x[0], x[1]);
    let delta = xo - xi;
    if delta == 0.0 {
        return Analysis::single([f64::NAN; N]);
    }
    let thr = if xo < 1.0 { 0.01 * xo } else { 0.01 };
    let d = seed(x);
    let b = d.get(2).copied().unwrap_or(Dual::<N>::ZERO);
    let run = |short| annular_branch(d[0], d[1], b, short);
    let first = delta < thr;
    let mut an = Analysis::empty();
    an.push(run(first).g);
    let var = if xo < 1.0 {
        0.99 * 0.99 * cov[1][1] + cov[0][0] - 2.0 * 0.99 * cov[0][1]
    } else {
        cov[0][0] + cov[1][1] - 2.0 * cov[0][1]
    };
    // A NaN variance (an overflowed covariance) is not read as 0: the rescaled sum is used, and
    // an unrepresentable one is an infinite spread, so the seam is kept.
    let sd = if var.is_finite() {
        libm::sqrt(var.max(0.0))
    } else {
        let mut g = [0.0; N];
        g[0] = 1.0;
        g[1] = if xo < 1.0 { -0.99 } else { -1.0 };
        match std_of_sum(&g, cov) {
            s if s.is_nan() => f64::INFINITY,
            s => s,
        }
    };
    if near(delta, thr, sd) {
        an.push(run(!first).g);
        an.step = libm::fabs(run(true).v - run(false).v);
        an.seam = Some("outer_mr");
    }
    an
}

uncertain_fn!(
    annular_fin_efficiency_adiabatic_tip_u,
    annular_fin_efficiency_adiabatic_tip_propagate,
    annular_fin_efficiency_adiabatic_tip,
    2,
    [inner_mr, outer_mr],
    |x, c| Ok(annular_analysis(x, c))
);
uncertain_fn!(
    annular_fin_efficiency_convective_tip_u,
    annular_fin_efficiency_convective_tip_propagate,
    annular_fin_efficiency_convective_tip,
    3,
    [inner_mr, outer_mr, tip_parameter],
    |x, c| Ok(annular_analysis(x, c))
);

#[rustfmt::skip]
#[path = "generated/fin.rs"]
mod forms;
pub use forms::*;
