I will inspect the retained Python number-form implementation and repository rules.
I will resolve the package-test, scope, and lint findings without changing task scope.
I will run focused tests and required lint checks; the factory owns the full gate run.
The base Cargo.toml is unchanged. Existing bridge tests already handle Rust-only packages; I am checking the retained Python code with refurb and focused tests.
Focused bridge tests passed (3 Rust tests and 81 Python cases); refurb found no issues in the hand-written number-form files. I am running the broader Python lint check and the focused verification test.
The task files pass refurb. A broader Python scan found one FURB123 issue in the measured-input test helper; I will replace its dict copy expression. mw-test cannot invoke Rust tests here (--collect-only is rejected), so I will use the native cargo test runner.
The FURB123 dict-copy fix is in place. Refurb and ruff are being rechecked; cargo fmt, workspace clippy (-D warnings), lint-standard checks, generator freshness, language coverage, and the no-skip-control test passed. Fixture replay is next.
Final: refurb and ruff pass; 104 focused Python tests and 4 fixture-replay tests pass; 3 Rust bridge tests and the no-skip-control check pass. Cargo.toml still matches the declared base. All work is written; the full gate is reserved for the factory.
