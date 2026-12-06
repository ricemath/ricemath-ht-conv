//! Observable boundary contracts supporting the fifth mutation group's equivalence arguments.

use ricemath_ht_conv::internal_turbulent::{gnielinski_nusselt, petukhov_friction_factor};
use ricemath_ht_conv::{Error, Float, TubeLayout, tube_bank_max_velocity_ratio};

const NO_VALUE: Error = Error::NoValue {
    reason: "the correlation gives no finite value greater than 0 here",
};

fn gnielinski_sign_boundaries<T: Float>() {
    // Given Reynolds numbers on both sides of 1000 and Prandtl numbers making
    // either sign of denominator, when evaluated, then every invalid sign pair
    // returns the complete NoValue error, including zero and underflowed numerators.
    for (re, pr, fd) in [
        (500.0, 1.0, 8.0),
        (500.0, 0.01, 8.0),
        (1000.0, 1.0, 8.0),
        (1000.0, 0.01, 8.0),
        (2000.0, 0.01, 8.0),
    ] {
        assert_eq!(
            gnielinski_nusselt(T::from_f64(re), T::from_f64(pr), T::from_f64(fd)),
            Err(NO_VALUE)
        );
    }
    assert_eq!(
        gnielinski_nusselt(T::from_f64(2000.0), T::ONE, T::MIN_POSITIVE * T::EPSILON),
        Err(NO_VALUE)
    );
    // Given unit Prandtl and f/8 = 1, when Re = 1001, then Nu = 1 exactly.
    let positive = gnielinski_nusselt(T::from_f64(1001.0), T::ONE, T::from_f64(8.0)).unwrap();
    assert_eq!(positive.value.to_f64().to_bits(), 1.0_f64.to_bits());
    assert_eq!(positive.out_of_range, Some("re"));
}

#[test]
fn gnielinski_sign_boundaries_f64() {
    gnielinski_sign_boundaries::<f64>();
}

#[test]
fn gnielinski_sign_boundaries_f32() {
    gnielinski_sign_boundaries::<f32>();
}

#[test]
fn petukhov_nonpositive_base_has_the_same_error() {
    // Given Re <= 1, ln(Re) <= 0; when evaluated, then the negative base
    // must be rejected rather than becoming positive after squaring.
    for re in [f64::MIN_POSITIVE, 0.5, 1.0] {
        assert_eq!(petukhov_friction_factor(re), Err(NO_VALUE));
    }
    for re in [f32::MIN_POSITIVE, 0.5, 1.0] {
        assert_eq!(petukhov_friction_factor(re), Err(NO_VALUE));
    }
}

#[test]
fn staggered_equal_gaps_preserve_value_bits() {
    // Given pitches 4 and 1.5, the diagonal is exactly 2.5 (a 3:4:5 triangle).
    // When either gap is chosen, then the velocity ratio is exactly rounded 4/3.
    let value = tube_bank_max_velocity_ratio(TubeLayout::Staggered, 4.0_f64, 1.5).unwrap();
    assert_eq!(value.value.to_bits(), (4.0_f64 / 3.0).to_bits());
    assert!(value.in_range());
    let value = tube_bank_max_velocity_ratio(TubeLayout::Staggered, 4.0_f32, 1.5).unwrap();
    assert_eq!(value.value.to_bits(), (4.0_f32 / 3.0).to_bits());
    assert!(value.in_range());
}
