Plan: port horizontal_plate first (small), add replay in ada/tests, then internal_classic and internal_laminar as far as the 400-line limit allows.
Reason: the row limit is 400 added lines; the three modules are 760 lines of Rust with docs.
- Done: Checks (shared helper), Horizontal_Plate, Internal_Classic (spec+body each) and ada/tests/plate_tests.adb (replay f64+f32, ports of Rust tests), wired in run_tests.adb.
- The AUnit project builds and links. The run_tests binary needs approval here, so it was NOT run.
- Left for a continuation row: internal_laminar (hausen, sieder_tate_laminar, vdi, shah entry, shah_london t/h1, rectangular_hydraulic_diameter).
