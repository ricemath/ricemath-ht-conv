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
- D3 endpoints, neighbouring floats, first-invalid arguments, table knots, limits and
  uncertainty jump/slope cases: repaired by `tools/sverif/endpoints.py` and its generated
  table. `tests/sverif.rs::endpoints::exact_endpoint_outcomes` and `_f32` replay exact errors,
  flags and bounded values; `spec_endpoint_inventory` reads specs at runtime and
  `removed_function_is_named` rejects every function deletion. Negative inclination is tested.
  The retained zero-underflow regression uses actual underflow inputs in both types;
  `flat_plate::mutation_tests::unheated_factor_preserves_subnormal` checks the exact
  positive subnormal that log/expm1 preserves. The focused library and endpoint tests pass.
  The retained `phase_change_uncertain::domain_errors_edges_and_range_warnings` regression
  now checks no warning and zero slope at angle zero, and `NearLimit` at either signed
  angular limit. Both typed endpoint replays cover these three uncertainty cases from
  the generated table; zero remains an interior point of the permitted angle domain.
  The two scalar boundary type errors are repaired: `pyright tools/sverif/endpoints.py`
  reports zero errors, and `python3 -I tools/sverif/endpoints.py` regenerates all 5048
  cases without changing the table. The five `endpoints::` tests pass, including the
  runtime inventory and function-removal check; repository-configured Ruff checks pass.
  The two retained Refurb FURB123 findings are repaired with NumPy scalar extraction;
  `refurb tools/sverif/endpoints.py` reports no findings and Pyright reports zero errors.
  Regenerating the 5048 cases preserves the table's SHA-256 exactly. In the latest
  attempt, `mw-test tests/sverif.rs` and `mw-test tests/phase_change_uncertain.rs`
  cannot execute their Rust tests: the wrapper passes unsupported `--collect-only`
  to Cargo. Merge validation must rerun the named endpoint tests and retained
  regressions; this attempt does not claim a Rust test or gate pass.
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
- repaired: the external Float implementation compile-fail probe (D1.21), uncertainty
  _u/_propagate pairing inventory (D1.31), per-module propagation checks (D4.32, D2.34), and
  batch reversal/position requirements (D4.31). Evidence: `cargo test --doc float`
  (compile_fail example at `Float`); `cargo test --test sverif_pairs`
  (`u_and_propagate_names_pair`, `matrix_cases_each_module`, `batch_bits_and_reverse_order`);
  `cargo test --test sverif fresh_uncertainty` (ten module rows from
  `tools/sverif/fresh_points.py`). The compile_fail example proves a refusal, not the exact
  reason; the seal itself is the private `Sealed` supertrait.
- Audit every documentation argument, property-evaluation location, example, citation
  and arithmetic-policy statement (D6). Presence and link checks pass; semantic coverage
  remains incomplete. F3 paragraph absence and F4 stale scope are independently closed.
- Complete generator/header/route audits (D7.1/D7.9) and the platform/no_std/dependency
  checks reserved for merge validation (D7.5/D7.8). No fixture is changed here.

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
