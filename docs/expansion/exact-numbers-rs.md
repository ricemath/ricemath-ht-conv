# Exact numbers in Rust

An exact number contains no measurement: an integer, a fraction of two integers,
a number defined by a standard, or a mathematical constant. Round it to the
float type once. The gate checks new decimal literals in the files listed in
`tools/exact_scope.txt`; existing arithmetic remains unchanged.

The arithmetic rules are:

a. Write a fraction as two integers and one division in the float type:
   `1.0 / 3.0`, never `0.3333333333333333`.
b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes `3/2`.
c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
   otherwise multiply by one constant.
d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, and `cbrt`
   for `1/3`. Use `pow` with one constant for another fixed `p/q`.
e. Take mathematical constants from `core::f64::consts` or `core::f32::consts`,
   or use one constant with 17 significant digits and its exact formula in a
   comment. Write every digit of a number defined by a standard.
f. Write a power of ten as `1eN`, with nonnegative `N`. Divide instead of using
   a negative power: `x / 1e7`.
g. A measured, fitted or chosen number is not exact. Write it as its source
   prints it, with a `cited` mark referring to the source in its documentation.

## Gate check and marks

Run `python3 -I tools/check_exact_numbers.py --self-test`, then
`python3 -I tools/check_exact_numbers.py`. Both are part of
`tools/gate.d/15-exact-numbers.sh`. The checker uses only the Python standard
library and evaluates decimal values as exact fractions, without a float
conversion. An integer value or a denominator that is a power of two passes.

The checker ignores comments (including nested block comments), ordinary and
raw strings, and character literals. Lifetimes remain code. Integer literals,
base-prefixed literals, tuple indices, ranges and integer method calls are not
decimal float literals. Checking stops at a standalone `#[cfg(test)]` line.

Exceptions use line comments whose content starts with the mark:

- `// cited: <source>` accepts literals on that line. Use it only for measured,
  fitted or chosen numbers, with the citation in the documentation.
- `// cited-begin: <source>` through `// cited-end` accepts those numbers across
  several lines.
- `// exact-ok: <reason>` accepts an algorithm tolerance or limit on that line.
  It must never excuse a formula coefficient.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` accepts only a table of
  mathematical constants under rule e. Give the formula or generator as the
  reason.

Every opening or inline mark requires nonempty text after its colon. A mark
inside another comment's text, such as `// note: cited: x`, is not accepted.
The checker recognizes marks syntactically; review must verify their sources
and permitted uses. It does not prove algebraic simplification, rounding count,
exponent choices, or whether a citation describes a measured number.

An unmarked inexact literal produces exit status 1 and a diagnostic of the form
`<file>:<line>: literal <literal> is not exact; use a fraction or mark`.
A scope entry that is not a file also fails. Successful runs print
`check_exact_numbers: ok`.

## Initial scope and deferred files

The sorted scope contains **12 handwritten Rust source files**. It was derived
from tracked `src/**/*.rs` files: only files passing unchanged are included.
Files in `src/generated/` are excluded. No other tracked Rust file has a first
comment declaring that a tool writes it. A task adding a source file with new
functions must add its path to the scope.

These handwritten files remain outside the scope; the counts are refused
literal occurrences in code before the test attribute, for a later task:

| Source file | Refused literals |
| --- | ---: |
| `src/annulus.rs` | 5 |
| `src/cylinder_sphere.rs` | 45 |
| `src/enclosure.rs` | 18 |
| `src/fin.rs` | 8 |
| `src/flat_plate.rs` | 22 |
| `src/horizontal_plate.rs` | 5 |
| `src/internal_classic.rs` | 16 |
| `src/internal_laminar.rs` | 45 |
| `src/internal_turbulent.rs` | 33 |
| `src/natural_external.rs` | 26 |
| `src/numeric_slope.rs` | 4 |
| `src/phase_change.rs` | 1 |
| `src/tube_bank.rs` | 49 |
| `src/uncertain.rs` | 4 |

The 13 files of the earlier inventory still account for 277 refused literals.
This checkout also contains the handwritten `src/numeric_slope.rs` (its first
comment describes its use by generated forms, not generation of that file).
Thus the current inventory has 26 handwritten files, 14 deferred files and 281
refused literals. No deferred literal is corrected by this task.
