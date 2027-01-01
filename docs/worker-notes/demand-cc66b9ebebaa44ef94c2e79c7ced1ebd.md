I will fix the two endpoint-generator lint findings and inspect the retained flat-plate regression.
I will preserve the endpoint criteria and generator-driven table, with changes limited to the task scope.
I will run focused checks through mw-test where available; the full gate is reserved for merge tests.
Removed both reported redundant scalar conversions; the retained flat-plate zero/subnormal regression is already corrected on this head. The first mw-test invocation failed because its default collection options target pytest, so I am trying an explicit focused Cargo command while checking generator reproducibility.
Direct removal exposed a NumPy float32-to-mpmath TypeError during regeneration. Replaced the two conversions with scalar item() extraction instead, preserving the numeric value and satisfying the lint without an exception. mw-test forwards arguments to Cargo, so the next focused invocation supplies Cargo target options directly.
