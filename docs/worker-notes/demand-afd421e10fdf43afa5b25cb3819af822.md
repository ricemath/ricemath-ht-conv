I will continue the existing C number forms implementation and resolve the retained coverage findings.
I will read the repository plan and relevant checks, preserving generated files and fixture rules.
I will run focused tests through mw-test and the relevant generation checks; the whole gate is forbidden in this session.
The binding check already excludes C number forms. The API name test still treats generated ratio/i64 names as plain functions; I will identify generated forms explicitly and add a regression assertion. The first mw-test invocation failed because its runner passed pytest options to cargo; I will select a supported focused command.
Added the generated-form regression test before fixing classification. The generic language coverage check also needs explicit documentation for the new C forms; its pre-existing gap register cannot grow. The mw-test runner supports --full for the named test files, avoiding its Python-only affected selection.
