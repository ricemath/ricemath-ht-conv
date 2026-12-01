# Notes: HTCONV-RELEASE-0-1-DRY-RUN

- Plan: write tests/release.rs first (VERSION and 31 README table lines), then fill README table from docs/validation-report.json, bump version in Cargo.toml, Cargo.lock, CITATION.cff, update CHANGELOG and PLAN status, write docs/release-checklist-0.1.md.
- Run tools/gate.sh last and record the result.
- Keep to the file set in the task; no src/, tools/, spec/ or existing tests/ edits.
