# Copyright (c) 2026 Kevin J. Rice
"""Package surface and loader checks."""

import ast
import inspect
import os
import subprocess
import sys
from pathlib import Path
from unittest import TestCase

import ricemath_ht_conv as ht

CHECK = TestCase()
ROOT = Path(__file__).resolve().parents[2]


def test_public_surface() -> None:
    """Given the stub, exported functions have the same parameter names."""
    tree = ast.parse((ROOT / "python/ricemath_ht_conv/__init__.pyi").read_text())
    declarations = {node.name: node for node in tree.body if hasattr(node, "name")}
    for name in ht.__all__:
        CHECK.assertIn(name, declarations)
        node = declarations[name]
        if isinstance(node, ast.FunctionDef):
            CHECK.assertEqual(
                list(inspect.signature(getattr(ht, name)).parameters),
                [arg.arg for arg in node.args.args],
            )
    version = next(
        line
        for line in (ROOT / "Cargo.toml").read_text().splitlines()
        if line.startswith("version = ")
    ).split('"')[1]
    CHECK.assertEqual(ht.__version__, version)


def test_missing_library(tmp_path: Path) -> None:
    """Given an explicit missing library, import reports both lookup locations."""
    missing = tmp_path / "missing.so"
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_ht_conv"],
        env={**os.environ, "RICEMATH_HT_CONV_LIB": str(missing)},
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    CHECK.assertNotEqual(result.returncode, 0)
    CHECK.assertIn("LibraryNotFoundError", result.stderr)
    CHECK.assertIn(str(missing), result.stderr)
    CHECK.assertIn("target/release", result.stderr)
