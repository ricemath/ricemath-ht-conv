//! Tests of the batch functions: each lane has the bits or the error of the scalar function.

use ricemath_ht_conv::natural_external::richardson_number;
use ricemath_ht_conv::{
    BatchError, Error, Estimate, Float, batch_kernel, flat_plate_laminar_local_nusselt,
    flat_plate_laminar_local_nusselt_batch, petukhov_nusselt, petukhov_nusselt_batch,
    richardson_number_batch,
};

type Lane<T> = Result<Estimate<T>, Error>;
type Batch2<T> = fn(&[T], &[T], &mut [Lane<T>]) -> Result<(), BatchError>;

/// The numeric arguments of the fixture rows of one function (f64 or f32 file).
fn rows<T: Float>(function: &str, n_args: usize) -> Vec<Vec<T>> {
    let name = if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    };
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).expect("fixture file");
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|f| f[0] == function)
        .map(|f| {
            f[2..2 + n_args]
                .iter()
                .map(|s| T::from_f64(s.parse().expect("number")))
                .collect()
        })
        .collect()
}

fn same<T: Float>(a: &Lane<T>, b: &Lane<T>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => {
            x.value.to_f64().to_bits() == y.value.to_f64().to_bits()
                && x.out_of_range == y.out_of_range
        }
        (Err(x), Err(y)) => x == y,
        _ => false,
    }
}

fn blank<T: Float>(n: usize) -> Vec<Lane<T>> {
    vec![
        Err(Error::NoValue {
            reason: "unwritten"
        });
        n
    ]
}

/// Inputs of `n` lanes: a pattern of valid values with a NaN, an infinity and an invalid lane.
fn grid<T: Float>(n: usize, lo: f64, step: f64) -> Vec<T> {
    (0..n)
        .map(|i| T::from_f64(lo + step * f64::from(u32::try_from(i % 37).unwrap())))
        .collect()
}

fn check2<T: Float>(batch: Batch2<T>, scalar: fn(T, T) -> Lane<T>, a: &[T], b: &[T]) {
    let mut out = blank::<T>(a.len());
    batch(a, b, &mut out).unwrap();
    for i in 0..a.len() {
        assert!(same(&out[i], &scalar(a[i], b[i])), "lane {i}");
    }
}

fn check_all<T: Float>() {
    // Fixture rows.
    for (name, n) in [
        ("flat_plate_laminar_local_nusselt", 2),
        ("petukhov_nusselt", 3),
    ] {
        let r = rows::<T>(name, n);
        assert!(!r.is_empty(), "{name}: no rows");
        let col = |k: usize| r.iter().map(|x| x[k]).collect::<Vec<T>>();
        if n == 2 {
            check2(
                flat_plate_laminar_local_nusselt_batch,
                flat_plate_laminar_local_nusselt,
                &col(0),
                &col(1),
            );
        } else {
            let mut out = blank::<T>(r.len());
            petukhov_nusselt_batch(&col(0), &col(1), &col(2), &mut out).unwrap();
            for (i, x) in r.iter().enumerate() {
                assert!(
                    same(&out[i], &petukhov_nusselt(x[0], x[1], x[2])),
                    "row {i}"
                );
            }
        }
    }
    // Lane counts, with NaN, infinity and an invalid input in one lane each.
    for n in [0_usize, 1, 63, 64, 65, 200] {
        let mut a = grid::<T>(n, 1e4, 1e3);
        let mut b = grid::<T>(n, 0.7, 0.1);
        let c = grid::<T>(n, 0.01, 0.001);
        for (k, bad) in [f64::NAN, f64::INFINITY, -1.0].into_iter().enumerate() {
            if n > 0 {
                a[(k * 31 + 1) % n] = T::from_f64(bad);
            }
        }
        if n > 2 {
            b[2] = T::from_f64(f64::NAN);
        }
        check2(
            flat_plate_laminar_local_nusselt_batch,
            flat_plate_laminar_local_nusselt,
            &a,
            &b,
        );
        check2(richardson_number_batch, richardson_number, &a, &b);
        let mut out = blank::<T>(n);
        petukhov_nusselt_batch(&a, &b, &c, &mut out).unwrap();
        for i in 0..n {
            assert!(
                same(&out[i], &petukhov_nusselt(a[i], b[i], c[i])),
                "lane {i}"
            );
        }
    }
}

#[test]
fn lanes_equal_scalar_f64() {
    check_all::<f64>();
}

#[test]
fn lanes_equal_scalar_f32() {
    check_all::<f32>();
}

#[test]
fn wrong_lengths_error_and_write_nothing() {
    let a = [1e4_f64; 3];
    let mut out = blank::<f64>(3);
    let before = out.clone();
    let err = BatchError {
        expected: 3,
        found: 2,
    };
    assert_eq!(
        flat_plate_laminar_local_nusselt_batch(&a, &a[..2], &mut out),
        Err(err)
    );
    assert_eq!(richardson_number_batch(&a, &a[..2], &mut out), Err(err));
    assert_eq!(petukhov_nusselt_batch(&a, &a, &a[..2], &mut out), Err(err));
    assert_eq!(petukhov_nusselt_batch(&a, &a[..2], &a, &mut out), Err(err));
    assert_eq!(
        flat_plate_laminar_local_nusselt_batch(&a, &a, &mut out[..2]),
        Err(err)
    );
    assert_eq!(petukhov_nusselt_batch(&a, &a, &a, &mut out[..2]), Err(err));
    assert_eq!(richardson_number_batch(&a, &a, &mut out[..2]), Err(err));
    assert_eq!(out, before);
    assert_ne!(err.to_string(), "");
}

#[cfg(not(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64"))))]
#[test]
fn kernel_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}

/// With the feature, both kernels give the scalar bits; the hook forces the scalar kernel.
#[cfg(all(feature = "simd", target_arch = "x86_64", feature = "std"))]
#[test]
fn both_kernels_equal_scalar() {
    use ricemath_ht_conv::batch::force_scalar_kernel;
    force_scalar_kernel(false);
    let want = if std::is_x86_feature_detected!("avx2") {
        "avx2"
    } else {
        "scalar"
    };
    assert_eq!(batch_kernel(), want);
    check_all::<f64>();
    check_all::<f32>();
    force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    check_all::<f64>();
    check_all::<f32>();
    force_scalar_kernel(false);
}

/// On ARM64 with the feature, the NEON kernel and the scalar kernel give the same bits.
#[cfg(all(feature = "simd", target_arch = "aarch64"))]
#[test]
fn neon_kernel_equals_scalar() {
    use ricemath_ht_conv::batch::force_scalar_kernel;
    force_scalar_kernel(false);
    assert_eq!(batch_kernel(), "neon");
    check_all::<f64>();
    check_all::<f32>();
    force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    check_all::<f64>();
    check_all::<f32>();
    force_scalar_kernel(false);
}
