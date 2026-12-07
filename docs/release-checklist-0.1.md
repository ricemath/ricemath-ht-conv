# Release 0.1.0 checklist

## crates.io package

Output line of the gate step `crates.io package: file list and size`:

```text
crates.io package: 116 files, archive 383033 bytes
```

Extra paths of the `include` list in `Cargo.toml` (also in the tuple `EXTRA` of the gate step),
with the test that reads each:

| Extra path | Test that reads it |
|---|---|
| `/docs/guide/**` | `tests/doc_examples.rs` (`include_str!` of guide pages; `guide_index_covers_readme_tasks`, `readme_and_guide_links_resolve` read the folder) |
| `/docs/validation-report.json` | `tests/validation_report.rs` (`report_matches_file`) |
| `/docs/c-api.md`, `/docs/excel-xll.md`, `/docs/excel.md`, `/docs/go.md`, `/docs/matlab.md`, `/docs/perl.md`, `/docs/python.md`, `/docs/wasm.md` | `tests/doc_examples.rs` (`readme_and_guide_links_resolve`: link targets of `README.md`) |
| `/spec/annulus.yaml`, `/spec/cylinder_sphere.yaml`, `/spec/enclosure.yaml`, `/spec/flat_plate.yaml`, `/spec/horizontal_plate.yaml`, `/spec/internal_classic.yaml`, `/spec/internal_laminar.yaml`, `/spec/internal_turbulent.yaml`, `/spec/natural_external.yaml`, `/spec/tube_bank.yaml` | `tests/doc_examples.rs` (`readme_and_guide_links_resolve`: link targets of `README.md` and `docs/guide`) |
| `/python/tests/*.py` | `tests/sverif.rs` (`no_ignore_or_skip_controls_in_test_sources` scans `python/tests` and needs more than 50 files; `src` and `tests` give 47) |
| `/tools/lint/check_fn_docs.py` | `tests/check_fn_docs.rs` |
| `/tools/lint/check_lints.py` | `tests/check_lints.rs` |

Trusted publishing, owner steps after the first publish by hand:

1. crates.io: open the crate `ricemath-ht-conv`, then Settings, then Trusted Publishing. Add a
   GitHub publisher: repository `ricemath/ricemath-ht-conv-rust`, workflow `release.yml`,
   environment `crates-io`.
2. GitHub: in the repository settings, add the environment `crates-io` with required reviewers.
3. Remove `publish = false` from `Cargo.toml` in the change that makes the next version; then a
   pushed tag `v<version>` runs `.github/workflows/release.yml`.

Proof (run once, not a gate step). `cargo package --allow-dirty --offline` in the repository,
last line:

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.52s
```

Then `cargo test --offline` in a copy of `package/ricemath-ht-conv-0.1.0/` of the cargo target
folder, in a temporary folder outside the repository (exit status 0; the temporary folder was
removed after the run), last line:

```text
all doctests ran in 1.07s; merged doctests compilation took 0.86s
```
