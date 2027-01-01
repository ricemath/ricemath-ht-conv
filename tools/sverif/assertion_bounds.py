"""List assertion/source bounds and stream extension rows for independent Rust replay.

No numerical library or code under test is imported. Output is computed from the
current specs, Rust assertions and generated data, never from a stored inventory.
Use --check for structural regressions, --rows f32|f64 for replay, otherwise list.
"""

import math
import pathlib
import re
import sys
from collections.abc import Iterator

ROOT = pathlib.Path(__file__).resolve().parents[2]


def tables(kind: str) -> Iterator[dict[str, str]]:
    """Read generated layouts, including the two commented column headers."""
    for path in sorted((ROOT / "tests/data").rglob("*.tsv")):
        if path.stem.endswith("_f32") != (kind == "f32"):
            if kind != "f32" or path.stem.endswith("_f32"):
                continue
            if path.with_name(path.stem + "_f32.tsv").exists():
                continue
        lines = path.read_text().splitlines()
        data = [(i, s) for i, s in enumerate(lines, 1) if s and not s.startswith("#")]
        if path.stem.startswith("cylinder_more"):
            columns = [
                "function",
                "re",
                "pr",
                "viscosity_ratio",
                "o",
                "x",
                "k",
                "error",
                "range",
            ]
        elif path.stem.startswith("liquid_metal"):
            columns = ["function", "variant", "a1", "o", "range", "error"]
        else:
            columns = data.pop(0)[1].split("\t")
        for line, text in data:
            row = dict(zip(columns, text.split("\t"), strict=True))
            row["id"] = f"{path.relative_to(ROOT)}:{line}"
            row["kind"] = kind
            yield row


def row_bound(row: dict[str, str]) -> tuple[float, str]:
    """Return absolute bound with the data file's scale and the target epsilon."""
    eps = 2.0 ** (-23 if row["kind"] == "f32" else -52)
    o = float(row["o"])
    scale = float(row.get("scale", abs(o)))
    if "k" in row:
        k = float(row["k"])
        assert math.isfinite(k), row["id"]
        assert k > 0, row["id"]
        return k * eps * scale, f"{k:g} * {eps.hex()} * {scale:.17g}"
    if "bound" in row:
        bound = float(row["bound"])
        return bound, f"absolute {row['bound']}"
    if "liquid_metal" in row["id"]:
        return 16 * eps * abs(o), f"16 * {eps.hex()} * abs(o)"
    if "annular_fin" in row["id"]:
        rel = 4e-6 if row["kind"] == "f32" else 2e-11
        return rel * abs(o), f"{rel:g} * abs(o)"
    message = f"unrecognized bound: {row['id']}"
    raise ValueError(message)


def replay_rows(
    kind: str,
) -> Iterator[tuple[dict[str, str], str, str, list[str], float, str]]:
    """Normalize public scalar rows; internal Bessel/gradient tables are listed separately."""
    for row in tables(kind):
        if "o" not in row or row["o"] == "-":
            continue
        if row.get("error", "-") != "-":
            continue
        name = row.get("function", "annular_fin_efficiency_convective_tip")
        variant = row.get("variant", "-")
        if "rl" in row:
            variant = ";".join(
                row[c] for c in ("rl", "rv", "ml", "kl", "cpl", "hfg", "st")
            )
            args = [row[c] for c in ("g", "p1", "p2", "p3")]
            if name == "condensate_flow_per_width":
                args = [row[c] for c in ("p1", "p2", "p3", "hfg")]
            elif name == "film_reynolds_number":
                args = [row["p1"], row["ml"]]
        elif "inner_mr" in row:
            args = [row[c] for c in ("inner_mr", "outer_mr", "tip_parameter")]
        elif "a1" in row:
            args = [row[f"a{i}"] for i in range(1, 6) if row.get(f"a{i}", "-") != "-"]
        else:
            args = [
                row[c] for c in ("re", "pr", "d_over_l", "viscosity_ratio") if c in row
            ]
        bound, formula = row_bound(row)
        assert math.isfinite(bound), row["id"]
        assert bound >= 0, row["id"]
        yield row, name, variant, args, bound, formula


def assertion_end(text: str, start: int) -> int:
    """Find the closing parenthesis while ignoring parentheses in quoted strings."""
    depth, quoted, escaped = 1, False, False
    end = start
    for end in range(start, len(text)):
        ch = text[end]
        if quoted:
            if escaped:
                escaped = False
            elif ch == "\\":
                escaped = True
            elif ch == '"':
                quoted = False
        elif ch == '"':
            quoted = True
        elif ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
            if not depth:
                break
    return end


def assertions(text: str) -> Iterator[tuple[int, str]]:
    """Extract balanced Rust assert macros and close calls, retaining source locations."""
    pattern = r"\b(?:assert(?:_eq|_ne)?!|close)\s*\("
    for match in re.finditer(pattern, text):
        start = match.end()
        end = assertion_end(text, start)
        body = " ".join(text[start:end].split())
        if re.search(r"\d|EPSILON|bound|tolerance|\.abs\(|\brel\b", body):
            yield text.count("\n", 0, match.start()) + 1, body


def property_inventory() -> Iterator[tuple[str, int, str, list[tuple[str, str]]]]:
    """Attach validation text to every numerical assertion in each specified test."""
    sources = {}
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        validation = path.read_text().split("validation:", 1)[-1]
        for test in re.findall(r"test: (tests/[^\s]+\.rs)", validation):
            sources.setdefault(test, []).append(
                (str(path.relative_to(ROOT)), validation)
            )
    sources.setdefault("tests/properties.rs", [])
    sources.setdefault("tests/sverif.rs", [])
    for path, specs in sorted(sources.items()):
        if not (ROOT / path).exists():
            continue
        for line, body in assertions((ROOT / path).read_text()):
            yield path, line, body, specs


def explicit_property_bound(
    path: str, body: str, validations: str, function: str
) -> float | None:
    """Resolve only the explicit thresholds declared by the matching validation text."""
    rules = (
        ("heat_flux_plate.rs", "q / t", "8 eps", 8 * 2.0**-52),
        ("heat_flux_plate.rs", "co / q", "2.5 percent", 0.025),
        ("rough_friction.rs", "smooth / petukhov", "5 percent", 0.05),
        ("rough_friction.rs", "approx.unwrap().value / fd", "3 percent", 0.03),
        ("shah_entry_mean.rs", "y - exact", "5 percent", 0.05),
    )
    for suffix, expression, declaration, bound in rules:
        if all((path.endswith(suffix), expression in body, declaration in validations)):
            return bound
    if all(
        (
            path.endswith(
                ("cylinder_more.rs", "natural_cylinders.rs", "liquid_metal.rs")
            ),
            "1e-5" in validations,
            function
            in (
                "rising_reynolds_float_agreement_and_finite_extrapolation",
                "cylinder_properties_and_precision",
                "f32_agrees_with_f64",
            ),
            ".abs()" in body,
        )
    ):
        return 1e-5
    return None


def property_bound(
    path: str, line: int, body: str, specs: list[tuple[str, str]]
) -> tuple[float | str, float | None]:
    """Compare explicit validation percentages and eps counts without treating a grid as a bound."""
    if path == "tests/properties.rs" and body.startswith('"'):
        return propagated_property_bound(body)
    text = (ROOT / path).read_text()
    prefix = "\n".join(text.splitlines()[:line])
    functions = re.findall(r"fn (\w+)", prefix)
    function = functions[-1] if functions else ""
    validations = " ".join(v for _, v in specs)
    rhs = re.search(r"(?:<=|<)\s*([0-9]+(?:\.[0-9]*)?(?:e[+-]?[0-9]+)?)", body)
    used = float(rhs[1]) if rhs else None
    permitted = explicit_property_bound(path, body, validations, function)
    if permitted is not None:
        if rhs is None:
            message = f"{path}:{line}: explicit bound needs a recognized numeric RHS"
            raise ValueError(message)
        used = float(rhs[1])
        rhs_text = body[rhs.end() :]
        if "eps" in rhs_text.lower():
            used *= 2.0 ** (-23 if "f32::EPSILON" in rhs_text else -52)
        if re.match(r"\s*\*\s*[2-9]", rhs_text) and "eps" not in rhs_text.lower():
            message = f"{path}:{line}: unexplained widening multiplier"
            raise ValueError(message)
        return permitted, used
    if "assert" not in body and ".abs()" not in body and not rhs:
        return "exact/order assertion; no tolerance", None
    return "no threshold in the spec", used


def propagated_property_bound(body: str) -> tuple[float, float]:
    """Independent propagation for the randomized laws, in f64 epsilon units.

    Main O mirrors use minimum 16; the phase-change header declares 64.
    Scaling compares two evaluations (32 or 128), plus two reference operations
    for the Colburn power law. The inverse cube propagates 64/3 + 64 + four
    reference roundings, rounded upward to 90. Exact shared expressions need 0.
    Mean/local and diameter symmetry each need four elementary roundings.
    """
    match = re.match(r'"([^"]+)"', body)
    if match is None:
        message = "propagated property must start with a quoted name"
        raise ValueError(message)
    name = match[1]
    steps = {
        "excess temperature": 90,
        "average": 4,
        "scale": 34,
        "enclosure": 32,
        "plate": 32,
        "hausen": 0,
        "symmetry": 4,
        "ri": 0,
        "ratio": 0,
        "cylinders": 32,
        "spheres": 32,
        "zuber": 128,
    }[name]
    used_steps = float(body.rstrip(", ").rsplit(",", 1)[-1])
    eps = 2.0**-52
    return steps * eps / (1 - steps * eps), used_steps * eps / (1 - used_steps * eps)


def self_test() -> None:
    """Negative controls: widening a recognized property must fail reconciliation."""
    cases = [
        ("tests/heat_flux_plate.rs", "(co / q - 1.0).abs() < 0.025", "2.5 percent"),
        ("tests/heat_flux_plate.rs", "(q / t).abs() <= 8.0 * eps", "8 eps"),
        ("tests/rough_friction.rs", "(smooth / petukhov).abs() < 0.05", "5 percent"),
    ]
    for path, body, spec in cases:
        permitted, used = property_bound(path, 1, body, [("spec", spec)])
        assert isinstance(permitted, float)
        assert used is not None
        assert used <= permitted
        widened = (
            body.replace("0.025", "0.026").replace("8.0", "9.0").replace("0.05", "0.06")
        )
        permitted, used = property_bound(path, 1, widened, [("spec", spec)])
        assert isinstance(permitted, float)
        assert used is not None
        assert used > permitted
    for kind, eps in (("f32", 2.0**-23), ("f64", 2.0**-52)):
        row = {"o": "3", "scale": "7", "k": "5", "kind": kind, "id": "negative control"}
        bound, _ = row_bound(row)
        assert bound == 5 * eps * 7
        row["k"] = "6"
        wider, _ = row_bound(row)
        assert wider > bound
    check_replay_comparison("assert!((y - oracle).abs() <= bound);")
    try:
        check_replay_comparison("assert!((y - oracle).abs() <= bound * 2.0);")
    except AssertionError:
        pass
    else:
        message = "widened row comparison was accepted"
        raise AssertionError(message)
    permitted, used = propagated_property_bound('"scale", got, want, 35')
    assert used > permitted
    print("assertion bounds negative controls: PASS")


def check_replay_comparison(rust: str) -> None:
    """Check the complete comparison, so an appended multiplier cannot pass."""
    comparisons = [
        body.split(",", 1)[0]
        for _, body in assertions(rust)
        if body.startswith("(y - oracle).abs()")
    ]
    assert comparisons == ["(y - oracle).abs() <= bound"], comparisons


def packaged_validation() -> str:
    """Copy source validation text for auditing when only package files are present."""
    sections = []
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        text = path.read_text()
        if "validation:" in text:
            sections.append(f"\n@@ {path.relative_to(ROOT)}\n" + text.split("validation:", 1)[1])
    return "Generated by tools/sverif/assertion_bounds.py --write-specs.\n" + "".join(sections)


def check() -> None:
    """Reject widening of the row replay, missing rows and known explicit P bounds."""
    snapshot = ROOT / "tests/sverif/generated/spec_validation.txt"
    assert snapshot.read_text() == packaged_validation(), "stale packaged validation text"
    rust = (ROOT / "tests/sverif/bounds.rs").read_text()
    check_replay_comparison(rust)
    rows = (ROOT / "tests/sverif/rows.rs").read_text()
    assert "T::EPSILON.to_f64()" in rows, "wrong epsilon"
    source = (ROOT / "tests/sverif.rs").read_text()
    assert "budget.max(k)" not in source, "function-wide maximum still used"
    assert "budgets.entry(fields[0]" not in source, "budget keyed only by function"
    assert "k * T::EPSILON.to_f64() * scale" in rows, "row bound not used"
    for kind in ("f64", "f32"):
        rows = list(replay_rows(kind))
        assert len(rows) > 1000, f"missing {kind} extension rows"
    for path, line, body, specs in property_inventory():
        permitted, used = property_bound(path, line, body, specs)
        if isinstance(permitted, float) and used is not None:
            assert used <= permitted, (
                f"{path}:{line}: used {used} > permitted {permitted}"
            )
    assert "no threshold in the spec" in (ROOT / "docs/sverif/bounds.md").read_text()


def fresh_inventory() -> None:
    """Name every fresh row without its own bound; no borrowed k is a certificate."""
    path = ROOT / "tests/sverif/generated/fresh_points.tsv"
    for kind in ("f64", "f32"):
        eps = 2.0 ** (-23 if kind == "f32" else -52)
        source = {}
        fixture = (
            ROOT
            / "tests/fixtures"
            / ("values_f32.tsv" if kind == "f32" else "values.tsv")
        )
        lines = [s for s in fixture.read_text().splitlines() if not s.startswith("#")]
        columns = lines.pop(0).split("\t")
        for text in lines:
            r = dict(zip(columns, text.split("\t"), strict=True))
            if r["k"] != "-":
                source.setdefault(r["function"], []).append(float(r["k"]))
        extension = {}
        for _row, name, _v, _a, bound, _formula in replay_rows(kind):
            o = float(_row["o"])
            k = bound / (eps * abs(o)) if o else 64
            extension.setdefault(name, []).append(k)
        for line, text in enumerate(path.read_text().splitlines()[2:], 3):
            f = text.split("\t")
            if f[0].endswith("_u"):
                k = 1024
            elif f[0] in source:
                k = min(source[f[0]])
            else:
                k = min([64, *extension.get(f[0], [])])
            bound = k * eps * float(f[8])
            print(
                f"{path.relative_to(ROOT)}:{line} {kind} {f[0]} inputs={f[2:7]}\t"
                f"no bound of its own; no threshold in the spec at this input\t"
                f"{k:g} * {eps.hex()} * {f[8]} = {bound:.17g}; exploratory"
            )


def main() -> None:
    """Emit an audit listing or the machine-readable replay stream."""
    if "--write-specs" in sys.argv:
        (ROOT / "tests/sverif/generated/spec_validation.txt").write_text(packaged_validation())
        return
    if "--rows" in sys.argv:
        kind = sys.argv[sys.argv.index("--rows") + 1]
        assert kind in ("f32", "f64")
        for row, name, variant, args, bound, formula in replay_rows(kind):
            print(
                "\t".join(
                    (
                        row["id"],
                        name,
                        variant,
                        ";".join(args),
                        row["o"],
                        repr(bound),
                        formula,
                    )
                )
            )
        return
    if "--self-test" in sys.argv:
        self_test()
        return
    if "--check" in sys.argv:
        check()
        print("assertion bounds: PASS")
        return
    print("assertion\tpermitted bound / source\tused bound / scale")
    for path, line, body, specs in property_inventory():
        refs = "; ".join(p + ":validation" for p, _ in specs)
        permitted, used = property_bound(path, line, body, specs)
        print(f"{path}:{line}\t{refs or 'D4.24'}: {permitted}\t{used}; {body}")
    fresh_inventory()
    for kind in ("f64", "f32"):
        for row, name, _variant, _args, bound, formula in replay_rows(kind):
            used = f"{formula} = {bound:.17g}"
            if name == "richardson_number" and float(row["o"]) == 0:
                used = (
                    "NoValue per positive-result spec; "
                    "data comparison retained in ignored F1 probe"
                )
            print(f"{row['id']} {kind} {name}\t{formula} = {bound:.17g}\t{used}")


if __name__ == "__main__":
    main()
