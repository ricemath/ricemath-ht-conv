"""Copyright (c) 2026 Kevin J. Rice. Build the C library and put it in a platform wheel."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools older than 70.1
    from wheel.bdist_wheel import bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
LIBRARY = {
    "darwin": "libricemath_ht_conv_capi.dylib",
    "win32": "ricemath_ht_conv_capi.dll",
}.get(sys.platform, "libricemath_ht_conv_capi.so")


def release_dir() -> Path:
    """Return the cargo release folder, honouring CARGO_TARGET_DIR and CARGO_BUILD_TARGET."""
    target = Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target")
    if not target.is_absolute():
        target = ROOT / target
    triple = os.environ.get("CARGO_BUILD_TARGET")
    return target / triple / "release" if triple else target / "release"


class BuildWithLibrary(build_py):
    """Build the Python files, then build and copy the C library into `pyrmhtconv/_lib/`."""

    def run(self) -> None:
        """Run cargo in the repository root and copy the shared library into the build copy."""
        super().run()
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            [
                "cargo",
                "build",
                "--release",
                "--locked",
                "--manifest-path",
                manifest,
                "-p",
                "ricemath-ht-conv-capi",
            ]
        )
        destination = Path(self.build_lib) / "pyrmhtconv" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(release_dir() / LIBRARY, destination / LIBRARY)


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: one wheel serves every Python 3 on one platform."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        return ("py3", "none", super().get_tag()[2])


class BinaryDistribution(Distribution):
    """A distribution with a native library, so the wheel is never `-any`."""

    def has_ext_modules(self) -> bool:
        """Report a native part."""
        return True


for name in ("LICENSE-MIT", "LICENSE-APACHE"):
    if (ROOT / name).is_file():
        shutil.copy2(ROOT / name, HERE / name)

BUILD = ROOT / "target" / "python-build"
BUILD.mkdir(parents=True, exist_ok=True)
setup(
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=BinaryDistribution,
    options={"build": {"build_base": str(BUILD)}, "egg_info": {"egg_base": str(BUILD)}},
)
