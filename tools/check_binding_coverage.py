"""Fail when a C function is missing from the Ada, Fortran, MATLAB or Excel XLL folder.

Usage: check_binding_coverage.py [--skip FOLDER] [--self-test] [HEADER] [ROOT]
--skip FOLDER: do not check that folder (the Ada folder is open: see the commit message).
--self-test: build a copy of the folders without one function and check that the name is printed.
HEADER: the C header (default capi/include/ricemath_htconv.h). ROOT: the repository root.
Prints "<folder>: missing <name>" for each C function that the folder does not have.
Exit 0: nothing missing. Exit 1: a name is missing. Exit 2: bad input.
The list of names is calculated on each run and is never stored. A name may be in EXCEPTIONS
only with a reason that says why the language cannot offer it.
"""

import re
import sys
import tempfile
from pathlib import Path

# folder -> {name: reason}. "Not written yet" is not a reason.
EXCEPTIONS = {
    "excel-xll": {
        "zuber_large_plate_constant": "it has no argument, and each XLL function has at least one",
    },
}

FUNCTION = re.compile(r"(?m)^(?:int32_t|double) rm_htconv_(\w+?)\((.*)\);$")


def c_names(header: Path) -> list:
    """Return the names of the f64 functions that give a value.

    The `_f32`, `_i64` and `_ratio` forms are left out: the forms of each language come with its
    own task.
    """
    out = []
    declarations = FUNCTION.findall(header.read_text(encoding="utf-8"))
    names = {name for name, _params in declarations}
    for name, params in declarations:
        if any(
            name.endswith(ending) and name.removesuffix(ending) in names
            for ending in ("_f32", "_i64", "_ratio")
        ):
            continue
        if name in ("error_kind", "error_kind_name", "version"):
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


def missing(header: Path, root: Path, skip: tuple = ()) -> list:
    """Return "<folder>: missing <name>" lines."""
    have = {
        "ada": names_ada(root),
        "fortran": names_fortran(root),
        "matlab": names_matlab(root),
        "excel-xll": names_xll(root),
    }
    lines = []
    for name in c_names(header):
        for folder, names in have.items():
            if folder not in skip and name not in names and name not in EXCEPTIONS.get(folder, {}):
                lines.append(f"{folder}: missing {name}")
    return lines


def self_test() -> int:
    """Check that a copy of the folders without one function fails and names the function."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        header = root / "h.h"
        header.write_text(
            "int32_t rm_htconv_alpha(double a, rm_htconv_estimate *out, "
            "rm_htconv_error_detail *detail);\n"
            "int32_t rm_htconv_beta(double a, rm_htconv_estimate *out, "
            "rm_htconv_error_detail *detail);\n"
            "int32_t rm_htconv_alpha_i64(int64_t a, rm_htconv_estimate *out, "
            "rm_htconv_error_detail *detail);\n"
            "int32_t rm_htconv_beta_ratio(rm_ratio a, rm_htconv_estimate *out, "
            "rm_htconv_error_detail *detail);\n"
            "int32_t rm_htconv_conductivity_ratio(double a, rm_htconv_estimate *out, "
            "rm_htconv_error_detail *detail);\n",
            encoding="utf-8",
        )
        for folder in (
            "ada/src",
            "fortran/src",
            "matlab/generated/+ricemath/+htconv",
            "excel-xll/src",
        ):
            (root / folder).mkdir(parents=True)
        (root / "ada/src/a.ads").write_text("function alpha return Integer;\n")
        (root / "fortran/src/ricemath_htconv.f90").write_text("  public :: alpha\n")
        (root / "matlab/generated/+ricemath/+htconv/alpha.m").write_text("\n")
        (root / "excel-xll/src/udf_list.h").write_text('UDF(alpha, ALPHA, E1, "x")\n')
        got = missing(header, root)
        if sorted(got) != sorted(
            f"{f}: missing {name}"
            for f in ("ada", "fortran", "matlab", "excel-xll")
            for name in ("beta", "conductivity_ratio")
        ):
            print("self-test failed:", got, file=sys.stderr)
            return 1
    print("self-test ok")
    return 0


def main(argv: list) -> int:
    """Run the check; return the exit code."""
    argv = argv.copy()
    if "--self-test" in argv:
        return self_test()
    skip = ()
    if "--skip" in argv:
        at = argv.index("--skip")
        skip = (argv[at + 1],)
        del argv[at : at + 2]
    header = Path(argv[1]) if len(argv) > 1 else Path("capi/include/ricemath_htconv.h")
    root = Path(argv[2]) if len(argv) > 2 else Path()
    if not header.is_file() or not (root / "ada").is_dir():
        print("usage: check_binding_coverage.py [HEADER] [ROOT]", file=sys.stderr)
        return 2
    lines = missing(header, root, skip)
    for line in lines:
        print(line)
    return 1 if lines else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
