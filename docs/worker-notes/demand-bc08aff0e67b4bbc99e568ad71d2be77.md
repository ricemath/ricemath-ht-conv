start: read AGENTS.md, pin libm, add tests edge_inputs/properties/api_names
libm pinned in Cargo.toml; next: edge_inputs, properties, api_names
wrote tests/edge_inputs.rs; running
zuber NaN fault fixed in rust/go/ada; next properties.rs, api_names.rs
edge_inputs passes; writing properties.rs, then api_names.rs, then go/ada build check
api_names written; running related tests (validation_report, repo_doc_links, check_basics, go, ada)
done: all tests written and passing; go test ok, ada builds; repo_doc_links and check_basics link checks fail on offline/base README links, not from this change
