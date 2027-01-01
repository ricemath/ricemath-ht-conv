"""Compile the C shared-corpus check and prove that removing a function fails."""

import pathlib
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]


def main():
    """Run the exact C comparison and its missing-function mutation."""
    build = ROOT / "target/sverif-parity"
    build.mkdir(parents=True, exist_ok=True)
    subprocess.run(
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
        cwd=ROOT,
        check=True,
    )
    exe = build / "c-parity"
    subprocess.run(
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
        cwd=ROOT,
        check=True,
    )
    corpus = ROOT / "tests/sverif/generated/rust_parity.tsv"
    subprocess.run([str(exe), str(corpus)], check=True)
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
        result = subprocess.run(
            [str(exe), str(path)], capture_output=True, text=True, check=False
        )
        assert (
            result.returncode != 0
            and "missing or duplicate function " + missing in result.stderr
        )
    print("C missing-function mutation: rejected dittus_boelter_nusselt")


if __name__ == "__main__":
    main()
