Start: check state of branch, retained review findings, verify gate.
C API+python done at head; now surveying other languages via fin as pattern.
R generator run (r/tools/gen_package.py). Next matlab, fortran, csharp gens.
committed generated R/matlab/fortran/cobol. Next: csharp, java, perl, xll, tests, docs.
csharp bindings+test written (untested). next: build check, java
java written; running java+csharp tests
csharp+java pass. next perl, xll, docs, gate
perl module edited; writing perl/t/05-phase-change.t
perl: test written, cannot run (no FFI::Platypus); podcheck done. next xll
xll: decided to document as not offered (needs 8-11 arg shapes; harness heavy). next: docs/pages + check_pages RUST_ONLY removal + gate
pages ok (check_pages). next: expansion note, functions.md note, CHANGELOG, commit, gate
