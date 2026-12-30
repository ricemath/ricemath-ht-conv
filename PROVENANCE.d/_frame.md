# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods in the generator (tolerance factors, range column) |
| ht | 1.2.0 | MIT | documentation | route X values: the generator calls its public functions (`tools/oracle/formulas.py`, `X_TABLE`); source not read |
| fluids, scipy | 1.3.1, 1.18.1 | MIT, BSD-3-Clause | documentation | called by `ht` only; not called directly; source not read |
| Incropera, F. P., DeWitt, D. P., Bergman, T. L. and Lavine, A. S., Fundamentals of Heat and Mass Transfer | as published | book (cite, no text copied) | text | named by the plan as a source; not read for the seed (`read: none`), not on the machine of the seed session |
| Wikipedia, article "Nucleate boiling" | read 2026-12-24 | CC BY-SA (equations only, no text copied) | text | Rohsenow form and the `Csf` examples of `src/phase_change.rs`, taken from the task text (`read: via`) |
| Lienhard, J. H. V and Lienhard, J. H. IV, A Heat Transfer Textbook, 6th edition (2024) | as published | free book, https://ahtt.mit.edu/ (cite, no text copied) | text | read directly on 2026-12-25 for the locators in `docs/bibliography/functions.toml` (`read: direct`; formulas of other authors that it gives are `read: via`) |
| The papers in `spec/*.yaml` | as published | papers (cite, no text copied) | text | the original sources of the correlations; not read for the seed (`read: none`) |
<!-- parts -->

The Rust code is written new from the correlations as the textbooks give them. No upstream code is
ported. The stable forms of the stub docs (for example `exp_m1((2/3) ln Pr)` for `Pr^(2/3) - 1`) were
chosen in the seed session and checked against the oracle.

The Python package `ht` (MIT, named by the plan as a source): the seed session called its public
functions for values (route X) in the oracle environment of the owner. It did not read the source
of `ht`, `fluids` or `scipy`, and no code of them is in this repository. Where `ht` uses another form
or another table bound, its values are dropped (`PLAN.md`, adjustments 5 and 6).

The validity ranges and the constants of the Zukauskas tables, of the enclosures and of the annuli
were written from memory of the textbook forms (`PLAN.md`, adjustment 3). A later row that reads a
source adds it here as read first.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and
any other GPL or LGPL code. Their existence may be named; their text and code may not be read or
copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL
library or of Numerical Recipes, and did not read the source of `ht`, while writing this repository.
Nothing was downloaded.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
