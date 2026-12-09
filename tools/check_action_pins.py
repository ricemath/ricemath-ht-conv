"""Reject bad GitHub Action pins in workflow files.

Fails when a workflow pins pypa/gh-action-pypi-publish to the commit that does not
exist (the old pin), or when a `uses: owner/repo@<sha>` line has a sha that is not
40 lowercase hex characters. Offline: no network access.

Usage: check_action_pins.py [--self-test] [WORKFLOW_DIR]
"""

import pathlib
import re
import sys

BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PYPI_PIN = "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*(\S+)")
# GitHub owner and repository names may contain upper-case letters (PyO3/maturin-action);
# only the sha must be 40 lowercase hex characters.
SHA_OK = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[\w./-]+)?@[0-9a-f]{40}$")


def check_text(name: str, text: str) -> list[str]:
    """Return a list of problem strings for one workflow file's text."""
    problems = []
    for number, line in enumerate(text.split("\n"), start=1):
        match = USES.match(line)
        if not match:
            continue
        ref = match.group(1)
        if BAD_PYPI_PIN in ref:
            problems.append(
                f"{name}:{number}: pins {BAD_PYPI_PIN}, which does not exist; "
                f"use {GOOD_PYPI_PIN}"
            )
        elif "@" in ref and not ref.startswith("./") and not SHA_OK.match(ref):
            problems.append(
                f"{name}:{number}: action {ref} must be pinned to 40 lowercase hex characters"
            )
    return problems


def check_dir(folder: str) -> list[str]:
    """Return the problems of every *.yml file in the folder."""
    problems = []
    for path in sorted(pathlib.Path(folder).glob("*.yml")):
        problems.extend(check_text(str(path), path.read_text(encoding="utf-8")))
    return problems


def self_test() -> int:
    """Check the bad pin, a short sha and a correct file; return 0 when all pass."""
    good = (
        "    - uses: actions/checkout@" + "a" * 40 + " # v4\n"
        "      - uses: PyO3/maturin-action@" + "e" * 40 + " # v1.51.0\n"
    )
    cases = [
        ("bad pin", "      - uses: " + BAD_PYPI_PIN + " # v1.14.3\n", 1),
        ("short sha", "      - uses: actions/checkout@abc123 # v4\n", 1),
        ("correct file", good, 0),
    ]
    failed = False
    for label, text, expected in cases:
        found = check_text(label, text)
        if len(found) != expected:
            print(f"self-test FAILED: {label}: expected {expected} problems, got {found}")
            failed = True
    if failed:
        return 1
    print("self-test ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, or check the workflow folder and report each problem."""
    if "--self-test" in argv:
        return self_test()
    folder = next((arg for arg in argv if not arg.startswith("--")), ".github/workflows")
    problems = check_dir(folder)
    for problem in problems:
        print(problem, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
