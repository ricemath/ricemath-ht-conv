#!/usr/bin/env bash
# Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
# Installs the Python source package in a new virtual environment (no built C library, no
# _lib/), checks that the ctypes layer loads the pyo3 module file, and runs the replay test.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <sdist folder> <results file>" >&2; exit 2; }
root="$(cd "$(dirname "$0")/../.." && pwd)"
sdist_dir="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
unset RICEMATH_HT_CONV_LIB PYTHONPATH
shopt -s nullglob
archives=("$sdist_dir"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] || { echo "need exactly one .tar.gz in $sdist_dir" >&2; exit 1; }
work="$(mktemp -d)"
trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$work"' EXIT
python3 -m venv --system-site-packages "$work/venv"
if [ -x "$work/venv/Scripts/python.exe" ]; then py="$work/venv/Scripts/python.exe"; else py="$work/venv/bin/python"; fi
if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --no-deps --no-build-isolation "${archives[0]}"
else
  # maturin is a program only: build the wheel from the unpacked archive and install it.
  mkdir "$work/src"
  tar -xzf "${archives[0]}" -C "$work/src"
  srcdir=("$work"/src/*/)
  (cd "${srcdir[0]}" && maturin build --release --offline --out "$work/wheels")
  "$py" -m pip install --no-deps --no-index --find-links "$work/wheels" pyrmathhtconv
fi
mkdir "$work/run"
cd "$work/run"
site="$("$py" -I -c 'import pyrmathhtconv, os; print(os.path.dirname(pyrmathhtconv.__file__))')"
if [ -e "$site/_lib" ]; then echo "_lib/ exists in the install: $site/_lib" >&2; exit 1; fi
"$py" -I -c '
import importlib.util
import pyrmathhtconv
from pyrmathhtconv import _native
origin = importlib.util.find_spec("pyrmathhtconv._native_pyo3").origin
assert origin and _native.LIB._name == origin, (_native.LIB._name, origin)
' || { echo "the ctypes layer did not load the module file" >&2; exit 1; }
RICEMATH_HT_CONV_RESULTS="$results" RICEMATH_HT_CONV_REQUIRE_PYO3=1 \
  "$py" -m pytest -q -p no:cacheprovider --rootdir . "$root/python/tests/test_replay.py"
echo "sdist install check passed"
