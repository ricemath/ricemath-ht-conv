Resolve the retained sverif package-test review findings without weakening branch or tuple checks.
Read repository rules and existing verification design, then add a focused regression before the fix.
Keep runtime package tests independent of Python while preserving generator validation in focused checks.
Run focused tests through mw-test; the full gate is reserved for merge tests.

Review failure confirmed in source: two sverif tests launch Python, unavailable in packaged test PATH. mw-test requires --full here because affected selection sends a Python option to cargo.

Added a regression that runs both retained tests with empty PATH. Implementing package-safe Rust replay and preserving Python validation as a repository gate step.

The empty-PATH regression failed on the original Python subprocess, as expected. Added Rust tuple decoding and generated spec metadata; retained Python checks now have their own gate part.

Generated 172 branch identities and 72 function argument schemas from specs. Fixed a strict Rust qualification lint; focused replay and clippy are running.

Focused suite found the positive-control input overflowed to an existing f32 infinity fixture; replace that control with a finite off-grid tuple. Clippy also requires core::iter.

All 35 sverif tests pass in 5.07 s, including empty-PATH replay. Focused clippy and lint-standard checks pass; checking the unpacked crate next.

Repository replay and strict checks pass. The first package probe nested under target hit Cargo workspace discovery; retry uses a separate temporary extraction, matching gate isolation. Checking deterministic regeneration too.

Completed: checkout sverif 35/35, unpacked crate sverif 35/35 (6.46 s), empty-PATH regression passes, clippy and lint standard pass, and all generated tables reproduce byte for byte. Full gate remains reserved for merge tests. Shellcheck is unavailable; the new gate part passes bash syntax validation.
