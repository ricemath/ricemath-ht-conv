#!/usr/bin/env python3
"""Copyright (c) 2026 Kevin J. Rice. Check the documented Python example and API."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_ht_conv as ht
from test_replay import require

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
    require(lines, f"missing expected output for {example}")
    return "\n".join(lines) + "\n"


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when executed, then Python and C documented output agree."""
    output = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        check=True,
        text=True,
        timeout=10,
    ).stdout
    python_doc = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    c_doc = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    expected = expected_output(python_doc, "python/examples/example.py")
    require(output == expected, "Python example differs from document")
    require(expected == expected_output(c_doc, "capi/examples/example.c"), "C output differs")


def test_document_sections_and_public_api() -> None:
    """Given the document, when inspected, then all sections and API exports exist."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    sections = ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example")
    require(all(f"## {section}\n" in document for section in sections), "missing section")
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    table = "\n".join(line for line in api.splitlines() if line.startswith("|"))
    names = set(re.findall(r"`([A-Za-z_][A-Za-z_0-9]*)`", table))
    exports = set(vars(ht)["__all__"])
    require(exports <= names, f"missing API names: {exports - names}")
