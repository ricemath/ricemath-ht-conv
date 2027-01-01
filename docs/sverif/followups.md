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
  Regenerating the 5048 cases preserves the table's SHA-256 exactly.
  Package endpoint replay is repaired and checked by
  `endpoints::endpoint_replay_needs_no_external_tools`: it reruns coverage, every
  function-removal control, both typed outcome tables and negative inclination with
  empty PATH, requiring each child to run its named test. Live inventory failures
  now fail the test; the generated package inventory must equal the live spec inventory.
  `cargo test --offline --locked -j 2 --test sverif endpoints::` passes all six tests.
  The retained library and phase-change uncertainty tests also pass. The stale
  `docs/validation-report.json` is regenerated through `HTCONV_WRITE_REPORT=1`;
  `cargo test --offline --locked -j 2 --test validation_report` checks the new report.
  Its only changes are the improved unheated-start error maxima in both types;
  no fixture or tolerance changed. The unpacked archive also passes the library,
  phase-change uncertainty, verification and report targets with no external tools.
  The inventory packs all 1686 requirements into 71 function rows; the live comparison
  checks expansion exactly, keeping cumulative task additions below 3000 lines.
  The retained C parity failure is repaired: `python3 -I tools/sverif/parity.py`
  refreshes the exact Rust corpus and its generated compressed Go copy after the
  unheated-start and signed-angle uncertainty changes. `mw-test capi/tests/parity.rs
  --full -p ricemath-ht-conv-capi` passes both tests: 388 function/type groups,
  52972 exact comparisons and the rejected missing-function mutation.
  `go test -C go -p 2 -tags ricemath_capi -run TestRust -count=1 ./cgo`
  also passes against the refreshed corpus. No tolerance,
  fixture or numerical implementation changed in this refresh.
  The retained documentation-audit failure is repaired: regenerated
  `docs/sverif/function-audit.md` with `python3 -I tools/oracle/gen_document_audit.py
  --write` after the signed-angle domain and source-line changes. Both
  `document_inventory_and_printed_examples_are_current` and
  `core_dependencies_follow_owner_policy` in `tests/check_fn_docs.rs` check it.
  The retained exact-number failure is repaired: the Bessel continuation anchor uses
  an integer fraction with identical f64 bits. `python3 -I tools/check_exact_numbers.py
  --self-test` and `python3 -I tools/check_exact_numbers.py` pass. Focused `mw-test
  --full` runs pass the endpoint table/inventory, function-removal controls,
  documentation audit, phase-change uncertainty, API pins, fins and validation report.
  Full gate execution remains with merge validation.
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
- repaired: typed C prototype/ABI verification for D5.1/D5.6. `capi/tests/header_types.c`
  assigns each header function to a pointer of its exact type (`capi/tests/header_ptrs.inc`,
  made by `tools/sverif/header_ptrs.py`), checks size, alignment and field offsets of each
  struct, each `RM_HTCONV_` constant and the version; shown by
  `cargo test -p ricemath-ht-conv-capi --test header_types` and the gate step
  `tools/gate.d/50-capi-header-types.sh`. The C99 lint regression is
  `c_test_passes_c99_lint_without_defines`; the version is a required runtime argument,
  and generated direct pointer assignments pass GCC, clang-tidy and cppcheck.
- D5.1-D5.16 C/Go/cgo parity infrastructure repaired in part: the shared direct-Rust
  corpus and C consumer pass `mw-test capi/tests/parity.rs --full -p
  ricemath-ht-conv-capi`; offered cgo functions pass `go test -C go -p 2 -tags
  ricemath_capi -run TestRust -count=1 ./cgo`. Missing-function mutations pass in
  C, pure Go, and cgo. Go unavailable-slope reason text is repaired, proved by
  `TestRustUnavailableDetail` (failing first). F1 numerical/error/flag parity remains
  open for pure Go: the strict `go/cmd/rust-parity` command exits 1; inputs, both
  bit patterns, causes, and remaining coverage limits are in [parity.md](parity.md).
  Standalone Go corpus access is repaired: `TestRustParityAudit` and
  `TestRustMissingFunction` use a generator-produced gzip copy inside the module,
  also consumed by cgo. `shared_rust_bits_and_missing_function` checks its decompressed
  bytes against the shared Rust corpus before running C comparisons. The standalone
  tests keep checking rows when the parent repository is absent.
  Surface exclusions are in [parity-surfaces.md](parity-surfaces.md). Complete gradients and
  exhaustive reachable-error coverage remain open.
- repaired: wasm, ctypes and pyo3 exact parity with Rust (D5.1-D5.16, plain functions, f64 and
  f32; wasm uncertainty in f64). Evidence: `node wasm/tests/parity.mjs
  target/wasm/ricemath_ht_conv_wasm.wasm` (27884 results equal, no tolerance) and `python -m pytest
  python/tests/test_parity.py` (ctypes and pyo3 layers, including the constant, 291 passed).
  The native module is required; both native test loaders share one cached module, so
  parity and exception tests pass together (366 tests). The retained C gate regression
  passes `mw-test capi/tests/parity.rs --full -p ricemath-ht-conv-capi`: 388 groups,
  52972 cases and a rejected missing-function mutation. Each package function has
  rows, or the test fails; absent surfaces, with reasons, are in
  [parity-wasm-python.md](parity-wasm-python.md), with a generator-checked line for each absent
  function. Missing constant rows fail both Python inventory controls. Wasm checks encoded
  warning/error input positions; unencoded derived warning names remain an ABI limitation.
  The wasm zero-argument-constant exclusion remains.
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
  XLL metadata consumption repaired: `excel-xll/tests/harness.c::measured_replay`
  skips generator comments before parsing uncertainty reference columns. The gate's
  "XLL: UDF harness under wine" step was run separately: the unchanged reader
  exits 1 with `FAIL: reference columns`; the repaired reader exits 0 with
  `134 registrations and UDFs checked; 0 failures` and 4026 f64 rows with zero
  differences. Both runs use the same generated data and library. The cross build
  with warnings denied, clang-tidy and cppcheck pass; no data or bound changed.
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
