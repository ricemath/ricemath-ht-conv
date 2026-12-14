Continue the existing C documentation implementation and preserve its acceptance criteria.
Read the repository plan and rules, then inspect the retained gate failure.
Fix only the required documentation or C document tests, and run the project gate.
Keep fixture data, binding code, and the task plan unchanged.
Reproduced rustfmt failure in capi/tests/doc_examples.rs; formatted only that test and started its focused replay.
Formatting passed; clippy then found unchecked slice indexing and expect in a helper. Replaced these with slice matching and propagated I/O errors; corrected the page test filename and required example exit success.
