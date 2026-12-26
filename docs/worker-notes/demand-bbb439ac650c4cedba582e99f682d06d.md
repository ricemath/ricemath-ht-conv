Plan: add `Precision:` paragraph to each column-0 `pub fn` doc in src/*.rs (comments only), via a script; test in tests/sverif.rs scans for them; f64-one-rounding test for the f64 functions; rewrite PLAN.md "Later" paragraph; report + CHANGELOG lines.
Finding: only dittus_boelter, annular_fin_efficiency_convective_tip (+adiabatic delegate), zuber_large_plate_constant use f64 once-rounded; inclined_plate_gravity cos in f64; the rest use caller type T.
Done: src paragraphs, 3 tests, PLAN.md, report, CHANGELOG. Running gate.
