//! Dependency-free batch measurements and document checks. Run with the command in
//! docs/benchmarks.md. The Cargo test harness runs the measurements in release mode.

#[test]
fn benchmark_document_has_complete_table() -> Result<(), Box<dyn core::error::Error>> {
    let doc = std::fs::read_to_string("docs/benchmarks.md")?;
    assert!(doc.contains("| Function | Type | Elements | Scalar loop ns/element | Batch scalar ns/element | Batch selected ns/element | Kernel |"));
    let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| `")).collect();
    assert_eq!(rows.len(), 18);
    for function in [
        "flat_plate_laminar_local_nusselt_batch",
        "petukhov_nusselt_batch",
        "richardson_number_batch",
    ] {
        for kind in ["f32", "f64"] {
            for n in [64, 1_000, 100_000] {
                let prefix = format!("| `{function}` | {kind} | {n} |");
                let matches: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                assert_eq!(matches.len(), 1, "{prefix}");
                let row = matches.first().ok_or("missing measurement")?;
                let fields: Vec<_> = row.split('|').map(str::trim).collect();
                assert_eq!(fields.len(), 9);
                for field in fields.iter().skip(4).take(3) {
                    let value: f64 = field.parse()?;
                    assert!(value.is_finite() && value > 0.0);
                }
                assert!(matches!(fields.get(7), Some(&"avx2" | &"neon" | &"scalar")));
            }
        }
    }
    assert!(
        doc.contains("cargo test --offline --locked --release -j 2 --features simd --bench batch")
    );
    assert!(doc.contains("rustc ") && doc.contains("Processor family:"));
    let readme = std::fs::read_to_string("README.md")?;
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits as the scalar function"));
    Ok(())
}

use core::hint::black_box;
use core::time::Duration;
use ricemath_ht_conv::natural_external::richardson_number;
use ricemath_ht_conv::{BatchError, Error, Estimate, Float};
use std::io::{Write, stdout};
use std::time::Instant;

type Lane<T> = Result<Estimate<T>, Error>;
const FUNCTIONS: [&str; 3] = [
    "flat_plate_laminar_local_nusselt_batch",
    "petukhov_nusselt_batch",
    "richardson_number_batch",
];

fn force_scalar(on: bool) {
    #[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
    ricemath_ht_conv::batch::force_scalar_kernel(on);
    black_box(on);
}

fn run<T: Float>(
    function: usize,
    scalar: bool,
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Lane<T>],
) -> Result<(), BatchError> {
    use ricemath_ht_conv::{
        flat_plate_laminar_local_nusselt, flat_plate_laminar_local_nusselt_batch, petukhov_nusselt,
        petukhov_nusselt_batch, richardson_number_batch,
    };
    if scalar {
        match function {
            0 => {
                for ((x, y), o) in a.iter().zip(b).zip(out) {
                    *o = flat_plate_laminar_local_nusselt(*x, *y);
                }
            }
            1 => {
                for (((x, y), z), o) in a.iter().zip(b).zip(c).zip(out) {
                    *o = petukhov_nusselt(*x, *y, *z);
                }
            }
            _ => {
                for ((x, y), o) in a.iter().zip(b).zip(out) {
                    *o = richardson_number(*x, *y);
                }
            }
        }
        Ok(())
    } else {
        match function {
            0 => flat_plate_laminar_local_nusselt_batch(a, b, out),
            1 => petukhov_nusselt_batch(a, b, c, out),
            _ => richardson_number_batch(a, b, out),
        }
    }
}

fn median_time(
    n: u32,
    mut call: impl FnMut() -> Result<(), BatchError>,
) -> Result<f64, BatchError> {
    call()?; // Warm the input and output buffers before measurement.
    let mut samples = [0.0_f64; 5];
    for sample in &mut samples {
        let start = Instant::now();
        let mut repeats = 0_u32;
        loop {
            call()?;
            repeats += 1;
            if start.elapsed() >= Duration::from_millis(10) {
                break;
            }
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(repeats) / f64::from(n);
    }
    samples.sort_by(f64::total_cmp);
    Ok(samples.into_iter().nth(2).unwrap_or_default())
}

fn measure<T: Float>(kind: &str) -> Result<(), Box<dyn core::error::Error>> {
    let mut output = stdout().lock();
    for (function, name) in FUNCTIONS.into_iter().enumerate() {
        for n in [64_u32, 1_000, 100_000] {
            let a: Vec<_> = (0..n)
                .map(|i| T::from_f64(1e4 + f64::from(i % 37) * 1e3))
                .collect();
            let b: Vec<_> = (0..n)
                .map(|i| T::from_f64(0.7 + f64::from(i % 19) * 0.1))
                .collect();
            let c = vec![T::from_f64(0.018); a.len()];
            let mut out = vec![
                Err(Error::NoValue {
                    reason: "unwritten"
                });
                a.len()
            ];
            run(function, true, &a, &b, &c, &mut out)?;
            let reference = out.clone();
            let mut times = Vec::new();
            let mut kernel = "scalar";
            for mode in 0..3 {
                force_scalar(mode == 1);
                times.push(median_time(n, || {
                    run(
                        function,
                        mode == 0,
                        black_box(&a),
                        black_box(&b),
                        black_box(&c),
                        black_box(&mut out),
                    )?;
                    black_box(&out);
                    Ok(())
                })?);
                for (actual, expected) in out.iter().zip(&reference) {
                    match (actual, expected) {
                        (Ok(x), Ok(y)) => {
                            assert_eq!(x.value.to_f64().to_bits(), y.value.to_f64().to_bits());
                            assert_eq!(x.out_of_range, y.out_of_range);
                        }
                        _ => assert_eq!(actual, expected),
                    }
                }
                if mode == 2 && function == 2 {
                    kernel = ricemath_ht_conv::batch_kernel();
                }
            }
            if let [scalar, batch, selected] = times.as_slice() {
                writeln!(
                    output,
                    "| `{name}` | {kind} | {n} | {scalar:.3} | {batch:.3} | {selected:.3} | {kernel} |"
                )?;
            }
        }
    }
    force_scalar(false);
    Ok(())
}

#[test]
fn measure_batches() -> Result<(), Box<dyn core::error::Error>> {
    measure::<f32>("f32")?;
    measure::<f64>("f64")
}
