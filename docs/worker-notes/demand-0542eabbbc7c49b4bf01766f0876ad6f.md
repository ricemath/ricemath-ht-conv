Plan: write tools/check_assistant.py (given), generate functions.json via a scratch generator from docs/pages/functions.md and the package signatures, questions.tsv, gate step, wheel data, changelog.
t1: wrote tools/check_assistant.py, built capi lib; next: generate functions.json from a scratch generator, questions.tsv, gate step, wheel data, changelog; rename plain_first import private (it is not a user function).
t2: functions.json (72 entries) + questions.tsv (39) pass --write; next: self-test, pyproject package data, test, gate.d step, changelog, ruff.
