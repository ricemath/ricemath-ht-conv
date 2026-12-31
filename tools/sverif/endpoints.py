"""Generate exact D3 endpoint outcomes independently of the Rust library.

Range and domain declarations below transcribe spec/* range_note and formula fields.
Numerical values use the existing independent mpmath oracle; flags use the float
mirror for original functions and explicit spec comparisons for extension functions.
--inventory uses only the standard library, including on a fresh checkout.
"""

from __future__ import annotations

import hashlib
import importlib.util
import math
from pathlib import Path
import re
import struct
import sys

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests/sverif/generated/endpoints.tsv"
# Per function, in the order of functions in its spec: argument index -> endpoints.
RANGES = {
    "internal_turbulent": [{0: [1e4], 1: [.6, 160]},
                           {0: [1000, 3000, 5e6], 1: [.5, 1, 2000]}, {0: [3000, 5e6]}],
    "internal_classic": [{0: [1e4], 1: [.7, 16700]}, {0: [1e4], 1: [.7, 160]},
                         {0: [1e4, 5e6], 1: [.5, 1, 2000]}],
    "internal_laminar": [{0: [2300], 2: [0]},
                         {0: [2300], 1: [.48, 16700], 2: [0], 3: [.0044, 9.75]}],
    "flat_plate": [{0: [5e5], 1: [.6]}, {0: [5e5], 1: [.6]},
                   {0: [5e5, 1e8], 1: [.6, 60]},
                   {0: [5e5, 1e8], 1: [.6, 60], 2: [1e5, 3e6]}, {0: [5e5]}],
    "cylinder_sphere": [{0: [.2]}, {0: [1, 40, 1000, 2e5, 1e6], 1: [.7, 10, 500]},
                        {0: [3.5, 7.6e4], 1: [.71, 380], 2: [1, 3.2]}],
    "tube_bank": [{0: [10, 100, 1000, 2e5, 2e6], 1: [.7, 500], 3: [.7, 2]},
                  {0: [0, 1, 2, 3, 4, 5, 7, 10, 13, 16, 20, 4294967295]}, {0: [1]}],
    "natural_external": [{0: [0, 1e12]}, {0: [0, 1e9]},
                         {0: [0, 1e12]}, {0: [0, 1e11], 1: [.7]}],
    "horizontal_plate": [{0: [0, 1e4, 1e7, 1e11]}, {0: [0, 1e5, 1e10]}],
    "enclosure": [{0: [0, 1708, 5830, 1e5]}, {0: [0, 3e5, 7e9]},
                  {0: [0, 1e10], 1: [1e-3, 1e5], 2: [1, 2, 10]},
                  {0: [0, 1e4, 1e7], 1: [1, 2e4], 2: [10, 40]}],
    "annulus": [{0: [0], 2: [1]}, {0: [0], 2: [1]}],
    "rough_friction": [{0: [4000, 1e8], 1: [0, .05]},
                       {0: [4000, 1e8], 1: [0, .05]},
                       {0: [5000, 1e8], 1: [1e-6, .05]}],
    "rectangular_duct": [{0: [0, 1]}, {0: [0, 1]}, {0: [0], 1: [0]}],
    "liquid_metal": [{0: [0, 100, 1e4]}] * 3,
    "mixed_convection": [{2: [3, 4]}, {0: [.1, 10]}],
    "heat_flux_plate": [{0: [5e5], 1: [.6]}, {0: [5e5, 1e8], 1: [.6, 60]},
                        {0: [5e5]}, {0: [0, 1]}, {0: [0, 1]}],
    "laminar_entry_mean": [{0: [2300], 1: [.1, 1000], 2: [0]}],
    "shah_entry_mean": [{0: [2300], 2: [0, .2, 1 / 30]}],
    "cylinder_more": [{0: [.1, 1e5]}, {0: [2e3, 1.2e5], 1: [1, 7]},
                      {0: [2e3, 9e4, 1e5], 1: [.7, 176]}],
    "natural_cylinders": [{0: [1e12], 1: [.01, 100]}, {0: [1e12]}],
    "fin": [{0: [0]}, {0: [0], 1: [0]}, {0: [0]}, {0: [0], 1: [0]},
            {0: [0], 1: [0]}, {0: [0, 1], 1: [0, 1]},
            {0: [0], 1: [1]}, {0: [0], 1: [1], 2: [0]}],
    "phase_change": [{}, {}, {}, {}, {1: [-.5, 0, math.pi / 2]}, {}, {}, {}, {}, {0: [7.5]}],
}


def specs() -> list[tuple[str, str, dict, str]]:
    """Read the function inventory and range text from repository specs."""
    result = []
    for module, ranges in RANGES.items():
        text = (ROOT / f"spec/{module}.yaml").read_text()
        names = re.search(r"^functions: \[(.*)\]", text, re.M)[1].split(", ")
        digest = hashlib.sha256(text.encode()).hexdigest()
        assert len(names) == len(ranges), module
        result.extend((module, n, r, digest) for n, r in zip(names, ranges, strict=True))
    return result


def inventory() -> list[str]:
    """Describe each independently declared endpoint, tied to the current spec text."""
    return [f"{module}\t{name}\t{arg}\t{bound!r}\t{digest}"
            for module, name, ranges, digest in specs()
            for arg, bounds in ranges.items() for bound in bounds]


def load_fresh() -> object:
    """Load the existing oracle adapter without adding a runtime test dependency."""
    spec = importlib.util.spec_from_file_location("fresh", ROOT / "tools/sverif/fresh_points.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def neighbour(x: float, offset: int, bits: int) -> float:
    """Return the bound or its immediate typed neighbour, including signed zero."""
    if bits == 64:
        return x if offset == 0 else math.nextafter(x, math.inf * offset)
    x = struct.unpack("f", struct.pack("f", x))[0]
    if offset == 0:
        return x
    if x == 0:
        return math.copysign(2**-149, offset)
    raw = struct.unpack("I", struct.pack("f", x))[0]
    raw += offset if x > 0 else -offset
    return struct.unpack("f", struct.pack("I", raw))[0]


def extra_flag(name: str, a: list[float], cast: object) -> str:
    """Apply extension validity ranges in the caller's type (spec range_note)."""
    def outside(i: int, low: float, high: float) -> bool:
        return not cast(low) <= a[i] <= cast(high)
    if name in {"colebrook_friction_factor", "haaland_friction_factor", "swamee_jain_friction_factor"}:
        sj = name.startswith("swamee")
        return "re" if outside(0, 5000 if sj else 4000, 1e8) else (
            "rel_roughness" if outside(1, 1e-6 if sj else 0, .05) else "in")
    if name.endswith("heat_flux_local_nusselt"):
        if name.startswith("flat_plate_laminar"):
            return "re" if a[0] >= cast(5e5) else ("pr" if a[1] < cast(.6) else "in")
        if name.startswith("flat_plate_turbulent"):
            return "re" if outside(0, 5e5, 1e8) else ("pr" if outside(1, .6, 60) else "in")
        return "re" if a[0] > cast(5e5) else ("pe" if cast(a[0] * a[1]) < cast(100) else "in")
    if name in {"seban_shimazaki_nusselt", "skupinski_nusselt", "lyon_nusselt"}:
        return "pe" if outside(0, 100, 1e4) else "in"
    if name == "mixed_convection_nusselt":
        return "exponent" if outside(2, 3, 4) else "in"
    if name == "richardson_number":
        return "ri" if not cast(.1) <= cast(a[0] / cast(a[1] * a[1])) <= cast(10) else "in"
    if name in {"vdi_laminar_mean_nusselt_t", "shah_entry_mean_nusselt_t"}:
        return "re" if a[0] > cast(2300) else (
            "pr" if name.startswith("vdi") and outside(1, .1, 1000) else "in")
    if name in {"fand_cylinder_nusselt", "perkins_leppert_cylinder_nusselt", "sanitjai_goldstein_cylinder_nusselt"}:
        limits = {"fand": (.1, 1e5, 0, math.inf), "perkins": (2e3, 1.2e5, 1, 7),
                  "sanitjai": (2e3, 9e4, .7, 176)}[name.split("_")[0]]
        return "re" if outside(0, *limits[:2]) else ("pr" if outside(1, *limits[2:]) else "in")
    if name == "film_reynolds_number":
        return "film_reynolds_number" if cast(4 * a[0] / a[1]) > cast(30) else "in"
    if name.startswith("popiel"):
        return "ra" if a[0] > cast(1e12) else ("pr" if outside(1, .01, 100) else "in")
    return "in"


def main() -> None:
    """Write one table, or print its inventory without importing numerical packages."""
    if "--inventory" in sys.argv:
        print("\n".join(inventory()))
        return
    fresh = load_fresh()
    g, _ = fresh.load_oracle(None)
    mp = g.mp
    mp.mp.dps = 70
    np = g.np
    original = {f.name: f for f in g.FUNCS}
    points = {}
    for line in (ROOT / "tests/sverif/generated/fresh_points.tsv").read_text().splitlines()[2:]:
        cells = line.split("\t")
        points.setdefault(cells[0], (cells[1], [float(x) for x in cells[2:7] if x != "-"]))
    rows = []
    for bits in (64, 32):
        cast = np.float64 if bits == 64 else np.float32
        for module, name, ranges, digest in specs():
            variant, base = points.get(name, ("aligned", [1.0]))
            if name == "sieder_tate_laminar_nusselt":
                base = [1024, 1, .01, 1]
            if name == "richardson_number":
                base = [1, 1]
            if name == "churchill_bernstein_cylinder_nusselt":
                base = [1, 1]
            if name.startswith("annular_fin"):
                base = [1, 2] + ([.1] if "convective" in name else [])
            if name == "overall_surface_efficiency":
                base = [.5, .5, 1]
            if name == "film_reynolds_number":
                base = [1, 1]
            variants = original[name].variants if name in original else [variant]
            if name == "zukauskas_row_correction":
                variants = ["aligned", "staggered"]
            for variant in variants:
                fields = (["rows"] if name == "zukauskas_row_correction" else
                          (original[name].args if name in original else argument_names(name)))
                for i, field in enumerate(fields):
                    a = [float(cast(x)) for x in base]
                    a[i:] = [math.nan] * (len(a) - i)
                    rows.append([module, name, str(bits), f"first-invalid:{i}", digest,
                                 variant, ";".join(repr(x) for x in a),
                                 f"InvalidInput:{field}", "-", "-", "-"])
                for arg, bounds in ranges.items():
                    for bound in bounds:
                        for side in (-1, 0, 1):
                            a = [float(cast(x)) for x in base]
                            a[arg] = neighbour(bound, side, bits)
                            if name == "zukauskas_row_correction":
                                a[arg] = min(4294967295, max(0, bound + side))
                            outcome = evaluate(g, fresh, name, variant, a, cast)
                            key = f"{arg}:{bound!r}:{side}"
                            rows.append([module, name, str(bits), key, digest, variant,
                                         ";".join(repr(x) for x in a), *outcome])
    header = "# generator: tools/sverif/endpoints.py; mpmath 70 digits; spec ranges and independent O\n"
    OUT.write_text(header + "\n".join("\t".join(row) for row in rows) + "\n")
    print(f"{len(rows)} endpoint rows")


def evaluate(g: object, fresh: object, name: str, variant: str,
             a: list[float], cast: object) -> list[str]:
    """Return the prescribed error or flag and independent value with an existing bound."""
    mp = g.mp
    functions = {f.name: f for f in g.FUNCS}
    fn = functions.get(name)
    if fn and name != "zukauskas_row_correction":
        for field, x in zip(fn.args, a, strict=True):
            if not g.rule_ok(g.RULES[field], x):
                return [f"InvalidInput:{field}", "-", "-", "-"]
    else:
        fields = ["rows"] if name == "zukauskas_row_correction" else argument_names(name)
        for i, (field, x) in enumerate(zip(fields, a, strict=True)):
            zero = field in {"pe", "gr", "rel_roughness", "d_over_l", "aspect", "xi_over_x",
                             "ml", "tip_parameter", "length", "area_over_perimeter", "fin_efficiency", "fin_area", "angle"}
            if not math.isfinite(x) or (x < 0 if zero else x <= 0):
                if field != "angle" or not math.isfinite(x):
                    return [f"InvalidInput:{field}", "-", "-", "-"]
            if field in {"aspect", "fin_efficiency"} and x > 1 or field == "xi_over_x" and x >= 1:
                return [f"InvalidInput:{field}", "-", "-", "-"]
            if field == "outer_mr" and x < a[0] or field == "fin_area" and x > a[2]:
                return [f"InvalidInput:{field}", "-", "-", "-"]
    if name == "inclined_plate_gravity":
        if math.cos(a[1]) <= 1e-12:
            return ["InvalidInput:angle", "-", "-", "-"]
        value = mp.mpf(a[0]) * mp.cos(a[1])
    elif name == "zukauskas_row_correction":
        if a[0] == 0:
            return ["InvalidInput:rows", "-", "-", "-"]
        value = g.F.row_correction(f"{variant}/{int(a[0])}")
    else:
        try:
            if fn:
                value = fn.o(variant, *map(mp.mpf, a))
            else:
                value = extension_value(fresh, mp, name, variant, a)
        except (g.F.NoValueError, ZeroDivisionError, ValueError):
            return ["NoValue", "-", "-", "-"]
    if not mp.isfinite(value) or value > float(np_max(cast)) or value < 0 or (value == 0 and name not in {"corrected_fin_length", "overall_surface_efficiency"}):
        return ["NoValue", "-", "-", "-"]
    flag = (g.M.flag(name, cast, variant, *map(cast, a)) or "in") if fn else extra_flag(name, a, cast)
    # Existing route O budget: never enlarge the declared per-function bound.
    budget = 16
    scale = abs(value)
    if fn and fn.scale == "mixed" and all(x > 1e-60 for x in a):
        scale = g.Gen(g.Typ(cast)).scale_of(fn, variant, list(map(mp.mpf, a)), value)
    return [flag, repr(float(value)), repr(float(scale)), str(budget)]


def extension_value(fresh: object, mp: object, name: str, variant: str, a: list[float]) -> object:
    """Evaluate added-family formulas from their existing independent oracle helpers."""
    x = list(map(mp.mpf, a))
    if name.startswith(("straight_fin", "pin_fin")):
        if x[0] == 0:
            return mp.mpf(1)
        t = mp.tanh(x[0])
        b = x[1] if len(x) == 2 else mp.mpf(0)
        return (t + b) / ((1 + b * t) * (x[0] + b))
    if name.startswith("annular_fin"):
        if x[0] == x[1]:
            return mp.mpf(1)
        return getattr(fresh, "_annular_o")(mp, x[0], x[1], x[2] if len(x) == 3 else mp.mpf(0))
    if name == "corrected_fin_length":
        return sum(x)
    if name == "overall_surface_efficiency":
        return 1 - x[1] / x[2] * (1 - x[0])
    if name == "film_reynolds_number":
        return 4 * x[0] / x[1]
    return fresh.extra_oracle(mp, name, variant, x)


def np_max(cast: object) -> float:
    """Return the largest finite value of the selected IEEE type."""
    return float.fromhex("0x1.fffffep127" if cast.__name__ == "float32" else "0x1.fffffffffffffp1023")


def argument_names(name: str) -> list[str]:
    """Read real argument names from the spec signature, without reading implementation code."""
    for module, candidate, _, _ in specs():
        if candidate == name:
            text = (ROOT / f"spec/{module}.yaml").read_text()
            match = re.search(r"pub fn " + re.escape(name) + r"[^\n]*?\((.*?)\)", text)
            if match:
                return re.findall(r"(\w+): T\b", match[1])
    return []


if __name__ == "__main__":
    main()
