# Open verification work after the independent recheck

Date: 2026-12-31. Assessed base: ee77cbd8247f2fe945d8b0419710375181511334.
Current grade: B. F1 remains open; F2, F3, F4 and F5 are closed for their reported defects.
The authoritative statement table and executable evidence are in
[report.md](report.md#independent-recheck-after-the-final-repairs-2026-12-31).
Earlier repair labels do not establish a pass. No library repair belongs to this recheck.

## F1: repository-local audits (grade B)

- Complete the formula-branch-to-fresh-input matrix for D2.1-D2.19. Existing 398 independent
  points replay and regenerate exactly, but branch completeness is not enumerated.
- Establish D2.20 tuple exclusion against every generated extension/data file in both types.
  The generator excludes main-fixture tuples; appended extension and new-family rows do
  not pass through an exhaustive exclusion check.
- Map D3 endpoints, neighbouring floats, first-invalid arguments, table knots and limits
  to every relevant function and type. Existing probes pass, but some assert only
  finite-or-error outcomes rather than the exact required result, flag or O bound.
  Include the admissible negative inclination angle and every uncertainty jump/slope case.
- D4 tolerance audit repaired for explicit spec limits and randomized-law propagation:
  Package execution repaired: the bound guards and row replay now run in native Rust.
  `assertion_audit::reviewed_tests_need_no_external_executable` reruns all six
  reported failures with empty PATH; each runs and passes. The unpacked package's
  focused `tests/sverif.rs` and `tests/properties.rs` tests also pass. Generated
  validation excerpts preserve the spec text omitted from the archive; originals
  are compared when present, and the repository auditor rejects stale excerpts.
  `tools/gate.d/21-sverif-assertion-bounds.sh` runs that auditor and its negative
  controls during merge validation. No tolerance or data value changed.
  `mw-test --full tests/sverif.rs tests/properties.rs` passes the assertion inventory,
  widening negative controls and tighter gamma_n randomized checks. Checker complexity
  and optional-match access repaired: `ruff check --select C901
  tools/sverif/assertion_bounds.py` and `pyright tools/sverif/assertion_bounds.py`
  pass after extracting balanced scanning and explicit threshold resolution. Full Ruff
  compliance repaired with typed signatures, split assertions and named exception
  messages: `ruff check --config tools/lint/ruff-baseline.toml tools tests` passes
  without new exceptions or changes to bounds. The command
  `python3 -I tools/sverif/assertion_bounds.py` lists assertions, source references,
  used bounds, typed epsilon and scales. D4.15 remains `no threshold in the spec`.
  The inventory preserves assertions without numerical thresholds; it does not certify
  every D4 grid/limit or supply missing independent propagation for those assertions.
  Remaining implementation: interpret each original test's bound expression against
  its own row/header and derive input-specific O or independently justified rounding
  bounds for all D4 identities; the mirror's minimum k is not a uniform error proof.
- D2.22/D7.2 extension-row replay repaired: the two
  `bounds::extension_rows_use_their_own_bound_f64`/`_f32` tests use each actual row's
  k and scale, header-relative bound or absolute bound. No function maximum remains.
  Every fresh row without its own bound is named in the tool's listing; its tightened
  conservative probe is explicitly exploratory, not a row-specific certification.
  Retained data/spec conflict: both `tests/data/mixed_convection*.tsv:227` declare
  Richardson `(gr=0,re=1)` equal to zero with absolute bound
  `9.9999999999999998e-13`; the positive-result spec requires `NoValue`.
  Error/bound is undefined (no numerical result). The ignored F1 probe
  `bounds::richardson_zero_data_conflicts_with_positive_result_spec` still fails
  explicitly. Generated data/generator repair is outside this task's file list;
  no tolerance was widened. Details and the propagation derivation: `bounds.md`.
- Complete typed C prototype/ABI verification for D5.1/D5.6. The passing inventory checks
  names, counts, version and kind constants; it does not compile every header signature.
- Add complete identical-input bit/error/flag parity for all present C, wasm, pure-Go,
  cgo, ctypes and pyo3 surfaces, plus batch and uncertainty where offered (D5.1-D5.16).
  Existing C, Node, Go/cgo and Python references are partial checks; 75 native pyo3
  error tests also pass, without establishing its full numerical parity. The wasm phase-change
  surface omits the zero-argument constant; retain that explicit surface exclusion.
- repaired: the external Float implementation compile-fail probe (D1.21), uncertainty
  _u/_propagate pairing inventory (D1.31), per-module propagation checks (D4.32, D2.34), and
  batch reversal/position requirements (D4.31). Evidence: `cargo test --doc float`
  (compile_fail example at `Float`); `cargo test --test sverif_pairs`
  (`u_and_propagate_names_pair`, `matrix_cases_each_module`, `batch_bits_and_reverse_order`);
  `cargo test --test sverif fresh_uncertainty` (ten module rows from
  `tools/sverif/fresh_points.py`). The compile_fail example proves a refusal, not the exact
  reason; the seal itself is the private `Sealed` supertrait.
- Repaired the repository-local D6 argument/property/example/arithmetic inventory:
  `tests/check_fn_docs.rs` rejects missing argument names and specified property locations;
  `docs/sverif/function-audit.md` records each declared, generated and macro numerical form.
  `document_inventory_and_printed_examples_are_current` rejects missing example output;
  `documented_examples_compile_and_run` and `tests/doc_examples.rs` execute examples.
  Generic bounds and callback names are excluded from the signature argument list,
  as proved by `generic_bounds_and_callback_names_are_not_arguments`. The nine phase-change
  uncertainty wrappers name their measured arguments and print computed outputs.
  The nine merged `_propagate` wrappers also name `values`, `std_devs` and `correlation`,
  inherit the plain argument units/domains, and print their computed outputs.
  `phase_change_propagation_audit_records_full_gradient_arithmetic` distinguishes
  their forward-differentiation and analytic full-gradient contracts.
  Warnings-as-errors `cargo doc --offline --locked -j 2 --no-deps
  -p ricemath-ht-conv` passes with `RUSTDOCFLAGS='-D warnings'`; SI unit brackets are quoted.
  `phase_change_uncertainty_audit_distinguishes_slope_methods` verifies that the inventory
  distinguishes their six numerical-slope and three analytic-slope arithmetic contracts.
  Existing citation
  locators are retained only as already recorded; external accuracy remains limited below.
- Repaired D7.1/D7.9 generator/header/route audits: `tools/check_fixtures.py` validates
  every extension and main-fixture TSV header;
  `rejects_removed_generator_and_each_metadata_field`,
  `every_new_family_rejects_a_removed_generator_line` and
  `main_fixture_metadata_is_checked_too` prove rejection; `spec_validation_routes_name_existing_tests` reads every spec at run time.
  All 23 TSV data files retain every noncomment line compared with the assigned base.
  Metadata-only migration retains historical dependency versions for ht-dependent files.
  D7.5/D7.8 gate steps are named in `dod.md`; `tools/gate.d/45-document-audit.sh`
  enforces permitted core dependencies. Its failure propagation is repaired with `set -eu`:
  `core_dependency_policy_failure_cannot_be_hidden_by_inventory_success` rejects an
  unapproved manifest even when the inventory command would succeed. Focused
  `mw-test --full tests/check_fn_docs.rs tests/doc_examples.rs tests/phase_change_uncertain.rs
  tests/sverif_pairs.rs` passes with default features and with `--no-default-features`.
  Full-gate/platform execution remains merge work.

## F1: permitted-evidence limits (grade B)

D1.24 and D2.21 cannot be certified from the supplied offline evidence. ht is absent;
all 398 fresh route X cells remain empty. External origin, table values, ranges and
locators in D2.22/D6.4/D6.6 also require permitted evidence, not a second spec evaluation.
Do not use paid standards, denied code, invented locators or incompatible-licence sources.
A supplied public academic paper, government publication or compatible upstream work
must satisfy the provenance rules before it can close these limits. Local branch,
endpoint, tolerance and documentation audits remain open independently of this limit.

## Merge validation

The worker instruction prohibits tools/gate.sh and any whole-gate command. The factory
must run the declared gate and establish exit 0 with final line GATE GREEN for acceptance
criterion 3 and D7.7. This unrun gate is not a failed run or a reason to invent a pass.
No push, publication, tag, service change, board read or Petri-net change occurred.
