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
- Reconcile every D4 grid, limit and tolerance with its exact criterion. Existing nineteen
  property targets pass; this is partial evidence. Retain missing numerical thresholds
  and unsupported discontinuities explicitly, including the unquantified plate comparison.
- Complete row-specific error-budget reconciliation for D2.22/D7.2. Taking the maximum
  declared k per function, or retaining an exploratory 64-eps cap, does not establish the
  permitted bound for every new assertion. Do not widen tolerances to obtain a pass.
- Complete typed C prototype/ABI verification for D5.1/D5.6. The passing inventory checks
  names, counts, version and kind constants; it does not compile every header signature.
- Add complete identical-input bit/error/flag parity for all present C, wasm, pure-Go,
  cgo, ctypes and pyo3 surfaces, plus batch and uncertainty where offered (D5.1-D5.16).
  Existing C, Node, Go/cgo and Python references are partial checks; 75 native pyo3
  error tests also pass, without establishing its full numerical parity. The wasm phase-change
  surface omits the zero-argument constant; retain that explicit surface exclusion.
- Complete the external Float implementation compile-fail probe (D1.21), uncertainty
  _u/_propagate pairing inventory (D1.31), per-module propagation checks (D4.32), and
  batch reversal/position requirements (D4.31).
- Repaired the repository-local D6 argument/property/example/arithmetic inventory:
  `tests/check_fn_docs.rs` rejects missing argument names and specified property locations;
  `docs/sverif/function-audit.md` records each declared, generated and macro numerical form.
  `document_inventory_and_printed_examples_are_current` rejects missing example output;
  `documented_examples_compile_and_run` and `tests/doc_examples.rs` execute examples.
  Generic bounds and callback names are excluded from the signature argument list,
  as proved by `generic_bounds_and_callback_names_are_not_arguments`. The nine phase-change
  uncertainty wrappers name their measured arguments and print computed outputs.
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
  enforces permitted core dependencies. Feature-mode/platform execution remains merge work.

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
