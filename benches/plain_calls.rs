//! Dependency-free time per call of the three most used scalar functions. Run with the command in
//! docs/benchmarks.md. The Cargo test harness runs the measurement in release mode.

use core::hint::black_box;
use ricemath_ht_conv::internal_turbulent::{dittus_boelter_nusselt, gnielinski_nusselt};
use ricemath_ht_conv::{Float, HeatFlow, flat_plate::flat_plate_laminar_local_nusselt};
use std::io::{Write, stdout};
use std::time::Instant;

const CALLS: usize = 200_000;
const CALLS_F64: f64 = 200_000.0;
const SAMPLES: usize = 5;

/// Median ns per call over `SAMPLES` samples of `CALLS` calls. The inputs change on each call so
/// that the compiler cannot hoist the call out of the loop.
fn time_per_call<T: Float>(call: impl Fn(T, T) -> T) -> f64 {
    let mut samples = [0.0_f64; SAMPLES];
    for sample in &mut samples {
        let start = Instant::now();
        let mut sum = 0.0_f64;
        for i in 0..CALLS {
            let step = f64::from(u32::try_from(i % 1000).unwrap_or(0));
            let re = T::from_f64(1.0e4 + step * 10.0);
            let pr = T::from_f64(0.7 + step * 0.005);
            sum += call(black_box(re), black_box(pr)).to_f64();
        }
        black_box(sum);
        *sample = start.elapsed().as_secs_f64() * 1.0e9 / CALLS_F64;
    }
    samples.sort_by(f64::total_cmp);
    samples.get(SAMPLES / 2).copied().unwrap_or(f64::NAN)
}

fn report<T: Float>(kind: &str, out: &mut impl Write) -> std::io::Result<()> {
    let zero = T::from_f64(0.0);
    let flat = time_per_call::<T>(|re, pr| {
        flat_plate_laminar_local_nusselt(re, pr).map_or(zero, |e| e.value)
    });
    let dittus = time_per_call::<T>(|re, pr| {
        dittus_boelter_nusselt(re, pr, HeatFlow::ToFluid).map_or(zero, |e| e.value)
    });
    let gnielinski = time_per_call::<T>(|re, pr| {
        gnielinski_nusselt(re, pr, T::from_f64(0.02)).map_or(zero, |e| e.value)
    });
    writeln!(
        out,
        "| flat_plate_laminar_local_nusselt | {kind} | {flat:.3} |"
    )?;
    writeln!(out, "| dittus_boelter_nusselt | {kind} | {dittus:.3} |")?;
    writeln!(out, "| gnielinski_nusselt | {kind} | {gnielinski:.3} |")?;
    assert!(flat > 0.0 && dittus > 0.0 && gnielinski > 0.0);
    Ok(())
}

#[test]
fn plain_call_times() -> std::io::Result<()> {
    let mut out = stdout();
    writeln!(out, "| Function | Type | ns/call |")?;
    report::<f64>("f64", &mut out)?;
    report::<f32>("f32", &mut out)
}

#[test]
fn benchmark_document_has_plain_call_table() -> Result<(), Box<dyn core::error::Error>> {
    let doc = std::fs::read_to_string("docs/benchmarks.md")?;
    assert!(doc.contains("--bench plain_calls"));
    for function in [
        "flat_plate_laminar_local_nusselt",
        "dittus_boelter_nusselt",
        "gnielinski_nusselt",
    ] {
        for kind in ["f32", "f64"] {
            let prefix = format!("| {function} | {kind} | ");
            let row = doc
                .lines()
                .find(|l| l.starts_with(&prefix))
                .ok_or("missing row")?;
            let cell = row
                .trim_end_matches('|')
                .trim()
                .rsplit('|')
                .next()
                .ok_or("no cell")?;
            let value: f64 = cell.trim().parse()?;
            assert!(value.is_finite() && value > 0.0);
        }
    }
    Ok(())
}
