# Install pyrmathhtconv

## Install from PyPI

```sh
pip install pyrmathhtconv
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
Each wheel has the tag `cp311-abi3-<platform>`.
One `abi3` wheel serves CPython 3.11 and each later version.
The [wheel notes](python-wheels.md) list the platforms.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathhtconv
```

On Windows (PowerShell):

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathhtconv
```

## Check the installation

Run this code with the Python of the environment.

```python
import pyrmathhtconv as ht

fd = ht.petukhov_friction_factor(1.0e4)
print(f"fd = {fd.value:.6f}")
```

The code prints `fd = 0.031480`.

## Build from source

Use this procedure when no wheel matches your platform.
The wheel workflow builds no source distribution.
Thus, start from a copy of the repository.

You need these tools:

- Rust. `rust-toolchain.toml` selects the `stable` channel. The wheel workflow uses Rust 1.100.1.
- maturin, version 1.5 or later and earlier than 2.
- Python 3.11 or later.

Run these commands in the root folder of the repository on Linux.
They follow the build steps of `tools/gate.sh`.

```sh
cargo build --release --locked -p ricemath-ht-conv-capi
mkdir -p python/pyrmathhtconv/_lib
cp target/release/libricemath_ht_conv_capi.so python/pyrmathhtconv/_lib/
cp LICENSE-MIT LICENSE-APACHE python/
(cd python && maturin build --quiet --release --offline --locked -i python3 --out ../target/wheels)
python3 -m pip install target/wheels/pyrmathhtconv-*.whl
```

The `--offline` option needs the Rust dependencies in the local Cargo cache.
Remove this option if the cache does not have them.
On macOS, copy `libricemath_ht_conv_capi.dylib`.
On Windows, copy `ricemath_ht_conv_capi.dll`.

## Use a C library that you built

An installed wheel uses its compiled module, which needs no separate C library.
The package uses the C library only when the compiled module does not import.
This occurs, for example, with a repository copy on `PYTHONPATH`.

Set `RICEMATH_HT_CONV_LIB` to the path of your library before you import the package.

```sh
cargo build --release --locked -p ricemath-ht-conv-capi
export PYTHONPATH="$PWD/python"
export RICEMATH_HT_CONV_LIB="$PWD/target/release/libricemath_ht_conv_capi.so"
python3 python/examples/example.py
```

If the variable is set, the package tries only that path.
If it is not set, the package looks in `pyrmathhtconv/_lib/` and in `target/release/` of the repository.

## The error when no library is found

The import raises `LibraryNotFoundError`, which is an `OSError`.
The message has this form:

```text
Cannot load RICEMATH_HT_CONV_LIB=(unset); tried <paths>; installed wheel: <path>; repository default: <path>
```

## Uninstall

```sh
pip uninstall pyrmathhtconv
```
