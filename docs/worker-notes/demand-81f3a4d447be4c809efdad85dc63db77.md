I will inspect the existing Python number forms implementation and retained review failures.
I will preserve the authorized Cargo.toml base and fix package-test portability within task paths.
I will run focused tests and the relevant gate lint commands; the full gate is reserved for the factory.
Cargo.toml matches the declared source head byte for byte. The Rust package bridge already checks for omitted binding files; one Python extension test still contains a forbidden skip. I started its focused guard test before editing.
The source guard reproduced the retained skip failure. Replaced it with a required-extension assertion and support for RICEMATH_HT_CONV_PYO3, matching the existing Python parity tests. Building both native backends for focused regression tests.
