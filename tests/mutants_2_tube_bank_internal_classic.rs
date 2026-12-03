//! Pins the Zukauskas row correction at every tabulated row count: the factor is exactly the
//! tabulated factor. Checked by hand against the `<` to `<=` change in `row_factor`: the result
//! is the same, so that change is listed as equivalent in `docs/mutants/`.

use ricemath_ht_conv::TubeLayout;
use ricemath_ht_conv::tube_bank::zukauskas_row_correction;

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
fn row_correction_is_exact_at_every_tabulated_row() {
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
