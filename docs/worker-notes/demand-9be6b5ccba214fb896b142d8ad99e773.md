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
- 2026-12-25T02:07:16Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: CHANGELOG.md, cobol/copy/dispatch.cpy, cobol/copy/htconv_abi.h, csharp/README.md, csharp/src/HtConv.cs, csharp/src/Native.Generated.cs, csharp/tests/Program.cs, docs/ada.md, docs/c-api.md, docs/excel.md, docs/expansion/boiling-and-film-condensation.md, docs/matlab.md.
- 2026-12-25T02:08:17Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: CHANGELOG.md, cobol/copy/dispatch.cpy, cobol/copy/htconv_abi.h, csharp/README.md, csharp/src/HtConv.cs, csharp/src/Native.Generated.cs, csharp/tests/Program.cs, docs/ada.md, docs/c-api.md, docs/excel.md, docs/expansion/boiling-and-film-condensation.md, docs/matlab.md.
gate GREEN. done; xll not offered, perl test unrun locally
