"""Gate check of the shared number crate copy (standard library only).

python3 -I tools/check_core_snapshot.py [folder]   check vendor/generated/num-core (or folder)
python3 -I tools/check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT is checked. A missing, extra, changed or linked
file fails, and the message names the file.
"""

import hashlib
import pathlib
import shutil
import sys
from collections.abc import Callable

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def read_listed(snap: pathlib.Path, errors: list[str]) -> dict[str, str]:
    """Return the path to sha256 map of the SNAPSHOT file lines."""
    listed: dict[str, str] = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if parts[0] == "file" and len(parts) == 3:
            if parts[2] in listed:
                errors.append(f"{parts[2]}: listed twice")
            listed[parts[2]] = parts[1]
    return listed


def check_listed(folder: pathlib.Path, rel: str, digest: str) -> list[str]:
    """Return the faults of one listed file."""
    path = folder / rel
    if path.is_symlink():
        return [f"{rel}: is a link"]
    if not path.is_file():
        return [f"{rel}: listed in SNAPSHOT but missing"]
    if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
        return [f"{rel}: sha256 differs from SNAPSHOT"]
    return []


def check(folder: pathlib.Path) -> list[str]:
    """Return the faults of one snapshot folder."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file():
        return [f"{snap}: SNAPSHOT is missing"]
    errors: list[str] = []
    listed = read_listed(snap, errors)
    for rel, digest in sorted(listed.items()):
        errors.extend(check_listed(folder, rel, digest))
    for path in sorted(folder.rglob("*")):
        rel = path.relative_to(folder).as_posix()
        if rel in listed or rel == "SNAPSHOT" or path.is_dir():
            continue
        errors.append(
            f"{rel}: is a link"
            if path.is_symlink()
            else f"{rel}: extra file, not in SNAPSHOT"
        )
    return errors


def self_test() -> int:
    """Run the checker on copies below target/; each fault must be found and named."""
    work = ROOT / "target" / "check_core_snapshot_selftest"
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    failed = 0

    def case(name: str, change: Callable[[pathlib.Path], None], needle: str) -> None:
        nonlocal failed
        copy = work / name
        shutil.copytree(DEFAULT, copy, symlinks=True)
        change(copy)
        found = check(copy)
        if not any(needle in f for f in found):
            print(f"self-test {name}: expected a fault naming {needle}, got {found}")
            failed += 1

    def edit(c: pathlib.Path) -> None:
        with (c / "src" / "lib.rs").open("ab") as f:
            f.write(b" ")

    def extra(c: pathlib.Path) -> None:
        (c / "src" / "extra.rs").write_bytes(b"")

    def missing(c: pathlib.Path) -> None:
        (c / "src" / "rules.rs").unlink()

    def link(c: pathlib.Path) -> None:
        (c / "src" / "float.rs").unlink()
        (c / "src" / "float.rs").symlink_to(c / "src" / "lib.rs")

    case("changed", edit, "src/lib.rs")
    case("extra", extra, "src/extra.rs")
    case("missing", missing, "src/rules.rs")
    case("link", link, "src/float.rs")
    shutil.rmtree(work)
    if check(DEFAULT):
        print("self-test: the real folder has faults:", check(DEFAULT))
        failed += 1
    return 1 if failed else 0


def main() -> int:
    """Entry point."""
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    folder = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    errors = check(folder)
    for e in errors:
        print(f"check_core_snapshot: {e}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
