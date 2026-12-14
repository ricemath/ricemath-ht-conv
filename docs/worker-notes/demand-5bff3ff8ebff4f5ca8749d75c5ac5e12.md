Implement the C archive release workflow and its user documentation within the authorized file set.
Read the repository plan, gate, C package, header, and existing workflows before implementation.
Start with a failing Rust contract test, then add pinned builds and tag-only release publication.
Run focused tests and the offline project gate; record outcomes and any remaining limitations here.
- 2026-12-14T18:30:31Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: capi/tests/c_release_workflow.rs, docs/worker-notes/demand-5bff3ff8ebff4f5ca8749d75c5ac5e12.md.
Read the required files and added contract tests first. The gate rejects retired macOS runners, so the workflow will use the existing native macos-15-intel and macos-15 runners.
Confirmed all three new tests fail before implementation. Added five-target archives, normalized archive metadata, native smoke checks, tag/version validation, checksum verification, and documentation; focused verification is next.
The focused contract tests pass. The first gate reached Clippy and rejected panic_any in the test helper; replaced it with the repository test style. Adding execution checks for packing and invalid release inputs before rerunning the gate.
