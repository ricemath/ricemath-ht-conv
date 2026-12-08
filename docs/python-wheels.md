# pyrmathhtconv wheels

The workflow [`wheels.yml`](../.github/workflows/wheels.yml) builds the wheels with maturin.

## Platforms

| Operating system | CPU | Rust target | Python and ABI tag | Platform tag of the wheel |
| --- | --- | --- | --- | --- |
| Linux (glibc) | x86_64 | `x86_64-unknown-linux-gnu` | `cp311-abi3` | Linux, `x86_64` |
| Linux (glibc) | aarch64 | `aarch64-unknown-linux-gnu` | `cp311-abi3` | Linux, `aarch64` |
| macOS | x86_64 | `x86_64-apple-darwin` | `cp311-abi3` | `macosx`, `x86_64` |
| macOS | arm64 | `aarch64-apple-darwin` | `cp311-abi3` | `macosx`, `arm64` |
| Windows | amd64 | `x86_64-pc-windows-msvc` | `cp311-abi3` | `win_amd64` |

The macOS wheels build on the runners `macos-15-intel` (x86_64) and `macos-15` (arm64).
The gate fails when a workflow file names a macOS runner that GitHub retired.

The workflow builds no musllinux wheel.
The workflow sets `manylinux: auto` for the Linux builds, so the Linux wheels carry a `manylinux_*` platform tag that PyPI accepts.
The workflow builds the C library of the Linux wheels inside the manylinux container (`before-script-linux`).
The gate fails when a Linux (`ubuntu-*`) build sets `manylinux: "off"`.
The workflow and `pyproject.toml` set no minimum glibc version and no minimum macOS version.

## Contents of a wheel

- The compiled pyo3 module `pyrmathhtconv._native_pyo3`. It calls the Rust crate directly.
- The C library in `pyrmathhtconv/_lib/`.
- The Python files, which include the ctypes layer over the C library.
- The type stubs (`__init__.pyi`) and the `py.typed` marker.
- The licence files `LICENSE-MIT` and `LICENSE-APACHE`.

## Runtime dependencies

The package has no runtime dependency (`dependencies = []`).

## Test of each wheel

The workflow installs each wheel in a new virtual environment.
It then replays the fixtures through the compiled module.

## Source distribution

The workflow builds no source distribution.
To build on another platform, see [Build from source](python-install.md#build-from-source).

## Releases

A tag `py-v<version>` starts the wheel builds and the publish job.
The version in `python/pyproject.toml` must be equal to the version in the tag.
The publish job uses PyPI trusted publishing (OIDC), so the repository holds no API token.
A manual start of the workflow on a branch builds the wheels but does not publish them.
See [the release procedure](python-release.md).
