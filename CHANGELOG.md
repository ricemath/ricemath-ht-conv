# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input check, the result
  type `Estimate` (the value and its validity-range flag) with `checked`, and the enums `HeatFlow`
  and `TubeLayout`.
- `dittus_boelter_nusselt`, `gnielinski_nusselt` and `petukhov_friction_factor`, with unit tests and
  the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 28 functions; fixtures for all 31 functions with an mpmath
  oracle, a second mpmath route and values of the Python package `ht`; fixture, spec and lint checks
  in the gate.
