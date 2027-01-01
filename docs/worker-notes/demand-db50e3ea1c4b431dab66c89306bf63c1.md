Resolve the retained sverif package-test review findings without weakening branch or tuple checks.
Read repository rules and existing verification design, then add a focused regression before the fix.
Keep runtime package tests independent of Python while preserving generator validation in focused checks.
Run focused tests through mw-test; the full gate is reserved for merge tests.

Review failure confirmed in source: two sverif tests launch Python, unavailable in packaged test PATH. mw-test requires --full here because affected selection sends a Python option to cargo.
