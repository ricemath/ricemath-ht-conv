Plan: read AGENTS.md, find how doc examples are checked (tools/document_examples.py / check_user_pages.py / tests/doc_examples.rs), write docs/pages/examples.md, add README link after ## Install, add CHANGELOG.d entry, run page checks.
Why: task needs worked examples page checked by the existing doc-example runner.
t1: read AGENTS, doc tests; plan 3 examples, new tests/examples_page.rs, README line in Help
t2: writing tests/examples_page.rs (tested copies + parse), page next; README line in Install block
t3: page written; flat plate value 1658.3 from test run; need tall-wall value
t4: example values now match; next README line, changelog, parts, fmt/clippy
t5: README bullet, CHANGELOG.d/worked-examples-page.md, parts run; running readme/doc tests and clippy
t6: tests pass, clippy+fmt clean; committing. Gate not run (per budget).
t7: final. Done: page, test, README bullet, changelog. Whole gate not run here; factory runs it.
