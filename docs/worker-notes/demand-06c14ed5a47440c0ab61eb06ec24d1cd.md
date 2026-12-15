Switched release.yml to the CARGO_REGISTRY_TOKEN secret (no id-token, no auth action).
Rewrote the release-workflow test in gate-prerequisites.mjs and added a negative test (job-level and second-step token fail).
node --test on the file: 75 pass, 0 fail. Running tools/gate.sh next.
