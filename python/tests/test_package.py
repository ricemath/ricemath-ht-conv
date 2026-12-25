#!/usr/bin/env python3
"""Copyright (c) 2026 Kevin J. Rice. Package surface and loader checks."""

import ast
import ctypes as ct
import inspect
import os
import re
import subprocess
import sys
from pathlib import Path

import pyrmathhtconv as ht
from pyrmathhtconv._native import LIB
from test_internal_flow import require

ROOT = Path(__file__).resolve().parents[2]


def test_public_surface(tmp_path: Path) -> None:
    """Given the stub, exported functions have the same parameter names."""
    tree = ast.parse((ROOT / "python/pyrmathhtconv/__init__.pyi").read_text())
    declarations = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef)}
    imports = {a.asname for n in tree.body if isinstance(n, ast.ImportFrom) for a in n.names}
    require(set(vars(ht)["__all__"]) <= declarations.keys() | imports)
    for name, node in declarations.items():
        fn = getattr(ht, name)
        require(list(inspect.signature(fn).parameters) == [a.arg for a in node.args.args])
        require(fn.__name__ == name)
        require(bool(fn.__doc__))
        if name.startswith("zuber_large_plate_constant"):
            # The C function returns the bare constant: it has no estimate or error detail argument.
            continue
        native = getattr(LIB, "rm_htconv_" + name)
        require(len(native.argtypes) == len(node.args.args) + 2 and native.restype is ct.c_int32)
        require(fn.__signature__.return_annotation == fn.__annotations__["return"])
    require((ht.TubeLayout.ALIGNED, ht.TubeLayout.STAGGERED) == (0, 1))
    version = re.findall('version = "(.*?)"', (ROOT / "Cargo.toml").read_text())[0]
    require(ht.__version__ == version)
    missing = tmp_path / "missing.so"
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathhtconv"],
        env=os.environ | {"RICEMATH_HT_CONV_LIB": str(missing)},
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    require(result.returncode != 0)
    for item in ("LibraryNotFoundError", str(missing), "target/release"):
        require(item in result.stderr)
