"""List the htconv functions that have an uncertainty form in C but none in ada/.

Usage: check_ada_uncertain_coverage.py [HEADER] [ADA_DIR]
HEADER: the C header with the _u / _propagate forms
        (default capi/include/ricemath_ht_conv_uncertain_calls.h).
ADA_DIR: the ada/ tree (default ada). Its .ads files under src/ are read.
Prints each missing function name, one per line, in alphabetical order.
Exit 0: no name missing. Exit 1: a name is missing. Exit 2: bad input.
The list is calculated on each run and is never stored.
"""
import re
import sys
from pathlib import Path

# Functions that cannot have an Ada form: name -> reason. Keep it short.
NOT_POSSIBLE = {}

C_FORM = re.compile(r"\brm_ht_conv_(\w+?)(?:_f32)?_(?:u|propagate)\s*\(")
ADA_FUNC = re.compile(r"\bfunction\s+(\w+)\b(.*?\breturn\b[^;]*);", re.DOTALL | re.IGNORECASE)


def c_names(header: Path) -> set:
    """Return the base names of the header (the _f32 form counts with its f64 form)."""
    return set(C_FORM.findall(header.read_text(encoding="utf-8")))


def ada_names(ada_dir: Path) -> set:
    """Lower-case names of the Ada functions that take a Measured input."""
    found = set()
    for spec in sorted(ada_dir.rglob("*.ads")):
        text = re.sub(r"--[^\n]*", "", spec.read_text(encoding="utf-8"))
        for m in ADA_FUNC.finditer(text):
            if re.search(r"\bMeasured\b", m.group(2)):
                found.add(m.group(1).lower())
    return found


def missing(header: Path, ada_dir: Path) -> list:
    """Return the sorted names that have a C form and no Ada form."""
    have = ada_names(ada_dir)
    return sorted(n for n in c_names(header) if n not in have and n not in NOT_POSSIBLE)


def main(argv: list) -> int:
    """Run the check; return the exit code."""
    default = "capi/include/ricemath_ht_conv_uncertain_calls.h"
    header = Path(argv[1]) if len(argv) > 1 else Path(default)
    ada_dir = Path(argv[2]) if len(argv) > 2 else Path("ada")
    if not header.is_file() or not ada_dir.is_dir():
        print("usage: check_ada_uncertain_coverage.py [HEADER] [ADA_DIR]", file=sys.stderr)
        return 2
    names = missing(header, ada_dir)
    for n in names:
        print(n)
    return 1 if names else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
