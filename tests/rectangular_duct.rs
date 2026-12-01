//! Tests for fully developed rectangular duct correlations.

use ricemath_ht_conv::Error;
use ricemath_ht_conv::internal_laminar::{
    rectangular_hydraulic_diameter, shah_london_rectangular_nusselt_h1,
    shah_london_rectangular_nusselt_t,
};

#[test]
fn correlations_at_square_duct() {
    let t = shah_london_rectangular_nusselt_t(1.0_f64).unwrap();
    let h = shah_london_rectangular_nusselt_h1(1.0_f64).unwrap();
    assert!((t.value - 2.98).abs() < 0.01);
    assert!((h.value - 3.61).abs() < 0.01);
    assert!(t.in_range() && h.in_range());
}

#[test]
fn aspect_endpoints_and_errors() {
    assert_eq!(
        shah_london_rectangular_nusselt_t(0.0_f64).unwrap().value,
        7.541
    );
    assert_eq!(
        shah_london_rectangular_nusselt_h1(0.0_f64).unwrap().value,
        8.235
    );
    for result in [
        shah_london_rectangular_nusselt_t(-0.1),
        shah_london_rectangular_nusselt_t(1.1),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput { name: "aspect", .. })
        ));
    }
}

#[test]
fn hydraulic_diameter_is_symmetric_and_equal_for_square() {
    assert_eq!(rectangular_hydraulic_diameter(2.0_f64, 2.0).unwrap(), 2.0);
    assert_eq!(
        rectangular_hydraulic_diameter(2.0_f64, 4.0).unwrap(),
        rectangular_hydraulic_diameter(4.0, 2.0).unwrap()
    );
}
