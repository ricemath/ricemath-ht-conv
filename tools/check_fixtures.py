"""Gate check of the fixtures (standard library only): python3 -I tools/check_fixtures.py.

tests/fixtures/MANIFEST lists the sha256 of each fixture file and of the generator sources
(tools/oracle/formulas.py, tools/oracle/mirror.py, tools/oracle/gen_fixtures.py), and the
number of data rows of each fixture file. A hand edit of a fixture, or a change of a
generator source without a new run of the generator, changes a sha256 and fails this check.
Every file in tests/fixtures/ must be listed, and each fixture file must start with the
generator header line.
"""

import hashlib
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FIX = ROOT / "tests" / "fixtures"
NEEDED = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
HEADER = "# generator: tools/oracle/gen_fixtures.py "


def check_file(rel: str, digest: str, rows: str) -> list[str]:
    """Return the faults of one listed file."""
    path = ROOT / rel
    if not path.is_file():
        return [f"{rel}: listed in MANIFEST but missing"]
    errors = []
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        errors.append(f"{rel}: sha256 differs from MANIFEST (hand edit, or generator not run)")
    if path.parent == FIX:
        text = data.decode("utf-8").splitlines()
        if not text or not text[0].startswith(HEADER):
            errors.append(f"{rel}: first line is not the generator header")
        body = [t for t in text if not t.startswith("#")]
        if len(body) - 1 != int(rows):
            errors.append(f"{rel}: {len(body) - 1} data rows, MANIFEST says {rows}")
    return errors


def check_header(path: pathlib.Path) -> list[str]:
    """Validate metadata without importing oracle dependencies or running the crate."""
    first = path.read_text(encoding="utf-8").splitlines()[0:1]
    header = first[0] if first else ""
    generator = re.search(r"^# (?:generator[:=]\s*)?(?:tools/oracle/)?([a-z_]+\.py)", header)
    required = {
        "generator": generator is not None and (ROOT / "tools/oracle" / generator[1]).is_file(),
        "version": re.search(r"version[= ]+[0-9]", header) is not None,
        "Python": re.search(r"python[= ]+[0-9]", header, re.IGNORECASE) is not None,
        "date": re.search(r"date[= ]+\d{4}-\d{2}-\d{2}", header) is not None,
        "precision": re.search(r"precision[= ]+\S+", header) is not None,
    }
    for dependency in ("mpmath", "numpy", "ht"):
        required[dependency] = (
            re.search(rf"\b{dependency}[= ]+(?:[0-9][^ ;,]*|unused)\b", header) is not None
        )
    return [f"{path}: header missing {key}" for key, present in required.items() if not present]


def main() -> None:
    """Check every file of tests/fixtures/MANIFEST; exit 1 on a fault."""
    if len(sys.argv) > 1:
        errors = [fault for arg in sys.argv[1:] for fault in check_header(pathlib.Path(arg))]
        for fault in errors:
            print(f"check_fixtures: {fault}", file=sys.stderr)
        sys.exit(bool(errors))
    errors: list[str] = []
    for path in sorted((ROOT / "tests/data").rglob("*.tsv")):
        errors += check_header(path)
    listed: set[pathlib.Path] = set()
    lines = (FIX / "MANIFEST").read_text(encoding="utf-8").splitlines()
    for line in lines:
        if line.startswith("#") or not line.strip():
            continue
        digest, rows, rel = line.split(None, 2)
        listed.add(ROOT / rel)
        errors += check_file(rel, digest, rows)
    errors += [
        f"{path.relative_to(ROOT)}: not listed in tests/fixtures/MANIFEST"
        for path in sorted(FIX.iterdir())
        if path.name != "MANIFEST" and path not in listed
    ]
    errors += [
        f"{rel}: must be listed in tests/fixtures/MANIFEST"
        for rel in NEEDED
        if ROOT / rel not in listed
    ]
    for e in errors:
        print(f"check_fixtures: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_fixtures: {len(listed)} files match tests/fixtures/MANIFEST")


if __name__ == "__main__":
    main()
