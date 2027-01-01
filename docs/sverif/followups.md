# Open verification work after the independent recheck

Date: 2026-12-31. Assessed base: ee77cbd8247f2fe945d8b0419710375181511334.
Current grade: B. F1 remains open; F2, F3, F4 and F5 are closed for their reported defects.
The authoritative statement table and executable evidence are in
[report.md](report.md#independent-recheck-after-the-final-repairs-2026-12-31).
Earlier repair labels do not establish a pass. No library repair belongs to this recheck.

## F1: repository-local audits (grade B)

- D2.1-D2.19 branch matrix repaired: `spec_branch_matrix_is_complete` in
  `tests/sverif.rs` checks `tests/sverif/generated/branches.tsv` against the nineteen
  spec files, including their explicitly referenced stub tables, then replays both
  types against independent 80-digit values. The matrix has 204 branch/type cases.
  Its 402 fresh points pass the shared tuple guard. The 41 separately named complete-set
  rows cover all 19 short row counts for each layout, the zero-argument constant,
  and the two zero-length single-input fin cases. Each complete set is counted from
  the spec domain and recomputed from the formula rather than fixture outputs.
- D2.20 tuple exclusion repaired: `fresh_tuple_exclusion_table` replays the generated
  table through the production guard (286 cases). `fixture_keys` indexes every
  numerical fixture/data TSV schema, normalizing type rounding, integer variants,
  fluid arguments and padding. All families, including extra and new-family rows,
  pass the same guard. `python3 -I tools/sverif/fresh_points.py --validate-tuples`
  exits 0. Collision cases stop with the complete rounded tuple and retained source.
- D2.23 branch-reference coverage repaired: every point records the 80-digit formula
  value at exact f32 inputs and its direct nearest-even f32 rounding.
  `branch_coefficients_f32_round_once` compares coefficient correlations in the matrix
  bit for bit; Colebrook iteration and coefficient-free Richardson arithmetic retain
  caller-type evaluation. The former f32 coefficient results differed, so their
  returned values now use f64 and one rounding. Caller-type validation, range flags
  and existing unrepresentable-output errors are retained. No bound was widened.
  All three generated tables reproduce byte for byte with
  `python3 -I tools/sverif/fresh_points.py`; `python3 -I tools/sverif/branches.py --check`
  reports `204 branch/type cases passed`. External-source and row-specific budget
  reconciliation remain separate findings below.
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
