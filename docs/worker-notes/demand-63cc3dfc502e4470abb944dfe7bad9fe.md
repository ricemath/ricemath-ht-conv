Implement the 25 Excel functions and fixture replay required by the work packet.
Read the plan and wrapper contracts, then write a failing replay test before implementation.
Use the owner-authorized wasm extensions only where the functions are missing.
Validate with focused Node/Rust checks and the declared project gate; keep fixture inputs unchanged.
Replay test is written first. Wasm build cannot run because the wasm target is absent; native replay remains available. Existing consumers require the original 8052-row output, so supplemental native replay will use an explicit mode without changing their stream.
Confirmed the test fails on the base with four exports instead of 29. Supplemental replay will send fixture-derived arguments to an explicit native producer mode, preserving existing consumer counts and proving direct-core equality for the added bindings.
