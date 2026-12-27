Start: read AGENTS.md, Java pkg, write tools/gen_kotlin.py, kotlin/gate.sh, tests, README.
t10min: design: gen_kotlin.py parses HtConv.java -> Kotlin wrappers + TSV + page table; uncertain f32/_u in TSV
t~20: read all Java tests; writing gen_kotlin.py now
t~28: gen_kotlin.py + README + generated files done; next TestMain.kt, gate.sh, ruff, commit
t~38: gate.sh + TestMain written, running gate; then fix example output, check_pages, lints
- 2026-12-27T23:06:02Z launcher: no commit for 60 s; 516 s elapsed. Files changed so far: docs/worker-notes/demand-fede7c29ee69484f9fbada9175e7cc2e.md, kotlin/README.md, kotlin/gate.sh, kotlin/not-in-this-package.tsv, kotlin/src/main/kotlin/com/ricemath/htconv/kotlin/Convection.kt, kotlin/src/main/kotlin/com/ricemath/htconv/kotlin/Types.kt, kotlin/src/test/kotlin/TestMain.kt, tools/gen_kotlin.py.
t~45: gate green locally, check_pages ok, lints ok; committing
