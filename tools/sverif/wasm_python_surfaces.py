"""Write the per-function exclusions of the wasm/Python floating parity consumers."""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
DOC = ROOT / "docs/sverif/parity-wasm-python.md"
MARKER = "\n## Per-function exclusions\n"


def generated() -> str:
    """Derive the absent API names from the shared Rust corpus, without changing it."""
    names = sorted(
        {
            line.split("/", 1)[0]
            for line in (ROOT / "tests/sverif/generated/rust_parity.tsv")
            .read_text()
            .splitlines()[1:]
        }
    )
    lines = [DOC.read_text().split(MARKER)[0].rstrip(), MARKER.rstrip(), ""]
    for name in names:
        if name == "zuber_large_plate_constant":
            lines.append(f"- wasm: `{name}`: no numbered entry for a constant with no argument.")
        elif name.endswith("_batch"):
            lines.append(f"- wasm, ctypes, pyo3: `{name}`: no batch entry point.")
        elif name.endswith("_u"):
            lines.append(
                f"- wasm, ctypes, pyo3: `{name}`: no named measured-number entry point; "
                "wasm uses its numbered propagation call."
            )
        elif name.endswith("_propagate"):
            lines.append(
                f"- ctypes, pyo3: `{name}`: no named propagation entry point; "
                "wasm compares f64 without correlation matrices only."
            )
    return "\n".join(lines) + "\n"


def main() -> None:
    """Write or check the documented per-function inventory."""
    text = generated()
    if sys.argv[1:] == ["--check"]:
        assert DOC.read_text() == text, "regenerate with tools/sverif/wasm_python_surfaces.py"
    else:
        assert not sys.argv[1:], "usage: wasm_python_surfaces.py [--check]"
        DOC.write_text(text)


if __name__ == "__main__":
    main()
