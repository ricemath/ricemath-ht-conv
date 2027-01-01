I will inspect the repository plan and the retained endpoint implementation.
I will fix the two reported redundant conversions without changing endpoint expectations.
I will run focused checks through mw-test and record their evidence; the merge tests run the gate.
Replaced both reported conversions with NumPy scalar extraction, preserving mpmath compatibility for both types. The initial mw-test selection of a Python tool collected no tests; next I will select the Rust endpoint target explicitly.
Both reported Refurb findings are gone and Pyright reports zero errors. Regeneration is running. mw-test rejects cargo-style selectors, so focused runs now use the named Rust test files; Ruff will use the repository lint configuration.
Regeneration completed: 5048 cases, identical SHA-256 before and after. Repository-configured Ruff check and format pass; Refurb is clean and Pyright reports zero errors. The Rust mw-test wrapper fails before execution because Cargo rejects --collect-only; merge validation must run the endpoint tests and retained regressions.
Complete: fixed both Refurb findings, added the changelog entry, and documented exact regeneration/lint evidence plus the Rust runner failure in the F1 followup. No generated expectations changed. Full gate remains reserved for merge validation.
