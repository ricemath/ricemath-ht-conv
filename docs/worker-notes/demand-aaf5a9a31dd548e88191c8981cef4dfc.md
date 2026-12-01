I read PLAN.md and the listed internal laminar module and tests, then implemented two polynomial correlations and hydraulic diameter.
I added focused direct Rust checks; cargo test --offline --test rectangular_duct passes all 3 tests.
The required oracle interpreter path does not exist, and the TSV files are only placeholders, not generated reference datasets.
The gate blocks at check_specs: it only reads tests/fixtures, while this row forbids modifying that directory and requires its own three function keys there.
Next: preserve scope, record the gate conflict and remaining fixture/test work, and report partial completion.
