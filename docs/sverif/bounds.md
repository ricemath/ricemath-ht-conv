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
