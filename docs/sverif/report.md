# SVERIF-2 report: check of the code against docs/sverif/dod.md

Base commit bdd23ff. Date 2026-12-06. No line of src/, capi/, wasm/, go/, python/, spec/,
tests/fixtures/, tests/common/ or tools/oracle/ was changed.

## What was done

- tools/sverif/fresh_points.py made tests/sverif/generated/fresh_points.tsv: 165 rows for 33 functions,
  3 to 5 inputs each, none equal to a fixture input, exact in f32 and f64; oracle value by route O
  (mpmath 1.3.0, 17 digits). The upstream column is `-` (see tools missing).
- tests/sverif.rs replays the tsv in f64 and f32 with the route tolerance of tests/common/ and
  checks that NaN, infinity and negative inputs give `InvalidInput`.
- Stub grep `grep -rnE 'todo!|unimplemented!|panic!' src/`: no hit.

## Tools that were missing

- The earlier run could not invoke cargo. Retained-review verification now ran
  `cargo test --offline --locked -j 2 --test sverif`: 6 passed, 0 failed, 0 ignored (3.78 s).
  `cargo test --offline --locked -j 2 --test sverif -- --ignored`: 0 tests, exit 0.
  Cargo is available; statements below still marked SKIPPED need the broader audit, rather
  than a missing-cargo workaround. These test runs do not establish every D2/D3 statement.
- `ht` (route X, upstream): not installed; one install try (pip in target/sverif-venv) needed an
  approval and was not made. SKIPPED: every upstream comparison. The tsv column `x` is `-`.
- The oracle modules of 8 other generators (gen_cylinder_more.py, gen_heat_flux_plate.py, ...) are not
  used: fresh points exist only for the 33 functions of gen_fixtures.py. SKIPPED for the rest.
- Go, C, wasm, Python replay checks (D5): not run, SKIPPED.

## Statements

| Ids | Result | Evidence |
|---|---|---|
| D1.23 | yes (stub part only) | grep of src/ for todo!, unimplemented!, panic!: 0 hits. `status: planned` in spec/ not checked. |
| D2.1 to D2.23 | SKIPPED | fresh points exist (tsv), six tests in tests/sverif.rs pass; full per-statement coverage has not been audited. |
| D1.1 to D1.22, D1.24, D1.25 | SKIPPED | check_specs reports 19 specs and 54 implemented functions; remaining inventory audit not done. |
| D3.1 to D3.26 | SKIPPED | fresh-point error tests pass; full edge/regime coverage audit not done. |
| D4.1 to D4.24 | SKIPPED | fresh_points_f32 passes; full property audit not done. |
| D5.1 to D5.13 | SKIPPED | binding replay tests not read or run in this run. |
| D6.1 to D6.6 | SKIPPED | check_fn_docs.py passes (56 public functions); manual doc audit not done. |
| D7.1 to D7.6 | SKIPPED | see retained-review verification below; remaining suite/provenance audit not done. |
| D7.7 | SKIPPED | gate exits 1 at the final Wine harness: runtime directory is read-only; see below. |

## Findings

- FIX-1 run 2026-12-06: `cargo test --offline --locked -j 2 --test sverif` (cargo at ~/.cargo/bin, not on
  PATH) passed 6, failed 0, ignored 0. No compile or tolerance error, so tests/sverif.rs is unchanged.
  `ht` is still not installed (`which ht` fails), so `--upstream-src` was not run and route X stays SKIPPED.
  D5 replay: the gate stages for C, wasm, Go and Python passed in the earlier gate run; no per-statement
  D5 audit exists, and capi/tests/sverif.c is outside the files this row may change. D5 stays SKIPPED
  for that reason (not for a missing cargo). The Wine stage still blocks GATE GREEN here.
- F1 (grade B, still open): every statement marked SKIPPED above. The remaining reasons are: no `ht`,
  no per-statement audit of D1 to D7, no D5 replay audit, and the read-only Wine runtime directory.
  None of them is a missing cargo.
  Fresh-point runs found no wrong result; the unverified statements remain outside that evidence.

No finding of grade C, D or F, so there is no `#[ignore]` test; the `--ignored` run reports 0 tests, exit 0.
The crate grade is the lowest grade of the findings: B. It is provisional until F1 is closed by
SVERIF-FIX-1.

## Retained-review verification

The generator now annotates the oracle with `SupportsAbs[object]`, matching its use
in sensitivity scaling, and checks the optional import specification and loader.
`pyright tools/sverif/fresh_points.py` reports 0 errors and 0 warnings;
Ruff passes without new exceptions. Regeneration with mpmath 1.4.1 into temporary
output reproduces all 165 retained data rows exactly. The six focused Rust tests
pass; the ignored-test run has zero tests and exits 0.
The required gate was rerun after this correction: all stages through XLL build
and static analysis passed, including 159 Python, 981 Perl and 27 Excel tests.
The final Wine harness again exited 1 because its runtime directory is read-only,
with the same diagnostic recorded below. D7.7 remains SKIPPED; no gate pass is claimed.

The formatting failure was reproduced with `cargo fmt --all -- --check` and corrected
in tests/sverif.rs. Exact representability checks now compare bits, satisfying Clippy
without changing their meaning. The generator's lint failures were resolved without
exceptions; rerunning it with mpmath 1.4.1 into a temporary output reproduced all 165
retained data rows exactly (excluding the version header). No reference values changed.
The MATLAB package test stages outside the checkout even when TMPDIR points inside it;
this preserves the package builder's source-tree guard.


The required gate ran with local TMPDIR and XDG_CACHE_HOME. Formatting, Clippy, lint,
workspace tests, no_std checks, documentation, C, wasm, Go, Python, Perl, MATLAB
(including test_pkg: 2 of 2), Excel and XLL build/static analysis all passed.
The final XLL harness could not start: exit 1, `wineserver: mkdir <runtime-directory>:
Read-only file system` (runtime path redacted). A writable XDG_RUNTIME_DIR override
was ineffective. The focused Wine retry reproduced this failure. This is an environment
limitation, not evidence of a numerical or binding defect. GATE GREEN was not reached;
D7.7 remains SKIPPED and included in F1. Rerun the unchanged gate where Wine can create
its runtime directory.


SVERIF: B 2026-12-06 bdd23ff
