Continue the retained C number-forms implementation without changing the work packet.
Inspect repository rules and the reported API-name/package and Java coverage failures.
Fix only checks or bindings needed by the authorized forms, then run focused tests.
The full gate is reserved for merge tests by the run instructions.
The retained coverage filters already exclude generated forms. Java directC still includes ratio forms; its expected comparison count also includes them. mw-test cannot invoke Rust tests here: it injects unsupported --collect-only, so focused cargo test is the available fallback.
API-name tests pass (3 tests), C forms generator is current, binding coverage self-test passes, and the 13-language check reports 503 functions. Fixed Java directC to share the deferred-number-input filter and count only supported signatures; added scalar/row-count regression assertions.
All 105 focused C tests pass, including form coverage, 2^53+1 rejection, zero denominator, f32 overflow and plain fixture replay. fmt, workspace clippy -D warnings and lint-standard checks pass. The declared-base Java test reproduces the missing ratio-wrapper failure; compiling the fix caught a local name collision, now corrected.
Java BindingTest now passes: 259 header functions, both 4026-row replays, fin/phase-change references, 284 direct C comparisons, error details and concurrency. PHP coverage passes for 506 functions. Checking packaged api_names and Kotlin/Swift coverage; the full gate remains reserved for merge tests.
