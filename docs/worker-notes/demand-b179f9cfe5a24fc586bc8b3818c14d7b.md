Plan: edit ci.yml to image job (digest, fetch-depth 0, safe.directory), strip gate-setup.sh to cargo fetch, update gate-prerequisites.mjs cases; run node --test.
- 19:27 wrote ci.yml and gate-setup.sh; next: update gate-prerequisites.mjs tests
- 19:27 spliced new CI/setup tests into gate-prerequisites.mjs; next: run node --test
- 19:29 node --test gate-prerequisites.mjs: 86 pass, 0 fail. Committing. Last line: done, no tool names changed; release files have no gate job.
