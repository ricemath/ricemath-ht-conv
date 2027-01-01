"""Copyright (c) 2026 Kevin J. Rice. Same bits, errors and flags as Rust for both Python layers.

Reads the shared Rust corpus tests/sverif/generated/rust_parity.tsv (tools/sverif/parity.py) and
compares every plain-function result of the ctypes layer and of the pyo3 module, bit for bit.
"""

import importlib.machinery
import importlib.util
import os
import pathlib
import struct
import sys
from types import ModuleType

import pytest
from pyrmathhtconv import FUNCTIONS, _errors, _functions

ROOT = pathlib.Path(__file__).resolve().parents[2]
CORPUS = ROOT / "tests/sverif/generated/rust_parity.tsv"
DOC = ROOT / "docs/sverif/parity-wasm-python.md"
DEFAULT = ROOT / "python/pyo3/target/release/lib_native_pyo3.so"
CODED = {
    "",
    "re",
    "pr",
    "ra",
    "re_c",
    "viscosity_ratio",
    "h_over_l",
    "st_over_sl",
    "pe",
    "gz",
}
KIND = {"invalid": "invalid_input"}  # corpus name -> C kind name
FIXED = {"heat_flow", "layout", "rows", "assisting"}


def load_pyo3() -> ModuleType:
    """Load the built pyo3 module; both layers are required for parity verification."""
    path = os.environ.get("RICEMATH_HT_CONV_PYO3", str(DEFAULT))
    assert pathlib.Path(path).is_file(), "pyo3 module missing; build python/pyo3 first"
    name = "pyrmathhtconv._native_pyo3"
    if name in sys.modules:
        return sys.modules[name]
    loader = importlib.machinery.ExtensionFileLoader(name, path)
    spec = importlib.util.spec_from_file_location(name, path, loader=loader)
    assert spec is not None
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    sys.modules[name] = module
    return module


def read_corpus() -> dict[str, list[list[str]]]:
    """Map each `name/width` key to its cases (args, value, kind, reason, note)."""
    rows = {}
    for line in CORPUS.read_text().splitlines()[1:]:
        key, *cases = line.split("\t")
        assert key not in rows, f"duplicate corpus group: {key}"
        assert cases, f"empty corpus group: {key}"
        rows[key] = [c.split("|") for c in cases]
    return rows


ROWS = read_corpus()
PYO3 = load_pyo3()
LAYERS = {"ctypes": _functions, "pyo3": PYO3}
# Corpus names that no Python layer offers as a function (docs/sverif/parity-wasm-python.md).
EXCLUDED_SUFFIX = ("_batch", "_u", "_propagate")
EXCLUDED_NAMES: set[str] = set()
OFFERED = set(FUNCTIONS)


def number(bits: str) -> float:
    """Decode the hexadecimal bits of a double."""
    return struct.unpack("d", struct.pack("Q", int(bits, 16)))[0]


def encode(value: float, width: str) -> str:
    """Return the hexadecimal bits of the result in the corpus spelling."""
    if width == "32":
        return f"{struct.unpack('I', struct.pack('f', value))[0]:x}"
    return f"{struct.unpack('Q', struct.pack('d', value))[0]:x}"


def arguments(name: str, text: str) -> list[float]:
    """Convert corpus bits to Python arguments; fixed choices and rows are integers."""
    values = [number(b) for b in text.split(",")] if text else []
    names = _functions.FUNCTIONS.get(name, ())  # the constant has no argument
    return [int(v) if n in FIXED else v for n, v in zip(names, values, strict=True)]


def test_each_offered_function_has_rows_and_each_absence_is_listed() -> None:
    """Given the corpus, when the offered names are listed, then each has both widths of rows."""
    for name in OFFERED:
        assert f"{name}/64" in ROWS, name
        assert f"{name}/32" in ROWS, name
    expected = {name + suffix for name in OFFERED for suffix in ("", "_f32")}
    for layer, module in LAYERS.items():
        exported = {
            name
            for name, member in vars(module).items()
            if not name.startswith("_")
            and callable(member)
            and not isinstance(member, type)
            and getattr(member, "__module__", None) == module.__name__
        }
        assert exported == expected, (layer, exported ^ expected)
    text = DOC.read_text()
    for key in ROWS:
        base = key.split("/")[0]
        if base in OFFERED:
            continue
        assert base in EXCLUDED_NAMES or base.endswith(EXCLUDED_SUFFIX), base
        assert f"`{base}`" in text, f"undocumented exclusion: {base}"
    for word in ("_batch", "_u", "_propagate"):
        assert word in text, word


@pytest.mark.parametrize("layer", sorted(LAYERS))
@pytest.mark.parametrize("name", sorted(OFFERED))
@pytest.mark.parametrize("width", ["64", "32"])
def test_results_equal_rust_bits_errors_and_flags(layer: str, name: str, width: str) -> None:
    """Given the Rust rows, when a layer runs the same inputs, then bits, error and flag agree."""
    module = LAYERS[layer]
    function = getattr(module, name + ("_f32" if width == "32" else ""))
    differences = []
    for i, (args, value, kind, reason, note) in enumerate(ROWS[f"{name}/{width}"]):
        try:
            estimate = function(*arguments(name, args))
        except (
            _errors.HtconvError,
            PYO3.HtconvError,
        ) as error:
            got = (
                error.kind_name,
                f"{error.name}: {error.reason}" if error.name else error.reason,
            )
            if got != (KIND.get(kind, kind), reason):
                differences.append((i, got, (kind, reason)))
            continue
        flag = note if note in CODED else "other"
        got = (encode(estimate.value, width), estimate.out_of_range or "")
        if (kind, got) != ("ok", (value.split(",")[0], flag)):
            differences.append((i, got, (kind, value, flag)))
    assert not differences, differences[:5]


@pytest.mark.parametrize("width", ["64", "32"])
def test_inventory_rejects_missing_constant_rows(
    width: str, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Given an offered constant, when its rows are removed, then inventory fails."""
    monkeypatch.delitem(ROWS, f"zuber_large_plate_constant/{width}")
    with pytest.raises(AssertionError, match="zuber_large_plate_constant"):
        test_each_offered_function_has_rows_and_each_absence_is_listed()
