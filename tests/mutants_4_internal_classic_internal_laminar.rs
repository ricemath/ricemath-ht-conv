//! Regression tests for the Shah entry-mean piece boundary.

use ricemath_ht_conv::internal_laminar::shah_entry_mean_nusselt_t;

/// Given reciprocal Graetz number 0.03, when evaluated with its neighbors,
/// then the boundary belongs to the fully developed piece above the entry piece.
#[test]
fn shah_boundary_uses_fully_developed_piece_f64() {
    let gz = 1.0 / 0.03_f64;
    assert_eq!((1.0 / gz).to_bits(), 0.03_f64.to_bits());
    let below = shah_entry_mean_nusselt_t(1.0, 1.0, gz.next_up()).unwrap();
    let at = shah_entry_mean_nusselt_t(1.0, 1.0, gz).unwrap();
    let above = shah_entry_mean_nusselt_t(1.0, 1.0, gz.next_down()).unwrap();
    // The documented jump at x = 0.03 is upward as x increases.
    assert!(at.value > below.value);
    assert!(at.value >= above.value);
    assert_eq!(at.out_of_range, None);
    assert_eq!(below.out_of_range, None);
    assert_eq!(above.out_of_range, None);
}

/// Given reciprocal Graetz number 0.03 in f32, when evaluated with its neighbors,
/// then rounding still assigns the boundary to the fully developed piece.
#[test]
fn shah_boundary_uses_fully_developed_piece_f32() {
    let gz = 1.0 / 0.03_f32;
    assert_eq!((1.0 / gz).to_bits(), 0.03_f32.to_bits());
    let below = shah_entry_mean_nusselt_t(1.0, 1.0, gz.next_up()).unwrap();
    let at = shah_entry_mean_nusselt_t(1.0, 1.0, gz).unwrap();
    let above = shah_entry_mean_nusselt_t(1.0, 1.0, gz.next_down()).unwrap();
    assert!(at.value > below.value);
    assert!(at.value >= above.value);
    assert_eq!(at.out_of_range, None);
    assert_eq!(below.out_of_range, None);
    assert_eq!(above.out_of_range, None);
}
