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

- cargo: the sandbox of this run refused every cargo call (not on PATH; a call with the full toolchain
  path needed an approval that nobody gives). SKIPPED: `cargo test --offline --test sverif`
  (the new tests are written but were never compiled or run), `cargo test -- --ignored`,
  `tools/gate.sh`, `cargo public-api`, `cargo llvm-cov`.
- `ht` (route X, upstream): not installed; one install try (pip in target/sverif-venv) needed an
  approval and was not made. SKIPPED: every upstream comparison. The tsv column `x` is `-`.
- The oracle modules of 8 other generators (gen_cylinder_more.py, gen_heat_flux_plate.py, ...) are not
  used: fresh points exist only for the 33 functions of gen_fixtures.py. SKIPPED for the rest.
- Go, C, wasm, Python replay checks (D5): not run, SKIPPED.

## Statements

| Ids | Result | Evidence |
|---|---|---|
| D1.23 | yes (stub part only) | grep of src/ for todo!, unimplemented!, panic!: 0 hits. `status: planned` in spec/ not checked. |
| D2.1 to D2.23 | SKIPPED | fresh points exist (tsv), the test tests/sverif.rs was not run (no cargo). |
| D1.1 to D1.22, D1.24, D1.25 | SKIPPED | inventory checks need cargo and the upstream list; not done. |
| D3.1 to D3.26 | SKIPPED | edge, regime and error checks need a test run; not done. |
| D4.1 to D4.24 | SKIPPED | property and f32 checks need a test run; not done. |
| D5.1 to D5.13 | SKIPPED | binding replay tests not read or run in this run. |
| D6.1 to D6.6 | SKIPPED | check_fn_docs.py and the doc read were not done. |
| D7.1 to D7.7 | SKIPPED | gate and test-suite checks need cargo; D7.7: `tools/gate.sh` not run. |

## Findings

- F1 (grade B): every statement marked SKIPPED above, for the reasons in "Tools that were missing".
  No wrong result was seen, but none was looked for with a run, so this is not a pass.

No finding of grade C, D or F, so there is no `#[ignore]` test and no `--ignored` output.
The crate grade is the lowest grade of the findings: B. It is provisional until F1 is closed by
SVERIF-FIX-1.

SVERIF: B 2026-12-06 bdd23ff
