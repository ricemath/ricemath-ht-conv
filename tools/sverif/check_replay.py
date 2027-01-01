"""Keep package-safe replay metadata synchronized with the repository specs.

The repository check retains the spec hashes, regime classification and generator
collision checks. Rust replays the same tables without an interpreter in the package.
"""

import importlib
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
branches = importlib.import_module("branches")
tuples = importlib.import_module("tuples")
ROOT = pathlib.Path(__file__).resolve().parents[2]


def metadata() -> dict[str, str]:
    """Derive branch identities and argument names only from spec files."""
    schema = "function\targuments\n" + "".join(
        f"{name}\t{','.join(args)}\n"
        for name, args in sorted(tuples.signatures().items())
    )
    return {"branch_inventory.tsv": branches.inventory(), "tuple_schema.tsv": schema}


def write() -> None:
    """Refresh the metadata alongside the independently generated reference tables."""
    for name, text in metadata().items():
        (ROOT / "tests/sverif/generated" / name).write_text(text)


def main() -> None:
    """Fail on stale metadata and run the retained repository-only checks."""
    if "--write" in sys.argv:
        write()
    for name, text in metadata().items():
        assert (ROOT / "tests/sverif/generated" / name).read_text() == text, name
    branches.validate()
    identities = {
        "\t".join(line.split("\t")[:5])
        for line in branches.OUT.read_text().splitlines()[1:]
    }
    assert identities == set(branches.inventory().splitlines()), "branch coverage"
    tuples.main()
    print("spec branch inventory and package replay metadata passed")


if __name__ == "__main__":
    main()
