Implement the caller-owned C error detail argument within capi/src/lib.rs.
Read repository design and API helpers, then add failing Rust coverage before implementation.
Preserve codes and output behavior, document the C boundary rules in AGENTS.md.
Run focused tests, no-default-features check, and the declared gate; leave changes for the launcher.
Added tests first and confirmed compilation fails because RmHtconvErrorDetail is absent; implemented compact faults, final detail write, and macro argument changes next.
