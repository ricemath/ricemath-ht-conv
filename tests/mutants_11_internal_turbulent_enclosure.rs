//! Boundary tests for the Gnielinski correlation that earlier tests did not pin.

use ricemath_ht_conv::internal_turbulent::gnielinski_nusselt;

#[test]
fn gnielinski_rejects_re_at_one_thousand() {
    // The numerator is exactly zero: no valid Nusselt number.
    assert!(gnielinski_nusselt(1000.0_f64, 1.0, 0.03).is_err());
}

#[test]
fn gnielinski_rejects_re_below_one_thousand() {
    // A negative numerator over a positive denominator must not give a value.
    assert!(gnielinski_nusselt(500.0_f64, 1.0, 0.03).is_err());
}

#[test]
fn gnielinski_accepts_re_above_one_thousand() {
    let e = gnielinski_nusselt(5000.0_f64, 1.0, 0.03).unwrap();
    assert!(e.value > 0.0 && e.value.is_finite());
}
