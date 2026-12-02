Implement the caller-owned C error detail argument within capi/src/lib.rs.
Read repository design and API helpers, then add failing Rust coverage before implementation.
Preserve codes and output behavior, document the C boundary rules in AGENTS.md.
Run focused tests, no-default-features check, and the declared gate; leave changes for the launcher.
Added tests first and confirmed compilation fails because RmHtconvErrorDetail is absent; implemented compact faults, final detail write, and macro argument changes next.
Focused C API tests pass (16 tests). Required no-default-features host check fails on missing panic handler/unwinding for staticlib; investigating an in-scope solution while the gate runs.
The no-default-features host check now passes using the platform panic runtime for hosted C artifacts; bare-metal handler and core no_std remain. Added uninitialized-detail and null-check priority coverage; finishing verification.
All 18 focused tests pass, including f32/f64 uninitialized detail writes, null priority, clearing, and thread independence. Final changes remain below 400 added lines; rerunning the gate on the final source.
Complete: 18 default-feature C API tests and 15 no-default-feature C API tests pass; required no-default-features check passes; final tools/gate.sh exits 0 and ends GATE GREEN. No git writes performed; changes left for launcher snapshots.
