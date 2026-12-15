//! Boundary tests for `hollands_horizontal_enclosure_nusselt`: at `ra = 1708` the result is
//! exactly 1 (conduction only), and at `ra = 5830` it is the first-term value only.

use ricemath_ht_conv::hollands_horizontal_enclosure_nusselt;

#[test]
fn conduction_limit_gives_exactly_one() {
    let nu = hollands_horizontal_enclosure_nusselt(1708.0_f64).unwrap();
    assert_eq!(nu.value, 1.0);
    let nu = hollands_horizontal_enclosure_nusselt(1708.0_f32).unwrap();
    assert_eq!(nu.value, 1.0_f32);
}

#[test]
fn second_term_starts_at_5830() {
    let at = hollands_horizontal_enclosure_nusselt(5830.0_f64)
        .unwrap()
        .value;
    let above = hollands_horizontal_enclosure_nusselt(5831.0_f64)
        .unwrap()
        .value;
    assert!(at > 1.0 && above > at);
    // 1 + 1.44 (1 - 1708/5830): the cube-root term is exactly zero here.
    assert!((at - (1.0 + 1.44 * (1.0 - 1708.0 / 5830.0))).abs() < 1e-12);
}
