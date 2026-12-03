"""Copyright (c) 2026 Kevin J. Rice. Check the documented Python example and API."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_ht_conv as ht

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Extract the first text block following the example marker, as the gate does."""
    marker = False
    block = False
    lines = []
    for line in document.splitlines():
        if line == f"<!-- expected output of {example} -->":
            marker = True
            continue
        if marker and line == "```text":
            block, marker = True, False
            continue
        if block and line == "```":
            break
        if block:
            lines.append(line)
    assert lines, f"missing expected output for {example}"
    return "\n".join(lines) + "\n"


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when executed, then Python and C documented output agree."""
    output = subprocess.check_output(  # Trusted interpreter and repository example; no shell.
        [sys.executable, str(ROOT / "python/examples/example.py")],
        text=True,
        timeout=10,
    )
    python_doc = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    c_doc = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    expected = expected_output(python_doc, "python/examples/example.py")
    assert output == expected
    assert expected == expected_output(c_doc, "capi/examples/example.c")


def test_document_sections_and_public_api() -> None:
    """Given the document, when inspected, then all sections and API exports exist."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    sections = ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example")
    assert all(f"## {section}\n" in document for section in sections)
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    table = "\n".join(line for line in api.splitlines() if line.startswith("|"))
    names = set(re.findall(r"`([A-Za-z_][A-Za-z_0-9]*)`", table))
    assert set(ht.__all__) <= names
