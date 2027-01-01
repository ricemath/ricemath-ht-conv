"""List assertion/source bounds and stream extension rows for independent Rust replay.

No numerical library or code under test is imported. Output is computed from the
current specs, Rust assertions and generated data, never from a stored inventory.
Use --check for structural regressions, --rows f32|f64 for replay, otherwise list.
"""

import math
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]


def tables(kind):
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
            columns = "function re pr viscosity_ratio o x k error range".split()
        elif path.stem.startswith("liquid_metal"):
            columns = "function variant a1 o range error".split()
        else:
            columns = data.pop(0)[1].split("\t")
        for line, text in data:
            row = dict(zip(columns, text.split("\t"), strict=True))
            row["id"] = f"{path.relative_to(ROOT)}:{line}"
            row["kind"] = kind
            yield row


def row_bound(row):
    """Return absolute bound with the data file's scale and the target epsilon."""
    eps = 2.0 ** (-23 if row["kind"] == "f32" else -52)
    o = float(row["o"])
    scale = float(row.get("scale", abs(o)))
    if "k" in row:
        k = float(row["k"])
        assert math.isfinite(k) and k > 0, row["id"]
        return k * eps * scale, f"{k:g} * {eps.hex()} * {scale:.17g}"
    if "bound" in row:
        bound = float(row["bound"])
        # The existing f32 replay parses its bound as f32; round downward
        # in the new replay instead, so it cannot exceed the decimal bound.
        return bound, f"absolute {row['bound']}"
    if "liquid_metal" in row["id"]:
        return 16 * eps * abs(o), f"16 * {eps.hex()} * abs(o)"
    if "annular_fin" in row["id"]:
        rel = 4e-6 if row["kind"] == "f32" else 2e-11
        return rel * abs(o), f"{rel:g} * abs(o)"
    raise ValueError(f"unrecognized bound: {row['id']}")


def replay_rows(kind):
    """Normalize public scalar rows; internal Bessel/gradient tables are listed separately."""
    for row in tables(kind):
        if "o" not in row or row["o"] == "-":
            continue
        if row.get("error", "-") != "-":
            continue
        name = row.get("function", "annular_fin_efficiency_convective_tip")
        variant = row.get("variant", "-")
        if "rl" in row:
            variant = ";".join(row[c] for c in ("rl", "rv", "ml", "kl", "cpl", "hfg", "st"))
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
            args = [row[c] for c in ("re", "pr", "d_over_l", "viscosity_ratio") if c in row]
        bound, formula = row_bound(row)
        assert math.isfinite(bound) and bound >= 0, row["id"]
        yield row, name, variant, args, bound, formula


def assertions(text):
    """Extract balanced Rust assert macros and close calls, retaining source locations."""
    pattern = r"\b(?:assert(?:_eq|_ne)?!|close)\s*\("
    for match in re.finditer(pattern, text):
        start = match.end()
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
        body = " ".join(text[start:end].split())
        if re.search(r"\d|EPSILON|bound|tolerance|\.abs\(|\brel\b", body):
            yield text.count("\n", 0, match.start()) + 1, body


def property_inventory():
    """Attach validation text to every numerical assertion in each specified test."""
    sources = {}
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        validation = path.read_text().split("validation:", 1)[-1]
        for test in re.findall(r"test: (tests/[^\s]+\.rs)", validation):
            sources.setdefault(test, []).append((str(path.relative_to(ROOT)), validation))
    sources.setdefault("tests/properties.rs", [])
    sources.setdefault("tests/sverif.rs", [])
    for path, specs in sorted(sources.items()):
        if not (ROOT / path).exists():
            continue
        for line, body in assertions((ROOT / path).read_text()):
            yield path, line, body, specs


def check():
    """Reject widening of the row replay, missing rows and known explicit P bounds."""
    rust = (ROOT / "tests/sverif/bounds.rs").read_text()
    assert "(y - oracle).abs() <= bound" in rust, "row bound comparison changed"
    assert "T::EPSILON.to_f64()" in rust, "wrong epsilon"
    source = (ROOT / "tests/sverif.rs").read_text()
    assert "budget.max(k)" not in source, "function-wide maximum still used"
    assert "budgets.entry(fields[0]" not in source, "budget keyed only by function"
    assert "row_bound" in rust, "row bound is not independently checked"
    for kind in ("f64", "f32"):
        rows = list(replay_rows(kind))
        assert len(rows) > 1000, f"missing {kind} extension rows"
    # The spec's explicit limits are checked against the actual assertion text.
    for path, _line, body, _specs in property_inventory():
        if path.endswith(("cylinder_more.rs", "natural_cylinders.rs", "liquid_metal.rs")):
            if "1e-5" in body:
                assert not re.search(r"1e-5\s*\*\s*[2-9]", body), body
    assert "no threshold in the spec" in (ROOT / "docs/sverif/bounds.md").read_text()


def main():
    """Emit an audit listing or the machine-readable replay stream."""
    if "--rows" in sys.argv:
        kind = sys.argv[sys.argv.index("--rows") + 1]
        assert kind in ("f32", "f64")
        for row, name, variant, args, bound, formula in replay_rows(kind):
            print("\t".join((row["id"], name, variant, ";".join(args), row["o"], repr(bound), formula)))
        return
    if "--check" in sys.argv:
        check()
        print("assertion bounds: PASS")
        return
    print("assertion\tpermitted bound / source\tused bound / scale")
    for path, line, body, specs in property_inventory():
        refs = "; ".join(p + ":validation" for p, _ in specs)
        print(f"{path}:{line}\t{refs or 'D4.24'}; see validation, or no threshold in the spec\t{body}")
    for kind in ("f64", "f32"):
        for row, name, _variant, _args, bound, formula in replay_rows(kind):
            print(f"{row['id']} {kind} {name}\t{formula} = {bound:.17g}\t{formula} = {bound:.17g}")


if __name__ == "__main__":
    main()
