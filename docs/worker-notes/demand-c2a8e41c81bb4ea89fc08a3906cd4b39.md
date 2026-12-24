Plan: check git grep use of perl/MYMETA.*, remove unused ones, add .gitignore patterns, add tracked-artifact step to tools/gate.sh, verify gate.
Removed perl/MYMETA.* (no reader in repo), added .gitignore scratch/build patterns, added tools/check_tracked_artifacts.py gate step; self-test shows one bad file fails and the list without it passes; real repo check exits 0.
