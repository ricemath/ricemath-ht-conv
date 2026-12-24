#!/usr/bin/env python3
"""Fail when a tracked file is scratch or build output.

Standard library only. Run as `python3 -I tools/check_tracked_artifacts.py [--self-test]`.
In a git checkout the file list is `git ls-files`. In a copy without git, the list is
every file under the repository except `target/` and `.git/`.
"""
import fnmatch
import os
import subprocess
import sys

# Patterns that must match no tracked file. Keep in step with the scratch and build lines of .gitignore.
PATTERNS = [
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
SUFFIXES = (".o", ".so", ".a", ".dll", ".exe", ".class", ".pyc")


def offenders(paths):
    """Return the paths that match a scratch or build pattern or a binary suffix."""
    bad = []
    for path in paths:
        name = path.rsplit("/", 1)[-1]
        if path.endswith(SUFFIXES) or any(
            fnmatch.fnmatch(path, pattern) or fnmatch.fnmatch(name, pattern)
            for pattern in PATTERNS
        ):
            bad.append(path)
    return bad


def tracked_files(root="."):
    """Return the tracked files of a git checkout, or every file of a copy without git."""
    try:
        out = subprocess.run(
            ["git", "-C", root, "ls-files", "-z"],
            check=True, capture_output=True,
        ).stdout.decode("utf-8", "replace")
        return [p for p in out.split("\0") if p]
    except (OSError, subprocess.CalledProcessError):
        found = []
        for dirpath, dirnames, filenames in os.walk(root):
            dirnames[:] = [d for d in dirnames if d not in ("target", ".git")]
            for name in filenames:
                rel = os.path.relpath(os.path.join(dirpath, name), root)
                found.append(rel.replace(os.sep, "/"))
        return found


def self_test():
    assert offenders(["src/lib.rs", "perl/lib/Foo.pm"]) == []
    assert offenders(["perl/MYMETA.json"]) == ["perl/MYMETA.json"]
    assert offenders(["a/b.orig", "x.tmp", "obj/x.o"]) == ["a/b.orig", "x.tmp", "obj/x.o"]
    assert offenders([".scratch-1/a.txt"]) == [".scratch-1/a.txt"]
    assert offenders(["lib/x.class", "lib/y.pyc", "lib/z.dll"]) == [
        "lib/x.class", "lib/y.pyc", "lib/z.dll",
    ]
    # One such file fails; the same list without it passes.
    with_bad = ["src/lib.rs", "perl/MYMETA.yml"]
    assert offenders(with_bad) == ["perl/MYMETA.yml"]
    assert offenders([p for p in with_bad if p not in offenders(with_bad)]) == []
    print("check_tracked_artifacts: self-test passed")


def main(argv):
    if "--self-test" in argv:
        self_test()
        return 0
    bad = offenders(tracked_files())
    for path in bad:
        print(f"tracked scratch or build file: {path}", file=sys.stderr)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
