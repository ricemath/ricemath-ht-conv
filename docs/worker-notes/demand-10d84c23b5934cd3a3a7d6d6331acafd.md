Plan: inspect the retained number-forms test and packaged crate behavior.
Fix only the scoped test/tool issue causing the gate failure, preserving task rules.
Run focused number-forms and package checks without running the whole gate.
Record each attempt and result here, then report evidence and remaining limits.
Inspection: number_forms already checks tools/ before python3, so it should skip in a package.
Next I am running that test directly and checking package exclusions for any remaining failure.
