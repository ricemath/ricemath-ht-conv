# X18: rough-tube Nusselt, impinging jets, fluid property functions

Status: nothing built. No new source, test or spec file. Each function of the task text is already
present or left out, with the reasons below.

C ABI (`capi/`) and wasm/TypeScript part: nothing to add, because this file lists no built function; no export was written.

Python part (ctypes and pyo3): nothing to add, because this file lists no built function; no binding was written.

Go part (`go/`): nothing to add, because this file lists no built function; no port was written.
Ada and Perl part: nothing to add, because this file lists no built function; no port or binding was written.
MATLAB/Octave and Excel (Office.js and XLL) part: nothing to add, because this file lists no built function; no wrapper was written.

## Search result

- `src/internal_turbulent.rs` has `gnielinski_nusselt(re, pr, fd)` and the rough friction factors
  `colebrook_friction_factor`, `haaland_friction_factor`, `swamee_jain_friction_factor`
  (`tests/rough_friction.rs` replays them).
- `src/` has no impinging-jet function and no fluid property function. A search for `jet`,
  `impinging`, `fluid_`, `density`, `viscosity` finds none in function names.

## Functions of the task text

| Function | State | Reason |
| --- | --- | --- |
| rough-tube Nusselt | already present (composition) | `gnielinski_nusselt` takes the Darcy factor `fd` as input, so a rough tube is `gnielinski_nusselt(re, pr, colebrook_friction_factor(re, rel_roughness))`. `docs/sverif/expansion.md` says a separate rough model needs source-backed range validation first; no such source is on record. |
| impinging jets | left out | reasons 1 to 4 |
| fluid property functions | left out | reasons 1 to 4, and reason 5 |

## Reasons

1. Recorded decision. `PLAN.md` (2026-12-01) puts impinging jets in the later list, and
   `docs/sverif/expansion.md` (row A4) records that the library takes dimensionless groups from the
   caller and that fluid properties need a separately approved dataset, fluid identity and
   dependencies. No record settles the jet model (single round or slot, Martin or other) or the
   dataset.
2. Fixture rule. `AGENTS.md` section 2: fixtures come from `tools/oracle/`, and a row may not change
   `tools/` or `tests/fixtures/`. No jet or property formula is defined there, so no independent
   reference values (mpmath) can be made. A typed value is forbidden.
3. File set. `AGENTS.md` section 3: a new module needs a `pub mod` line in `src/lib.rs`, which a row
   may not edit; it also needs a new spec file and a test file in one row of its own.
4. Citation rule. `AGENTS.md` section 5: no text source on jets was read here, so no locator can be
   written.
5. Data licence. A property function needs a data table or fit. No licence-clear dataset is on
   record in `PROVENANCE.md`, and the task forbids a table whose licence is not clear.

## What a later task needs

- An owner decision on the jet method(s) and the property dataset (with licence, in `PROVENANCE.md`).
- A change of `tools/oracle/` for the formulas, with regenerated fixtures and `MANIFEST`.
- Permission to edit `src/lib.rs` and add `spec/` files.
- A text source with `read: direct`.
