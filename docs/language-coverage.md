# Language coverage

Each language folder of this library has the same functions as the C header. When a language
cannot have a function, the table below gives the technical reason. A function that is not
written yet is not in this table. It is in `tools/language_gaps.txt`, and that list only becomes
shorter. The check `tools/check_language_functions.py` runs in the gate.

| language | function | reason |
| --- | --- | --- |
| excel | zuber_large_plate_constant | The add-in calls the wasm dispatcher, whose function table has no entry point for this zero argument scalar constant. |
