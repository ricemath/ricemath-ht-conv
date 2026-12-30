"""Copyright (c) 2026 Kevin J. Rice. Print the state of the GIL before and after the package import.

Run it in a fresh process: `python3 gil_probe.py`. It prints one JSON line `[before, after]`.
"""

import importlib
import json
import sys


def gil_enabled() -> bool:
    """Return True when this Python runs with the global interpreter lock."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def compare(*, before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the import left the lock as the build of Python wants it."""
    if free_threaded:
        return before is False and after is False
    return before == after


def main() -> None:
    """Read the lock state, import the package, read it again and print both."""
    before = gil_enabled()
    importlib.import_module("pyrmathhtconv")

    print(json.dumps([before, gil_enabled()]))


if __name__ == "__main__":
    main()
