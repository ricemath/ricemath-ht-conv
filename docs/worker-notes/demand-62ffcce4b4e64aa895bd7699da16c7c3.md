Plan: port horizontal_plate first (small), add replay in ada/tests, then internal_classic and internal_laminar as far as the 400-line limit allows.
Reason: the row limit is 400 added lines; the three modules are 760 lines of Rust with docs.
- Ada horizontal_plate package written as spec+body using Float_Ops; next: wire replay in convection_tests.
