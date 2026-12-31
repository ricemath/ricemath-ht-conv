# Worker notes: HTCONV-NUMBER-FORMS-TOOL

Plan: write tools/gen_number_forms.py from the task text (4-space indents), check its sha256,
add the gate step (tools/gate.d/12-number-forms.sh if gate is joined, else tools/gate.sh),
add the AGENTS.md "Number forms" section and a CHANGELOG entry. Run only the focused checks
(the --check run, sha256sum, lint of the one file); the full gate is left to the factory.
