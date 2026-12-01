Implement the four enclosure correlations using the existing module contract and spec.
Write replay and property tests first and verify that the missing functions fail to compile.
Keep changes limited to the assigned module, tests, spec, and these required worker notes.
Run the focused tests and project gate; preserve fixture and shared infrastructure files.
Read the plan, provenance, module contract, spec, and shared API; the new enclosure tests fail with unresolved imports for all four functions as expected. Implementing the prescribed operation order next.
Implemented all four formulas and ordered input/range checks; all six focused tests pass, including both precision replays with the required counts. Running the full gate next.
Finished: tools/gate.sh exited 0 with GATE GREEN; default and no-default-feature tests, doctests, clippy, fixture integrity, spec validation, and the microcontroller no_std build all passed. No fixture or shared infrastructure changes were needed.
