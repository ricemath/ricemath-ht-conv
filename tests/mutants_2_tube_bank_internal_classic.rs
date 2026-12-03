//! Tests that pin the boundary behaviour of the Zukauskas row correction: at a tabulated row
//! count the factor is exactly the tabulated factor, with no rounding from interpolating the
//! previous interval up to its end.

use ricemath_ht_conv::tube_bank::zukauskas_row_correction;
use ricemath_ht_conv::TubeLayout;

const ALIGNED: [(u32, f64); 10] = [
    (1, 0.70),
    (2, 0.80),
    (3, 0.86),
    (4, 0.90),
    (5, 0.92),
    (7, 0.95),
    (10, 0.97),
    (13, 0.98),
    (16, 0.99),
    (20, 1.0),
];

const STAGGERED: [(u32, f64); 10] = [
    (1, 0.64),
    (2, 0.76),
    (3, 0.84),
    (4, 0.89),
    (5, 0.92),
    (7, 0.95),
    (10, 0.97),
    (13, 0.98),
    (16, 0.99),
    (20, 1.0),
];

#[test]
fn row_correction_is_exact_at_every_tabulated_row_f64() {
    for (layout, table) in [
        (TubeLayout::Aligned, &ALIGNED),
        (TubeLayout::Staggered, &STAGGERED),
    ] {
        for &(rows, factor) in table {
            let got = zukauskas_row_correction::<f64>(layout, rows).unwrap();
            assert_eq!(got.value.to_bits(), factor.to_bits(), "rows {rows}");
        }
    }
}

#[test]
fn row_correction_is_exact_at_every_tabulated_row_f32() {
    for (layout, table) in [
        (TubeLayout::Aligned, &ALIGNED),
        (TubeLayout::Staggered, &STAGGERED),
    ] {
        for &(rows, factor) in table {
            let got = zukauskas_row_correction::<f32>(layout, rows).unwrap();
            #[expect(clippy::cast_possible_truncation, reason = "table value to f32")]
            let want = factor as f32;
            assert_eq!(got.value.to_bits(), want.to_bits(), "rows {rows}");
        }
    }
}
