Continue the retained endpoint implementation and resolve the reported package-test failure.
Read repository requirements and verification documents before changing source or tests.
Reproduce the flat-plate assertion with focused tests, then correct its exact expected outcome.
Run focused checks through the available test runner; the full gate is reserved for merge tests.
The endpoint implementation is retained. The reported unit test still assumes the old subtractive formula underflows; log/expm1 now preserves that positive subnormal. Reproducing before replacing the zero case and retaining a positive-subnormal assertion.
