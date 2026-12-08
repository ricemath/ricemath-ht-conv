//! Boundary tests for the guard of `gnielinski_nusselt`: the result is `NoValue` whenever the
//! numerator or the denominator is not positive, including the case where both are negative and
//! the quotient would be positive. The `&&` to `||` change of that guard is equivalent (see
//! `docs/mutants/8-internal-turbulent-enclosure.md`); these tests pin the user-visible status.

use ricemath_ht_conv::{Error, gnielinski_nusselt};

#[test]
fn gnielinski_negative_numerator_and_denominator_gives_no_value_f64() {
    // num = (1/8) (500 - 1000) 0.01 < 0; den = 1 + 12.7 sqrt(1/8) (0.01^(2/3) - 1) < 0.
    let result = gnielinski_nusselt(500.0_f64, 0.01, 1.0);
    assert!(
        matches!(result, Err(Error::NoValue { .. })),
        "expected NoValue, got {result:?}"
    );
}

#[test]
fn gnielinski_negative_numerator_and_denominator_gives_no_value_f32() {
    let result = gnielinski_nusselt(500.0_f32, 0.01, 1.0);
    assert!(
        matches!(result, Err(Error::NoValue { .. })),
        "expected NoValue, got {result:?}"
    );
}

#[test]
fn gnielinski_negative_numerator_positive_denominator_gives_no_value() {
    // re below 1000 with pr = 1: the numerator is negative and the denominator is 1.
    let result = gnielinski_nusselt(500.0_f64, 1.0, 0.04);
    assert!(matches!(result, Err(Error::NoValue { .. })));
}

#[test]
fn gnielinski_positive_numerator_negative_denominator_gives_no_value() {
    // re above 1000 with the negative denominator of the first test.
    let result = gnielinski_nusselt(5000.0_f64, 0.01, 1.0);
    assert!(matches!(result, Err(Error::NoValue { .. })));
}
