//! Regression tests for the Shah entry-mean piece boundary.

use ricemath_ht_conv::internal_laminar::shah_entry_mean_nusselt_t;

/// Given reciprocal Graetz number 0.03, when evaluated with its neighbors,
/// then the boundary belongs to the fully developed piece above the entry piece.
#[test]
fn shah_boundary_uses_fully_developed_piece_f64() {
    let gz = 1.0 / 0.03_f64;
    let higher_gz = f64::from_bits(gz.to_bits() + 1);
    let lower_gz = f64::from_bits(gz.to_bits() - 1);
    assert_eq!((1.0 / gz).to_bits(), 0.03_f64.to_bits());
    assert!(1.0 / higher_gz < 0.03);
    assert!(1.0 / lower_gz > 0.03);
    let below = shah_entry_mean_nusselt_t(1.0, 1.0, higher_gz).unwrap();
    let at = shah_entry_mean_nusselt_t(1.0, 1.0, gz).unwrap();
    let above = shah_entry_mean_nusselt_t(1.0, 1.0, lower_gz).unwrap();
    // The documented jump at x = 0.03 is upward as x increases.
    assert!(at.value > below.value);
    assert!(at.value >= above.value);
    assert_eq!(at.out_of_range, None);
    assert_eq!(below.out_of_range, None);
    assert_eq!(above.out_of_range, None);
}

/// Given adjacent f32 Graetz numbers straddling x = 0.03, when evaluated,
/// then the result jumps upward on entering the fully developed piece.
#[test]
fn shah_boundary_neighbors_straddle_jump_f32() {
    let gz = 1.0 / 0.03_f32;
    let lower_gz = f32::from_bits(gz.to_bits() - 1);
    assert!(1.0 / gz < 0.03);
    assert!(1.0 / lower_gz > 0.03);
    let below = shah_entry_mean_nusselt_t(1.0, 1.0, gz).unwrap();
    let above = shah_entry_mean_nusselt_t(1.0, 1.0, lower_gz).unwrap();
    assert!(above.value > below.value);
    assert_eq!(below.out_of_range, None);
    assert_eq!(above.out_of_range, None);
}
