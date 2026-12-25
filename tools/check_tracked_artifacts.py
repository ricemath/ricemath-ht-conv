"""Fail when a tracked file is scratch or build output.

Standard library only. Run as `python3 -I tools/check_tracked_artifacts.py [--self-test]`.
In a git checkout the file list is `git ls-files`. In a copy without git, the list is
every file under the repository except `target/` and `.git/`.
"""

import fnmatch
import os
import shutil
import subprocess
import sys
from pathlib import Path

# Patterns that must match no tracked file. Keep in step with the scratch and build lines
# of .gitignore.
PATTERNS: list[str] = [
    "*.orig",
    "*.tmp",
    ".grok-write-*",
    ".scratch*/*",
    "perl/blib/*",
    "perl/pm_to_blib",
    "perl/MYMETA.*",
    "python/build/*",
    "obj/*",
]
# Binary and compiled-output suffixes that must never be tracked.
SUFFIXES: tuple[str, ...] = (".o", ".so", ".a", ".dll", ".exe", ".class", ".pyc")


def offenders(paths: list[str]) -> list[str]:
    """Return the paths that match a scratch or build pattern or a binary suffix."""
    bad: list[str] = []
    for path in paths:
        name = path.rsplit("/", 1)[-1]
        if path.endswith(SUFFIXES) or any(
            fnmatch.fnmatch(path, pattern) or fnmatch.fnmatch(name, pattern) for pattern in PATTERNS
        ):
            bad.append(path)
    return bad


def walk_files(root: str) -> list[str]:
    """Return every file under root except target/ and .git/, with / separators."""
    found: list[str] = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = [d for d in dirnames if d not in ("target", ".git")]
        for name in filenames:
            rel = os.path.relpath(Path(dirpath, name), root)
            found.append(rel.replace(os.sep, "/"))
    return found


def tracked_files(root: str = ".") -> list[str]:
    """Return the tracked files of a git checkout, or every file of a copy without git."""
    git = shutil.which("git")
    if git is None:
        return walk_files(root)
    try:
        out = subprocess.run(  # noqa: S603  # git found by which, fixed arguments
            [git, "ls-files", "-z"],
            check=True,
            capture_output=True,
            cwd=root,
        ).stdout.decode("utf-8", "replace")
    except (OSError, subprocess.CalledProcessError):
        return walk_files(root)
    return [p for p in out.split("\0") if p]


def self_test() -> None:
    """Check the pattern rules, including that one such file fails and its absence passes."""
    assert not offenders(["src/lib.rs", "perl/lib/Foo.pm"])
    assert offenders(["perl/MYMETA.json"]) == ["perl/MYMETA.json"]
    assert offenders(["a/b.orig", "x.tmp", "obj/x.o"]) == ["a/b.orig", "x.tmp", "obj/x.o"]
    assert offenders([".scratch-1/a.txt"]) == [".scratch-1/a.txt"]
    assert offenders(["lib/x.class", "lib/y.pyc", "lib/z.dll"]) == [
        "lib/x.class",
        "lib/y.pyc",
        "lib/z.dll",
    ]
    # One such file fails; the same list without it passes.
    with_bad = ["src/lib.rs", "perl/MYMETA.yml"]
    assert offenders(with_bad) == ["perl/MYMETA.yml"]
    assert not offenders([p for p in with_bad if p not in offenders(with_bad)])
    print("check_tracked_artifacts: self-test passed")


def main(argv: list[str]) -> int:
    """Run the self-test when asked, otherwise check the tracked files and return 1 on a hit."""
    if "--self-test" in argv:
        self_test()
        return 0
    bad = offenders(tracked_files())
    for path in bad:
        print(f"tracked scratch or build file: {path}", file=sys.stderr)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
