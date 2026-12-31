KEY_TAIL: SVERIF-FIX-R5-1-FILM-ARGUMENT-ORDER
TITLE: Htconv SVERIF fix: film functions name x before delta_t
SIZE: m
DEPENDS_ON: none
TEXT: Close F5 (D3.30, grade C). In src/phase_change.rs the three `nusselt_film_*` functions check `delta_t` (inside `film_scale`) before `x` or `length`; the signature order is `fluid, g, x, delta_t`. Move the check of `x` (`length` for the plate) before `delta_t` without changing any value. The ignored test is `film_functions_name_x_before_delta_t` in tests/sverif.rs: remove its `#[ignore = "F5"]` line, and remove the F5 skip in `first_error_order`. Files it may change: src/phase_change.rs, tests/sverif.rs, docs/sverif/report.md. Pass when: `cargo test --offline --test sverif` passes with no ignored test and `tools/gate.sh` ends with GATE GREEN.
CRITERIA:
1. Given a valid fluid and g, when `x` and `delta_t` are both 0, then each of `nusselt_film_thickness` and `nusselt_film_local_coefficient` returns InvalidInput naming `x`, and `nusselt_film_condensation_plate` names `length`, in f32 and f64.
2. Given any valid input, when the three functions run, then the values are bit-identical to the base.
3. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then `film_functions_name_x_before_delta_t` is not ignored and passes.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R5-2-D1-D2-INVENTORY
TITLE: Htconv SVERIF fix: write the D1 signature and D2 branch inventories
SIZE: m
DEPENDS_ON: none
TEXT: Close the D1/D2 part of F1 (grade B): D1.1 to D1.22 and D2.1 to D2.22 of docs/sverif/report.md are SKIPPED. Add a test in tests/sverif.rs that reads spec/*.yaml and checks each public signature and argument order of the 54 older functions, and a branch inventory with at least one fresh point in each formula branch (use tools/sverif/fresh_points.py, at most 400 rows in total, so drop duplicate rows first). Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Pass when: `tools/gate.sh` ends with GATE GREEN.
CRITERIA:
1. Given each of D1.1 to D1.22, when docs/sverif/report.md is read, then it has yes or no and a named test.
2. Given each formula branch of the older functions, when the TSV is read, then it has a row in that branch and `fresh_points_f64` and `fresh_points_f32` pass.
3. Given a wrong value found, when the row ends, then the test is kept with `#[ignore = "F<n>"]` and the code is not changed.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R5-3-D3-D4-D5-SKIPPED
TITLE: Htconv SVERIF fix: probe the D3, D4, D5 and D7 statements still SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT: Close the rest of F1 (grade B): D3.1 to D3.26 (per function), D3.36 (jump of a `_u` form), D4.1 to D4.24, D5.1 to D5.16, D6.8, D6.9, D7.1 to D7.3 and D7.9 are SKIPPED in docs/sverif/report.md. Add both-type probes in tests/sverif.rs for D3 and D4, run each binding replay that has a toolchain here for D5, and give each statement a result with a named test. Files it may change: tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` ends with GATE GREEN.
CRITERIA:
1. Given each listed statement, when docs/sverif/report.md is read, then it has yes, no or SKIPPED with a specific reason and a named test or command.
2. Given both precisions, when `cargo test --offline --test sverif` runs, then the new probes pass and each takes under five seconds.
3. Given a probe that shows a wrong value, when the row ends, then the test is kept with `#[ignore = "F<n>"]` and the code is not changed.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.


## Disposition of the open findings (2026-12-31)

These dispositions supersede the requested actions above; the historical task definitions are
retained. No new grade is assigned. A passing test below is only evidence for what it asserts.
The statement ledger below includes every SKIPPED/no statement of the last report, and records
limits explicitly instead of promoting incomplete audits to passes.

- **F5: repaired.** `tests/sverif.rs::film_functions_name_x_before_delta_t` failed before the
  repair (delta_t instead of x), now runs without an ignore, and passes for both precisions.
  `first_invalid_argument_is_reported_first` no longer excludes the film functions.
  `film_valid_results_keep_their_bits` compares every fresh film input with the pre-repair
  arithmetic in its original order. Only validation order changed: fluid, g, x/length, delta_t.
  The Go port has the same repair and `go/phase_change_test.go::TestFilmArgumentOrder`.
- **F1, signature inventory: repaired.** `spec_signatures_match_public_declarations` checks
  every public spec signature against executable declarations, including argument names, order,
  generic bounds and return types. Its first real discrepancy was the tube-bank velocity helper:
  the spec used sl_over_d where the declaration uses longitudinal_pitch. The spec now describes
  the declaration; the reported error field remains sl_over_d. Whitespace and commas are ignored
  for multiline/trailing-comma formatting; argument reordering is not ignored.
- **F1, citation status: repaired.** `unread_citations_do_not_claim_a_reading` failed for the
  phase-change Wikipedia entry: its via text explicitly said the source was not read. It is now
  read:none with locator missing. This does not claim that Wikipedia was read in this task.
- **F1, tolerance explanation: repaired in part.** `fresh_points_f64/f32` now obtain available
  extension budgets from generated per-type data, capped at the previous 64-eps exploratory limit.
  Missing budgets for an unknown function fail. Headerless cylinder/liquid-metal data and the
  absolute-bound mixed-convection data retain the explicitly identified exploratory 64-eps cap.
  That cap preserves the previous check; it is not an independently derived forward-error bound.
  Therefore the full D2.22/D7.2 reconciliation remains unverified.
- **F1, source-dependent evidence: cannot be closed in this offline repository.** `ht` is absent
  (`importlib.util.find_spec('ht')` is None); no upstream documentation was provided for D1.24.
  Re-evaluating a spec in mpmath cannot establish the provenance of its empirical constants,
  validity ranges or a missing external table. No route X agreement or source locator is invented.
- **F1, exhaustive audit remainder: not repaired.** The ledger identifies the remaining branch,
  endpoint, tolerance, binding-parity and documentation audits. Existing passing probes are
  partial evidence, not a reason those repository-local audits cannot be completed. They remain
  work for a continuation; this task does not silently close them with a gate result.
- **F2/F3/F4: previously repaired, retained.** Precision regressions and the precision paragraph
  inventory pass in `tests/sverif.rs`; the present-scope list remains in PLAN.md. No grade is written.

### Statement ledger

Commands below use `nice -n 10`, Cargo `--offline --locked -j 2`, and named test targets.
`S` means `cargo test --test sverif` with those options.
`R` means `cargo test --test check_fn_docs`; repository-only signature, citation and method-link
audits live there because their specs and method pages are excluded from the crate package. The full gate is reserved for factory
validation by the session instruction; its result on this head is not claimed here.

| Statement | Disposition | Proof or specific remaining limit |
|---|---|---|
| D1.1 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.2 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.3 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.4 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.5 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.6 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.7 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.8 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.9 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.10 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.11 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.12 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.13 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.14 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.15 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.16 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.17 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.18 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.19 | repaired | R: `spec_signatures_match_public_declarations`; S: `fresh_points_f64/f32`; exact declarations and both-type consumers. |
| D1.20 | repaired | S: `shared_api_both_precisions`, both fresh replays; public items, result operations, trait bounds and enum declarations. |
| D1.22 | repaired | S: `shared_api_both_precisions`, both fresh replays; public items, result operations, trait bounds and enum declarations. |
| D1.21 | partial | S: `shared_api_both_precisions` checks constants/operations and private seal; an external compile-fail probe remains unwritten. |
| D1.24 | cannot close offline | Upstream documentation is not supplied; no source-completeness claim follows from spec coverage. |
| D1.31 | partial | Number-form completeness command and fin uncertainty consumers pass; complete per-module `_u`/`_propagate` signature audit remains unwritten. |
| D2.1 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.2 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.3 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.4 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.5 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.6 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.7 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.8 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.9 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.10 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.11 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.12 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.13 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.14 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.15 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.16 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.17 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.18 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.19 | partial | S: `fresh_points_f64/f32` pass. Five moved inputs per form do not prove branch completeness; an explicit per-branch inventory remains unwritten. |
| D2.20 | partial | Generator rejects main-fixture tuples; extension/data tuple exclusion is not exhaustive. No new generated point is claimed by this repair. |
| D2.21 | cannot close offline | ht is absent; retained fresh TSV route X cells are empty. Existing fixture route X is separate evidence. |
| D2.22 | partial | Generated extension budgets are used without widening the previous cap. Full source/table and per-assertion budget reconciliation remains unverified. |
| D3.1 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.2 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.3 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.5 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.6 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.7 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.8 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.9 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.10 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.11 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.12 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.13 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.14 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.15 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.16 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.17 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.18 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.19 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.20 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.21 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.22 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.23 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.24 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.25 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.26 | partial | S: `edge_zero_subnormal_extreme_give_finite_or_error`, `first_invalid_argument_is_reported_first`, `range_endpoints_and_neighbours`, `branch_and_limit_probes_d3`; complete per-function endpoints and branch matrix remains unwritten. |
| D3.30 | repaired | S: enabled `film_functions_name_x_before_delta_t`, `first_invalid_argument_is_reported_first`, `film_valid_results_keep_their_bits`; phase-change input probes pass. |
| D3.36 | partial | S: `uncertain_jump_and_exact_value_both_precisions`; uncertainty part2/3/4/u jump tests pass. A jump/non-finite-slope case in every applicable module is not yet mapped. |
| D4.1 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.2 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.3 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.4 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.5 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.6 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.7 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.8 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.9 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.10 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.11 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.12 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.13 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.14 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.15 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.16 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.17 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.18 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.19 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.20 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.21 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.22 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.23 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D4.24 | partial | Existing property/limit probes in S pass; a per-statement reconciliation of all grids and tolerances with the stronger definitions remains unwritten. |
| D5.1 | repaired | C `--test replay`: `present_c_surface_inventory_and_abi` passes. |
| D5.6 | repaired | C `--test replay`: `present_c_surface_inventory_and_abi` passes. |
| D5.7 | partial | C `--test replay`: `c_error_identity_null_and_bad_enum` passes; panic/unknown fallback paths are not triggered by public safe calls. |
| D5.14 | partial | C phase-change references, Node fin/phase-change replays and Python phase-change references pass in both precisions. Full fresh-input cross-binding bit/error parity remains unimplemented. |
| D5.2 | partial | Node fin/phase-change and core batch/uncertainty consumers pass; complete wasm/batch/uncertainty binding inventory and identical-input parity remains unimplemented. |
| D5.8 | partial | Node fin/phase-change and core batch/uncertainty consumers pass; complete wasm/batch/uncertainty binding inventory and identical-input parity remains unimplemented. |
| D5.11 | partial | Node fin/phase-change and core batch/uncertainty consumers pass; complete wasm/batch/uncertainty binding inventory and identical-input parity remains unimplemented. |
| D5.15 | partial | Node fin/phase-change and core batch/uncertainty consumers pass; complete wasm/batch/uncertainty binding inventory and identical-input parity remains unimplemented. |
| D5.16 | partial | Node fin/phase-change and core batch/uncertainty consumers pass; complete wasm/batch/uncertainty binding inventory and identical-input parity remains unimplemented. |
| D5.3 | partial | Go phase-change replay and film-order regression pass; fresh independent O through pure Go/cgo remains unimplemented. |
| D5.4 | partial | Go phase-change replay and film-order regression pass; fresh independent O through pure Go/cgo remains unimplemented. |
| D5.9 | partial | Go phase-change replay and film-order regression pass; fresh independent O through pure Go/cgo remains unimplemented. |
| D5.5 | partial | Python phase-change references and invalid-input checks pass; complete original Python ABI/error replay was not rerun in this task. |
| D5.10 | partial | Python phase-change references and invalid-input checks pass; complete original Python ABI/error replay was not rerun in this task. |
| D5.12 | partial | C original replay passes; fresh O parity across every binding remains unimplemented. |
| D5.13 | partial | The historical absence of pyo3 is stale: python/pyo3 now exists. Its complete SVERIF inventory and native-extension replay are still required. |
| D6.1 | partial | Signature/precision/method-link tests pass; semantic per-argument property-location and per-type example/citation audit remains unimplemented. |
| D6.2 | partial | Signature/precision/method-link tests pass; semantic per-argument property-location and per-type example/citation audit remains unimplemented. |
| D6.4 | partial | Unread new-family citation status is tested; external locators cannot be validated merely by checking local syntax. |
| D6.5 | repaired | S: `shared_api_both_precisions`, existing range/error tests and phase-change tests distinguish invalid input, NoValue, flagged values and checked OutOfRange. |
| D6.8 | repaired | R: `unread_citations_do_not_claim_a_reading`; unread phase-change citation corrected; fin/film derivations remain identified in specs/method pages. |
| D6.9 | repaired | R: `new_family_method_links_resolve` checks links to actual method-page headings. |
| D7.1 | partial | Fixture manifest command passes; fresh oracle has no upstream X; exhaustive generator/header inspection remains unimplemented. |
| D7.2 | partial | S uses available declared extension k values and explicit retained caps; complete tolerance derivation for all assertions remains unverified. |
| D7.3 | repaired | `cargo test --test replay_guard`: 15 tests pass, including deliberate wrong values, flags and error names. |
| D7.5 | partial | Focused no-default-features tests and clippy check the changed code; full platform/dependency/build matrix belongs to the factory gate. |
| D7.9 | partial | Specs/fixture manifest checks pass; no fixture was hand edited. Full fin/phase-change generator/header audit remains unimplemented. |


### Continuation requirements

The exhaustive F1 remainder exceeds this task's writing allocation. Continue after these repairs:
first add a branch-to-fresh-point inventory covering every old formula branch and enforce extension
fixture/data tuple exclusion; then map every D3/D4 endpoint/property assertion to its defined grid
and justified tolerance. Add fresh independent O parity through each present binding, including the
now-present pyo3 surface, and complete the per-item documentation and generator audits. Retain every
statement in the ledger and every current regression. Source-dependent claims must remain unverified
until permitted upstream documentation and packages are supplied. The continuation must run focused
checks; the factory must run the full gate. No new grade follows from this repair record.

### Package test repair (2026-12-31)

Repaired the unpacked-crate compilation failure: `unread_citations_do_not_claim_a_reading`
embedded two specs omitted from the package. The signature inventory and method-link audit also
need repository-only files at runtime. All three checks now run unchanged in
`tests/check_fn_docs.rs`, an existing repository-only target that the gate runs. No missing-file
bypass or ignore was added. `tests/sverif.rs` retains the numerical and public-API probes.
The unpacked package test is the regression: before this repair it cannot compile; after the
repair it must run successfully with python3, node and git absent from PATH.

Validation of the package repair:

- Before the move, the unpacked archive's `cargo test --offline --locked -j 2 --test sverif
  --no-run` exits 101 with the two missing-spec errors.
- After the move, repository `cargo test --offline --locked -j 2 --test sverif --test check_fn_docs`
  passes 32 + 8 tests, with zero ignored; the same command with `--no-default-features` also passes.
- `cargo package --no-verify --allow-dirty --offline` followed by the gate's unpacked-package
  test setup passes `cargo test --offline --locked -j 2`, including 32 numerical verification
  tests and 88 doctests, with python3, node and git absent from PATH. Both Cargo invocations
  use the gate's temporary `ricemath-core` path patch; this does not publish a package.
- Focused Clippy with warnings denied, rustfmt, lint standard v1, and
  `tools/check_basics.py --self-test` plus `tools/check_basics.py` pass.
- Full `tools/gate.sh` is not run under the session rule; its final result remains for the factory.
