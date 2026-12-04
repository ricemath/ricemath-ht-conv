I will inspect the retained gate implementation and reproduce its failing checks.
I will update only prerequisite handling and authorized assertions that retain optional-tool behavior.
I will preserve file guards and run focused regressions followed by tools/gate.sh.
Prerequisite regressions pass: 51 tests. Required Windows target is installed in this checkout environment.
The retained Excel dispatch test still expects skipped tools; I will update its isolated gate assertions.
