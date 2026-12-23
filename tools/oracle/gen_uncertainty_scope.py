"""Writes docs/uncertainty-scope.md.

Run from the repository root:  python3 -I tools/oracle/gen_uncertainty_scope.py

Sources read: src/*.rs (function list, input checks, validity limits). Seam values are calculated
with mpmath at 50 digits from the formulas of the seam sites that the table names (src/ file and
line of the branch). Nothing here calls the crate. The seam formulas are written from the code
branches, not from fixtures.
"""

import re
from pathlib import Path

from mpmath import mp, mpf, diff, cbrt, log1p, exp, sqrt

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
    "zukauskas_row_correction": "integer function: the input is a row count (u32), the value is a table interpolation",
}


def public_functions():
    """Top-level `pub fn` items of src/*.rs: list of (module, name, line, block text)."""
    found = []
    for path in sorted(SRC.glob("*.rs")):
        lines = path.read_text().split("\n")
        for i, line in enumerate(lines):
            m = re.match(r"pub (?:const )?fn (\w+)", line)
            if not m:
                continue
            j = i
            while j < len(lines) and lines[j] != "}" and not (
                lines[j].startswith("pub fn ") and j > i
            ):
                j += 1
            found.append((path.stem, m.group(1), i + 1, "\n".join(lines[i : j + 1])))
    return found


def limits(block):
    parts = []
    for kind, name, lo, hi in re.findall(
        r'\.(within|at_least|at_most)\(\s*"(\w+)",\s*[^,]+,\s*([^,)]+?)(?:,\s*([^,)]+?))?\s*,?\s*\)', block
    ):
        pass
    for m in re.finditer(r'\.(within|at_least|at_most)\(\s*"(\w+)",\s*[\w .*()]+?,\s*([^,\n]+?)(?:,\s*([^,\n]+?))?\s*,?\s*\)', block):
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
def seams():
    z = mpf
    out = []

    def add(fn, var, x0, fixed, left, right, where):
        out.append((fn, var, mpf(x0), fixed, left, right, where))

    pr = z("0.7")
    for x0, (cl, ml), (cr, mr) in [
        (40, (z("0.75"), z("0.4")), (z("0.51"), z("0.5"))),
        (1000, (z("0.51"), z("0.5")), (z("0.26"), z("0.6"))),
        (200000, (z("0.26"), z("0.6")), (z("0.076"), z("0.7"))),
    ]:
        add("zukauskas_cylinder_nusselt", "re", x0, "pr=0.7, pr_wall=0.7",
            lambda x, c=cl, m=ml: c * x**m * pr ** z("0.37"),
            lambda x, c=cr, m=mr: c * x**m * pr ** z("0.37"), "src/cylinder_sphere.rs:154-163")
    add("zukauskas_cylinder_nusselt", "pr", 10, "re=1e4, pr_wall=pr",
        lambda x: z("0.26") * z(10) ** 4 ** 0 * z(10000) ** z("0.6") * x ** z("0.37"),
        lambda x: z("0.26") * z(10000) ** z("0.6") * x ** z("0.36"), "src/cylinder_sphere.rs:164")
    # tube bank, st_over_sl = 1.5, pr = pr_wall = 0.7
    s = z("1.5")
    f36 = pr ** z("0.36")
    for layout, brk in [("aligned", [(100, (z("0.80"), z("0.4")), (z("0.51"), z("0.5"))),
                                     (1000, (z("0.51"), z("0.5")), (z("0.27"), z("0.63"))),
                                     (200000, (z("0.27"), z("0.63")), (z("0.021"), z("0.84")))]),
                        ("staggered", [(100, (z("0.90"), z("0.4")), (z("0.51"), z("0.5"))),
                                       (1000, (z("0.51"), z("0.5")), (z("0.35") * s ** z("0.2"), z("0.6"))),
                                       (200000, (z("0.35") * s ** z("0.2"), z("0.6")), (z("0.022"), z("0.84")))])]:
        for x0, (cl, ml), (cr, mr) in brk:
            add("zukauskas_tube_bank_nusselt", "re", x0, f"layout={layout}, pr=0.7, pr_wall=0.7, st_over_sl=1.5",
                lambda x, c=cl, m=ml: c * x**m * f36, lambda x, c=cr, m=mr: c * x**m * f36,
                "src/tube_bank.rs:159-174")
    add("zukauskas_tube_bank_nusselt", "st_over_sl", 2, "layout=staggered, re=1e4, pr=0.7, pr_wall=0.7",
        lambda x: z("0.35") * x ** z("0.2") * z(10000) ** z("0.6") * f36,
        lambda x: z("0.40") * z(10000) ** z("0.6") * f36, "src/tube_bank.rs:176-183")
    # staggered narrowest gap switch, st_over_d = 2.5
    st = z("2.5")
    add("tube_bank_max_velocity_ratio", "longitudinal_pitch", sqrt(st**2 / 4 * 0 + (z("1.75") ** 2 - (st / 2) ** 2)),
        "layout=staggered, st_over_d=2.5",
        lambda x: st / (2 * (sqrt(x * x + (st / 2) ** 2) - 1)), lambda x: st / (st - 1),
        "src/tube_bank.rs:320-328")
    add("hollands_horizontal_enclosure_nusselt", "ra", 1708, "none",
        lambda x: z(1), lambda x: 1 + z("1.44") * (1 - z(1708) / x), "src/enclosure.rs:94-97")
    add("hollands_horizontal_enclosure_nusselt", "ra", 5830, "none",
        lambda x: 1 + z("1.44") * (1 - z(1708) / x), lambda x: 1 + z("1.44") * (1 - z(1708) / x) + cbrt(x / z(5830)) - 1,
        "src/enclosure.rs:99-100")
    g = lambda ra: (pr / (z("0.2") + pr)) * ra
    add("catton_vertical_enclosure_nusselt", "h_over_l", 2, "ra=1e5, pr=0.7",
        lambda x: z("0.18") * g(z(10) ** 5) ** z("0.29"),
        lambda x: z("0.22") * g(z(10) ** 5) ** z("0.28") / sqrt(sqrt(x)), "src/enclosure.rs:198-203")
    add("horizontal_plate_upper_hot_nusselt", "ra", 10**7, "none",
        lambda x: z("0.54") * x ** z("0.25"), lambda x: z("0.15") * cbrt(x), "src/horizontal_plate.rs:81-85")
    add("shah_entry_mean_nusselt_t", "gz", 200, "none (value depends on gz only)",
        lambda x: z("1.615") * cbrt(x) - z("0.2"), lambda x: z("1.615") * cbrt(x) - z("0.7"),
        "src/internal_laminar.rs:238-242")
    add("shah_entry_mean_nusselt_t", "gz", z(1) / z("0.03"), "none (value depends on gz only)",
        lambda x: z("3.657") + z("0.0499") * x, lambda x: z("1.615") * cbrt(x) - z("0.2"),
        "src/internal_laminar.rs:238-242")
    # mixed convection, assisting, n_natural = 50, exponent 3: nu_forced -> 0
    nn, n = z(50), z(3)
    add("mixed_convection_nusselt", "nu_forced", z("1e-30"), "nu_natural=50, exponent=3, assisting=true (right side is the limit nu_forced = 0)",
        lambda x: x * exp(log1p((nn / x) ** n) / n), lambda x: nn, "src/natural_external.rs:245-249")
    # fin: tip_parameter >= ml branch, ml = tip = 1.2, tanh
    from mpmath import tanh
    add("straight_fin_efficiency_convective_tip", "tip_parameter", z("1.2"), "ml=1.2",
        lambda b: ((tanh(z("1.2")) / z("1.2") + b / z("1.2")) / (1 + b / z("1.2"))) / (1 + b * tanh(z("1.2"))),
        lambda b: ((1 + tanh(z("1.2")) / b) / (1 + z("1.2") / b)) / (1 + b * tanh(z("1.2"))),
        "src/fin.rs:50-55")
    add("straight_fin_efficiency_convective_tip", "ml", 0, "tip_parameter=0 (right side is the returned value 1; left side is the limit tanh(ml)/ml)",
        lambda x: tanh(x) / x, lambda x: z(1), "src/fin.rs:44-46")
    return out


def analyse():
    rows = []
    for fn, var, x0, fixed, left, right, where in seams():
        vl, vr = left(x0), right(x0)
        step = vr - vl
        try:
            sl, sr = diff(left, x0), diff(right, x0)
        except Exception:
            sl = sr = mpf("nan")
        scale = max(abs(vl), abs(vr))
        rel = abs(step) / scale if scale else mpf(0)
        limit = CORNER_FRACTION * TYPICAL_RELATIVE_SD
        result = "corner" if rel <= limit else "jump"
        rows.append((fn, var, x0, fixed, vl, vr, step, rel, sl, sr, result, where))
    return rows


def fmt(x, digits=8):
    return mp.nstr(x, digits)


def main():
    funcs = public_functions()
    seam_rows = analyse()
    seamed = {r[0] for r in seam_rows}
    lines = []
    w = lines.append
    w("# Uncertainty scope of ricemath-ht-conv")
    w("")
    w("<!-- Generated by python3 -I tools/oracle/gen_uncertainty_scope.py. Do not edit by hand. -->")
    w("")
    w("Plan for numbers with an uncertainty (a value and a std_dev). This page lists each public")
    w("function of `src/`, says whether it is in scope, and for the functions in scope gives the input")
    w("limits and the seams. A caller who does not want uncertainty sees no change: the plain")
    w("functions, their results and the C header are pinned by `tests/plain_api_unchanged.rs`.")
    w("")
    w("**In scope:** a function that takes real numbers (`f64` or `f32`) and returns a number or a")
    w("small record of numbers (here `Estimate`: the value and the range flag). A function may take a")
    w("fixed choice (`HeatFlow`, `TubeLayout`, a `bool`) besides the real inputs; the choice is not an")
    w("uncertain input.")
    w("")
    w("**Not in scope:** exact and integer functions, functions that take arrays or callbacks, batch")
    w("and SIMD functions, and helpers. The methods `Estimate::in_range` and `Estimate::checked` are")
    w("helpers of the result type and are not listed as functions of the table.")
    w("")
    w("## Seam rule")
    w("")
    w("A seam is a place where the formula, a table row, a clamp or a regime changes. At a seam the")
    w("step is the value on the high side of the input minus the value on the low side, in the limit.")
    w("The result is a **corner** when the step is at most 1 % of the std_dev that the caller can")
    w("expect, else a **jump**. Typical std_dev used here: 5 % of the value (a typical scatter of a")
    w("correlation); so the limit is a step of at most 0.05 % of the value. All step and slope numbers")
    w("are calculated with mpmath at 50 digits (`tools/oracle/gen_uncertainty_scope.py`) from the")
    w("formulas of the code branches; the slopes are `d value / d input` with the other inputs fixed")
    w("as the table says. A jump is not smoothed by a std_dev of this size.")
    w("")
    w("## Functions")
    w("")
    w("| Function | Module | Scope | Input limits (from `src/`) | Seams |")
    w("|---|---|---|---|---|")
    for module, name, line, block in funcs:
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
    w("")
    w("`tube_bank_max_velocity_ratio` and the other in-scope functions list validity limits as the")
    w("flag `out_of_range` of the result: outside a limit the value is still computed and the flag")
    w("names the first input outside.")
    w("")
    w("## Seam table")
    w("")
    w("| Function | Input | At | Other inputs | Value low side | Value high side | Step | Step / value | Slope low side | Slope high side | Result | Code |")
    w("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for fn, var, x0, fixed, vl, vr, step, rel, sl, sr, result, where in seam_rows:
        w(f"| `{fn}` | `{var}` | {fmt(x0, 10)} | {fixed} | {fmt(vl)} | {fmt(vr)} | {fmt(step, 4)} | {fmt(rel, 3)} | {fmt(sl)} | {fmt(sr)} | {result} | `{where}` |")
    w("")
    w("Notes on the table. A step is 0 (to 50 digits) where both sides are the same function written in")
    w("two forms, as in the fin branch `tip_parameter >= ml`. For `mixed_convection_nusselt` the right")
    w("side is the returned value at `nu_forced = 0` and the left side is evaluated at 1e-30. For")
    w("`hollands_horizontal_enclosure_nusselt` each term starts from 0 at its own seam, so both are")
    w("corners. The Shah entry seams are given in `gz = re pr d_over_l`; the code tests `x = 1 / gz`.")
    w("")
    w("## Domain edges (not seams)")
    w("")
    w("These checks reject an input or give no value; they are not a change of formula inside the")
    w("domain, so the plain function has no value on the other side:")
    w("")
    w("- `unheated_start_laminar_factor`, `unheated_start_turbulent_factor`: `xi_over_x >= 1` is an error (`src/flat_plate.rs:498`).")
    w("- `gnielinski_nusselt`: no value when `re <= 1000` (`src/internal_turbulent.rs:131-135`).")
    w("- `petukhov_friction_factor`: no value when `0.79 ln(re) - 1.64 <= 0` (`src/internal_turbulent.rs:177-181`).")
    w("- `petukhov_nusselt`: no value when the denominator is not positive (`src/internal_classic.rs:157-161`).")
    w("- `mixed_convection_nusselt` opposing: no value when `(nu_natural / nu_forced)^exponent >= 1` (`src/natural_external.rs:253`).")
    w("- `annular_fin_efficiency_*`: `outer_mr < inner_mr` is an error (`src/fin.rs:362`); `inner_mr == outer_mr` returns 1 (`src/fin.rs:370`).")
    w("- `overall_surface_efficiency`: `fin_efficiency > 1` and `fin_area > total_area` are errors (`src/fin.rs:276-283`).")
    w("- `shah_london_rectangular_nusselt_*`: `aspect > 1` is an error (`src/internal_laminar.rs:276`, `:320`).")
    w("- `concentric_*_conductivity_ratio`: `diameter_ratio <= 1` is an error (`src/annulus.rs:34`).")
    w("- Range flags (`re >= 5e5` of `flat_plate_laminar_heat_flux_local_nusselt`, `src/flat_plate.rs:340`, and the `Range` limits above) change the flag, not the value.")
    w("")
    w("## Not computed")
    w("")
    w("- The short-gap branch of `annular_fin_efficiency_convective_tip` (`delta < 0.01`, `src/fin.rs:377`) is a series form of the same Bessel formula. Its step was not calculated in this row; the formula of the series was not re-derived here. Treat it as an open seam.")
    w("- `dittus_boelter_nusselt` selects the exponent by `HeatFlow` (0.4 or 0.3, `src/internal_turbulent.rs:76`); this is a choice of the caller, not a seam of a real input.")
    w("- Seams in the helpers of `zukauskas_tube_bank_nusselt` for `pr` (none) and `pr_wall` (none): the exponent of `pr` is fixed at 0.36 in the bank function.")
    w("")
    OUT.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
