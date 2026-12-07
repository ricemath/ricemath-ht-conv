# SVERIF recheck 1: code against docs/sverif/dod.md

Base commit 5e33309966bd73121df189b5b33bd00bda4aff60. Date 2026-12-06.
The previous report's sole open finding was F1 (B). This recheck retains F1,
closes its missing-cargo explanation, and adds the reproduced precision finding F2.
No implementation, specification, original fixture or oracle source was changed.

## Commands and independent evidence

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif`:
  6 passed, 0 failed, 2 ignored (6.40 s). The two new tests each take less than
  0.01 s. The existing count test is renamed `fresh_points_have_at_least_three_inputs`:
  it checks points per represented function, rather than claiming complete API coverage.
- The same command with `-- --ignored`: exit 101; exactly two failures, named
  `fresh_points_cover_spec_inventory` (F1) and `dittus_boelter_f32_rounds_once` (F2).
  Both were first run without ignores and failed. No known failure is counted as a pass.
- `nice -n 10 cargo test --offline --locked -j 2 --test replay_guard`:
  15 passed, 0 failed, 0 ignored (2.61 s), including wrong values, errors and flags.
- `python3 -I -c 'import mpmath'`: ModuleNotFoundError. Retried in the
  supplied isolated oracle environment: mpmath 1.4.1, numpy 2.5.5; `ht` absent
  (`importlib.util.find_spec('ht')` returns None). No network/install attempt.
- Loaded tools/sverif/fresh_points.py, redirected its OUT to temporary output,
  and called main using the isolated oracle environment. Output: `165 rows`.
  Every data row equals the retained TSV; only the dependency-version header differs.
  The loaded oracle has `mp.mp.dps == 70`; 17 significant digits are serialized.
  Correction to the earlier report: these are **30 distinct functions, 33 variants**,
  not 33 functions. All 165 route X cells are `-`.
- Retried imports of all nine extension generators. gen_liquid_metal.py,
  gen_mixed_convection.py and gen_rough_friction.py import successfully;
  gen_cylinder_more.py, gen_heat_flux_plate.py, gen_laminar_entry_mean.py,
  gen_natural_cylinders.py, gen_rectangular_duct.py and gen_shah_entry_mean.py
  fail with `ModuleNotFoundError: No module named 'ht'`. Import success alone
  establishes neither fresh-point coverage nor an upstream comparison.
- Reviewed the present C/wasm/Go/Python replay entry points and the shared Float,
  Estimate, manifest and oracle definitions. Existing replay evidence is distinguished
  below from the stronger, still incomplete per-statement SVERIF audit.

## Statements rechecked

Grouped rows retain all statement ids from the prior report. A partial result does
not close the full statement. SKIPPED means the specified evidence remains incomplete.

| Ids | Result | Evidence / remaining work |
|---|---|---|
| D1.1 to D1.22 | SKIPPED (partial checks pass) | Gate spec/compile checks and shared API review; exact signature/argument-order inventory across all 54 spec functions is not fully mapped to these statements. |
| D1.23 | yes | Gate check_specs: all specs implemented; core stub-token scan has no hits. Public calls execute in the focused and workspace suites. |
| D1.24 | SKIPPED | Upstream documentation still unavailable locally; no network permitted. No upstream-completeness claim. |
| D1.25 | SKIPPED | PLAN distinguishes original release scope and extensions, but the complete exclusion-to-present-surface inventory remains unaudited. |
| D2.1 to D2.19 | SKIPPED (partial checks pass) | Fresh rows now cover all 54 spec functions (see Recheck 2); they replay in both types. Branch-complete coverage is still not established by five moved inputs per function. |
| D2.20 | SKIPPED (partial checks pass) | Generator excludes existing values.tsv/values_f32.tsv tuples and uses independent O; extension data/branch inventory remains incomplete. |
| D2.21 | SKIPPED | ht absent in both the original and isolated oracle environments; no fresh upstream value exists. Existing fixture X values are separate evidence. |
| D2.22 | SKIPPED | The full spec-bound/table/source reconciliation is still missing; imported extension generators do not supply that audit. |
| D2.23 | yes | F2 resolved: Dittus-Boelter evaluates coefficients and powers in f64 and rounds once to the caller type; tests/sverif.rs::dittus_boelter_f32_rounds_once is enabled and passes. |
| D3.1 to D3.3, D3.5 to D3.26 | SKIPPED (partial checks pass) | Focused NaN/infinity/negative tests pass on represented inputs; complete zero/subnormal/extreme, first-error, endpoint-neighbor and regime evidence is not mapped across all functions. |
| D3.4 | yes | src/estimate.rs implements in_range/checked directly from the flag; unit tests and doctests exercise preservation and OutOfRange identity in the gate. |
| D4.1 to D4.24 | SKIPPED (partial checks pass) | Existing property tests run in the gate. Their grids and tolerances have not all been reconciled with each stronger statement, including near-limit and discontinuity requirements. |
| D5.1 to D5.13 | SKIPPED (partial checks pass) | Present replay entry points were reviewed; gate runs binding suites and examples. This is not a complete ABI/error/inventory and identical-input parity audit for every D5 statement. No missing-cargo claim remains. |
| D6.1, D6.2 | SKIPPED (partial checks pass) | check_fn_docs and compiling examples check structure/use; full argument/property/citation/example coverage for every public item still needs manual audit. |
| D6.3 | no (partial counterexample) | Dittus-Boelter docs do not state the required f32 arithmetic policy; F2 identifies the corresponding precision-contract conflict. Other functions remain unaudited. |
| D6.4 | SKIPPED (partial checks pass) | Reviewed provenance and citation declarations; unread sources remain read:none. No missing locator was invented; a complete citation audit remains outstanding. |
| D6.5 | yes | Estimate and function docs distinguish invalid input, flagged extrapolation, checked OutOfRange and NoValue; doc_examples and doctests execute the documented paths. |
| D6.6 | SKIPPED | PLAN still describes some now-present bindings/extensions as later work; complete present-scope and upstream-difference reconciliation remains part of F1. |
| D7.1, D7.2 | SKIPPED (partial checks pass) | Independent regeneration and manifest checks pass. Full generator/header/tolerance inspection across extensions remains outstanding; no absent X value is counted as upstream agreement. |
| D7.3 | yes | replay_guard: all 15 tests pass, including deliberate value/error/range mutations. |
| D7.4 | SKIPPED (partial checks pass) | Scan of core/C/wasm/Go/Python test sources found no existing ignore controls; the two added ignores name F1/F2 and each fails when explicitly run. Other binding controls remain unaudited. |
| D7.5 | yes | Core manifest has only libm and no dev-dependency; sealed Float dispatches math through libm; core forbids unsafe and contains no allocation calls. Gate builds/tests both modes and embedded no_std. |
| D7.6 | yes for this row | Only verification tests/docs changed; new tests run under 0.01 s. No board, database, Petri or service operations. Consuming Rust tests run in the gate. |
| D7.7 | SKIPPED | Final gate exits 1 at the XLL Wine harness: wineserver cannot create its runtime directory on the read-only filesystem. All preceding stages pass; GATE GREEN is not reached. |

## Findings

### F1 — grade B, still open: incomplete verification

The cargo availability subproblem is **closed**: six active focused tests and
15 replay-guard tests pass. Independent regeneration is **closed** for the retained
165 rows, at 70 decimal digits. The earlier Wine failure is rechecked by the gate below.

F1 as a whole remains open: fresh points omit 24 of 54 spec functions, `ht` is
unavailable, original sources are absent, and the per-statement audits identified
above are incomplete. Ignored reproduction: `fresh_points_cover_spec_inventory`.
It compares represented names with all spec function lists and fails listing exactly
24 missing names, including zukauskas_row_correction and the extension families.
A passing existing suite cannot substitute for these missing acceptance checks.

### F2 — resolved (policy: f64 evaluation, one rounding): f32 precision contract conflict

D2.23 explicitly requires coefficient-based f32 evaluation in f64 followed by one
rounding; it asks that conflict with the earlier caller-type mirror be a finding.
In src/internal_turbulent.rs, dittus_boelter_nusselt converts coefficients/exponents
to T and calls T::powf. Float's f32 implementation uses libm::powf.
At the generated exact inputs Re=10123, Pr=7.259699821472168, ToFluid, the result bits
are 1117958599; independently evaluating the documented expression with libm::pow
in f64 and rounding once gives 1117958598. No reference value was typed into a test.

Ignored reproduction: `dittus_boelter_f32_rounds_once`, using the retained generated
inputs and an independent expression, not another call to the function as its oracle.
This is a precision-policy failure, not evidence that the current route O tolerance
is exceeded. D6.3's per-function precision statement is also absent for this function.
No implementation or tolerance was changed. Any repair must preserve the repository's
specified methods and resolve the documented precision conflict explicitly.

## Final gate and grade

The first gate attempt overlapped the deliberate failing-test phase and stopped on
those two tests. The final run used:

```sh
mkdir -p target/sverif-tmp target/sverif-cache
TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh
```

Exit status: **1**. Last stage: `XLL: UDF harness under wine`.
Diagnostic (runtime path redacted):
`wineserver: mkdir <runtime-directory>: Read-only file system`.
The previous environment failure is reproduced, not closed. D7.7 remains SKIPPED
under F1; no GATE GREEN is claimed. The unchanged harness must run where Wine can
create its runtime directory. No service or protected configuration was changed.

All preceding stages passed: prerequisite/spec/fixture/doc/lint checks, workspace
and no_std tests, documentation and embedded builds, C smoke (607 checks), C examples,
wasm replay (8,052 fixture rows with equal bits and 18 wrapper checks), Go race tests,
benchmarks and cross builds, Python, Perl, MATLAB, Excel and XLL build/static analysis.
MATLAB replay reports 8,052 lines with zero differences; test_pkg and test_replay each
report 2 of 2 passed. These suite results do not promote unaudited D1-D7 statements.

The lowest open finding is C (F2); F1 remains B. No crate/binding is promoted to A
without the missing evidence. Separate binding grades remain unverified under F1.

SVERIF: C 2026-12-06 5e33309966bd73121df189b5b33bd00bda4aff60

## Recheck 2: core evidence for F1 (fresh points for the 24 omitted functions)

- `tools/sverif/fresh_points.py` now writes 295 rows (was 165). The 24 functions that had no
  fresh row (the rough-friction, mixed-convection, heat-flux-plate, liquid-metal, rectangular-duct,
  entry-mean, extra-cylinder and natural-cylinder families, plus `zukauskas_row_correction`) have
  5 rows each (mixed convection: 5 assisting, 5 opposing). The oracle is mpmath at 70 digits,
  written from the `formula:` text of each spec file, with no call to the crate and none to `ht`.
  Row correction reuses `row_correction` of `tools/oracle/formulas.py`. Inputs are chosen in the
  generator and rounded to f32, so one set is exact in both types. mpmath came from the isolated
  environment (`PYTHONPATH`); numpy is not needed by the new code.
- `tests/sverif.rs::fresh_points_cover_spec_inventory` has no `#[ignore]` and passes. The two
  replay tests pass in f64 and f32; the whole file runs in 0.17 s (debug build).
- Tolerance for the 24 functions: these have no row in `tests/fixtures/values*.tsv`, so the test
  uses k = 64 (`64 * eps * scale`). This is a choice of this row, not a value taken from a generator
  header. The `x` column stays `-` for all rows: `ht` is not available, so no upstream agreement is
  claimed for any of them.
- NaN/inf/negative probes run over the new functions too. `zukauskas_row_correction` takes an
  integer `rows`, so the float probes skip it.
- NOT done in this row (still open under F1): the per-statement audit of D1-D4 and D7.1-D7.4
  (zero/subnormal/extreme inputs, first-error order, range neighbours, discontinuities,
  properties, acceptance bounds) is not written. Five inputs per function do not exercise every
  formula branch (for example both pieces of the Shah entry-mean formula are hit, but the
  Colebrook non-convergence path and the opposing-mixed NoValue path are not). D7.7: the gate was
  not run to the end here (Wine and other tools are not available in this run), so no GATE GREEN
  is claimed. A continuation row must add the edge/property probes and the statement audit.

## Recheck 3: open findings after fix rows R2-1, R2-2 and R2-3

Base commit 02cc2e9c4d435aad4188b2b12d3432d8f460044d. No code, spec, fixture or oracle file was changed.

- `cargo test --offline --test sverif`: 8 passed, 0 failed, 0 ignored (0.08 s). No `#[ignore]` is left
  in tests/sverif.rs, so no ignored test names an open finding.
- `python3 -I -c 'import mpmath'` works here (mpmath 1.3.0). `importlib.util.find_spec('ht')` returns
  None, so no upstream (`ht`) value can be produced. Statements that need one stay SKIPPED.

### Finding status

- **F2 (D2.23, Dittus-Boelter single rounding): closed.** Evidence: `dittus_boelter_f32_rounds_once`
  is enabled and passes in the run above. The fix row R2-3 is merged.
- **Part of F1, fresh points for all 54 spec functions: closed.** Evidence:
  `fresh_points_cover_spec_inventory` is enabled and passes (Recheck 2, run again above).
- **F1 remainder (grade B), still open, no test reproduces it:** the statement table above keeps its
  SKIPPED rows. Of these, D1.24, D2.21, D7.1/D7.2 (upstream part) cannot be checked because `ht` and the
  upstream documentation are absent. D1.1 to D1.22, D1.25, D2.1 to D2.20, D2.22, D3.x, D4.x, D5.x, D6.x
  and D7.4 need the per-statement audit that no row has written. D5.x: the R2-2 audit is not recorded
  in this report and is not counted here. D7.7: this recheck did not run the full gate (the Wine
  step failed in an earlier run); no GATE GREEN is claimed from this document.
- D2.23 changes from the earlier table: yes (unchanged). D6.3 remains partial for the other functions.

The lowest grade of the open findings is B (F1 remainder). Follow-up rows are in docs/sverif/followups.md.

SVERIF: B 2026-12-06 02cc2e9c4d435aad4188b2b12d3432d8f460044d

## Recheck 4: D5, D6 and D7 statements one by one (row SVERIF-FIX-R3-2)

Base: dev-001 at 2a562d6. Only tests/sverif.rs, this report and docs/sverif/followups.md change.
Commands: `cargo test --offline -j 2 --test sverif`: 9 passed, 0 failed, 0 ignored (0.37 s); the new
test `no_ignore_or_skip_controls_in_test_sources` is one of the 9. The binding evidence named below
is the R2-2 audit (merge 8dddace) plus the earlier replay suites; all of them run in `tools/gate.sh`.
No pyo3 crate exists (no Cargo.toml names pyo3). `ht` and the original sources are absent, so no
upstream (X) agreement is claimed and no citation locator is claimed as read.

| Id | Result | Evidence or reason |
|---|---|---|
| D5.1 | yes | capi/tests/replay.rs::present_c_surface_inventory_and_abi reads the 54 names from the D5.1 row of dod.md and finds exactly one `rm_htconv_<name>(` and one `_f32(` declaration each in capi/include/ricemath_htconv.h, and no undeclared extra. Typed consumers: capi/tests/replay.rs::replay_f64, replay_f32 and the gate C smoke (607 checks). |
| D5.2 | yes | wasm/tests/replay.mjs: 54 functionNames, every f64/f32 member maps to a function name, 8,052 fixture rows replay with equal bits, dynamic `call` checked against named calls. VERSION/version check is in the same script. |
| D5.3 | yes (partial: no fresh-point O comparison) | Pure Go generic functions compile for float32 and float64 in the go/*_test.go replay tests (go/replay_test.go and per-family tests, run with `-race` in the gate); go/docs_test.go::TestDocsGoNamesEveryFunction checks the 54 names. Fresh points are not replayed through Go: no go/sverif_test.go exists. |
| D5.4 | yes (partial: no fresh-point O comparison) | go/cgo/htconvcgo_test.go::TestFixtureAgreement (both types against the fixture rows of the 31 families), TestStatusErrors, TestInvalidEnums, TestCgoErrorSentinels, TestConcurrentCalls. |
| D5.5 | yes | python/tests/test_replay.py::test_every_function_covered (EXPECTED_FUNCTIONS = 31, names match the fixture rows) and ::test_fixture_rows_replay (8,052 rows, equal value/range bits and status/name), integer/enum inputs included through the fixture variants. |
| D5.6 | yes | capi/tests/replay.rs::present_c_surface_inventory_and_abi: every RM_HTCONV kind constant is `#define`d with its value, rm_htconv_error_kind/rm_htconv_error_kind_name decode it, unknown codes name "unknown", rm_htconv_version equals the Rust VERSION. Struct sizes/offsets are checked by the C smoke compile only; no separate offset test (not counted). |
| D5.7 | yes (partial: PANIC/UNKNOWN not triggerable) | capi/tests/replay.rs::c_error_identity_null_and_bad_enum: bad enum code gives INVALID_INPUT with position >= 1 and no output write; null out gives NULL_POINTER; NaN gives INVALID_INPUT at position 1 with a null detail allowed. capi/tests/replay.rs::input_checks covers the per-input details. PANIC and UNKNOWN_ERROR cannot be reached through a public call; only their decoding is tested. |
| D5.8 | yes | wasm/tests/replay.mjs: KIND equals {OK 0 ... UNKNOWN_ERROR 6, BAD_CALL 100}; colburnNusselt(-1, 0.7) throws kind 1, kindName invalid_input, position 0, input re, non-empty reason, in f64 and f32; malformed dynamic calls give BAD_CALL with status 100. |
| D5.9 | yes | go/replay_test.go::TestErrorIdentity (InvalidInputError, NoValueError, OutOfRangeError with errors.Is/As and names); go/cgo/htconvcgo_test.go::TestCgoErrorSentinels (C codes 4, 5, 6 become distinct errors that match no domain sentinel). |
| D5.10 | yes | python/tests/test_replay.py::test_shared_items_and_error_identity: the three error classes derive from HtconvError, LibraryNotFoundError does not, InvalidInputError keeps name, reason, kind, kind_name and position. |
| D5.11 | yes | go/replay_test.go::TestSharedItemsAndErrorIdentity (Version, HeatFlow/TubeLayout codes and String methods), go/estimate_test.go::TestEstimateCheckedAndInRange; Python test above (__version__, HeatFlow, TubeLayout); wasm/tests/replay.mjs (HEAT_FLOW, TUBE_LAYOUT, functionNames, version). |
| D5.12 | yes for fixture rows; SKIPPED for fresh O through bindings | C (replay_f64/replay_f32), wasm (8,052 rows, equal bits), Python (8,052 rows, equal bits), Go cgo (TestFixtureAgreement) and pure Go (route tolerance) replay every fixture row of their present functions. Fresh-point O comparison runs only in Rust (tests/sverif.rs::fresh_points_f64/f32), not through bindings. |
| D5.13 | yes (absent surface recorded) | No pyo3 crate or declaration exists in this checkout; it is excluded from findings. Other bindings present: C, wasm, Go pure, Go cgo, Python ctypes (plus Perl/MATLAB/Excel, not in D5). |
| D6.1 | SKIPPED (partial checks pass) | tests/check_fn_docs.rs::passes_on_the_crate checks that every public function has its rustdoc sections. A manual read of units, characteristic length and property location for every argument of every public item is not done. |
| D6.2 | SKIPPED (partial checks pass) | Doctests and tests/doc_examples.rs compile the examples; go/docs_test.go::TestDocsGoHoldsTheExample. A per-item citation/example map for every type and constant is not written. |
| D6.3 | no | Of the 54 public functions in src/*.rs, only dittus_boelter_nusselt has a `Precision:` statement (src/internal_turbulent.rs:42-43, f64 with one rounding, matching F2). The other 53 do not state whether f32 calls use f64 with one rounding or the caller type. Finding F3 below. |
| D6.4 | yes (partial: locators not checkable) | Every citation in spec/*.yaml (19 files) has `read: none`; none claims a direct reading. The locators cannot be compared with the original text because the sources are absent; no locator is added or claimed as read here. |
| D6.5 | yes | Unchanged from the first table: Estimate and function docs, doc_examples and doctests. |
| D6.6 | no | PLAN.md:62-65 lists as "Later, not in 0.1" non-circular ducts and the hydraulic diameter, rough tubes, liquid metals, mixed convection and the Python package, which are all present (spec/rectangular_duct.yaml, rough_friction.yaml, liquid_metal.yaml, mixed_convection.yaml, python/). Stale scope language: finding F4 below. Upstream differences are listed in PLAN.md (items 1-6 before that line). |
| D7.1 | SKIPPED (partial checks pass) | `python3 tools/check_fixtures.py` runs in the gate; tools/sverif/fresh_points.py uses mpmath only (Recheck 2). No X value exists without `ht`; the generator-by-generator header audit is not done here. |
| D7.2 | SKIPPED (partial checks pass) | Fresh points use the largest fixture `k` per function, or k = 64 for the 24 functions with no fixture row (Recheck 2); no X cell is counted. The per-assertion audit of tests/common and every function test is not done. |
| D7.3 | yes | Unchanged: replay_guard. |
| D7.4 | yes | tests/sverif.rs::no_ignore_or_skip_controls_in_test_sources scans the Rust, C, Go, Python and Node test sources for ignore/skip markers and finds none. Steps the gate cannot run fail the gate; they are not counted as passes. |
| D7.5, D7.6 | yes | Unchanged. This row changes tests and docs only; the new test takes under 0.01 s. |
| D7.7 | see "Final gate" below | |

### F3 — grade C, open: f32 precision policy not documented (D6.3)

Rustdoc of 53 of the 54 public functions does not state whether f32 calls use f64 with one rounding or the caller type.
Follow-up row SVERIF-FIX-R4-1-PRECISION-DOCS.

### F4 — grade C, open: stale scope text in PLAN.md (D6.6)

PLAN.md:62-65 calls present extensions and the Python package later work. Follow-up row
SVERIF-FIX-R4-2-SCOPE-DOCS.
