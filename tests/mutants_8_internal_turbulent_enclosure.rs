//! Kills the `&&` to `||` change in the guard of `gnielinski_nusselt`. Below `re = 1000` the
//! numerator is negative; with small `pr` and large `fd` the denominator is negative too, so
//! the quotient is positive. The real guard needs both parts positive and gives no value; the
//! changed guard would give a positive Nusselt number.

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
