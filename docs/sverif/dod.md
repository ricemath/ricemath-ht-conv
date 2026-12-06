SVERIF definitions of done, written from the inputs only, 2026-12-06, base b101b086dda85ed38f3efb125341d41b8c76e082

These are acceptance definitions for SVERIF-2, not results of code verification.
Inputs: PLAN.md scope, design points and exclusions; all 19 spec files; PROVENANCE.md;
Rust root re-exports; the C header; filtered public declarations of wasm, Go and Python ctypes.
SKIPPED: pinned upstream documentation, Incropera and cited papers were not supplied as local inputs;
network access is forbidden for this run, so no download was attempted. Upstream public-function
completeness cannot be established from these inputs; names below are only those named by specs.
No implementation audit, fixture inspection or test inspection informed these definitions.
Input-limit disclosure: the required codegraph search displayed workflow and lint/spec-checker
helper code outside the permitted list; it was excluded from criterion derivation. Signature-line
filters also displayed several Go inline method/function bodies and Python declaration-table lines;
these were excluded. No core Rust function bodies or oracle sources were read.
The required project gate runs only after this document is written; its results are not criteria.
The required worker notes are a separate file-set exception to the packet's single-file criterion.

Each table row is a yes/no criterion. References to a spec mean its named YAML field, not an
unread paper locator. D1 inventories define function groups used by later rows. Original release
scope is distinct from additional functions specified on this base. D5 runs early and applies
only to surfaces and function families present on this base: absent future bindings or additions
are not findings. The packet includes C, wasm, Go, Python ctypes and pyo3 in the done bar;
PLAN.md's older language exclusions are documentation discrepancies, not binding exclusions.
SVERIF-2 records unavailable evidence as unverified, never as a pass or an invented source fact.

| Id | Statement | Input | How SVERIF-2 checks it |
|---|---|---|---|
