"""Writes docs/uncertainty-scope.md.

Run from the repository root:  python3 -I tools/oracle/gen_uncertainty_scope.py

Sources read: src/*.rs (function list, input checks, validity limits). Seam values are calculated
with mpmath at 50 digits from the formulas of the seam sites that the table names (src/ file and
line of the branch). Nothing here calls the crate. The seam formulas are written from the code
branches, not from fixtures.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from pathlib import Path

from mpmath import cbrt, diff, exp, log1p, mp, mpf, sqrt, tanh
from mpmath.ctx_mp_python import _mpf

Seam = tuple[str, str, _mpf, str, Callable[[_mpf], _mpf], Callable[[_mpf], _mpf], str]
SeamResult = tuple[str, str, _mpf, str, _mpf, _mpf, _mpf, _mpf, _mpf, _mpf, str, str]

mp.dps = 50
SRC = Path("src")
OUT = Path("docs/uncertainty-scope.md")
TYPICAL_RELATIVE_SD = mpf("0.05")  # typical std_dev of a correlation value: 5 % of the value
CORNER_FRACTION = mpf("0.01")  # corner when the step is at most 1 % of that std_dev

OUT_OF_SCOPE = {
    "batch_kernel": "helper: returns the name of a kernel, no number",
    "flat_plate_laminar_local_nusselt_batch": "batch function: takes slices, writes a slice",
    "richardson_number_batch": "batch function: takes slices, writes a slice",
    "petukhov_nusselt_batch": "batch function: takes slices, writes a slice",
    "zukauskas_row_correction": (
        "integer function: the input is a row count (u32), the value is a table interpolation"
    ),
}


def public_functions() -> list[tuple[str, str, int, str]]:
    """Top-level `pub fn` items of src/*.rs: list of (module, name, line, block text)."""
    found = []
    for path in sorted(SRC.glob("*.rs")):
        lines = path.read_text().split("\n")
        for i, line in enumerate(lines):
            m = re.match(r"pub (?:const )?fn (\w+)", line)
            if not m:
                continue
            j = i
            while (
                j < len(lines)
                and lines[j] != "}"
                and not (lines[j].startswith("pub fn ") and j > i)
            ):
                j += 1
            found.append((path.stem, m.group(1), i + 1, "\n".join(lines[i : j + 1])))
    return found


def limits(block: str) -> tuple[list[str], list[str]]:
    """Extract validity ranges and domain checks from a function block."""
    parts = []
    for m in re.finditer(
        r'\.(within|at_least|at_most)\(\s*"(\w+)",\s*[\w .*()]+?,\s*'
        r"([^,\n]+?)(?:,\s*([^,\n]+?))?\s*,?\s*\)",
        block,
    ):
        kind, name, a, b = m.groups()
        if kind == "within":
            parts.append(f"{name} in [{a.strip()}, {b.strip()}]")
        elif kind == "at_least":
            parts.append(f"{name} >= {a.strip()}")
        else:
            parts.append(f"{name} <= {a.strip()}")
    checks = []
    for name, zero in re.findall(r'check_input\("(\w+)", \w+, (true|false)\)', block):
        checks.append(f"{name} finite, {'>= 0' if zero == 'true' else '> 0'}")
    return parts, checks


# Seams: (function, variable, seam value, fixed inputs text, left formula, right formula, src hint).
def seams() -> list[Seam]:
    """Describe each seam with independent formulas for its two branches."""
    z = mpf
    out = []

    def add(
        fn: str,
        var: str,
        x0: int | _mpf,
        *,
        branches: tuple[Callable[[_mpf], _mpf], Callable[[_mpf], _mpf]],
        site: tuple[str, str],
    ) -> None:
        left, right = branches
        fixed, where = site
        out.append((fn, var, mpf(x0), fixed, left, right, where))

    pr = z("0.7")
    for x0, (cl, ml), (cr, mr) in [
        (40, (z("0.75"), z("0.4")), (z("0.51"), z("0.5"))),
        (1000, (z("0.51"), z("0.5")), (z("0.26"), z("0.6"))),
        (200000, (z("0.26"), z("0.6")), (z("0.076"), z("0.7"))),
    ]:
        add(
            "zukauskas_cylinder_nusselt",
            "re",
            x0,
            branches=(
                lambda x, c=cl, m=ml: c * x**m * pr ** z("0.37"),
                lambda x, c=cr, m=mr: c * x**m * pr ** z("0.37"),
            ),
            site=("pr=0.7, pr_wall=0.7", "src/cylinder_sphere.rs:154-163"),
        )
    add(
        "zukauskas_cylinder_nusselt",
        "pr",
        10,
        branches=(
            lambda x: z("0.26") * z(10000) ** z("0.6") * x ** z("0.37"),
            lambda x: z("0.26") * z(10000) ** z("0.6") * x ** z("0.36"),
        ),
        site=("re=1e4, pr_wall=pr", "src/cylinder_sphere.rs:164"),
    )
    # tube bank, st_over_sl = 1.5, pr = pr_wall = 0.7
    s = z("1.5")
    f36 = pr ** z("0.36")
    for layout, brk in [
        (
            "aligned",
            [
                (100, (z("0.80"), z("0.4")), (z("0.51"), z("0.5"))),
                (1000, (z("0.51"), z("0.5")), (z("0.27"), z("0.63"))),
                (200000, (z("0.27"), z("0.63")), (z("0.021"), z("0.84"))),
            ],
        ),
        (
            "staggered",
            [
                (100, (z("0.90"), z("0.4")), (z("0.51"), z("0.5"))),
                (1000, (z("0.51"), z("0.5")), (z("0.35") * s ** z("0.2"), z("0.6"))),
                (200000, (z("0.35") * s ** z("0.2"), z("0.6")), (z("0.022"), z("0.84"))),
            ],
        ),
    ]:
        for x0, (cl, ml), (cr, mr) in brk:
            add(
                "zukauskas_tube_bank_nusselt",
                "re",
                x0,
                branches=(
                    lambda x, c=cl, m=ml: c * x**m * f36,
                    lambda x, c=cr, m=mr: c * x**m * f36,
                ),
                site=(
                    f"layout={layout}, pr=0.7, pr_wall=0.7, st_over_sl=1.5",
                    "src/tube_bank.rs:159-174",
                ),
            )
    add(
        "zukauskas_tube_bank_nusselt",
        "st_over_sl",
        2,
        branches=(
            lambda x: z("0.35") * x ** z("0.2") * z(10000) ** z("0.6") * f36,
            lambda _x: z("0.40") * z(10000) ** z("0.6") * f36,
        ),
        site=("layout=staggered, re=1e4, pr=0.7, pr_wall=0.7", "src/tube_bank.rs:176-183"),
    )
    # staggered narrowest gap switch, st_over_d = 2.5
    st = z("2.5")
    add(
        "tube_bank_max_velocity_ratio",
        "longitudinal_pitch",
        sqrt(st**2 / 4 * 0 + (z("1.75") ** 2 - (st / 2) ** 2)),
        branches=(
            lambda x: st / (2 * (sqrt(mpf(x) * x + (st / 2) ** 2) - 1)),
            lambda _x: st / (st - 1),
        ),
        site=("layout=staggered, st_over_d=2.5", "src/tube_bank.rs:320-328"),
    )
    add(
        "hollands_horizontal_enclosure_nusselt",
        "ra",
        1708,
        branches=(lambda _x: z(1), lambda x: 1 + z("1.44") * (1 - z(1708) / x)),
        site=("none", "src/enclosure.rs:94-97"),
    )
    add(
        "hollands_horizontal_enclosure_nusselt",
        "ra",
        5830,
        branches=(
            lambda x: 1 + z("1.44") * (1 - z(1708) / x),
            lambda x: 1 + z("1.44") * (1 - z(1708) / x) + cbrt(x / z(5830)) - 1,
        ),
        site=("none", "src/enclosure.rs:99-100"),
    )

    def g(ra: _mpf) -> _mpf:
        return (pr / (z("0.2") + pr)) * ra

    add(
        "catton_vertical_enclosure_nusselt",
        "h_over_l",
        2,
        branches=(
            lambda _x: z("0.18") * g(z(10) ** 5) ** z("0.29"),
            lambda x: z("0.22") * g(z(10) ** 5) ** z("0.28") / sqrt(sqrt(x)),
        ),
        site=("ra=1e5, pr=0.7", "src/enclosure.rs:198-203"),
    )
    add(
        "horizontal_plate_upper_hot_nusselt",
        "ra",
        10**7,
        branches=(lambda x: z("0.54") * x ** z("0.25"), lambda x: z("0.15") * cbrt(x)),
        site=("none", "src/horizontal_plate.rs:81-85"),
    )
    add(
        "shah_entry_mean_nusselt_t",
        "gz",
        200,
        branches=(
            lambda x: z("1.615") * cbrt(x) - z("0.2"),
            lambda x: z("1.615") * cbrt(x) - z("0.7"),
        ),
        site=("none (value depends on gz only)", "src/internal_laminar.rs:238-242"),
    )
    add(
        "shah_entry_mean_nusselt_t",
        "gz",
        z(1) / z("0.03"),
        branches=(
            lambda x: z("3.657") + z("0.0499") * x,
            lambda x: z("1.615") * cbrt(x) - z("0.2"),
        ),
        site=("none (value depends on gz only)", "src/internal_laminar.rs:238-242"),
    )
    # mixed convection, assisting, n_natural = 50, exponent 3: nu_forced -> 0
    nn, n = z(50), z(3)
    add(
        "mixed_convection_nusselt",
        "nu_forced",
        z("1e-30"),
        branches=(lambda x: x * exp(log1p((nn / x) ** n) / n), lambda _x: nn),
        site=(
            ("nu_natural=50, exponent=3, assisting=true (right side is the limit nu_forced = 0)"),
            "src/natural_external.rs:245-249",
        ),
    )
    # fin: tip_parameter >= ml branch, ml = tip = 1.2, tanh
    add(
        "straight_fin_efficiency_convective_tip",
        "tip_parameter",
        z("1.2"),
        branches=(
            lambda b: (
                ((tanh(z("1.2")) / z("1.2") + b / z("1.2")) / (1 + b / z("1.2")))
                / (1 + b * tanh(z("1.2")))
            ),
            lambda b: ((1 + tanh(z("1.2")) / b) / (1 + z("1.2") / b)) / (1 + b * tanh(z("1.2"))),
        ),
        site=("ml=1.2", "src/fin.rs:50-55"),
    )
    add(
        "straight_fin_efficiency_convective_tip",
        "ml",
        z("1e-30"),
        branches=(lambda x: tanh(x) / x, lambda _x: z(1)),
        site=(
            (
                "tip_parameter=0 (right side is the returned value 1 at ml=0; left "
                "side tanh(ml)/ml is evaluated at 1e-30)"
            ),
            "src/fin.rs:44-46",
        ),
    )
    return out


def analyse() -> list[SeamResult]:
    """Calculate seam values, steps and slopes at the configured precision."""
    rows = []
    for fn, var, x0, fixed, left, right, where in seams():
        vl, vr = left(x0), right(x0)
        step = vr - vl
        sl, sr = diff(left, x0), diff(right, x0)
        scale = max(abs(vl), abs(vr))
        rel = abs(step) / scale if scale else mpf(0)
        limit = CORNER_FRACTION * TYPICAL_RELATIVE_SD
        result = "corner" if rel <= limit else "jump"
        rows.append((fn, var, x0, fixed, vl, vr, step, rel, sl, sr, result, where))
    return rows


def fmt(x: _mpf, digits: int = 8) -> str:
    """Format a high-precision value for the documentation table."""
    result = mp.nstr(x, digits)
    assert isinstance(result, str)
    return result


def main() -> None:
    """Write the scope table and seam calculations to the documentation page."""
    funcs = public_functions()
    seam_rows = analyse()
    seamed = {r[0] for r in seam_rows}
    lines = []
    w = lines.append
    lines.extend(
        [
            "# Uncertainty scope of ricemath-ht-conv",
            "",
            (
                "<!-- Generated by python3 -I tools/oracle/gen_uncertainty_scope.py. "
                "Do not edit by hand. -->"
            ),
            "",
            (
                "Plan for numbers with an uncertainty (a value and a std_dev). This "
                "page lists each public"
            ),
            (
                "function of `src/`, says whether it is in scope, and for the "
                "functions in scope gives the input"
            ),
            (
                "limits and the seams. A caller who does not want uncertainty sees no "
                "change: the plain"
            ),
            (
                "functions, their results and the C header are pinned by "
                "`tests/plain_api_unchanged.rs`."
            ),
            "",
            (
                "**In scope:** a function that takes real numbers (`f64` or `f32`) and "
                "returns a number or a"
            ),
            (
                "small record of numbers (here `Estimate`: the value and the range "
                "flag). A function may take a"
            ),
            (
                "fixed choice (`HeatFlow`, `TubeLayout`, a `bool`) besides the real "
                "inputs; the choice is not an"
            ),
            "uncertain input.",
            "",
            (
                "**Not in scope:** exact and integer functions, functions that take "
                "arrays or callbacks, batch"
            ),
            (
                "and SIMD functions, and helpers. The methods `Estimate::in_range` and "
                "`Estimate::checked` are"
            ),
            "helpers of the result type and are not listed as functions of the table.",
            "",
            "## Seam rule",
            "",
            (
                "A seam is a place where the formula, a table row, a clamp or a regime "
                "changes. At a seam the"
            ),
            (
                "step is the value on the high side of the input minus the value on "
                "the low side, in the limit."
            ),
            (
                "The result is a **corner** when the step is at most 1 % of the "
                "std_dev that the caller can"
            ),
            (
                "expect, else a **jump**. Typical std_dev used here: 5 % of the value "
                "(a typical scatter of a"
            ),
            (
                "correlation); so the limit is a step of at most 0.05 % of the value. "
                "All step and slope numbers"
            ),
            (
                "are calculated with mpmath at 50 digits "
                "(`tools/oracle/gen_uncertainty_scope.py`) from the"
            ),
            (
                "formulas of the code branches; the slopes are `d value / d input` "
                "with the other inputs fixed"
            ),
            "as the table says. A jump is not smoothed by a std_dev of this size.",
            "",
            "## Functions",
            "",
            "| Function | Module | Scope | Input limits (from `src/`) | Seams |",
            "|---|---|---|---|---|",
        ]
    )
    for module, name, _line, block in funcs:
        if name in OUT_OF_SCOPE:
            w(f"| `{name}` | {module} | not in scope: {OUT_OF_SCOPE[name]} | | |")
            continue
        parts, checks = limits(block)
        lim = "; ".join(checks + parts) if (checks or parts) else "see the function"
        if name in seamed:
            sm = "see the seam table"
        else:
            sm = "none found in the code (a domain edge is not a seam; see below)"
        w(f"| `{name}` | {module} | in scope | {lim} | {sm} |")
    lines.extend(
        [
            "",
            (
                "`tube_bank_max_velocity_ratio` and the other in-scope functions list "
                "validity limits as the"
            ),
            (
                "flag `out_of_range` of the result: outside a limit the value is still "
                "computed and the flag"
            ),
            "names the first input outside.",
            "",
            "## Seam table",
            "",
            (
                "| Function | Input | At | Other inputs | Value low side | Value high "
                "side | Step | Step / value | Slope low side | Slope high side | "
                "Result | Code |"
            ),
            "|---|---|---|---|---|---|---|---|---|---|---|---|",
        ]
    )
    for fn, var, x0, fixed, vl, vr, step, rel, sl, sr, result, where in seam_rows:
        w(
            f"| `{fn}` | `{var}` | {fmt(x0, 10)} | {fixed} | {fmt(vl)} | {fmt(vr)} | "
            f"{fmt(step, 4)} | {fmt(rel, 3)} | {fmt(sl)} | {fmt(sr)} | {result} | `{where}` |"
        )
    lines.extend(
        [
            "",
            (
                "Notes on the table. A step is 0 (to 50 digits) where both sides are "
                "the same function written in"
            ),
            (
                "two forms, as in the fin branch `tip_parameter >= ml`. For "
                "`mixed_convection_nusselt` the right"
            ),
            (
                "side is the returned value at `nu_forced = 0` and the left side is "
                "evaluated at 1e-30. For"
            ),
            (
                "`hollands_horizontal_enclosure_nusselt` each term starts from 0 at "
                "its own seam, so both are"
            ),
            (
                "corners. The Shah entry seams are given in `gz = re pr d_over_l`; the "
                "code tests `x = 1 / gz`."
            ),
            "",
            "## Domain edges (not seams)",
            "",
            (
                "These checks reject an input or give no value; they are not a change "
                "of formula inside the"
            ),
            "domain, so the plain function has no value on the other side:",
            "",
            (
                "- `unheated_start_laminar_factor`, `unheated_start_turbulent_factor`: "
                "`xi_over_x >= 1` is an error (`src/flat_plate.rs:498`)."
            ),
            (
                "- `gnielinski_nusselt`: no value when `re <= 1000` "
                "(`src/internal_turbulent.rs:131-135`)."
            ),
            (
                "- `petukhov_friction_factor`: no value when `0.79 ln(re) - 1.64 <= 0` "
                "(`src/internal_turbulent.rs:177-181`)."
            ),
            (
                "- `petukhov_nusselt`: no value when the denominator is not positive "
                "(`src/internal_classic.rs:157-161`)."
            ),
            (
                "- `mixed_convection_nusselt` opposing: no value when `(nu_natural / "
                "nu_forced)^exponent >= 1` (`src/natural_external.rs:253`)."
            ),
            (
                "- `annular_fin_efficiency_*`: `outer_mr < inner_mr` is an error "
                "(`src/fin.rs:362`); `inner_mr == outer_mr` returns 1 "
                "(`src/fin.rs:370`)."
            ),
            (
                "- `overall_surface_efficiency`: `fin_efficiency > 1` and `fin_area > "
                "total_area` are errors (`src/fin.rs:276-283`)."
            ),
            (
                "- `shah_london_rectangular_nusselt_*`: `aspect > 1` is an error "
                "(`src/internal_laminar.rs:276`, `:320`)."
            ),
            (
                "- `concentric_*_conductivity_ratio`: `diameter_ratio <= 1` is an "
                "error (`src/annulus.rs:34`)."
            ),
            (
                "- Range flags (`re >= 5e5` of "
                "`flat_plate_laminar_heat_flux_local_nusselt`, "
                "`src/flat_plate.rs:340`, and the `Range` limits above) change the "
                "flag, not the value."
            ),
            "",
            "## Not computed",
            "",
            (
                "- The short-gap branch of `annular_fin_efficiency_*` "
                "(`delta < min(0.01, 0.01 outer_mr)`, `src/fin.rs`) is a series form of "
                "the same Bessel formula. The `_u` forms calculate the step at run time "
                "(rounding only, so a corner). At `inner_mr == outer_mr` the plain value "
                "is 1; the slope there is a one-sided limit that is not calculated, so "
                "an input with a standard deviation makes the output unavailable."
            ),
            (
                "- `dittus_boelter_nusselt` selects the exponent by `HeatFlow` (0.4 or "
                "0.3, `src/internal_turbulent.rs:76`); this is a choice of the caller, "
                "not a seam of a real input."
            ),
            "",
        ]
    )
    OUT.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
