//! The shared measured-value type of the number crate goes into the `_u` functions with no
//! conversion, and `Measured::from_fraction` gives an input with no uncertainty.

use ricemath_ht_conv::Fraction;
use ricemath_ht_conv::internal_classic::colburn_nusselt_u;

#[test]
fn shared_measured_goes_into_a_u_function() {
    let re: num_core::measured::Measured<f64> =
        num_core::measured::Measured::new(2.0e4, 200.0).unwrap();
    let pr = num_core::measured::Measured::exact(0.7);
    let shared = colburn_nusselt_u(re, pr).unwrap();
    let local = colburn_nusselt_u(
        ricemath_ht_conv::Measured::new(2.0e4_f64, 200.0).unwrap(),
        ricemath_ht_conv::Measured::exact(0.7),
    )
    .unwrap();
    assert_eq!(shared, local);
    assert!(shared.std_dev > 0.0);
}

#[test]
fn from_fraction_gives_an_exact_input() {
    let f = Fraction::new(7, 10).unwrap();
    let pr = ricemath_ht_conv::Measured::<f64>::from_fraction(f).unwrap();
    assert_eq!(pr.std_dev(), 0.0);
    let r = colburn_nusselt_u(ricemath_ht_conv::Measured::exact(2.0e4_f64), pr).unwrap();
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bad_std_dev_text_is_the_same() {
    let e = ricemath_ht_conv::UncertainError::from(
        ricemath_ht_conv::Measured::new(1.0_f64, -1.0).unwrap_err(),
    );
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
