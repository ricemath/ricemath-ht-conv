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

## Recheck 4 (fix row R3-1): statement-by-statement audit of D1 to D4

No code, spec, fixture or oracle file was changed; only `tests/sverif.rs` and this report.
`ht` is still absent, so no route X value exists for a fresh point: every `x` cell of
`tests/sverif/generated/fresh_points.tsv` is `-` and none is counted as agreement.

Command: `cargo test --offline --test sverif` (debug build): **15 passed, 0 failed, 0 ignored,
0.14 to 0.17 s for the whole file**, so each probe takes well under five seconds. Every probe is a
generic function run for `f64` and then `f32` in the same test. New probes (all in `tests/sverif.rs`):

- `edge_zero_subnormal_extreme_give_finite_or_error`: every argument of every fresh point of the 53
  float-argument functions replaced by +0, -0, the smallest subnormal of the type, `MIN_POSITIVE` and
  `MAX`; the outcome is an error or a finite, nonnegative value (no NaN, no infinity, no negative).
- `first_invalid_argument_is_reported_first`: for every pair i < j of arguments, NaN in both gives
  the same `InvalidInput` name as NaN in i alone.
- `range_endpoints_and_neighbours`: Richardson [0.1, 10], liquid-metal Pe [100, 1e4] (all three
  forms) and mixed-convection exponent [3, 4]: in range at the bound and at the inner neighbour,
  flagged at the outer neighbour; flagged liquid-metal values are finite and positive.
- `discontinuities_pole_and_branch_switch`: 17 consecutive representable inputs around the Petukhov
  friction pole exp(1.64/0.790) switch once from `NoValue` to finite positive values; the upper-hot
  plate at Ra = 1e7 equals its lower neighbour within 8 eps (quarter-power side) and jumps above it;
  Gnielinski at Re = 1000 is `NoValue`.
- `colebrook_non_convergence_is_no_value`: Re = smallest subnormal gives `NoValue` ("Colebrook
  iteration did not converge"), never a non-finite value; Re = 1e5 at zero roughness converges in range.
- `opposing_mixed_convection_no_value`: opposing with natural >= forced (10, 10.5, 20 against 10) is
  `NoValue` at exponents 3, 3.5, 4; opposing with natural < forced is in (0, forced); assisting is
  symmetric within 16 eps and tends to the forced value as natural Nu tends to zero.
- `identities_rows_and_hydraulic_diameter`: mixed flat plate at Re = Re_c equals the laminar mean
  within 8 eps (Re 1e4, 5e5, 1e6); row correction: 0 rows is `InvalidInput`, values do not fall over
  1..=25 rows, and are exactly 1 at 20 rows and at `u32::MAX`, both layouts; hydraulic diameter is
  symmetric, scales by 4 within 4 eps, and an underflowing product gives `NoValue` (f32 at 1e-30)
  or, when the input rounds to zero in the type, `InvalidInput`.

Probe corrections found while writing (test assumptions, not crate faults): the pole value rounded
in the type is not itself the crate's switch point (only the single switch is asserted); the
f32 diameter at 1e-30 underflows to `NoValue`, which is the positive finite result rule.

### D1 to D4 table

"yes" = checked by the named test or command in this run. SKIPPED = not proven; the reason is given.

| Id | Result | Evidence / reason |
|---|---|---|
| D1.1 | yes | `fresh_points_f64`/`_f32` call both annulus functions as `fn<T: Float>(..) -> Result<Estimate<T>, Error>` through `annulus` re-exports; argument order is fixed by agreement with the independent oracle (spec `module: annulus`). |
| D1.2 | yes | Same tests via `cylinder_sphere::*` (spec `module: cylinder_sphere`); all three forms agree with route O in both types. |
| D1.3 | yes | Same tests, root re-exports; route O agreement in both types. |
| D1.4 | yes | Same tests (`enclosure` re-exports), four functions. |
| D1.5 | yes | Same tests via `flat_plate::*`, five functions. |
| D1.6 | yes | Same tests via `flat_plate::*`; the two unheated-start factors return `Result<T, Error>` (wrapped by `plain`), the others `Result<Estimate<T>, Error>`. |
| D1.7 | yes | Same tests, both horizontal-plate functions. |
| D1.8 | yes | Same tests via `internal_classic::*`. |
| D1.9 | yes | Same tests via `internal_laminar::*`. |
| D1.10 | yes | Same tests via `internal_turbulent::*`; HeatFlow is the third argument. |
| D1.11 | yes | Same tests via `internal_laminar::*` (spec module). |
| D1.12 | yes | Same tests via `internal_classic::*` (spec `module: internal_classic`). |
| D1.13 | yes | Same tests via `natural_external::*` (spec `module: natural_external`); `assisting: bool` is the fourth argument. |
| D1.14 | yes | Same tests via `natural_external::*`. |
| D1.15 | yes | Same tests, four functions. |
| D1.16 | yes | Same tests; `rectangular_hydraulic_diameter` returns `Result<T, Error>`. |
| D1.17 | yes | Same tests via `internal_turbulent::*` (spec `module: internal_turbulent`). |
| D1.18 | yes | Same tests via `internal_laminar::*`. |
| D1.19 | yes | Same tests; `zukauskas_row_correction::<T>(TubeLayout, u32)` also in `identities_rows_and_hydraulic_diameter`. |
| D1.20 | yes | `tests/sverif.rs` compiles with `use ricemath_ht_conv::*` and uses `Float`, `Error`, `Estimate`, `HeatFlow`, `TubeLayout`; `src/lib.rs` re-exports the original-scope functions and defines `pub const VERSION` (unit test `version_is_set`). |
| D1.21 | yes | `src/float.rs`: all listed constants and methods present; trait is sealed (`private::Sealed`), so a third-party implementation does not compile. Both types run every probe. |
| D1.22 | yes | `src/estimate.rs`: pub `value`, `out_of_range`, `in_range`, `checked`; `src/error.rs`: `#[non_exhaustive]`, `Display`, `core::error::Error`; `src/kinds.rs`: both enums `#[non_exhaustive]`. Used in all probes. |
| D1.25 | yes (documentation discrepancy recorded) | PLAN.md lines 35-37 and 62-66 list fins, boiling, condensation, non-circular ducts, rough tubes, liquid metals, mixed convection, jets, properties, units, calculator pages, printed tables and the platform matrix as later; the reason (own property inputs and validation) is kept. Rectangular duct, rough friction, liquid metal and mixed convection are present extensions (specs `status: implemented`); PLAN.md still calls them later: discrepancy, see follow-up. |
| D2.1 to D2.19 | yes for the fresh points; SKIPPED for "every formula branch" | `fresh_points_f64`/`_f32`: 295 independent mpmath rows over all 54 functions agree with route O in both types. Branch completeness per function is not enumerated (five inputs per extension function); extra branch evidence: `discontinuities_pole_and_branch_switch` (upper-hot plate both pieces), `opposing_mixed_convection_no_value` (both mixed branches). Reason for SKIPPED part: no per-branch input inventory written. |
| D2.20 | yes | `tools/sverif/fresh_points.py` excludes the tuples of `values.tsv`/`values_f32.tsv` and evaluates O in mpmath without the crate (Recheck 1 regeneration: identical rows). |
| D2.22 | SKIPPED | Needs the cited sources (coefficient tables) or upstream documentation, which are not on this machine; no tolerance invented. k = 64 for functions without fixture rows is recorded in Recheck 2 as this row's own choice. |
| D3.1 | yes | `edge_zero_subnormal_extreme_give_finite_or_error` plus `nan_and_infinity_are_invalid_input`, `negative_input_is_invalid_input` (row correction's integer argument excluded; covered by `identities_...`). |
| D3.2 | yes | `first_invalid_argument_is_reported_first` (all pairs, all functions, both types). |
| D3.3 | partial | `range_endpoints_and_neighbours` covers the Richardson, liquid-metal and mixed-exponent endpoints; `branch_and_limit_probes_d3` covers the laminar heat-flux Re = 5e5 bound (exclusive) and the isothermal one (inclusive). Open: the other range_note endpoints have no neighbour probe in tests/sverif.rs (R3-1 remainder in followups.md). |
| D3.5 | partial | Gnielinski Re = 1000 `NoValue` (`discontinuities_...`); the Pr-near-1 cancellation bound is not probed. |
| D3.6 | yes | `discontinuities_pole_and_branch_switch`: single switch NoValue to finite positive over 17 neighbours. |
| D3.7 | yes | `branch_and_limit_probes_d3` (`petukhov_pr_one`): 17 Pr neighbours around 1 (Re = 1e4, f = 0.03), each step changes Nu by less than 64 eps, both types; Pr = 1e-6, f = 8 (denominator below 0) gives `NoValue`. No fresh O row at Pr = 1, so the O-bound part rests on the stability check only. |
| D3.8 | yes | `branch_and_limit_probes_d3` (`entry_zero`): at D/L = 0 Hausen and VDI agree within 4 eps, Shah differs from them by less than 2e-3 and is not equal, Sieder-Tate gives `NoValue`; the smallest positive D/L is within 1e-4 of the D/L = 0 value; both types. |
| D3.9 | yes | `branch_and_limit_probes_d3` (`shah_pieces`): Re = 1000, Pr = 1, D/L = 0.2 and 1/30 (x = 0.005, 0.03) with 8 neighbours each side: exactly one piece jump per boundary, downward as D/L rises, size under 10 % (measured 5.4 % at x = 0.005 in f64); both types. |
| D3.10 | partial | Re = Re_c equals the laminar mean (`identities_rows_and_hydraulic_diameter`); flags and far-below NoValue not probed. |
| D3.11 | yes | `branch_and_limit_probes_d3` (`heat_flux_and_unheated`): heat-flux laminar at Re = 5e5 is flagged and one step below is in range; isothermal laminar at 5e5 is in range; both unheated factors give exactly 1 at r = 0, a finite value >= 1 at the smallest positive r and one step below 1, and `InvalidInput` at 1, one step above 1 and 2. Agreement with O just below 1 is not checked: no fresh O row there. |
| D3.12 | SKIPPED | The expected table row at Re = 40 and each boundary comes from the Zukauskas tables, which spec/cylinder_sphere.yaml cites with locator "missing" (values written from memory, PLAN.md). Without that source the expected row at equality cannot be fixed independently. |
| D3.13 | SKIPPED | Same reason as D3.12: the tube-bank C, m table and bank factors come from a source with locator "missing" in spec/tube_bank.yaml; no independent table is on this machine. |
| D3.14 | partial | 0 rows invalid, 1..=25 nondecreasing, 20 and `u32::MAX` give 1, both layouts; the knot values are not compared with the table. |
| D3.15 | yes | `branch_and_limit_probes_d3` (`velocity_ratio`): st/D = 1 is `InvalidInput` and one step above 1 is accepted for both layouts; staggered S_D < 1 (st 1.2, sl 0.5) is `InvalidInput`; aligned ratio equals st/(st - 1) within 4 eps; the staggered ratio is never below the aligned ratio over five geometries on both sides of 2(S_D - 1) = S_T - 1; both types. |
| D3.16 | yes | `branch_and_limit_probes_d3` (`natural_ra_zero`): the four natural_external functions return a finite positive value at Ra = 0 (Pr = 0.7) and the smallest positive Ra is within 1e-5 of it; both types. |
| D3.17 | partial | Ra = 1e7 quarter-power side and upper jump (`discontinuities_...`); Ra = 0 is not asserted to be NoValue (the probe accepts both). |
| D3.18 | partial | `branch_and_limit_probes_d3` (`enclosure_annulus`): Hollands is constant (within 4 eps) at 1708 and one step below, and rises at 1800; Globe-Dropkin, Catton and MacGregor-Emery give `NoValue` at Ra = 0. Open: Ra = 5830 and the Catton H/L = 2 neighbours. |
| D3.19 | partial | `branch_and_limit_probes_d3` (`enclosure_annulus`): both annulus forms give `InvalidInput` at ratio 0.5 and 1, accept one step above 1 (value or `NoValue`), and give `NoValue` at Ra = 0. Open: effective Ra_c/Ra_s range endpoints. |
| D3.20 | partial | Colebrook non-convergence gives `NoValue`; zero roughness converges in range (`colebrook_non_convergence_is_no_value`); Swamee-Jain range endpoints not probed. |
| D3.21 | partial | Underflow gives `NoValue`, symmetry and scaling hold (`identities_...`); aspect 0/1 endpoints not probed. |
| D3.22 | partial | Pe endpoints and neighbours (`range_endpoints_and_neighbours`); Pe = 0 constant not probed. |
| D3.23 | yes | `opposing_mixed_convection_no_value` (exponents 3, 3.5, 4; base zero and negative) and Richardson flags at [0.1, 10] (`range_endpoints_and_neighbours`). |
| D3.24 | partial | `branch_and_limit_probes_d3` (`cylinder_more_extrapolation`): Sanitjai-Goldstein at Re = 1e5 is finite positive in both types. Open: Re/Pr endpoint flags of the added cylinder forms. |
| D3.25 | partial | Zero/nonfinite inputs covered by `edge_...` and `nan_and_infinity_...`; Popiel bounds and Kuehn-Goldstein Ra = 1e12 in f32 not probed. |
| D3.26 | partial | `edge_...` runs MAX and subnormal inputs in f32 with no non-finite value; the f32-versus-f64 precision rule at these points is not compared. |
| D4.1 to D4.21, D4.23 | yes (tests pass); tolerance reconciliation SKIPPED | Each property runs in the file that dod.md names. `cargo test --offline --tests` on this head: internal_turbulent 8, internal_classic 7, internal_laminar 8, laminar_entry_mean 4, shah_entry_mean 3, flat_plate 9, heat_flux_plate 1, cylinder_sphere 5, cylinder_more 2, tube_bank 8, natural_external 6, horizontal_plate 6, enclosure 6, annulus 6, liquid_metal 5, rectangular_duct 3, rough_friction 2, mixed_convection 3, natural_cylinders 3 tests; all passed, 0 failed. SKIPPED part: tolerances tied to O bounds need the error bounds of the cited sources (locator "missing" in the specs). |
| D4.7 | partial | Mixed mean at Re = Re_c equals laminar mean within 8 eps; mean = 2 x local not probed. |
| D4.13 | partial | Row correction rises to 1 at 20 rows (`identities_...`). |
| D4.20 | yes | Symmetry and scaling of the hydraulic diameter (`identities_...`). |
| D4.22 | partial | Symmetry and natural-to-zero limit (`opposing_mixed_convection_no_value`); scaling and Ri scaling not probed. |
| D4.24 | yes for the new probes | Each new tolerance is a small eps multiple tied to the operation count (8 or 16 eps) or an exact comparison; no monotonic claim crosses a branch. |

D1.23, D1.24, D2.21, D2.23 and D3.4: unchanged from the table above (D1.24 and D2.21 SKIPPED:
`ht` and upstream documentation absent).

F1 remainder (grade B) stays open for the SKIPPED and partial D3/D4 rows above; see follow-ups. Round 2 of this row added `branch_and_limit_probes_d3` (D3.7, D3.8, D3.9, D3.11, D3.15, D3.16, D3.18, D3.19, D3.24); `cargo test --offline --test sverif`: 16 passed, 0 failed, 0.18 s.

Gate for this row: `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh`
exited 0; the last stage was `XLL: UDF harness under wine` (54 registrations, 0 failures) and the last
line was `GATE GREEN`. This closes the earlier Wine environment failure for this run only; D7.7 is left
to fix row R3-2 (Recheck 5 below).

## Recheck 5: D5, D6 and D7 statements one by one (row SVERIF-FIX-R3-2)

This section was written on dev-001 in parallel with Recheck 4 (both rows started from the same
base) and was numbered Recheck 4 there; it is numbered 5 here only to keep the headings unique.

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

2026-12-26: closed. Every public free function in `src/` has a `Precision:` paragraph. Tests in
`tests/sverif.rs`: `every_public_function_has_a_precision_paragraph`, `annular_fin_f32_rounds_once`,
`zuber_constant_f32_rounds_once` (and `dittus_boelter_f32_rounds_once`). `inclined_plate_gravity` is
described as mixed (cosine in f64, product in the caller type) and has no one-rounding test. The
grade line is not changed; a new check gives the grade.

### F4 — grade C, open: stale scope text in PLAN.md (D6.6)

PLAN.md:62-65 calls present extensions and the Python package later work. Follow-up row
SVERIF-FIX-R4-2-SCOPE-DOCS.

2026-12-26: closed. PLAN.md now states three groups (in 0.1, added later, still absent) compared with
`src/` and the language folders. No test checks the paragraph; the grade line is not changed.

## Recheck 6: open findings after fix rows R3-1 and R3-2

Base: dev-001 at a0369184fe6f9545a3d00cbc370262bf0402cc13 (both fix rows merged). This row changes
only this report, docs/sverif/followups.md and the worker notes; no line of src/ or of the other
folders of Limits changes, and no new test is added.

Commands and results in this run:

- `cargo test --offline --test sverif`: 17 passed, 0 failed, 0 ignored (0.16 s). tests/sverif.rs
  holds no `#[ignore]` (checked by `no_ignore_or_skip_controls_in_test_sources`, which passes), so no
  test was turned on by this row and no ignored test names a finding.
- `python3 -I -c 'import mpmath'`: exits 0 (mpmath is present; the fresh points of Recheck 2 replay).
- `python3 -I -c 'import ht'`: `ModuleNotFoundError: No module named 'ht'`. The upstream package and
  the cited original sources are still absent and no network is used. Statements SKIPPED for that
  reason (D1.24, D2.21, D2.22, D3.12, D3.13, the X part of D7.1/D7.2 and the locator part of D6.4)
  stay SKIPPED with the same reason; mpmath alone cannot supply an upstream value or a table row.
- `grep -c 'Precision:' src/*.rs`: one hit only (src/internal_turbulent.rs). F3 is not fixed.
- PLAN.md (its "Later, not in 0.1" paragraph) still calls non-circular ducts and the hydraulic
  diameter, rough tubes, liquid metals, mixed convection and the Python package later work. F4 is not
  fixed.

### Statement table changes

None. Every row of the tables of Recheck 4 (D1 to D4) and Recheck 5 (D5 to D7) keeps its result:
the fix rows R3-1 and R3-2 wrote those tables, and this run reproduces their test evidence (17 tests
of tests/sverif.rs pass). The partial and SKIPPED rows listed there stay partial or SKIPPED.

### Finding status

- **F1 remainder — grade B, still open.** Partial or SKIPPED: D1.1 to D1.22 (inventory),
  D1.25, D2.1 to D2.19 (branch inventory), D2.20, D2.22, D3.3, D3.5, D3.10, D3.12 to D3.14,
  D3.17 to D3.22, D3.24 to D3.26, D4.1 to D4.23 (tolerance reconciliation), D4.7, D4.13, D4.22,
  D5.3, D5.4, D5.12 (fresh points through bindings), D6.1, D6.2, D7.1, D7.2. No test reproduces it;
  it is a gap in evidence, not a wrong value. Follow-ups R4-1, R4-4 and R4-5.
- **F2 — closed** (unchanged; `dittus_boelter_f32_rounds_once` passes).
- **F3 — grade C, still open** (D6.3): 53 of 54 public functions have no `Precision:` paragraph.
  Follow-up R4-2.
- **F4 — grade C, still open** (D6.6): stale later-scope text in PLAN.md. Follow-up R4-3.

### Final gate and grade

Gate: `mkdir -p target/sverif-tmp target/sverif-cache && TMPDIR="$PWD/target/sverif-tmp"
XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh`: exit 0; the last stage was
`XLL: UDF harness under wine` (54 registrations, 0 failures) and the last line was `GATE GREEN`.

The grade is the lowest grade of the open findings (F3 and F4, grade C).

## Recheck 7 (SVERIF-4-RECHECK-4): all statements on the code of 2026-12-26

Base commit 0f748c9cc1111acf22da5925102caa27e63d0c20. Date 2026-12-26. No line of `src/` or the other
protected folders was changed. `docs/sverif/dod.md` has the new section "Scope added since 2026-12-07"
with 41 statements (D1.26 to D1.32, D2.24 to D2.34, D3.27 to D3.36, D4.25 to D4.32, D5.14 to D5.16,
D6.7 to D6.9, D7.8 to D7.10). Public names: 56 at a0369184fe6f, 83 at the base.

### Commands

- `cargo test --offline --test sverif`: 28 passed, 0 failed, 1 ignored (about 0.3 s). The ignored test
  is `film_functions_name_x_before_delta_t` (F5); `-- --ignored` runs it and it fails
  (`left: "delta_t"`, `right: "x"`).
- `tools/sverif/fresh_points.py` (mpmath 1.4.1, 70 digits, no `ht`): 398 rows. 103 are new: 8 fin
  functions (annular points up to `outer_mr` 1100, short annuli, large `ml`), 10 phase-change functions
  (two fluids, film Reynolds number on both sides of 30, angle near pi/2) and first-order standard
  deviations of the 8 fin `_u` forms (mpmath derivatives). The annular and straight values are each
  checked inside the generator by a second method (base-normalised Bessel solution with the exact
  integral of `x I0` and `x K0`; exponential form of tanh).
- New tests: `fresh_points_f64`, `fresh_points_f32` (now with the new rows), `fresh_uncertainty_f64`,
  `fresh_uncertainty_f32`, `fresh_points_cover_new_families`, `new_fin_edges`, `new_phase_change_edges`,
  `new_family_properties`, `new_batch_checks`, `measured_and_propagate`. The old
  `no_ignore_or_skip_controls_in_test_sources` now allows only `#[ignore = "F<n>"]`.
- `first_invalid_argument_is_reported_first` skips the three `nusselt_film_*` functions (F5).

### Findings of the last report, read again

- **F1 remainder (B): still open.** D1.1 to D1.22 (signature inventory), D2.1 to D2.22 (branch inventory),
  D3 and D4 partial rows and D5 audit are not proven complete. Nothing in this row closed them.
- **F2: closed.** `dittus_boelter_f32_rounds_once` passes; two more inputs: the new f32 rows of
  `fresh_points_f32` and `annular_fin_f32_rounds_once` (15 and more annular inputs) pass.
- **F3: closed.** `every_public_function_has_a_precision_paragraph` passes; the two other inputs are
  `annular_fin_f32_rounds_once` and `zuber_constant_f32_rounds_once`, and the new batch statement
  D4.31 (`new_batch_checks`: f32 lanes equal the scalar f32 call for lengths 0 to 17). The mixed
  `inclined_plate_gravity` has no one-rounding test; D2.30 values pass at 4 fresh points in both types.
- **F4: closed.** PLAN.md lines 62 to 76 name the added families (rectangular duct, rough tubes, liquid
  metals, mixed convection, `phase_change`, `fin`, `_u`/`_propagate`, batch, the language folders) as
  present; the "still absent" list holds only impinging jets, fluid properties, units, calculator
  pages, printed-table comparison and the platform matrix. The names were compared with `src/` and the
  folder list of the repository root.
- **F5 (C), open, new:** the film functions check `delta_t` before `x` (and `length`), against the
  signature order. Input: `nusselt_film_thickness(water, 9.75, x = 0, delta_t = 0)`. Expected
  `InvalidInput` naming `x`; found `delta_t`. Test: `film_functions_name_x_before_delta_t`.

### Statement table

| Ids | Result | Evidence / reason |
|---|---|---|
| D1.1 to D1.22 | SKIPPED | Signature and argument-order inventory of the 54 old spec functions is still not mapped statement by statement (F1). The gate compiles every function through the spec check. |
| D1.23 | yes | Gate `check_specs`; unchanged. |
| D1.24 | SKIPPED | Upstream documentation not available offline. |
| D1.25 | yes | PLAN.md:62-76 groups, compared with `src/` (see F4). |
| D2.1 to D2.22 | SKIPPED | Branch inventory (F1); fresh rows replay for all old functions (`fresh_points_f64`, `fresh_points_f32`). Not checked in this row beyond that replay. |
| D2.23 | yes | `dittus_boelter_f32_rounds_once`. |
| D3.1 to D3.3, D3.5 to D3.26 | SKIPPED | Partial checks pass (`edge_zero_subnormal_extreme_give_finite_or_error`, `range_endpoints_and_neighbours`, `discontinuities_pole_and_branch_switch`); not checked in this row for each old function. |
| D3.4 | yes | `in_range` is used in `new_phase_change_edges` (Re = 30 inside, above flagged). |
| D4.1 to D4.24 | SKIPPED | Not checked in this row; the gate runs the old property tests. |
| D5.1 to D5.13 | SKIPPED | Not checked in this row; gate binding suites pass. |
| D6.1, D6.2, D6.4, D6.5 | SKIPPED | Not checked in this row; gate doc checks pass. |
| D6.3 | yes | F3 closed (above). |
| D6.6 | yes | F4 closed (above). |
| D7.1 to D7.3, D7.5 | SKIPPED | Not checked in this row; the gate runs `replay_guard` and the core build. |
| D7.4 | yes | `no_ignore_or_skip_controls_in_test_sources` (only `#[ignore = "F5"]` is allowed). |
| D7.6, D7.7 | yes | Gate: see the final gate below. |
| D1.26 | yes | `tests/sverif.rs`: the 8 fin functions are called in `call_new` and `new_fin_edges` in f32 and f64, with the spec argument order. |
| D1.27 | yes | `call_u` calls the 8 `_u` forms; `measured_and_propagate` calls `_propagate`. |
| D1.28 | yes | `call_new` and `fluid_calls` call the 10 phase-change functions with `Saturation`. |
| D1.29 | yes | `new_batch_checks` calls the 3 batch functions and `batch_kernel`. |
| D1.30 | yes | `measured_and_propagate`; `in_range` in `new_phase_change_edges`. |
| D1.31 | SKIPPED | Only the fin `_u`/`_propagate` pairs were checked (one pair run); the full inventory is not checked in this row. |
| D1.32 | yes | PLAN.md:70-73 names `phase_change`, `fin`, `_u`/`_propagate` and batch forms as present. |
| D2.24, D2.25 | yes | `fresh_points_f64/f32` rows of the straight and pin forms; `new_family_properties` (straight = pin). |
| D2.26 | yes | `fresh_points_f64/f32`, 14 annular rows, outer radius to 1100. |
| D2.27 | yes | `fresh_points_f64/f32` rows of `corrected_fin_length` and `overall_surface_efficiency`. |
| D2.28, D2.29 | yes | Rows of the four boiling functions and `zuber_large_plate_constant` (pi/24 from mpmath). |
| D2.30 | yes | 4 rows of `inclined_plate_gravity` (g cos(angle)). |
| D2.31, D2.32 | yes | Rows of the three film functions, `condensate_flow_per_width`, `film_reynolds_number`. |
| D2.33 | yes | `new_batch_checks`: lanes equal the scalar results (`assert_eq` on the whole result) for lengths 0 to 17. |
| D2.34 | yes | `fresh_uncertainty_f64/f32`: bits of the value equal the plain call; standard deviation within 1024 eps of the mpmath derivative result (8 fin functions, one point each). Other modules not checked in this row. |
| D3.27 | yes | `new_fin_edges`: ml = 0 gives 1; 1e10 gives 1/ml within 1e-5; MAX is finite or NoValue; NaN, infinity, negative name `ml`. |
| D3.28 | yes | `new_fin_edges`: equal radii give 1; `inner_mr`, `outer_mr`, `tip_parameter` named in order; (700,1100), (1000,1001), (90,5000) finite in (0,1). |
| D3.29 | yes | `new_fin_edges`: zero length, zero area, bad efficiency and areas named. |
| D3.30 | no | F5: `x` before `delta_t` not kept by the film functions. Other fields and the order for the rest pass (`new_phase_change_edges`). |
| D3.31 | yes | `new_phase_change_edges`: Re = 30 in range; above 30 flagged. |
| D3.32 | yes | `new_phase_change_edges`: angle 0 and 1.57 accepted; pi/2, 1.6, NaN, infinity rejected. Negative angle not tested. |
| D3.33, D3.34 | yes | `new_batch_checks`: `BatchError { expected, found }`, nothing written, bad lane stays in its lane. |
| D3.35 | yes | `measured_and_propagate`. |
| D3.36 | SKIPPED | Not checked in this row: no jump input of a `_u` function was run. |
| D4.25, D4.26 | yes | `new_family_properties`. |
| D4.27, D4.28, D4.29, D4.30 | yes | `new_family_properties`: cubic law, round trip, constant, g^(1/4), film identities, inclined decrease. |
| D4.31 | yes | `new_batch_checks`. |
| D4.32 | yes | `measured_and_propagate`: `_u` equals `_propagate`; identity matrix same; three bad matrices give `BadCorrelation`. |
| D5.14 to D5.16 | SKIPPED | Not checked in this row: the bindings were not run here. The names exist in `capi`, `wasm`, `go`, `python` (`git grep`). |
| D6.7 | yes | `every_public_function_has_a_precision_paragraph` and gate doc checks. |
| D6.8, D6.9 | SKIPPED | Not checked in this row. |
| D7.8 | yes | `tests/fin.rs`, `tests/phase_change.rs`, `tests/batch.rs` exist and pass in the gate. |
| D7.9 | SKIPPED | Not checked in this row. |
| D7.10 | yes | The only ignored test is `film_functions_name_x_before_delta_t` (F5); it fails when run with `--ignored`. |

### Final gate and grade

See the result line of the gate in the final message of the row. The grade is the lowest grade of the
open findings: F5 (C) and F1 remainder (B) are open, so the grade is C. Statements of class D2 and D3
that are SKIPPED stay as in earlier reports; no grade A is given.

SVERIF: C 2026-12-26 0f748c9cc1111acf22da5925102caa27e63d0c20

## Repair disposition (2026-12-31)

This section records repairs, not a new independent check or grade. The historical sections above
retain their results for the heads they checked. Current finding and statement dispositions are
listed individually in `docs/sverif/followups.md#statement-ledger`.

F5 is repaired. The enabled `film_functions_name_x_before_delta_t` first failed with delta_t
instead of x on the unchanged implementation; it now passes in f32 and f64. The film exclusion
in the general first-error test is removed. The helper validates fluid and gravity, then distance,
then temperature, before evaluating precisely the previous expression. `film_valid_results_keep_their_bits`
checks those expressions at the fresh film inputs. The Go regression similarly fails against the
base implementation and passes after the corresponding validation-order repair.

The new signature inventory found and repaired a spec/declaration spelling mismatch in
`tube_bank_max_velocity_ratio`: the Rust parameter is longitudinal_pitch, while the error field
remains sl_over_d. The citation-status regression found and repaired the contradictory unread
phase-change citation. Method-link and both-precision uncertainty-jump checks are also enabled.
The available extension budgets now constrain fresh-point checks without widening their prior caps;
headerless/absolute-bound exceptions are explicit and remain exploratory evidence.

Focused validation (Cargo commands use `nice -n 10`, `--offline --locked -j 2`):

- Core `--test sverif`: all enabled tests pass, no ignored test. Individual probes are below one second.
- Core `--test phase_change`: 9 pass; `--test replay_guard`: 15 pass;
  `--test number_forms`: 2 pass. `uncertain_part2/3/4/u`: 35 pass (longest file 10 seconds).
- C `--test phase_change --test replay`: 11 pass, including ABI inventory, error identity and both precisions.
- `node --test wasm/tests/fin.mjs wasm/tests/phase_change.mjs`: 7 pass after rebuilding wasm.
- Python ctypes phase-change tests against the rebuilt C library: 5 pass.
- Go `go test -p 2 -run 'Test(PhaseChange|Film)' -count=1 .`: passes in the Go folder.
- Spec, fixture manifest, number-form completeness and lint-baseline checks pass.

The `mw-test` wrapper cannot collect this Rust target: it passes the unsupported `--collect-only`
argument to Cargo. Direct focused Cargo commands above were used instead. The full gate is reserved
for the factory by the session instruction; no GATE GREEN result is claimed on this head.

F1 remains open in part. The ledger names the missing repository-local audits as remaining work,
separately from unavailable upstream documentation/package evidence. In particular the complete
branch matrix, extension tuple exclusion, all endpoint cases, per-assertion tolerance reconciliation,
fresh O parity through every binding, and semantic per-item documentation audit are not closed.
The presence of python/pyo3 also makes the earlier absent-surface exclusion stale; it needs an
inventory and replay. No unavailable X value, unwritten audit or unrun gate is counted as a pass.

## Package audit repair (2026-12-31)

The unpacked package failed to compile `tests/sverif.rs` because its new citation audit
embedded specs excluded from the package. The new signature and method-link audits would
also require excluded repository files at runtime. These three checks now belong to
`tests/check_fn_docs.rs`, the existing repository-only documentation target. Their assertions
are retained; the numerical verification target remains packaged. This is a packaging repair,
not a new independent grade or a closure of the remaining F1 audits.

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

## Independent R5 recheck (2027-01-01)

Assigned base: de30ba3ae459a6bbc96c23d639e1d5d309b5117c. The supplied checkout
also includes the endpoint repair at f9d2d11b9bd9c76c02a43fbeea9b2e415502e0f9.
All commands below ran on that checkout. Historical sections above retain their earlier
results; this statement table and these findings supersede earlier dispositions.
No implementation, spec, fixture or tolerance is repaired. The Go difference report is
refreshed through its generator, rather than edited by hand. The full gate is reserved
for factory merge validation under the session rule; no GATE GREEN is claimed here.

### Current statement table

S = verification target; E = its endpoint tests; D = documentation audit and examples;
Q = pairing/matrix/batch-order tests; P = original property and new-family targets;
N = focused no-default-features targets; C = C targets; H = focused gate fragments;
W = wasm; Y = Python; G = Go; B = assertion/row-bound audit; T = oracle regeneration;
M = manifest/spec/number-form/lint checks; F = Float compile-fail doctest;
L = unavailable permitted external evidence. Commands and outcomes follow the table.
A partial result is not a pass for the full statement. A case-limited yes certifies
only the stated inventory; neither finite replay nor regeneration proves every float.

| Statement | Result | Rechecked evidence and remaining limit |
|---|---|---|
| D1.1 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.2 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.3 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.4 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.5 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.6 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.7 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.8 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.9 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.10 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.11 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.12 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.13 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.14 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.15 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.16 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.17 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.18 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.19 | yes | D: `spec_signatures_match_public_declarations`; S: both fresh replays. Exact spec/declaration signatures and both-type consumers pass. |
| D1.20 | yes | S: `shared_api_both_precisions`, both fresh replays; public items, result operations, trait bounds and enum declarations. |
| D1.21 | yes | S: `shared_api_both_precisions`; F: external Float implementation compile-fail doctest passes. The private Sealed supertrait is retained. |
| D1.22 | yes | S: `shared_api_both_precisions`, both fresh replays; public items, result operations, trait bounds and enum declarations. |
| D1.23 | yes | M: 22 specs, 73 listed functions, 91 implementations, all consistent; S calls the represented functions without a stub failure. |
| D1.24 | SKIPPED (evidence limit) | L: no supplied upstream inventory; ht lookup returns None. All 408 fresh route X cells are empty. Local replay cannot certify upstream completeness or agreement. |
| D1.25 | yes (scope discrepancy documented) | PLAN.md:62-76 classifies present extensions and remaining exclusions; checked against the present spec inventory. This supersedes the older blanket exclusion wording in this criterion. |
| D2.1 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.2 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.3 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.4 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.5 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.6 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.7 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.8 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.9 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.10 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.11 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.12 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.13 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.14 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.15 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.16 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.17 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.18 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.19 | SKIPPED (partial; branch coverage closed) | S: `spec_branch_matrix_replays_both_types` and T reproduce 244 rows covering the spec regimes in both widths. Fresh-input row-specific forward bounds remain unresolved; see F1 tolerance finding. Zukauskas table origin is an evidence limit. |
| D2.20 | yes with finite-domain exceptions | S: `fresh_tuple_exclusion_regressions` and package replay; T: `check_replay.py` checks all fixture/data tuple layouts after type rounding. Complete sets 1..19, zero-argument constants and finite zero-height fin cases are counted exceptions, not fresh tuples. |
| D2.21 | SKIPPED (evidence limit) | L: no supplied upstream inventory; ht lookup returns None. All 408 fresh route X cells are empty. Local replay cannot certify upstream completeness or agreement. |
| D2.22 | SKIPPED (partial; limits recorded) | B lists missing bounds and the Richardson data/spec conflict; D4.15 has no numeric spec threshold. T labels oracle-table regimes. External origin, ranges, table values and locators remain limits; no new bound or source is invented. |
| D2.23 | SKIPPED (partial) | S: Dittus-Boelter, annular-fin and Zuber round-once regressions pass. T rounds each matrix f32 reference directly once from 80-digit O at exact f32 inputs. This does not prove every implementation follows the universal arithmetic rule; D records caller-type arithmetic elsewhere. |
| D3.1 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.2 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.3 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.4 | yes | S: `shared_api_both_precisions` checks in_range and checked, preserving the value or the OutOfRange name. |
| D3.5 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.6 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.7 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.8 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.9 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.10 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.11 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.12 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.13 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.14 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.15 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.16 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.17 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.18 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.19 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.20 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.21 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.22 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.23 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.24 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.25 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D3.26 | yes for generated D3 cases | E: exact outcomes in both types, runtime inventory and removed-function controls pass. T reproduces 5048 cases, including endpoint neighbors, first-invalid order, special inputs, knots, limits and exact error/flag identity. This certifies the declared cases, not an exhaustive floating-point proof. |
| D4.1 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.2 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.3 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.4 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.5 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.6 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.7 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.8 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.9 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.10 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.11 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.12 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.13 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.14 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.15 | SKIPPED (missing acceptance detail) | P heat-flux/isothermal comparisons pass; B explicitly reports no threshold in the spec for the stated few-per-cent comparison. No test constant is promoted to a spec acceptance bound. |
| D4.16 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.17 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.18 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.19 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.20 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.21 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.22 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.23 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D4.24 | SKIPPED (partial) | P: the original property target passes; S identity/limit probes and B explicit-bound/negative controls pass. Every original assertion still needs its own row/header interpretation and independently justified propagation over its full grid. A smaller borrowed budget is not a proof. |
| D5.1 | yes for typed C headers and ABI | C: header_types target and H runtime C consumer pass. Generated exact prototype assignments, every struct size/alignment/offset, constants and version are checked; removed-function control fails as required. |
| D5.2 | yes for offered wasm surface | W: 27884 exact corpus comparisons and 15 wrapper tests pass. Generated per-function exclusions record absent constant/batch/measured entry points and propagation restrictions; no absent surface is counted as a failure. |
| D5.3 | SKIPPED (strict parity fails) | G: pure-Go audit/missing-function/detail tests pass, but strict rust-parity exits 1 with 18434 exact differences, including 1794 error/flag differences. Audit success is not parity success. |
| D5.4 | yes for offered cgo surface | G: cgo TestRust and fixture/status/enum/sentinel tests pass with exact corpus replay. The package offers 31 scalar correlations; exclusions are explicit in parity-surfaces.md. |
| D5.5 | yes for offered Python scalar surface | Y: both required ctypes and native pyo3 layers replay the exact corpus; the constant is included. Missing-function mutations and pyo3 error tests pass; absent named measured/propagation/batch surfaces are documented. |
| D5.6 | yes for typed C headers and ABI | C: header_types target and H runtime C consumer pass. Generated exact prototype assignments, every struct size/alignment/offset, constants and version are checked; removed-function control fails as required. |
| D5.7 | SKIPPED (partial) | C: null, enum, input, NoValue, output preservation and encoded error checks pass. Public safe calls do not trigger panic/unknown fallback paths; no injected-fault proof is supplied. |
| D5.8 | yes for exercised wasm errors | W compares exact error kinds, encoded positions, warnings and standard-deviation input names; wrapper error tests pass. Derived warning names absent from the ABI remain explicitly excluded. |
| D5.9 | SKIPPED (partial; pure-Go differences) | G: sentinel/status/enum and unavailable-detail tests pass for offered surfaces; strict pure-Go corpus still differs in error identity and flags. See generated parity.md for reproduced inputs and bits. |
| D5.10 | yes for exercised Python errors | Y: native error tests and exact scalar parity pass for both layers. This proves the exercised errors; loader/error paths outside the named targets are not an exhaustive fault-injection audit. |
| D5.11 | yes for exercised shared items | S shared API, G Go shared/status tests, W wrapper tests and Y package/error/parity consumers pass; no binding-surface absence is hidden. |
| D5.12 | SKIPPED (partial; pure-Go parity fails) | C, cgo, W and Y compare identical inputs with Rust bits on offered surfaces. Strict pure-Go comparison fails. Full cross-binding parity therefore remains open; fixture replay cannot substitute for exact parity. |
| D5.13 | yes for offered Python scalar surface | Y: both required ctypes and native pyo3 layers replay the exact corpus; the constant is included. Missing-function mutations and pyo3 error tests pass; absent named measured/propagation/batch surfaces are documented. |
| D6.1 | yes for repository-local argument inventory | D: missing argument/property-location negative controls, signature inventory, current generated function audit and printed examples all pass. External accuracy of empirical ranges remains under L. |
| D6.2 | yes for repository-local documentation | D: examples execute, missing sections are rejected, links resolve and generated function-audit.md is current. Existing provenance is recorded; no unread external locator is certified. |
| D6.3 | SKIPPED (partial; local inventory closed) | D records each plain/generated/uncertainty arithmetic contract and distinguishes phase-change slope/gradient methods; S paragraph and three round-once probes pass. This structured inventory is not independent semantic proof of every coefficient operation; D2.23 remains partial. |
| D6.4 | SKIPPED (evidence limit) | D local citation/scope/link checks and PLAN present-extension classification pass. L: external origin, tables, ranges, locators and upstream-form differences require permitted source evidence not supplied offline. |
| D6.5 | yes | S: `shared_api_both_precisions`, existing range/error tests and phase-change tests distinguish invalid input, NoValue, flagged values and checked OutOfRange. |
| D6.6 | SKIPPED (evidence limit) | D local citation/scope/link checks and PLAN present-extension classification pass. L: external origin, tables, ranges, locators and upstream-form differences require permitted source evidence not supplied offline. |
| D7.1 | yes for local generator/header/route audit | M manifest/spec checks and D generator/header metadata-removal controls, new-family headers and spec-to-existing-test route inventory pass; T independently regenerates retained verification data. Absent fresh X stays an L limit. |
| D7.2 | SKIPPED (partial) | B and S extension-row replay use the actual row k/scale, typed epsilon, header-relative or absolute bound. Widening controls pass. Fresh-point transfer budgets and remaining D4 forward-bound proofs are unresolved; Richardson zero-data conflict is reproduced. |
| D7.3 | yes | S: all 15 replay guards pass, rejecting changed values, flags and errors. |
| D7.4 | yes within scanned surfaces | S skip-control scan passes. Its one F1 ignore is explicitly rerun with --ignored --exact and fails as reported; no ignored failure is counted as a pass. |
| D7.5 | SKIPPED (merge/platform validation) | N focused no-default-features targets pass; H dependency policy permits only libm and approved num_core without dev/build dependencies. Embedded/platform/allocation-wide gate checks remain with merge validation. |
| D7.6 | yes for this documentation recheck | Only verification report/follow-ups, generator-made Go parity report, changelog part and required worker notes change. No tests or production code are added; no board/service/Petri operation is performed. |
| D7.7 | SKIPPED (merge validation) | The worker rule prohibits the whole gate. Factory merge validation must establish tools/gate.sh exit 0 and final GATE GREEN; this session makes no gate-pass claim. |
| D1.26 | yes (named probes) | S: call_new/new_fin_edges and both fresh replays instantiate fin functions; R signature comparison passes. |
| D1.27 | yes (local inventory) | Q: `u_and_propagate_names_pair` checks both name sets; S fin consumers and Q matrix calls execute paired forms. This is a name/call inventory, not a universal derivative proof. |
| D1.28 | yes (named probes) | S: call_new/new_phase_change_edges; R signature comparison passes. |
| D1.29 | yes (named probes) | S: new_batch_checks compiles and calls batch functions in both types. |
| D1.30 | yes (named probes) | S: measured_and_propagate and shared_api_both_precisions. |
| D1.31 | yes (local inventory) | Q: `u_and_propagate_names_pair` checks both name sets; S fin consumers and Q matrix calls execute paired forms. This is a name/call inventory, not a universal derivative proof. |
| D1.32 | yes (named probes) | PLAN.md:70-73 names fin, phase_change, uncertainty and batch as present. |
| D2.24 | yes (named probes) | S: fresh_points_f64/f32 and new_family_properties. |
| D2.25 | yes (named probes) | S: fresh_points_f64/f32 and new_family_properties. |
| D2.26 | yes (named probes) | S: fresh_points_f64/f32 including large annular arguments; independent generator integral check passes. |
| D2.27 | yes (named probes) | S: fresh_points_f64/f32 for corrected length and surface efficiency. |
| D2.28 | yes (named probes) | S: fresh_points_f64/f32 for Rohsenow and inverse. |
| D2.29 | yes (named probes) | S: fresh_points_f64/f32 for Zuber; zuber_constant_f32_rounds_once. |
| D2.30 | yes (named probes) | S: fresh_points_f64/f32 for gravity. |
| D2.31 | yes (named probes) | S: fresh_points_f64/f32 for all film functions; film_valid_results_keep_their_bits. |
| D2.32 | yes (named probes) | S: fresh_points_f64/f32 for flow and film Reynolds number. |
| D2.33 | yes (named probes) | S: new_batch_checks compares complete scalar results for both types. |
| D2.34 | SKIPPED (partial) | S: both fresh uncertainty replays pass, now including ten additional module rows as well as fin cases; Q checks paired nominal/deviation results per module. A full independent derivative comparison for every measured function is not supplied. |
| D3.27 | yes (named probes) | S: new_fin_edges. |
| D3.28 | yes (named probes) | S: new_fin_edges. |
| D3.29 | yes (named probes) | S: new_fin_edges. |
| D3.30 | yes for generated field/order cases | E: saturation field/domain cases and first-invalid cases pass in both types; S film order and preserved-bit regressions pass. The generated matrix replaces the earlier missing-field-audit evidence. |
| D3.31 | yes (named probes) | S: new_phase_change_edges. |
| D3.32 | yes | E: `negative_inclination_is_admissible` and both outcome replays accept negative inclination and zero, check signed angular endpoints and reject invalid gravity. S phase-change edges pass. |
| D3.33 | yes (named probes) | S: new_batch_checks. |
| D3.34 | yes (named probes) | S: new_batch_checks. |
| D3.35 | yes (named probes) | S: measured_and_propagate. |
| D3.36 | yes for mapped jump/slope cases | E: both typed uncertainty tables replay jumps, corners and nonfinite slopes with nonzero and exact deviations; S jump and U uncertainty tests pass. This is the mapped seam inventory, not an exhaustive derivative theorem. |
| D4.25 | yes (named probes) | S: new_family_properties. |
| D4.26 | yes (named probes) | S: new_family_properties. |
| D4.27 | yes (named probes) | S: new_family_properties. |
| D4.28 | yes (named probes) | S: new_family_properties. |
| D4.29 | yes (named probes) | S: new_family_properties. |
| D4.30 | yes (named probes) | S: new_family_properties. |
| D4.31 | yes | Q: `batch_bits_and_reverse_order` checks both widths, lane position, tested lengths and reversed order against scalar bits; S batch checks and P batch target pass. |
| D4.32 | yes for per-module matrix cases | Q: `matrix_cases_each_module` checks paired calls, no matrix, identity, asymmetric, nonunit diagonal and non-positive-semidefinite matrices. Per-module checks pass; tolerance derivation remains subject to B. |
| D5.14 | SKIPPED (partial; pure-Go parity fails) | C, cgo, W and Y compare identical inputs with Rust bits on offered surfaces. Strict pure-Go comparison fails. Full cross-binding parity therefore remains open; fixture replay cannot substitute for exact parity. |
| D5.15 | SKIPPED (partial; audited surfaces pass) | Q proves Rust batch/scalar bits and order. The C, pure-Go, cgo, wasm and Python parity inventories explicitly record absent batch entry points; no absent entry point is treated as a failure. Other language-folder coverage is outside this corpus. |
| D5.16 | SKIPPED (partial; pure-Go parity fails) | C measured/propagation corpus and W offered f64 propagation comparisons pass. Python and cgo absent named surfaces are excluded explicitly. Pure-Go measured/propagation outputs still differ; complete gradients and all covariance errors remain outside the corpus. |
| D6.7 | SKIPPED (partial; external/semantic limits) | D per-argument, printed-example, method-link and phase-change arithmetic inventory checks pass; S precision paragraphs pass. Universal semantic arithmetic proof and external locator accuracy remain as D6.3/L. |
| D6.8 | yes | D: `unread_citations_do_not_claim_a_reading`; unread phase-change citation corrected; fin/film derivations remain identified in specs/method pages. |
| D6.9 | yes | D: `new_family_method_links_resolve` checks links to actual method-page headings. |
| D7.8 | SKIPPED (gate portion) | P and N new-family targets pass, with focused test execution below one minute per target. Full gate/platform completion is reserved for the factory. |
| D7.9 | yes for local generator/header/route audit | M manifest/spec checks and D generator/header metadata-removal controls, new-family headers and spec-to-existing-test route inventory pass; T independently regenerates retained verification data. Absent fresh X stays an L limit. |
| D7.10 | yes for present verification ignore | S has one F1-named ignored Richardson conflict; its explicit isolated run exits 101 with the reported NoValue. All ordinary verification tests pass; no failing reproduction is promoted to a pass. |

### Reproduced commands and results

The focused runner supplies offline/locked Cargo options and the two-job CPU limit.
`--full` keeps the named targets; none of the commands below is the whole gate.
All successful commands exit 0 unless a deliberate failure is explicitly stated.

- **S/D/Q:** `mw-test tests/sverif.rs tests/check_fn_docs.rs tests/replay_guard.rs
  tests/sverif_pairs.rs tests/properties.rs tests/doc_examples.rs
  tests/phase_change_uncertain.rs tests/validation_report.rs --full` passes.
  S has 47 passed and one ignored; Q has three passed, and validation_report has two.
  The S run takes 20.72 seconds, including its child-process rejection controls.
  Endpoint and bound package checks execute their named children with empty PATH;
  no absent external executable silently turns a child into a pass.
- **E:** the same S invocation passes `endpoints::spec_endpoint_inventory`,
  `removed_function_is_named`, `exact_endpoint_outcomes`, `exact_endpoint_outcomes_f32`,
  `negative_inclination_is_admissible` and `endpoint_replay_needs_no_external_tools`.
  Live spec metadata equals the packaged inventory. Every removed function is named.
  These replace the earlier report's missing endpoint/first-error/field matrix evidence.
- **P:** `mw-test tests/internal_turbulent.rs tests/internal_classic.rs
  tests/internal_laminar.rs tests/laminar_entry_mean.rs tests/shah_entry_mean.rs
  tests/flat_plate.rs tests/heat_flux_plate.rs tests/cylinder_sphere.rs
  tests/cylinder_more.rs tests/tube_bank.rs tests/natural_external.rs
  tests/horizontal_plate.rs tests/enclosure.rs tests/annulus.rs tests/liquid_metal.rs
  tests/rectangular_duct.rs tests/rough_friction.rs tests/mixed_convection.rs
  tests/natural_cylinders.rs tests/fin.rs tests/phase_change.rs tests/batch.rs
  tests/uncertain_part2.rs tests/uncertain_part3.rs tests/uncertain_part4.rs
  tests/uncertain_u.rs tests/number_forms.rs --full` passes all 27 named targets
  (28 seconds including runner/build overhead). Passing the existing properties does
  not supply the missing independent bound derivations described under F1.
- **N:** `mw-test tests/check_fn_docs.rs tests/sverif.rs tests/fin.rs
  tests/phase_change.rs tests/batch.rs tests/uncertain_part2.rs tests/uncertain_part3.rs
  tests/uncertain_part4.rs tests/uncertain_u.rs tests/number_forms.rs
  tests/sverif_pairs.rs --full --no-default-features` passes (45 seconds including
  runner/build overhead). The one known Richardson ignore is retained.
- **F:** `nice -n 10 cargo test --offline --locked -j 2 --doc float
  -p ricemath-ht-conv` passes the external Float implementation compile-fail example
  at `src/float.rs:21`; one compile-fail test actually runs. This proves refusal;
  the private Sealed supertrait explains the restriction.
- **C:** `mw-test capi/tests/header_types.rs capi/tests/parity.rs capi/tests/replay.rs
  capi/tests/fin.rs capi/tests/phase_change.rs capi/tests/number_forms.rs --full
  -p ricemath-ht-conv-capi` passes. Exact parity covers 388 function/type groups and
  52972 cases; removing Dittus-Boelter is rejected by name. Typed-header source,
  current pointer inventory, missing-function control and C99/static checks pass.
- **H:** the isolated `tools/gate.d/50-capi-header-types.sh` fragment is run with a
  printing `step` helper and `set -eu`. The first run cannot create its executable
  because its build-output directory is absent. After `mkdir -p target/capi`, the
  unchanged fragment passes, exit 0, including runtime layouts/constants/version.
  The prerequisite failure is not counted as a pass.
  `bash tools/gate.d/45-document-audit.sh` passes: only libm and approved num_core,
  no dev/build dependencies, and a current generated document inventory.
- **W:** `nice -n 10 cargo build --offline --locked -j 2 --release
  --target wasm32-unknown-unknown -p ricemath-ht-conv-wasm` passes.
  `node wasm/tests/parity.mjs
  target/wasm32-unknown-unknown/release/ricemath_ht_conv_wasm.wasm` passes:
  27884 results equal Rust, 25908 rows excluded by documented API surface.
  `mw-test wasm/tests/fin.mjs wasm/tests/phase_change.mjs wasm/tests/uncertain.mjs
  --full` passes 15 tests, zero skipped. The constant, absent batch/measured calls,
  f32 propagation, and correlation/derived-warning-name restrictions stay explicit
  in the generator-checked `parity-wasm-python.md`; absence is not a failed function.
- **Y:** `nice -n 10 cargo build --offline --locked -j 2 --release
  --manifest-path python/pyo3/Cargo.toml` passes. With `PYTHONPATH=python`,
  `PYTHONDONTWRITEBYTECODE=1`, `RICEMATH_HT_CONV_LIB` set to the release C shared
  library and `RICEMATH_HT_CONV_PYO3` to the release native module, run
  `nice -n 10 python3 -m pytest -q -p no:cacheprovider python/tests/test_parity.py
  python/tests/test_pyo3_errors.py python/tests/test_phase_change.py
  python/tests/test_package.py`: **372 passed in 2.67 seconds**. Both layers are
  required; the constant and missing-function mutations are included. This is the
  existing Python binding suite, not a newly introduced project test framework.
- **G:** `nice -n 10 go test -C go -p 2 -run 'Test(Rust|PhaseChange|Film)'
  -count=1 .` passes (3.526 seconds). These audit/missing-function/detail tests do
  not claim strict pure-Go parity. `nice -n 10 go test -C go -p 2
  -tags ricemath_capi -run
  'Test(Rust|FixtureAgreement|StatusErrors|InvalidEnums|CgoErrorSentinels)'
  -count=1 ./cgo` passes (0.443 seconds) against the refreshed shared corpus.
- **B:** `python3 -I tools/sverif/assertion_bounds.py --check` prints
  `assertion bounds: PASS`; `--self-test` prints
  `assertion bounds negative controls: PASS`. S passes actual extension-row replay
  in both types and `rows::row_bounds_preserve_k_scale_and_typed_epsilon`.
  No bound is widened and no row's k/scale is replaced by a function maximum.
- **M:** `python3 -I tools/check_fixtures.py`: five manifest files match;
  `python3 -I tools/check_specs.py`: 22 specs, 73 listed functions, 91 implemented,
  all consistent; `python3 -I tools/gen_number_forms.py --check --complete`:
  14 modules, none missing; `python3 -I tools/lint/check_lints.py`:
  lint standard v1 passes with eight existing exceptions. Both
  `python3 -I tools/check_exact_numbers.py --self-test` and its ordinary invocation
  pass. No exception, tolerance, fixture or production code changes here.
- **T/D:** `python3 -I tools/sverif/check_replay.py` passes tuple rejection and
  spec branch/package metadata checks; `python3 -I tools/oracle/gen_document_audit.py
  --check`, `python3 -I tools/sverif/header_ptrs.py --check` and
  `python3 -I tools/sverif/wasm_python_surfaces.py --check` all pass.

Additional focused checks pass after the documentation update:
`mw-test tests/check_fn_docs.rs tests/doc_examples.rs tests/replay_guard.rs
 tests/properties.rs tests/phase_change_uncertain.rs --full` exits 0;
`nice -n 10 cargo test --offline --locked -j 2 -p ricemath-ht-conv --lib`
passes 95 tests, including the exact positive-subnormal unheated-factor regression;
the corresponding `--doc` command passes 106 ordinary doctests and one compile-fail
doctest. `python3 -I tools/check_basics.py --self-test`, its ordinary invocation,
and `python3 -I tools/check_pages.py` all exit 0. No new test or lint exception
is introduced by this documentation recheck.

### Independent regeneration and evidence limits

`python3 -I -c 'import mpmath'` succeeds (1.3.0); the fallback interpreter is not
needed. The ht module lookup returns None. The following temporary-output replay
ran with `python3 -I`; it reads only repository oracle/spec/data sources and makes
no call to the library under test:

```python
import importlib.util
import pathlib
import sys
import tempfile

root = pathlib.Path.cwd()

def load(name, path):
    spec = importlib.util.spec_from_file_location(name, root / path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module

fresh = load("recheck_fresh", "tools/sverif/fresh_points.py")
with tempfile.TemporaryDirectory(prefix="sverif-recheck-") as temporary:
    output = pathlib.Path(temporary)
    fresh.OUT = output / "fresh.tsv"
    fresh.branches.OUT = output / "branches.tsv"
    fresh.main()
    retained = root / "tests/sverif/generated"
    for made, name, skip in [
        (fresh.OUT, "fresh_points.tsv", 1),
        (fresh.branches.OUT, "branches.tsv", 0),
    ]:
        assert made.read_text().splitlines()[skip:] == (
            retained / name
        ).read_text().splitlines()[skip:]
    rows = fresh.OUT.read_text().splitlines()[2:]
    assert len(rows) == 408
    assert all(row.split("\t")[9] == "-" for row in rows)
    endpoints = load("recheck_endpoints", "tools/sverif/endpoints.py")
    endpoints.OUT = output / "endpoints.tsv"
    endpoints.main()
    assert endpoints.OUT.read_text().splitlines()[1:] == (
        retained / "endpoints.tsv"
    ).read_text().splitlines()[1:]
```

Result: **408 fresh rows, 244 branch replay rows, 5048 endpoint cases**.
Every compared data line matches. The fresh/endpoint dependency-version header is
excluded from equality; the branch table is byte-for-byte text equal. Fresh and
branch O use 80 digits; endpoints use 70. Regeneration is reproducibility of the
independent local oracle, not proof of external empirical coefficients or ranges.
The branch metadata distinguishes spec regimes from `oracle-table` detail omitted
from Zukauskas specs. Finite complete sets and constants are explicitly counted.
No unavailable X cell is counted as upstream agreement.

### Current findings and grade

- **F1 — grade B, open: incomplete verification and reproduced discrepancies.**
  Branch membership, tuple exclusion, the declared endpoint/first-error/field matrix,
  typed C ABI, local documentation/header/route inventory, Float refusal, paired
  names, matrix cases and batch reversal now have executed evidence above. These
  repository-local gaps are closed to the scope stated in the table. The remaining
  portions are not excused by missing external sources:
  - **Tolerance reconciliation remains open (D2.1–D2.19, D4, D7.2).** The assertion
    auditor preserves actual expressions and rejects widening; actual extension rows
    use their own bounds. A fresh point's borrowed/intersected k and an unexplained
    operation-count budget still do not prove its own forward error. Each original
    identity needs its own independently justified propagation over the stated grid.
    D4.15 has no numerical acceptance threshold in the spec. See `bounds.md`.
  - **Generated Richardson data/spec conflict remains open (D2.22/D7.2).**
    `mw-test tests/sverif.rs --full
    bounds::richardson_zero_data_conflicts_with_positive_result_spec --
    --ignored --exact` exits **101**: the one selected test fails with `NoValue`.
    Both mixed-convection data files declare `(gr=0,re=1)` equal to zero, while the
    positive-result spec requires NoValue. No numerical error/bound ratio exists.
    The ignore names F1 and is not counted as a pass; no data is hand-edited here.
  - **Pure-Go exact parity remains open (D5.3/D5.9/D5.12/D5.14/D5.16).**
    `nice -n 10 go run -C go ./cmd/rust-parity
    ../tests/sverif/generated/rust_parity.tsv` exits **1**:
    **18434 exact differences, including 1794 error/flag differences**.
    This supersedes the earlier generated 18252/1788 counts after R5 endpoint fixes.
    `python3 -I tools/sverif/go_report.py` reproduces the failure and refreshes
    `parity.md`; its exit 0 means the failure report was generated, not parity passed.
    For example, negative inclined gravity is valid in Rust but rejected in Go.
    Go audit tests passing cannot close this strict comparison.
  - **Remaining semantic/coverage audit stays open.** D2.23's universal arithmetic
    requirement is not proved by three regressions or a reference rounding policy.
    D2.34 needs independent derivatives beyond the mapped rows. C panic/unknown
    injection, complete gradients/covariance-error coverage and binding folders beyond
    the audited corpus remain unproved. Exact equality on supplied inputs is not an
    exhaustive reachable-error proof. API absences are exclusions, not defects.
- **F1 evidence limits — grade B, open.** D1.24 lacks a supplied upstream function
  list; D2.21 lacks ht and fresh route X values. The external-origin, coefficient-table,
  range and locator portions of D2.22/D6.4/D6.6 lack permitted source evidence.
  No local replay can close them. Only a permitted public academic paper, government
  publication or licence-compatible work, entered under the provenance rules, can
  supply that evidence. Paid standards and incompatible-licence code cannot be used.
  No source, number or locator is invented and no external input request is needed
  to record these explicitly assigned limits.
- **F2 — closed for the reported Dittus-Boelter precision defect.**
  S `dittus_boelter_f32_rounds_once` passes with zero ignore; annular-fin and Zuber
  round-once probes also pass. Universal D2.23 compliance remains separate under F1.
- **F3 — closed for missing precision paragraphs.**
  S `every_public_function_has_a_precision_paragraph` and D documentation/negative
  controls pass. The generated arithmetic inventory is current; semantic scope is
  bounded above and unread source accuracy is not certified.
- **F4 — closed for stale present-scope wording.** PLAN.md:62–76 names fin,
  phase-change, ducts, rough tubes, liquid metals, mixed convection, batch,
  uncertainty and bindings as present; it names the remaining exclusions separately.
  The D1.25/D1.32 scope comparison and D local inventory pass. External upstream differences
  remain a limit, rather than a reason to reopen this wording defect.
- **F5 — closed for film first-error order.** S
  `film_functions_name_x_before_delta_t`, `first_invalid_argument_is_reported_first`
  and `film_valid_results_keep_their_bits` pass in both types; E's field/order matrix
  and G's `TestFilmArgumentOrder` pass. No validation-order code is changed here.

The lowest grade of open findings is **B** (F1, including its evidence limits).
D7.7 and acceptance criterion 3 require the factory merge gate. The worker rule
prohibits that command here; neither a gate pass nor GATE GREEN is claimed.

### Retained review recheck (2027-01-01)

Declared base: `35026c55b55ee4537abae07cb1f526dd3645dc3a`.
The earlier command evidence above remains historical evidence from its stated checkout.
This continuation checks the two retained review findings against the declared base:

- `git diff --exit-code 35026c55b55ee4537abae07cb1f526dd3645dc3a --
  .github/workflows/gate-prerequisites.mjs` exits **0**. The workflow prerequisite
  test file already equals its base text; no workflow change or timeout relaxation
  is needed or made.
- `nice -n 10 node --test --test-name-pattern='CI JDK installer selects all runner platforms'
  .github/workflows/gate-prerequisites.mjs` exits **0**, one test passes.
- `nice -n 10 node --test .github/workflows/gate-prerequisites.mjs` exits **0**,
  **90 passed, zero failed, zero skipped**, including test 88, the offline JDK
  platform/checksum regression. The complete prerequisite file takes 9.14 seconds.
  The previously reported null exit status does not recur in either invocation;
  these passes do not establish the cause of that earlier failure.

The verification evidence was also rerun on the declared base:

- `mw-test tests/sverif.rs tests/check_fn_docs.rs tests/replay_guard.rs
  tests/sverif_pairs.rs tests/doc_examples.rs --full` exits **0** (30 seconds).
  The verification target has **47 passed, zero failed, one known ignore**;
  the pairing target has **three passed, zero failed**. This reruns the F2–F5
  numerical, precision-documentation, scope and first-error regression evidence.
- `python3 -I tools/sverif/assertion_bounds.py --check` and `--self-test`
  both exit **0**: assertion bounds and negative controls pass.
  `python3 -I tools/sverif/check_replay.py` exits **0**, including tuple
  exclusions and spec branch/package metadata. `tools/parts.py --check` passes.
- The explicitly selected ignored Richardson regression still exits **101**
  with `NoValue`, as reported under F1. Strict pure-Go replay still exits **1**
  with **18434 exact differences**. Neither reproduction is counted as a passing
  regression; their failures confirm the open findings.

The prerequisite gate step passes on the unchanged base version. The complete gate
remains for factory merge validation under the session rule. D7.7 is still pending
that gate, and no GATE GREEN is claimed. The open F1 findings and evidence limits
retain grade B; the closed F2–F5 findings retain their stated scope.

SVERIF: B 2027-01-01 35026c55b55ee4537abae07cb1f526dd3645dc3a
