Port enclosure and flat-plate functions to the existing native Ada API.
Read the plan, Rust definitions, and Ada replay support before writing tests.
Add failing fixture and behavioral tests first, then implement both packages.
Keep changes in ada/ plus this required work record; run the declared gate.
Added replay and property tests first; the AUnit build fails because both Ada module specs are absent, as expected. Include all current flat-plate functions and their generated heat-flux data.
