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

import pytest
import ricemath_ht_conv as ht

ROOT = Path(__file__).resolve().parents[2]


def test_public_surface() -> None:
    """Given the stub, exported functions have the same parameter names."""
    tree = ast.parse((ROOT / "python/ricemath_ht_conv/__init__.pyi").read_text())
    declarations = {
        n.name: n for n in tree.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))
    } | {
        alias.asname: alias for n in tree.body if isinstance(n, ast.ImportFrom) for alias in n.names
    }
    for name in vars(ht)["__all__"]:
        node, function = declarations[name], getattr(ht, name)
        if isinstance(node, ast.FunctionDef) and (
            list(function.__signature__.parameters) != [arg.arg for arg in node.args.args]
            or inspect.signature(function) != function.__signature__
            or function.__name__ != name
            or not function.__doc__
            or function.__signature__.return_annotation != function.__annotations__["return"]
        ):
            pytest.fail(name)
    if (ht.TubeLayout.ALIGNED, ht.TubeLayout.STAGGERED) != (0, 1):
        pytest.fail("tube layout ABI")
    if (
        ht.__version__
        != re.findall(r'^version = "(.*?)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)[0]
    ):
        pytest.fail("version differs")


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
    if result.returncode == 0 or any(
        item not in result.stderr
        for item in ("LibraryNotFoundError", str(missing), "target/release")
    ):
        pytest.fail(result.stderr)
