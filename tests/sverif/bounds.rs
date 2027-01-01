//! Per-row replay: bounds are normalized by a standard-library-only source auditor.
use super::{Float, call};

fn replay<T: Float>() {
    let rows = super::rows::rows::<T>();
    let mut count = 0;
    for row in rows {
        let args: Vec<T> = row.args.iter().map(|&v| T::from_f64(v)).collect();
        let oracle = row.oracle;
        let bound = row.bound;
        if &row.name == "richardson_number" && oracle == 0.0 {
            assert!(
                matches!(
                    call::<T>(&row.name, &row.variant, &args).unwrap(),
                    Err(super::Error::NoValue { .. })
                ),
                "{}",
                row.id
            );
            continue;
        }
        let y = call::<T>(&row.name, &row.variant, &args)
            .unwrap()
            .unwrap_or_else(|e| {
                panic!(
                    "{} {} inputs={}: {e:?}",
                    row.id,
                    &row.name,
                    format!("{:?}", row.args)
                )
            })
            .value
            .to_f64();
        assert!(
            (y - oracle).abs() <= bound,
            "{} {} inputs={} got={y:e} oracle={oracle:e} bound={bound:e} error/bound={:e}",
            row.id,
            &row.name,
            format!("{:?}", row.args),
            (y - oracle).abs() / bound
        );
        count += 1;
    }
    assert!(count > 1000);
}

#[test]
fn extension_rows_use_their_own_bound_f64() {
    replay::<f64>();
}

#[test]
fn extension_rows_use_their_own_bound_f32() {
    replay::<f32>();
}

/// The intersection is only an extra probe for fresh inputs, never a row certificate.
pub(super) fn budgets<T: Float>() -> Vec<(String, String, f64)> {
    super::rows::rows::<T>()
        .into_iter()
        .map(|row| {
            let k = if row.oracle == 0.0 {
                64.0
            } else {
                row.bound / (T::EPSILON.to_f64() * row.oracle.abs())
            };
            (row.id, row.name, k)
        })
        .collect()
}

/// The data currently asks for zero while the spec requires a positive result.
#[test]
#[ignore = "F1: mixed_convection data declares zero Richardson values; positive-result spec requires NoValue"]
fn richardson_zero_data_conflicts_with_positive_result_spec() {
    let value = super::richardson_number(0.0_f64, 1.0).unwrap().value;
    assert_eq!(value, 0.0);
}
