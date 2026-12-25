"""Fail when a C function of the header is missing from the Ada, Fortran, MATLAB or Excel XLL folder.

Usage: check_binding_coverage.py [HEADER] [ROOT]
HEADER: the C header (default capi/include/ricemath_htconv.h). ROOT: the repository root.
Prints "<folder>: missing <name>" for each C function that the folder does not have.
Exit 0: nothing missing. Exit 1: a name is missing. Exit 2: bad input.
The list of names is calculated on each run and is never stored. A name may be in EXCEPTIONS
only with a reason that says why the language cannot offer it.
"""
import re
import sys
from pathlib import Path

# folder -> {name: reason}. "Not written yet" is not a reason.
EXCEPTIONS = {
    "excel-xll": {
        "zuber_large_plate_constant": "it has no argument, and each XLL function has at least one",
    },
}

FUNCTION = re.compile(r"(?m)^(?:int32_t|double) rm_htconv_(\w+?)\((.*)\);$")


def c_names(header: Path) -> list:
    """Return the names of the f64 functions that give a value (no `_f32` form)."""
    out = []
    for name, params in FUNCTION.findall(header.read_text(encoding="utf-8")):
        if name.endswith("_f32") or name in ("error_kind", "error_kind_name", "version"):
            continue
        if params == "void" or "estimate *out" in params:
            out.append(name)
    return sorted(set(out))


def names_ada(root: Path) -> set:
    """Lower-case names of the functions in the .ads files of ada/src."""
    found = set()
    for spec in (root / "ada" / "src").glob("*.ads"):
        text = re.sub(r"--[^\n]*", "", spec.read_text(encoding="utf-8"))
        found.update(m.lower() for m in re.findall(r"\bfunction\s+(\w+)", text, re.IGNORECASE))
    return found


def names_fortran(root: Path) -> set:
    """Names of the `public ::` entries of the Fortran module."""
    text = (root / "fortran" / "src" / "ricemath_htconv.f90").read_text(encoding="utf-8")
    return {n.strip() for m in re.findall(r"(?m)^\s*public :: (.*)$", text) for n in m.split(",")}


def names_matlab(root: Path) -> set:
    """Names of the generated MATLAB wrappers."""
    folder = root / "matlab" / "generated" / "+ricemath" / "+htconv"
    return {p.stem for p in folder.glob("*.m")}


def names_xll(root: Path) -> set:
    """Names of the UDF rows of excel-xll/src/udf_list.h."""
    text = (root / "excel-xll" / "src" / "udf_list.h").read_text(encoding="utf-8")
    return set(re.findall(r"(?m)^UDF\((\w+),", text))


def missing(header: Path, root: Path) -> list:
    """Return "<folder>: missing <name>" lines."""
    have = {"ada": names_ada(root), "fortran": names_fortran(root), "matlab": names_matlab(root),
            "excel-xll": names_xll(root)}
    lines = []
    for name in c_names(header):
        for folder, names in have.items():
            if name not in names and name not in EXCEPTIONS.get(folder, {}):
                lines.append(f"{folder}: missing {name}")
    return lines


def main(argv: list) -> int:
    """Run the check; return the exit code."""
    header = Path(argv[1]) if len(argv) > 1 else Path("capi/include/ricemath_htconv.h")
    root = Path(argv[2]) if len(argv) > 2 else Path(".")
    if not header.is_file() or not (root / "ada").is_dir():
        print("usage: check_binding_coverage.py [HEADER] [ROOT]", file=sys.stderr)
        return 2
    lines = missing(header, root)
    for line in lines:
        print(line)
    return 1 if lines else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
