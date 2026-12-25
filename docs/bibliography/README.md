# Bibliography register

Every public function shows where its method comes from and how it works inside. The register
below is the source of that statement; `tools/bibliography.py` checks it and writes the pages.

    python3 -I tools/bibliography.py --check   # the gate runs this
    python3 -I tools/bibliography.py --write   # writes the files listed at the end

## works.toml

One table for each work, named by first author and year, for example `[brent1973]`. Keys: `kind`
(paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when they
exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` says
where the publication data were checked, with the date, or is "no". The data prove the publication,
not that the work was read.

## functions.toml

One table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain
accessors of a type. Keys:

- `kind`: published (a correlation or standard), textbook, derived (this repository derives it),
  definition (a definition or a simple helper), algorithm, constants, or same-as (a bulk, `_u`,
  `_into` or typed form; `of` names the plain function; no refs).
- `method`: `docs/methods/<module>.md#<heading>`. The section says what the function calculates, the
  equation with symbols and units, the steps that the code does (branches, series, iteration, stop
  rule), the valid range and the errors, and the derivation or the source. Not needed for same-as.
- `refs`: a list of `{ work, locator, read, via, role }`. `read` is `direct`, `via` (then `via` is the
  key of the work that was read) or `none` (then `locator` is `"missing"`). `role` is formula,
  algorithm, constants, range or see-also.
- `note`: free text; where the code and the source differ, the difference is written here.
- `differs`: text, only when a constant of the code differs from the source. The function then stays
  incomplete.
- `derivation`: `true` for a definition or derived function whose section gives the definition or a
  full derivation from stated starting equations. Fitted coefficients cannot be derived.

A function is complete when it is definition or derived with `derivation = true`, or has one ref with
a locator and `read` direct or via (and no `differs`), or is same-as a complete function.

## Gap lists

`docs/missing-citations.txt` has one line `name<TAB>reason` for each function that is not complete.
`docs/bibliography/first-gaps.txt` holds the names at the start; it only gets shorter. A new public
function comes with its entry and its method section; it cannot be added to the gap lists.

## What `--check` finds

A public function with no entry that is not in the gap list; a complete function in the gap list; a
gap name that is not in first-gaps.txt; a name that does not exist in `src/`; a ref to a work that is
not in works.toml; a missing `via` or heading; a direct or via ref without a locator; a spec citation
(`work:` line in `spec/*.yaml`) that says more `read` than the register; a written file that differs
from what `--write` gives.

## Written files

`docs/bibliography/works.bib`, `docs/pages/bibliography.md`, the `# References` part of the rustdoc of
each public function, a `**Sources:**` line for each function in `docs/pages/functions.md`, and the
"Sources and methods" line of `README.md`.
