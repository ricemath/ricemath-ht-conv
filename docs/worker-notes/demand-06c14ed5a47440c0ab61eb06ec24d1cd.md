Switched release.yml to the CARGO_REGISTRY_TOKEN secret (no id-token, no auth action).
Rewrote the release-workflow test in gate-prerequisites.mjs and added a negative test (job-level and second-step token fail).
node --test on the file: 75 pass, 0 fail. Running tools/gate.sh next.
- 2026-12-15T01:37:19Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-06c14ed5a47440c0ab61eb06ec24d1cd.md.
- 2026-12-15T01:38:20Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-06c14ed5a47440c0ab61eb06ec24d1cd.md.
- 2026-12-15T01:39:21Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-06c14ed5a47440c0ab61eb06ec24d1cd.md.
- 2026-12-15T01:40:22Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-06c14ed5a47440c0ab61eb06ec24d1cd.md.
- 2026-12-15T01:41:23Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-06c14ed5a47440c0ab61eb06ec24d1cd.md.
- 2026-12-15T01:42:24Z launcher: no commit for 60 s; 425 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-06c14ed5a47440c0ab61eb06ec24d1cd.md.
- 2026-12-15T01:43:25Z launcher: no commit for 60 s; 486 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-06c14ed5a47440c0ab61eb06ec24d1cd.md.
- 2026-12-15T01:44:25Z launcher: no commit for 60 s; 546 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-06c14ed5a47440c0ab61eb06ec24d1cd.md.
- 2026-12-15T01:45:28Z launcher: no commit for 61 s; 609 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-06c14ed5a47440c0ab61eb06ec24d1cd.md.
