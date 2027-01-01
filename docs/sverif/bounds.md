# Assertion bound audit

Run `python3 -I tools/sverif/assertion_bounds.py` to list numeric assertions and
extension rows with source references, used expressions, epsilon and scale.
`--rows f32` and `--rows f64` produce the exact source rows consumed by
`bounds::extension_rows_use_their_own_bound_f32` and its f64 counterpart.
No data file is changed. The comparison uses the row's k without a cap;
absolute bounds remain absolute and the liquid-metal header supplies 16 eps.

The fresh input grid is distinct from the extension rows. Its additional probe
intersects existing row budgets rather than borrowing the largest k. This is
stricter than the earlier check, but transferring a budget to another input is
not a proof of that input's forward error. Actual extension rows are replayed
separately. Rows without a matching supplied bound retain an exploratory cap;
they must not be counted as spec validation.

For D4.15 (the two plate forms), **no threshold in the spec**: “a few per cent”
is not a numerical bound. The listing preserves assertions with no numerical
validation threshold as unresolved; it does not turn a test's chosen number
into a spec number. Exact comparisons use zero tolerance. Strict order checks
have no rounding allowance. The printed expression preserves absolute versus
relative scale and typed EPSILON; f32 uses 2^-23, f64 uses 2^-52.

## Randomized laws

`tests/properties.rs::close` uses `gamma_n = n*eps/(1-n*eps)`, with
f64 epsilon. Both evaluations contribute to the budget. The independent audit
recomputes the permitted count rather than accepting the count at the call site:

| Law | Propagation count | Reason |
|---|---:|---|
| Rohsenow inverse | 90 | 64/3 from cubic forward flux, 64 from inverse, four reference roundings, rounded upward |
| Mean/local laminar plate | 4 | coefficient normalization and relative comparison; multiplication by two is exact |
| Colburn scale | 34 | two 16-epsilon O evaluations plus power/reference multiplication |
| Enclosure, horizontal plate, annuli scale | 32 | two 16-epsilon O evaluations; binary power scale factor is exact |
| Zuber gravity scale | 128 | two 64-epsilon phase-change O evaluations |
| Hydraulic symmetry | 4 | two elementary evaluations with exchanged inputs |
| Hausen zero length, Richardson identity, aligned-bank ratio | 0 | the reference and implementation use identical expressions at these inputs |

These are tightened rounding-propagation controls for the stated randomized
grids, not additional constants in the specs. Their decimal predecessors were
all wider. The 16-epsilon mirror floor is not a uniform forward-error theorem
over those grids: the remaining audit must derive input-specific O bounds or
justify the operation bounds independently before certifying every identity. `assertion_bound_negative_controls` rejects increases in the counts,
changes to explicit percentage limits, and appended row-bound multipliers.

## Retained conflict

`tests/data/mixed_convection.tsv:227` and its `_f32` counterpart declare
`richardson_number(gr=0,re=1) = 0`, with absolute bound
`9.9999999999999998e-13`. The core's positive-result rule returns `NoValue`.
A numerical error/bound ratio is undefined because there is no numerical
result. The ordinary replay checks the spec's `NoValue`; the named ignored
probe `bounds::richardson_zero_data_conflicts_with_positive_result_spec`
retains the incompatible data expectation and fails when explicitly run.
The generated files and their generator are outside this repair's allowed
file list; no value or tolerance was edited to conceal the conflict.

## Remaining reconciliation

The listing and explicit-limit checks do not yet interpret every original Rust
bound expression against its row/header, or establish an independent forward
bound for every D4 identity over its full grid. In particular, intersecting
budgets from other inputs tightens a probe but cannot certify fresh inputs.
These remain open in the follow-ups; the passing new replay certifies the
actual supplied extension rows, subject to the explicit Richardson conflict.
