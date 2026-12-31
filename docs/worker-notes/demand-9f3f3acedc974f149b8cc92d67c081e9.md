I will inspect the current number-forms test and the gate's packaged-crate check.
I will fix the missing packaged-file/python availability behavior within the task scope.
I will run focused Rust and number-form/lint checks, not the whole gate.
The first completeness check found the joined index omitted the listed batch/kernel module.
I fixed `--join` to include listed module TSVs; completeness now passes and both number_forms tests pass.
Next I will verify the packaged test path and run focused formatting/lint checks.
