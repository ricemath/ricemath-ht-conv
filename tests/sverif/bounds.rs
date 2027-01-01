//! Per-row replay: bounds are normalized by a standard-library-only source auditor.
use super::{Float, call};

fn output(args: &[&str]) -> String {
    let result = std::process::Command::new("python3")
        .arg("-I")
        .arg("tools/sverif/assertion_bounds.py")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}

fn replay<T: Float>() {
    let kind = if T::MANTISSA_DIGITS == 24 {
        "f32"
    } else {
        "f64"
    };
    let rows = output(&["--rows", kind]);
    let mut count = 0;
    for line in rows.lines() {
        let f: Vec<_> = line.split('\t').collect();
        let args: Vec<T> = f[3]
            .split(';')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let oracle: f64 = f[4].parse().unwrap();
        let bound: f64 = f[5].parse().unwrap();
        // Independently verify the stream's k/epsilon/scale arithmetic in Rust.
        if let Some((k, rest)) = f[6].split_once(" * ") {
            if let Ok(k) = k.parse::<f64>() {
                let scale = if rest.ends_with("abs(o)") {
                    oracle.abs()
                } else {
                    rest.rsplit(" * ").next().unwrap().parse().unwrap()
                };
                let row_bound = if rest.starts_with("0x") {
                    k * T::EPSILON.to_f64() * scale
                } else {
                    k * scale
                };
                assert_eq!(row_bound.to_bits(), bound.to_bits(), "{}", f[0]);
            }
        }
        if f[1] == "richardson_number" && oracle == 0.0 {
            assert!(
                matches!(
                    call::<T>(f[1], f[2], &args).unwrap(),
                    Err(super::Error::NoValue { .. })
                ),
                "{}",
                f[0]
            );
            continue;
        }
        let y = call::<T>(f[1], f[2], &args)
            .unwrap()
            .unwrap_or_else(|e| panic!("{} {} inputs={}: {e:?}", f[0], f[1], f[3]))
            .value
            .to_f64();
        assert!(
            (y - oracle).abs() <= bound,
            "{} {} inputs={} got={y:e} oracle={oracle:e} bound={bound:e} error/bound={:e}",
            f[0],
            f[1],
            f[3],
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
    let kind = if T::MANTISSA_DIGITS == 24 {
        "f32"
    } else {
        "f64"
    };
    output(&["--rows", kind])
        .lines()
        .map(|line| {
            let f: Vec<_> = line.split('\t').collect();
            let oracle: f64 = f[4].parse().unwrap();
            let bound: f64 = f[5].parse().unwrap();
            let k = if oracle == 0.0 {
                64.0
            } else {
                bound / (T::EPSILON.to_f64() * oracle.abs())
            };
            (f[0].to_string(), f[1].to_string(), k)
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
