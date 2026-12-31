# Excel XLL

See [the XLL guide](../docs/excel-xll.md) for installation and the registered function table.
`HTCONV.ZUBER_LARGE_PLATE_CONSTANT()` takes no arguments and returns the C library constant.
Use it as the constant argument of `HTCONV.ZUBER_CRITICAL_HEAT_FLUX`.
`HTCONV.VERSION()` takes no arguments and returns the C library version as text.
The harness in `tests/harness.c` checks registration and replays the constant references
from `tests/data/phase_change/phase_change.tsv` through `tests/scalars.c`.
