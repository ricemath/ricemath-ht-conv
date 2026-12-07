# demand-21cdead6 notes
Plan: audit D1-D4 statements in docs/sverif/dod.md, map each to a test/command in docs/sverif/report.md, add edge/property probes to tests/sverif.rs, keep SKIPPED with reasons where ht/upstream docs needed. Keep gate green.
turn5: reading signatures
turn7: writing probes in tests/sverif.rs (edge, first-error, neighbours, pole, colebrook, mixed NoValue, rows, rect)
turn13: fixed 3 probe assumptions (pole rounding, f32 underflow NoValue, limit tolerance)
turn16: probes pass + clippy; next report.md per-statement table
turn20: writing report table
turn22: report + followup written; waiting for gate
