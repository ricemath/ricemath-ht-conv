"""Enumerate D2.1-D2.19 spec formula regimes and generate independent 80-digit replay rows.

The two Zukauskas specs refer to tables without embedding their bounds. Their regimes are
listed explicitly as oracle-table detail, not as independently sourced table validation.
No Rust implementation is read. --inventory needs only the standard library.
"""

import hashlib
import json
import pathlib
import re
import struct
import sys
from types import ModuleType
from typing import SupportsFloat

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "tests/sverif/generated/branches.tsv"
CYLINDER_REGIMES = ["re<40", "40<=re<1000", "1000<=re<200000", "re>=200000"]
BANK_REGIMES = ["re<100", "100<=re<1000", "1000<=re<200000", "re>=200000"]
MODULES = (
    "annulus",
    "cylinder_more",
    "cylinder_sphere",
    "enclosure",
    "flat_plate",
    "heat_flux_plate",
    "horizontal_plate",
    "internal_classic",
    "internal_laminar",
    "internal_turbulent",
    "laminar_entry_mean",
    "liquid_metal",
    "mixed_convection",
    "natural_cylinders",
    "natural_external",
    "rectangular_duct",
    "rough_friction",
    "shah_entry_mean",
    "tube_bank",
)


def specs() -> dict[str, tuple[str, str]]:
    """Read the function inventory, formulas and conditions directly from each spec."""
    result = {}
    for module in MODULES:
        text = (ROOT / "spec" / (module + ".yaml")).read_text()
        assert "formula:" in text, module
        assert "range_note:" in text, module
        names = re.search(r"^functions: \[(.*)\]$", text, re.MULTILINE)
        assert names is not None, module
        for name in names[1].split(","):
            result[name.strip()] = (module, text)
    return result


def regimes(name: str, text: str) -> list[str]:
    """Expand each piecewise formula; assertions fail closed when spec conditions change."""
    if name == "dittus_boelter_nusselt":
        assert "heating" in text
        assert "cooling" in text
        return ["to_fluid", "from_fluid"]
    if name == "zukauskas_cylinder_nusselt":
        assert "table of PLAN.md" in text
        return [
            f"oracle-table:{CYLINDER_REGIMES[i]}:pr{['<=10', '>10'][j]}"
            for i in range(4)
            for j in range(2)
        ]
    if name == "zukauskas_tube_bank_nusselt":
        assert "table of the stub doc" in text
        return [
            f"oracle-table:{v}:{BANK_REGIMES[i]}"
            + (f":pitch{['<2', '>=2'][p]}" if v == "staggered" and i == 2 else "")
            for v in ("aligned", "staggered")
            for i in range(4)
            for p in (range(2) if v == "staggered" and i == 2 else range(1))
        ]
    if name == "zukauskas_row_correction":
        assert "fewer than 20 rows" in text
        return [
            f"{v}:{part}"
            for v in ("aligned", "staggered")
            for part in ("complete set 1..19", "rows>=20")
        ]
    if name == "tube_bank_max_velocity_ratio":
        assert "2 (S_D - D) < S_T - D" in text
        return ["aligned", "staggered:diagonal", "staggered:transverse"]
    result = continuous_regimes(name, text)
    if name == "kuehn_goldstein_horizontal_cylinder_nusselt":
        assert "s=max(p,q)" in text
        result = ["p>=q", "p<q"]
    return result


def continuous_regimes(name: str, text: str) -> list[str]:
    """Expand the non-table piecewise formula conditions."""
    if name == "hollands_horizontal_enclosure_nusselt":
        limits = re.findall(r"1708|5830", text.split("range_note:", maxsplit=1)[0])
        assert limits == ["1708", "5830"]
        return ["ra<=1708", "1708<ra<=5830", "ra>5830"]
    if name == "catton_vertical_enclosure_nusselt":
        assert "1 <= H/L < 2" in text
        assert "2 <= H/L <= 10" in text
        return ["h/l<2", "h/l>=2"]
    if name == "horizontal_plate_upper_hot_nusselt":
        assert "Ra <= 1e7" in text
        assert "Ra > 1e7" in text
        return ["ra<=1e7", "ra>1e7"]
    if name == "shah_entry_mean_nusselt_t":
        assert "x <= 0.005" in text
        assert "0.005 < x < 0.03" in text
        return ["gz=0", "x<=0.005", "0.005<x<0.03", "x>=0.03"]
    if name == "mixed_convection_nusselt":
        assert "assisting" in text
        assert "opposing" in text
        return ["assisting", "opposing"]
    return (
        ["d/l=0", "d/l>0"]
        if name in ("hausen_nusselt", "vdi_laminar_mean_nusselt_t")
        else ["formula"]
    )


def classify(name: str, v: str, a: list[float]) -> str:
    """Classify exact caller inputs by the spec formula conditions, independently of Rust."""
    if name == "zukauskas_cylinder_nusselt":
        i = sum(a[0] >= x for x in (40, 1000, 200000))
        return f"oracle-table:{CYLINDER_REGIMES[i]}:pr{'<=10' if a[1] <= 10 else '>10'}"
    if name == "zukauskas_tube_bank_nusselt":
        i = sum(a[0] >= x for x in (100, 1000, 200000))
        suffix = (
            f":pitch{'<2' if a[3] < 2 else '>=2'}"
            if v == "staggered" and i == 2
            else ""
        )
        return f"oracle-table:{v}:{BANK_REGIMES[i]}{suffix}"
    if name == "zukauskas_row_correction":
        return v + (":complete set 1..19" if a[0] < 20 else ":rows>=20")
    if name == "tube_bank_max_velocity_ratio":
        if v == "aligned":
            return v
        diagonal = (a[1] ** 2 + (a[0] / 2) ** 2) ** 0.5
        return v + (":diagonal" if 2 * (diagonal - 1) < a[0] - 1 else ":transverse")
    return (
        v
        if name in ("dittus_boelter_nusselt", "mixed_convection_nusselt")
        else classify_continuous(name, a)
    )


def classify_continuous(name: str, a: list[float]) -> str:
    """Classify continuous piecewise formulas from their exact input conditions."""
    if name == "hollands_horizontal_enclosure_nusselt":
        return ["ra<=1708", "1708<ra<=5830", "ra>5830"][
            sum(a[0] > x for x in (1708, 5830))
        ]
    if name == "catton_vertical_enclosure_nusselt":
        return "h/l<2" if a[2] < 2 else "h/l>=2"
    if name == "horizontal_plate_upper_hot_nusselt":
        return "ra<=1e7" if a[0] <= 1e7 else "ra>1e7"
    if name == "shah_entry_mean_nusselt_t":
        gz = a[0] * a[1] * a[2]
        if gz == 0:
            return "gz=0"
        x = 1 / gz
        return "x<=0.005" if x <= 0.005 else "0.005<x<0.03" if x < 0.03 else "x>=0.03"
    result = "formula"
    if name == "kuehn_goldstein_horizontal_cylinder_nusselt":
        p = 0.518 * a[0] ** 0.25 * (1 + (0.559 / a[1]) ** 0.6) ** (-5 / 12)
        q = 0.1 * a[0] ** (1 / 3)
        result = "p>=q" if p >= q else "p<q"
    if name in ("hausen_nusselt", "vdi_laminar_mean_nusselt_t"):
        result = "d/l=0" if a[2] == 0 else "d/l>0"
    return result


def seeds() -> list[tuple]:
    """Supply off-grid inputs on every side of the piecewise conditions, never output values."""
    result = []
    for re_ in (13.7, 173.1, 1731.0, 317311.0):
        result.extend(
            ("zukauskas_cylinder_nusselt", "-", [re_, pr, 1.731])
            for pr in (3.13, 23.17)
        )
        for v in ("aligned", "staggered"):
            result.extend(
                ("zukauskas_tube_bank_nusselt", v, [re_, 3.13, 1.731, pitch])
                for pitch in (1.371, 2.371)
            )
    result.extend(continuous_seeds())
    return result


def continuous_seeds() -> list[tuple]:
    """Generate geometry, enclosure and entry-length inputs off the existing grids."""
    result = []
    for v in ("aligned", "staggered"):
        result.append(("zukauskas_row_correction", v, [731.0]))
        result.extend(("zukauskas_row_correction", v, [float(n)]) for n in range(1, 20))
    for v, sl in (("aligned", 1.371), ("staggered", 0.731), ("staggered", 2.371)):
        result.append(("tube_bank_max_velocity_ratio", v, [2.731, sl]))
    result.extend(
        ("hollands_horizontal_enclosure_nusselt", "-", [ra])
        for ra in (731.3, 3173.1, 17313.0)
    )
    result.extend(
        ("catton_vertical_enclosure_nusselt", "-", [73131.0, 3.13, h])
        for h in (1.371, 3.731)
    )
    result.extend(
        ("horizontal_plate_upper_hot_nusselt", "-", [ra])
        for ra in (731313.0, 73131313.0)
    )
    for dl in (0.0, 0.000731, 0.00731, 0.0731, 0.1371):
        result.extend(
            (name, "-", [731.3, 3.13, dl])
            for name in (
                "shah_entry_mean_nusselt_t",
                "hausen_nusselt",
                "vdi_laminar_mean_nusselt_t",
            )
        )
    return result


def inventory() -> str:
    """Emit stable branch identities and spec digests for runtime completeness verification."""
    rows = []
    for name, (module, text) in specs().items():
        digest = hashlib.sha256(text.encode()).hexdigest()
        rows.extend(
            f"{module}\t{name}\t{kind}\t{branch}\t{digest}"
            for kind in ("f64", "f32")
            for branch in regimes(name, text)
        )
    return "\n".join(rows) + "\n"


def generate(fresh: ModuleType, g: ModuleType, rows: list[list[str]]) -> None:
    """Evaluate every matrix reference at 80 digits; f32 is rounded directly once."""
    mp = g.mp
    mp.mp.dps = 80
    funcs = {f.name: f for f in g.FUNCS}
    candidates = [(r[0], r[1], [float(x) for x in r[2:7] if x != "-"]) for r in rows]
    candidates.extend(seeds())
    keys = fresh.fixture_keys()
    output = []
    for identity in inventory().splitlines():
        module, name, kind, branch, digest = identity.split("\t")
        complete = branch.endswith("complete set 1..19")
        selected = select_points(fresh, candidates, keys, (name, kind, branch))
        for v, point in selected:
            args = [mp.mpf(x) for x in point]
            if name == "zukauskas_row_correction":
                oracle = g.F.row_correction(f"{v}/{int(point[0])}")
                scale = oracle
            elif name in funcs:
                fn = funcs[name]
                oracle = fn.o(v, *args)
                scale = fresh.point_scale(fn, v, args, oracle, mp)
            else:
                oracle = fresh.extra_oracle(mp, name, v, args)
                scale = abs(oracle)
            ref = float(oracle) if kind == "f64" else round_f32(mp, oracle, fresh)
            status = "complete set" if complete else "fresh"
            count = "19" if complete else "0"
            output.append(
                "\t".join(
                    [
                        module,
                        name,
                        kind,
                        branch,
                        digest,
                        status,
                        count,
                        v,
                        ",".join(repr(x) for x in point),
                        repr(ref),
                        mp.nstr(scale, 25),
                    ]
                )
            )
    header = "module\tfunction\ttype\tbranch\tspec_sha256\tstatus\tcount\tvariant\tinputs\to\tscale"
    OUT.write_text(header + "\n" + "\n".join(output) + "\n")
    print(f"{len(output)} branch replay rows")


def select_points(
    fresh: ModuleType, candidates: list, keys: set, identity: tuple[str, str, str]
) -> list:
    """Require unused points or prove the entire discrete domain is replayed."""
    name, kind, branch = identity
    complete = branch.endswith("complete set 1..19")
    selected = []
    for n, v, a in candidates:
        if n != name or classify(n, v, a) != branch:
            continue
        point = [fresh.to_f32(x) if kind == "f32" else x for x in a]
        if not complete:
            try:
                fresh.require_unused(n, v, point, keys)
            except ValueError:
                continue
        if point not in [p for _, p in selected]:
            selected.append((v, point))
        if not complete:
            break
    assert selected, (name, kind, branch, "no unused input")
    if complete:
        assert sorted(p[0] for _, p in selected) == list(range(1, 20))
        assert all((name, kind, v, tuple(p)) in keys for v, p in selected)
    return selected


def round_f32(mp: ModuleType, value: SupportsFloat, fresh: ModuleType) -> float:
    """Choose the closest binary32 using exact high precision distances, ties to even."""
    near = fresh.to_f32(float(value))
    bits = struct.unpack("I", struct.pack("f", near))[0]
    choices = [
        (struct.unpack("f", struct.pack("I", b))[0], b)
        for b in (bits - 1, bits, bits + 1)
    ]
    return min(choices, key=lambda pair: (abs(mp.mpf(pair[0]) - value), pair[1] % 2))[0]


def validate() -> None:
    """Check table identity, regime membership, exact inputs and fresh-tuple exclusion."""
    sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
    tuples = __import__("tuples")
    keys = tuples.fixture_keys()
    for line in OUT.read_text().splitlines()[1:]:
        fields = line.split("\t")
        name, kind, branch = fields[1:4]
        point = [float(v) for v in fields[8].split(",") if v]
        assert classify(name, fields[7], point) == branch, line
        assert all(tuples.rounded(x, kind) == x for x in point), line
        if fields[5] == "fresh":
            tuples.require_unused(name, fields[7], point, keys)
        else:
            assert fields[5:7] == ["complete set", "19"], line


if __name__ == "__main__":
    if "--inventory" in sys.argv:
        validate()
        print(inventory(), end="")
    else:
        print(json.dumps({"error": "run fresh_points.py to generate references"}))
        sys.exit(1)
