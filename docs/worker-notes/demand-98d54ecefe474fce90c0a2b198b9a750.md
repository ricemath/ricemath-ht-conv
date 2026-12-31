# Worker notes: HTCONV-NUMBER-FORMS-TOOL

Plan: write tools/gen_number_forms.py from the task text (4-space indents), check its sha256,
add the gate step (tools/gate.d/12-number-forms.sh, a part), the AGENTS.md "Number forms"
section and a CHANGELOG part. Run only the focused checks; the full gate is left to the factory.

- sha256 of tools/gen_number_forms.py matches 3da1328f...8098f.
- `python3 -I tools/gen_number_forms.py --check` exits 0 (no list yet, 0 modules listed).
- `ruff check` on the generator: clean. `ruff format --check` would reflow it; not changed, because the task fixes the bytes (sha).
- Last line: committing; the tools/gate.sh full run is not done here (factory runs it).
