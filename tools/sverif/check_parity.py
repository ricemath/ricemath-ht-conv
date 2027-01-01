"""Compile the C shared-corpus check and prove that removing a function fails."""

import asyncio
import gzip
import importlib.util
import pathlib
import re
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]

spec = importlib.util.spec_from_file_location(
    "parity_generator", ROOT / "tools/sverif/parity.py"
)
if spec is None or spec.loader is None:
    msg = "cannot load repository parity generator"
    raise ImportError(msg)
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)


def check_declarations(declarations: set[str], calls: set[str]) -> None:
    """Check floating exports; number forms are covered by capi/tests/number_forms.rs.

    The corpus encodes floating inputs, not exact integers or numerator/denominator
    pairs. Exclude only a number form whose plain counterpart is actually called;
    an unknown export or a missing plain counterpart must still fail inventory.
    """
    number_forms = {
        name
        for name in declarations
        for suffix in ("_i64", "_ratio")
        if name.endswith(suffix) and name.removesuffix(suffix) in calls
    }
    assert declarations - number_forms == calls, sorted(
        (declarations - number_forms) ^ calls
    )


def main() -> None:
    """Run the exact C comparison and its missing-function mutation."""
    corpus = ROOT / "tests/sverif/generated/rust_parity.tsv"
    go_corpus = ROOT / "go/testdata/sverif/rust_parity.tsv.gz"
    assert gzip.decompress(go_corpus.read_bytes()) == corpus.read_bytes(), (
        "Go standalone corpus differs from the shared Rust corpus; regenerate with "
        "tools/sverif/parity.py"
    )
    declarations = set()
    for header in (ROOT / "capi/include").glob("*.h"):
        declarations.update(
            re.findall(
                r"^(?:int32_t|double|float|const char \*)\s*(rm_\w+)\(",
                header.read_text(),
                re.MULTILINE,
            )
        )
    helpers = {
        "rm_htconv_error_kind",
        "rm_htconv_error_kind_name",
        "rm_htconv_version",
        "rm_ht_conv_note_text",
    }
    calls = set(
        re.findall(r"\b(rm_\w+)\(", (ROOT / "capi/tests/parity_dispatch.h").read_text())
    )
    check_declarations(declarations - helpers, calls)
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
