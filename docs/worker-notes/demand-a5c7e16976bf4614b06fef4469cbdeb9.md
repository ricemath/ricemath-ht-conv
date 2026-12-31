Continue the retained C number-forms implementation without changing the work packet.
Inspect repository rules and the reported API-name/package and Java coverage failures.
Fix only checks or bindings needed by the authorized forms, then run focused tests.
The full gate is reserved for merge tests by the run instructions.
The retained coverage filters already exclude generated forms. Java directC still includes ratio forms; its expected comparison count also includes them. mw-test cannot invoke Rust tests here: it injects unsupported --collect-only, so focused cargo test is the available fallback.
API-name tests pass (3 tests), C forms generator is current, binding coverage self-test passes, and the 13-language check reports 503 functions. Fixed Java directC to share the deferred-number-input filter and count only supported signatures; added scalar/row-count regression assertions.
