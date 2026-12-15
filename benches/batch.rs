//! Dependency-free batch measurements and document checks. Run with the command in
//! docs/benchmarks.md. The Cargo test harness runs the measurements in release mode.

#[test]
fn benchmark_document_has_complete_table() -> Result<(), Box<dyn std::error::Error>> {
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
    assert!(doc.contains("cargo test --offline --locked --release -j 2 --features simd --bench batch"));
    assert!(doc.contains("rustc ") && doc.contains("Processor family:"));
    let readme = std::fs::read_to_string("README.md")?;
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits as the scalar function"));
    Ok(())
}
