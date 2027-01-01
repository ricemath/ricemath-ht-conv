# Open verification work after the independent R5 recheck

Date: 2027-01-01. Current declared base: 35026c55b55ee4537abae07cb1f526dd3645dc3a.
The earlier R5 recheck evidence identifies its own checkout in the report.
Current grade: **B**. F1 remains open, including its evidence limits. F2–F5 are
closed for their reported defects with rerun evidence. The authoritative table,
commands and finding dispositions are in
[report.md](report.md#independent-r5-recheck-2027-01-01).
No implementation repair belongs to this recheck.

## F1: remaining repository-local work (grade B)

1. **Reconcile each numerical bound (D2.1–D2.19, D4, D7.2).** Actual extension
   rows now replay with their own k, scale, typed epsilon and absolute/header bounds;
   the assertion auditor and widening controls pass. The remaining work is to interpret
   every original assertion against its own row/header and independently justify each
   identity's forward-error propagation over its full grid. Transferring/intersecting
   k values from other inputs or applying the mirror's minimum k is not a proof.
   Fresh branch coverage is established separately; it does not close this issue.
   D4.15 has no numeric threshold in the spec: retain that missing acceptance detail
   until a permitted specification/owner decision supplies it. See [bounds.md](bounds.md).
2. **Resolve the generated Richardson data/spec conflict (D2.22/D7.2).** Both
   `tests/data/mixed_convection*.tsv:227` declare `(gr=0,re=1)` equal to zero;
   the positive-result spec requires `NoValue`. The explicit isolated
   `bounds::richardson_zero_data_conflicts_with_positive_result_spec` run exits 101.
   Its F1 ignore remains honest; the ordinary spec replay is not agreement with this
   incompatible numerical data row. Any authorized data correction must go through
   its generator; no typed value, wider tolerance or hidden ignore closes it.
3. **Complete pure-Go exact parity (D5.3/D5.9/D5.12/D5.14/D5.16).** The strict
   `go run -C go ./cmd/rust-parity ../tests/sverif/generated/rust_parity.tsv`
   exits 1 with **18434 exact differences, including 1794 error/flag differences**.
   [parity.md](parity.md), refreshed by its generator, gives exact inputs and results.
   This includes negative inclination accepted by Rust but rejected by Go after the
   endpoint fixes. Passing Go inventory/missing-function/detail tests does not prove
   strict parity. Preserve the standard-library-only and no-upstream-port rules.
4. **Finish semantic arithmetic and derivative coverage (D2.23/D2.34/D6.3/D6.7).**
   Three round-once regressions and the current generated arithmetic documentation
   inventory pass. They do not establish the universal coefficient-arithmetic policy
   or an independent derivative comparison for every measured function. Ten additional
   module oracle rows, fin rows and per-module matrix cases pass; extend the independent
   coverage where the full statement still lacks it, without claiming the nominal
   implementation as its own oracle.
5. **Finish residual error/gradient and language coverage (D5).** C and cgo exact
   offered-surface replay, typed C ABI/runtime checks, wasm parity and both Python
   layers pass. The retained corpus does not prove every reachable error, complete
   gradients, all covariance-error combinations or injected C panic/unknown fallbacks.
   Other language folders are not certified by these five binding audits. Keep the
   per-function exclusions in [parity-surfaces.md](parity-surfaces.md) and
   [parity-wasm-python.md](parity-wasm-python.md); an absent API is not a failing API.

The R5 branch/tuple, declared endpoint/first-error/field matrix, typed C ABI,
Float refusal, paired-name inventory, per-module matrix cases, batch reversal,
local argument/example/header/route inventory and offered C/cgo/wasm/Python parity
checks have been rerun. They are not follow-up rows merely because the earlier
report said they were missing. Their exact scope and residual limits stay in the table.

## F1: permitted-evidence limits (grade B)

- **D1.24:** no upstream public-function inventory is supplied, so local spec
  completeness cannot establish upstream completeness.
- **D2.21:** ht is absent and all **408** fresh route X cells are empty; independent
  local O agreement is not an upstream comparison.
- **External portions of D2.22/D6.4/D6.6:** coefficient origin, table values, ranges,
  locators and upstream-form differences lack permitted independent sources. Local
  table replay and citation syntax cannot establish their external accuracy.

These limits remain open with their grade and reasons. Only a public academic paper,
government publication or compatible-licence work that meets the provenance rules
can supply the missing evidence. Do not use paid standards, denied/incompatible code,
invented numbers or unread locators. No external source is requested for this task:
its instruction explicitly requires recording these limits without closing them.

## Factory merge validation

D7.7 and acceptance criterion 3 require `tools/gate.sh` to exit 0 with final line
`GATE GREEN`. The session rule prohibits running the whole gate here. Focused
checks pass except the two explicit known-failure reproductions above; no gate pass
is claimed. Full platform/build/allocation checks under D7.5 and gate completion
under D7.8 remain for factory validation. This pending test run is not unfinished
report-writing work and does not change the B grade.

The retained prerequisite failure was rechecked: all 90 tests in
`.github/workflows/gate-prerequisites.mjs` pass, including the offline JDK installer
regression. That file equals its declared base text. This focused gate-step pass
does not replace the required factory gate result.
