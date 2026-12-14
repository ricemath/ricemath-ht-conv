I will inspect the existing Ada implementation and the reported size limits.
I will consolidate files and shorten the change without changing the planned API.
I will run focused checks and the configured gate, and record any unavailable tools.
Focused Ada checks pass; consolidate nested generic packages and the AUnit runner, and move gate steps into the existing Ada runner to preserve prerequisite checks.
Consolidated the Ada units; all 10 Ada checks and 74 prerequisite checks pass, including SPARK verification. The full gate is next; gnatcheck is unavailable.
The full gate has passed prerequisite, fixture, spec, Rust format and Rust lint checks; shortened the AUnit runner while retaining its assertions.
The task diff is 377 added lines and 10 files with spec/body pairs counted once. Lint checks passed; the full gate is building and running Rust tests.
