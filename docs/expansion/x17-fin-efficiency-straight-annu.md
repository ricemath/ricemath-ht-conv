# X17: fin efficiency (straight, annular, pin)

Status: nothing built. Every function of the task text is left out, with the reasons below.

## Search result

`src/` holds no fin function. A search for `fin`, `fin_eff` and `fin efficiency` in `src/`, `spec/` and
`tests/` finds none. Fins appear only in `PLAN.md` and `docs/sverif/expansion.md`.

## Functions of the task text

| Function | State | Reason |
| --- | --- | --- |
| straight fin efficiency | left out | see reasons 1 to 4 |
| annular fin efficiency | left out | see reasons 1 to 4 |
| pin fin efficiency | left out | see reasons 1 to 4 |

## Reasons

1. Recorded decision. `PLAN.md` (2026-12-01, adjustment 1 and the "Later, not in 0.1" list) puts fins
   in a later release: they need their own inputs and validation. The owner row of 2026-12-15 asks for
   the build, but `docs/sverif/expansion.md` (row A1) records that the fin tip model (adiabatic or
   convective tip) and the `ml` normalisation, and the BUILD-1 boundary, must be settled before a
   formula is drafted. No record settles them. The annular fin also needs a choice of the exact
   (Bessel function) form or a published approximation, and `libm` gives `j0`, `j1`, `y0`, `y1` only,
   so the Bessel-based forms need a decision on `libm` accuracy for the annular case.
2. Fixture rule. `AGENTS.md` section 2: a fixture value is made by `tools/oracle/gen_fixtures.py` and
   a row may not change `tools/` or `tests/fixtures/`. The task needs independent reference values
   (route O, mpmath). No fin definition exists in `tools/oracle/formulas.py`, so the tests cannot get
   fixtures without a change to `tools/`, which is outside the scope of this row. A typed value is
   forbidden.
3. File set. `AGENTS.md` section 3: a function row edits only its own module, test and spec files.
   A new module `src/fin.rs` needs a `pub mod` line and re-exports in `src/lib.rs`, which a row
   may not edit.
4. Citation rule. `AGENTS.md` section 5: no source text on fins was read in this session, so no
   locator can be written.

## What a later task needs

- An owner decision on the tip model, the `ml` normalisation and the annular method.
- A change of `tools/oracle/` that defines the fin formulas (mpmath) and regenerates fixtures and the
  `MANIFEST`.
- Permission to add a module line and re-exports to `src/lib.rs`, and a spec file `spec/fin.yaml`.
- A text source for the formulas (a heat transfer textbook or paper) with `read: direct`.

## C ABI and wasm/TypeScript

Nothing is built in Rust for this row, so no function is added to `capi/` or `wasm/`; nothing is built for this part.

## Python (ctypes and pyo3)

Nothing is built in Rust for this part, so no Python function is added (ctypes or pyo3); nothing is built for this part.

## Ada and Perl

Nothing is built in Rust for this part, so no Ada or Perl function is added; nothing is built for this part.

## Go (go/)

Nothing is built in Rust for this part, so no function is added to the native Go port (go/); nothing is built for this part.

## MATLAB/Octave and Excel (matlab/, excel/, excel-xll/)

Nothing is built in Rust for this part, so no MATLAB/Octave function and no Excel function (Office.js or XLL) is added; nothing is built for this part.
