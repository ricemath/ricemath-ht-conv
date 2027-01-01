# Open verification work after the independent recheck

Date: 2026-12-31. Assessed base: ee77cbd8247f2fe945d8b0419710375181511334.
Current grade: B. F1 remains open; F2, F3, F4 and F5 are closed for their reported defects.
The authoritative statement table and executable evidence are in
[report.md](report.md#independent-recheck-after-the-final-repairs-2026-12-31).
Earlier repair labels do not establish a pass. No library repair belongs to this recheck.

## F1: repository-local audits (grade B)

- Repaired the D2.1-D2.19 formula-branch replay inventory: `tests/sverif.rs::
  spec_branch_matrix_replays_both_types` checks spec hashes, branch membership, both
  types and independent 80-digit references in `tests/sverif/generated/branches.tsv`.
  Exhausted row counts 1..19 are labelled `complete set`, counted and replayed in full;
  rows >=20 have unused inputs. Zero-argument constants and the finite zero-length fin
  branch are labelled and counted separately, never claimed as fresh inputs.
  `python3 -I tools/sverif/fresh_points.py` regenerates both tables deterministically.
  Package replay is repaired: `branch_and_tuple_replay_needs_no_external_tools`
  runs both matrix and tuple tests with empty PATH. Spec-derived branch and argument
  metadata is packaged with the tables; `python3 -I tools/sverif/check_replay.py`
  checks it against current specs and retains regime and generator rejection checks
  in the repository gate. Rust always checks inventory coverage and numerical replay.
  For D2.23 every matrix f32 reference is rounded directly once from the 80-digit value
  at exact f32 inputs, with nearest-even tie handling. This numerical replay does not
  establish universal compliance of implementation arithmetic with D2.23; the existing
  three arithmetic-policy probes remain unchanged. Zukauskas specs omit their tables;
  `oracle-table` branch labels expose that limitation. The oracle regimes are covered,
  but external table validation and missing spec details remain under D2.22 below.
- Repaired D2.20 fixture/data tuple exclusion: all numerical files in both folders are
  read and rounded for their caller type, including headerless, aggregate-fluid and
  gradient-reference layouts. All appended rows use the same rejection path. Evidence:
  `tests/sverif.rs::fresh_tuple_exclusion_regressions` replays the generated cases in
  `tests/sverif/generated/tuple_cases.tsv` through the generator checker and requires
  a rejection naming the tuple. Runtime matrix validation also rejects reused inputs.
  The packaged Rust replay reads fixture/data files directly with generated argument
  metadata and checks rounded aliases and unused control tuples without Python.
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
