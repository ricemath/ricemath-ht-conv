#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Package surface and loader checks."""

import ast
import inspect
import os
import re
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
    declarations = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef)}
    imports = {a.asname for n in tree.body if isinstance(n, ast.ImportFrom) for a in n.names}
    CHECK.assertTrue(set(vars(ht)["__all__"]) <= declarations.keys() | imports)
    for name, node in declarations.items():
        fn = getattr(ht, name)
        CHECK.assertEqual(list(inspect.signature(fn).parameters), [a.arg for a in node.args.args])
        CHECK.assertEqual(fn.__name__, name)
        CHECK.assertTrue(fn.__doc__)
        CHECK.assertEqual(fn.__signature__.return_annotation, fn.__annotations__["return"])
    CHECK.assertEqual((ht.TubeLayout.ALIGNED, ht.TubeLayout.STAGGERED), (0, 1))
    version = re.findall('version = "(.*?)"', (ROOT / "Cargo.toml").read_text())[0]
    CHECK.assertEqual(ht.__version__, version)


def test_missing_library(tmp_path: Path) -> None:
    """Given an explicit missing library, import reports both lookup locations."""
    missing = tmp_path / "missing.so"
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_ht_conv"],
        env=os.environ | {"RICEMATH_HT_CONV_LIB": str(missing)},
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    CHECK.assertNotEqual(result.returncode, 0)
    for item in ("LibraryNotFoundError", str(missing), "target/release"):
        CHECK.assertIn(item, result.stderr)
