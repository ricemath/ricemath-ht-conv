"""Generate scaled modified Bessel references, independently through mpmath."""

import argparse
import importlib
import pathlib
import platform

mp = importlib.import_module("mpmath")


def generate(date: str) -> None:
    """Evaluate library special functions at 80 digits, without crate code."""
    with mp.workdps(80):
        (pathlib.Path(__file__).resolve().parents[2] / "tests/data/fin").mkdir(
            parents=True, exist_ok=True
        )
        rows = []
        points = [
            1e-10,
            1e-8,
            0.001,
            0.01,
            0.1,
            0.5,
            1,
            2,
            4,
            8,
            16,
            24,
            31,
            31.99,
            32,
            32.01,
            40,
            64,
            100,
            512,
            1000,
            1e4,
            1e6,
        ]
        for raw in points:
            x = mp.mpf(raw)
            values = [mp.exp(-x) * mp.besseli(n, x) for n in (0, 1)]
            values += [mp.exp(x) * mp.besselk(n, x) for n in (0, 1)]
            rows.append("\t".join(["scaled", repr(raw), *(mp.nstr(v, 82) for v in values)]))
        header = (
            f"# generator: tools/oracle/gen_bessel_mod.py version 1; "
            f"Python={platform.python_version()}; mpmath={mp.__version__}; "
            f"numpy=unused; ht=unused; date={date}; precision=80 digits\n"
            "# Relative tolerance: 2e-12 for each scaled value.\n"
        )
        root = pathlib.Path(__file__).resolve().parents[2]
        (root / "tests/data/fin/bessel_mod.tsv").write_text(
            header + "function\tx\ti0e\ti1e\tk0e\tk1e\n" + "\n".join(rows) + "\n", encoding="utf-8"
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
