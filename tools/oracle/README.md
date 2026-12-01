# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and `ht` (with its own dependencies). The
gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: route O (each correlation in mpmath at 70 digits in a stable form, the decimal constants exact), route S (the textbook form written a second time, at 100 digits) and route X (the public functions of `ht` in float64, `X_TABLE`). |
| `mirror.py` | A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs, and of their validity ranges. It sets the tolerance factor `k` and the `range` column of each fixture row. It is not code under test. |
| `gen_fixtures.py` | The grids, the input error rows, the scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ, when the mirror and the oracle do not agree on a value or a no-value case, or when a row cannot be computed. |

Run from the repository root (a few seconds), with a Python that has the three packages:

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

The option `--density K` (integer, default 1) writes fixtures with K times the points in every grid
(today's points stay), with the same routes, checks and tolerance rules. For K > 1 `--out DIR` is
required and the files go to DIR, never to `tests/fixtures/`; with K = 1 the output is unchanged.

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the
gate fails until the generator is run again. Function rows do not run it and do not edit this
directory.
