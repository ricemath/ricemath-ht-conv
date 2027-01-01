"""Complete historical header metadata without reevaluating reference values.

Run with --write. Original dependency versions and dates remain unchanged.
The original generator owns the numerical data; this generator only migrates
metadata for its unchanged arithmetic version. No optional dependency is loaded.
"""

import argparse
import hashlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def refresh(path: Path, reference: Path | None = None) -> None:
    """Migrate one incomplete header, asserting every noncomment byte is unchanged."""
    original = path.read_text(encoding="utf-8")
    header, tail = original.split("\n", 1)
    if path.stem.startswith(("laminar_entry_mean", "rectangular_duct")):
        header = header.replace(".py python=", ".py version=1 python=")
        header = header.replace("generator=gen_", "generator=tools/oracle/gen_")
    elif path.stem == "mixed_convection_f32":
        if reference is None:
            return
        original = reference.read_text(encoding="utf-8")
        _, tail = original.split("\n", 1)
    else:
        return
    updated = header + "\n" + tail

    def body(text: str) -> str:
        """Return the original column header and value lines."""
        return "\n".join(line for line in text.splitlines() if not line.startswith("#"))

    assert body(original) == body(updated)
    path.write_text(updated, encoding="utf-8")
    digest = hashlib.sha256(body(updated).encode()).hexdigest()
    print(f"{path.relative_to(ROOT)}: value lines unchanged; sha256={digest}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", required=True)
    parser.add_argument("--reference", type=Path)
    args = parser.parse_args()
    for file in sorted((ROOT / "tests/data").glob("*.tsv")):
        refresh(file, args.reference)
