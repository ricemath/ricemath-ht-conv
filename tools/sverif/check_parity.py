"""Compile the C shared-corpus check and prove that removing a function fails."""

import asyncio
import importlib.util
import pathlib
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]

spec = importlib.util.spec_from_file_location(
    "parity_generator", ROOT / "tools/sverif/parity.py"
)
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)


def main() -> None:
    """Run the exact C comparison and its missing-function mutation."""
    build = ROOT / "target/sverif-parity"
    build.mkdir(parents=True, exist_ok=True)
    runner.run(
        [
            "nice",
            "-n",
            "10",
            "cargo",
            "build",
            "--offline",
            "--locked",
            "-j",
            "2",
            "--release",
            "-p",
            "ricemath-ht-conv-capi",
        ],
    )
    exe = build / "c-parity"
    runner.run(
        [
            "cc",
            "-std=c11",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-Icapi/include",
            "capi/tests/parity.c",
            "target/release/libricemath_ht_conv_capi.a",
            "-ldl",
            "-lpthread",
            "-lm",
            "-o",
            str(exe),
        ],
    )
    corpus = ROOT / "tests/sverif/generated/rust_parity.tsv"
    print(runner.run([str(exe), str(corpus)]), end="")
    missing = "dittus_boelter_nusselt"
    with tempfile.TemporaryDirectory(dir=build) as temp:
        path = pathlib.Path(temp) / "removed.tsv"
        path.write_text(
            "".join(
                line
                for line in corpus.read_text().splitlines(keepends=True)
                if not line.startswith(missing + "/")
            )
        )
        code, _, err = asyncio.run(runner.process([str(exe), str(path)]))
        assert code != 0
        assert "missing or duplicate function " + missing in err
    print("C missing-function mutation: rejected dittus_boelter_nusselt")


if __name__ == "__main__":
    main()
