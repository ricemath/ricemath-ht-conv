#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.cargo/bin:$HOME/.local/bin:$HOME/.local/rlang/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
J="-j 2"
# Tests that start another program fail, not skip, when it is missing (tests/tool_present).
export RICEMATH_REPO_TESTS=1

step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
# require_tools NAME...: every program must be on PATH. Names all missing ones at once, exit 1.
require_tools() {
  local missing=0 name
  for name in "$@"; do
    if ! command -v "$name" >/dev/null 2>&1; then
      printf 'MISSING TOOL: %s\n' "$name" >&2
      missing=1
    fi
  done
  [ "$missing" -eq 0 ] || exit 1
}
require_tool() { require_tools "$1"; }
require_target() {
  local name="$1"
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$name"$'\n'*) ;;
    *) fail "required Rust target $name is not installed (rustup target add $name)" ;;
  esac
}

require_tools c++ cargo cc clang-tidy cppcheck eslint g++ gcc go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prettier \
  prove pyright python3 qemu-aarch64 aarch64-linux-gnu-gcc R Rscript ruff rustup staticcheck tsc wine \
  x86_64-w64-mingw32-gcc
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu \
  aarch64-unknown-linux-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
Rscript -e 'if (!requireNamespace("testthat", quietly = TRUE)) quit(status = 1)' >/dev/null 2>&1 || fail "required R package testthat is missing"
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required Office.js package $package is missing"
done
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "shared number crate copy matches its SNAPSHOT (standard library, with self-test)"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "no tracked scratch or build files (git ls-files; standard-library check with self-test)"
python3 -I tools/check_tracked_artifacts.py --self-test
python3 -I tools/check_tracked_artifacts.py

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'JS_PINS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
let bad = false;
for (const file of existsSync(folder) ? readdirSync(folder).filter((name) => name.endsWith('.yml')) : []) {
  const lines = readFileSync(`${folder}/${file}`, 'utf8').split('\n');
  lines.forEach((line, index) => {
    if (/^\s*(?:-\s*)?uses:/.test(line) &&
        !/^\s*(?:-\s*)?uses:\s+[\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[0-9a-fA-F]{40} # \S+$/.test(line)) {
      console.error(`${folder}/${file}:${index + 1}: action must be OWNER/REPO[/PATH]@<40 hex> # TAG`);
      bad = true;
    }
  });
}
if (bad) process.exit(1);
JS_PINS

step "bibliography register: every public function has its sources and method, or a visible gap (standard library)"
python3 -I tools/bibliography.py --check

step "NOTICE: the licence texts of the compiled-in crates are current; the npm package and the C archive carry NOTICE"
python3 -I tools/third_party_notices.py --check
python3 -I - <<'NOTICE_COPIES'
import pathlib
import sys

problems = []
root = pathlib.Path(".")
notice = (root / "NOTICE").read_bytes()
for part in ("wasm/build-npm.sh", "wasm/js/package.json", ".github/workflows/c-release.yml"):
    text = (root / part).read_text(encoding="utf-8")
    if "NOTICE" not in text:
        problems.append(f"{part} does not carry NOTICE")
for part in ("python/pyproject.toml",):
    if '"NOTICE"' not in (root / part).read_text(encoding="utf-8"):
        problems.append(f"{part} license-files does not name NOTICE")
if (root / "wasm/js/NOTICE").exists() and (root / "wasm/js/NOTICE").read_bytes() != notice:
    problems.append("wasm/js/NOTICE differs from NOTICE")
if problems:
    sys.exit("NOTICE copies: " + "; ".join(problems))
NOTICE_COPIES

step "action pin check: old publish pin and short shas"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows

step "npm workflow publishes only on an npm-v tag from environment npm (standard-library check with self-test)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "wheels.yml publishes on py-v* tags through the publish job (standard-library check)"
python3 -I - <<'WHEELS_PUBLISH'
import pathlib
import re
import sys

text = pathlib.Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
problems = []
head, _, jobs = text.partition("\njobs:\n")
if not re.search(r'^\s*tags:\s*\["py-v\*"\]\s*$', head, re.M):
    problems.append("trigger must be tags [\"py-v*\"]")
if re.search(r'tags:.*"v\*"', head):
    problems.append("a v* tag trigger is not allowed")
if "workflow_dispatch:" not in head:
    problems.append("workflow_dispatch trigger is missing")
match = re.search(r"^  publish:\n(.*)", jobs, re.M | re.S)
if not match:
    problems.append("job publish is missing")
else:
    publish = match.group(1)
    build = jobs[: match.start()]
    if not re.search(r"^    needs: wheels$", publish, re.M):
        problems.append("publish must need the build jobs (needs: wheels)")
    if "startsWith(github.ref, 'refs/tags/py-v')" not in publish:
        problems.append("publish must run only on refs/tags/py-v")
    if not re.search(r"^    runs-on: ubuntu-24\.04$", publish, re.M):
        problems.append("publish must run on ubuntu-24.04")
    if not re.search(r"^      name: pypi$", publish, re.M) or (
        "url: https://pypi.org/p/pyrmathhtconv" not in publish
    ):
        problems.append("publish environment must be pypi with url https://pypi.org/p/pyrmathhtconv")
    if "pypa/gh-action-pypi-publish@" not in publish or "packages-dir: dist" not in publish:
        problems.append("publish must upload with pypa/gh-action-pypi-publish and packages-dir: dist")
    if "python/pyproject.toml" not in publish or "GITHUB_REF_NAME#py-v" not in publish:
        problems.append("publish must check the version of python/pyproject.toml against the tag")
    if "id-token" in build:
        problems.append("id-token: write is allowed only in the publish job")
    if not re.search(r"^      id-token: write$", publish, re.M):
        problems.append("publish needs id-token: write")
if problems:
    for problem in problems:
        print(f".github/workflows/wheels.yml: {problem}", file=sys.stderr)
    sys.exit(1)
WHEELS_PUBLISH

step "wheels.yml: no Linux build has manylinux off (standard-library check with self-test)"
python3 -I - <<'WHEELS_MANYLINUX'
import pathlib
import re
import sys

# PyPI refuses linux_* wheel tags. A maturin step with manylinux off tags the Linux wheels
# linux_x86_64 and linux_aarch64, so no ubuntu-* build may turn the manylinux container off.
OFF = re.compile(r"""^\s*(?:-\s*)?manylinux:\s*["']?off["']?\s*$""", re.I)
OFF_INLINE = re.compile(r"""\bmanylinux:\s*["']?off["']?\s*[,}]""", re.I)
UBUNTU = re.compile(r"ubuntu-[0-9A-Za-z.\-]+")


def faults(text):
    """Return the ubuntu-* runners that a maturin build builds with manylinux off."""
    found = []
    _, _, jobs = ("\n" + text).partition("\njobs:\n")
    for block in re.split(r"(?m)^  (?=[A-Za-z_][\w-]*:\s*$)", jobs):
        if "PyO3/maturin-action" not in block:
            continue
        runners = UBUNTU.findall(block)
        bl = block.splitlines()
        for i, line in enumerate(bl):
            if line.lstrip().startswith("#"):
                continue
            if OFF_INLINE.search(line):
                # Matrix entry on one line: { os: ubuntu-24.04, manylinux: "off", ... }
                found.extend(UBUNTU.findall(line))
            elif OFF.match(line):
                # Matrix entry in block form, or the literal setting of the maturin step.
                start = i
                while start > 0 and not bl[start].lstrip().startswith("- "):
                    start -= 1
                end = i + 1
                while end < len(bl) and not bl[end].lstrip().startswith("- "):
                    end += 1
                first = bl[start].lstrip()
                in_matrix = first.startswith("- ") and "uses:" not in first and "name:" not in first
                if in_matrix:
                    found.extend(UBUNTU.findall("\n".join(bl[start:end])))
                else:
                    found.extend(runners)
    return sorted(set(found))


GOOD = """jobs:
  wheels:
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        include:
          - { os: ubuntu-24.04, arch: x86_64 }
          - { os: macos-15, arch: arm64 }
    steps:
      - uses: PyO3/maturin-action@abc
        with:
          manylinux: auto
  publish:
    runs-on: ubuntu-24.04
    steps:
      - run: echo
"""
LITERAL = GOOD.replace("manylinux: auto", 'manylinux: "off"')
MATRIX = GOOD.replace("arch: x86_64 }", 'arch: x86_64, manylinux: "off" }')
BLOCK = GOOD.replace("          - { os: ubuntu-24.04, arch: x86_64 }\n",
                     "          - os: ubuntu-24.04\n            manylinux: off\n")
MAC_ONLY = GOOD.replace("arch: arm64 }", 'arch: arm64, manylinux: "off" }')
if faults(GOOD):
    sys.exit("manylinux check self-test: a correct file is rejected")
for name, sample in (("literal", LITERAL), ("matrix entry", MATRIX), ("block matrix entry", BLOCK)):
    if faults(sample) != ["ubuntu-24.04"]:
        sys.exit(f"manylinux check self-test: {name} with manylinux off is not rejected")
if faults(MAC_ONLY):
    sys.exit("manylinux check self-test: manylinux off on a macOS entry is rejected")

bad = faults(pathlib.Path(".github/workflows/wheels.yml").read_text(encoding="utf-8"))
if bad:
    for runner in bad:
        print(f".github/workflows/wheels.yml: runner {runner} builds with manylinux off", file=sys.stderr)
    sys.exit(1)
WHEELS_MANYLINUX


step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "no workflow file names a retired macOS runner (standard-library check with self-test)"
python3 -I - <<'RETIRED_RUNNERS'
import pathlib
import re
import sys

# GitHub retired these runners: a job on macos-13 never gets a runner and a job on macos-14
# stops with "configuration not supported". Use macos-15-intel (x86_64) and macos-15 (arm64).
retired = re.compile(r"\bmacos-1[34]\b")


def faults(name, text):
    """Return one fault for each line of a workflow text that names a retired runner."""
    return [
        f"{name}: line {number}: retired macOS runner (use macos-15-intel or macos-15)"
        for number, line in enumerate(text.splitlines(), 1)
        if retired.search(line)
    ]


# Self-test: the check rejects each retired runner and accepts the current ones.
for old in ("macos-13", "macos-14"):
    if not faults("test.yml", f"os: {old},\n"):
        sys.exit(f"retired runner check self-test: {old} is not rejected")
for new in ("macos-15-intel", "macos-15", "macos-latest"):
    if faults("test.yml", f"os: {new},\n"):
        sys.exit(f"retired runner check self-test: {new} is rejected")
problems = []
for path in sorted(pathlib.Path(".github/workflows").glob("*.yml")):
    problems += faults(str(path), path.read_text(encoding="utf-8"))
if problems:
    for problem in problems:
        print(problem, file=sys.stderr)
    sys.exit(1)
RETIRED_RUNNERS

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'RELEASE_FILES'
import json
import pathlib
import re
import sys


def cff_values(text, key):
    # Read the scalar fields of the seed CFF without a YAML dependency.
    values = re.findall(r"^\s*(?:-\s+)?" + re.escape(key) + r":\s*([^\n]*)$", text, re.M)
    result = []
    for value in values:
        value = value.strip()
        if value.startswith('"'):
            value = json.loads(value)
        elif value.startswith("'") and value.endswith("'"):
            value = value[1:-1].replace("''", "'")
        elif not value or value in ("null", "~", "|", ">"):
            raise ValueError(f"CITATION.cff: {key} must be a scalar string")
        result.append(value)
    return result


try:
    cff = pathlib.Path("CITATION.cff").read_text(encoding="utf-8")
    zenodo = json.loads(pathlib.Path(".zenodo.json").read_text(encoding="utf-8"))
    if cff_values(cff, "cff-version") != ["1.2.0"]:
        raise ValueError("CITATION.cff: expected cff-version 1.2.0")
    titles = cff_values(cff, "title")
    if len(titles) != 1 or not titles[0] or zenodo["title"] != titles[0]:
        raise ValueError("release titles must be present and equal")
    license_name = "MIT OR Apache-2.0"
    if cff_values(cff, "license") != [license_name] or zenodo["license"] != license_name:
        raise ValueError("release licenses must be MIT OR Apache-2.0")
    for field in ("orcid", "doi", "date-released"):
        if any(value != "" for value in cff_values(cff, field)):
            raise ValueError(f"CITATION.cff: {field} must be absent or empty")
    for field in ("doi", "publication_date"):
        if zenodo[field] != "":
            raise ValueError(f".zenodo.json: {field} must be empty")
    if not isinstance(zenodo["creators"], list) or not zenodo["creators"]:
        raise ValueError(".zenodo.json: creators must be a nonempty list")
    if any(creator["orcid"] != "" for creator in zenodo["creators"]):
        raise ValueError(".zenodo.json: creator orcid must be empty")
except (OSError, ValueError, KeyError, TypeError) as error:
    print(f"release files: {error}", file=sys.stderr)
    sys.exit(1)
RELEASE_FILES

step "crates.io package: file list and size"
python3 -I - <<'CRATE_PACKAGE'
import os
import pathlib
import subprocess
import sys
import tarfile
import tempfile

ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/")
# The extra paths of the include list in Cargo.toml (a path ending in / is a folder).
EXTRA = (
    "docs/guide/", "docs/validation-report.json",
    "spec/annulus.yaml", "spec/cylinder_sphere.yaml", "spec/enclosure.yaml",
    "spec/flat_plate.yaml", "spec/horizontal_plate.yaml", "spec/internal_classic.yaml",
    "spec/internal_laminar.yaml", "spec/internal_turbulent.yaml", "spec/natural_external.yaml",
    "spec/tube_bank.yaml",
    "python/tests/",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def allowed(path):
    if path in ALLOWED or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


run = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if run.returncode != 0:
    print(f"crates.io package: cargo package --list failed:\n{run.stderr}", file=sys.stderr)
    sys.exit(1)
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
bad = [path for path in paths if not allowed(path)]
if bad:
    print(f"crates.io package: path not allowed: {', '.join(bad)}", file=sys.stderr)
    sys.exit(1)
leaked = [path for path in paths if path.startswith("tests/bibliography/")]
if leaked:
    print(f"crates.io package: repository test packed: {', '.join(leaked)}", file=sys.stderr)
    sys.exit(1)
missing = [path for path in REQUIRED if path not in paths]
if missing:
    print(f"crates.io package: required path missing: {', '.join(missing)}", file=sys.stderr)
    sys.exit(1)
handle, name = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(name, "w:gz") as archive:
        for path in paths:
            if pathlib.Path(path).is_file():
                archive.add(path)
    size = pathlib.Path(name).stat().st_size
finally:
    pathlib.Path(name).unlink()
if size > LIMIT:
    print(f"crates.io package: archive is {size} bytes, limit {LIMIT}", file=sys.stderr)
    sys.exit(1)
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
CRATE_PACKAGE

step "crates.io package: the unpacked package passes its own tests (no python3, node or git on PATH)"
# The core crate 0.1.3 is not on crates.io yet and cargo ignores [patch.crates-io] of a packaged
# manifest, so both cargo calls get the patch by --config. The copy of vendor/generated/num-core
# into the unpacked folder is only for this test.
PKG_PATCH='patch.crates-io.ricemath-core.path="vendor/generated/num-core"'
GATE_ROOT=$PWD
rm -rf target/package
cargo package --no-verify --allow-dirty --offline --config "$PKG_PATCH"
PKG_CRATES=(target/package/ricemath-ht-conv-*.crate)
[ "${#PKG_CRATES[@]}" -eq 1 ] && [ -f "${PKG_CRATES[0]}" ] || fail "expected exactly one ricemath-ht-conv .crate file in target/package"
PKG_TMP=$(mktemp -d "${TMPDIR:-/tmp}/htconv-package.XXXXXX")
tar -xzf "${PKG_CRATES[0]}" -C "$PKG_TMP"
PKG_DIR=$(ls -d "$PKG_TMP"/ricemath-ht-conv-*/)
mkdir -p "$PKG_DIR/vendor/generated"
cp -R vendor/generated/num-core "$PKG_DIR/vendor/generated/num-core"
mkdir "$PKG_TMP/bin"
for tool in cargo rustc cc gcc ld as ar; do
  require_tools "$tool"
  tool_path=$(command -v "$tool")
  ln -s "$tool_path" "$PKG_TMP/bin/$tool"
done
(
  cd "$PKG_DIR"
  PATH="$PKG_TMP/bin" CARGO_TARGET_DIR="$GATE_ROOT/target/package-test" \
    cargo test --offline --config "$PKG_PATCH" 2>&1 | tee "$PKG_TMP/test.log"
  test "${PIPESTATUS[0]}" -eq 0
) || fail "the unpacked package fails its own tests"
PKG_RUN=$(grep -E '^test result: ok\. [0-9]+ passed' "$PKG_TMP/test.log" | awk '{n += $4} END {print n + 0}')
[ "$PKG_RUN" -gt 0 ] || fail "the unpacked package ran no tests"
echo "unpacked package: $PKG_RUN tests passed"
rm -rf "$PKG_TMP"

step "Ada: each C uncertainty form has an Ada form (standard-library check; a name printed fails the gate)"
python3 -I tools/check_ada_uncertain_coverage.py capi/include/ricemath_ht_conv_uncertain.h ada

step "Bindings: Fortran, MATLAB and Excel XLL contain each C function (coverage test, names the missing function)"
python3 -I tools/check_binding_coverage.py --self-test
python3 -I tools/check_binding_coverage.py --skip ada

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "each public function has its rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "user text: no plan-row words, task names or task-row words (standard-library check with self-test)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "no C files in this repository"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort); do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "cargo clippy and cargo test --features simd (AVX2 kernels)"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --features simd --test batch

step "batch benchmark document checks"
cargo test --offline --locked $J --features simd --bench batch benchmark_document_has_complete_table

step "cargo clippy and batch tests for aarch64 (NEON kernels)"
cargo clippy --offline --locked $J --all-targets --features simd --target aarch64-unknown-linux-gnu -- -D warnings
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
  cargo test --offline --locked $J --features simd --target aarch64-unknown-linux-gnu --test batch

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-ht-conv-capi
mkdir -p target/capi

step "Java: required tools, compile for Java 22, replay and API documentation"
if ! javac --release 22 -version >/dev/null 2>&1; then
  for jdk in /usr/lib/jvm/*/; do
    if [ -x "${jdk}bin/javac" ] && "${jdk}bin/javac" --release 22 -version >/dev/null 2>&1; then
      PATH="${jdk}bin:$PATH"
      export PATH
      break
    fi
  done
fi
for tool in javac java javadoc jar; do
  require_tool "$tool"
done
mkdir -p target/java target/java-doc
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/htconv/*.java java/src/test/java/com/ricemath/htconv/*.java
java --enable-native-access=ALL-UNNAMED -Dricemath.ht-conv.lib="$PWD/target/release/libricemath_ht_conv_capi.so" -cp target/java com.ricemath.htconv.BindingTest
java --enable-native-access=ALL-UNNAMED -Dricemath.ht-conv.lib="$PWD/target/release/libricemath_ht_conv_capi.so" -cp target/java com.ricemath.htconv.PageTest
java -cp target/java com.ricemath.htconv.UncertainTypesTest
java --enable-native-access=ALL-UNNAMED -Dricemath.ht-conv.lib="$PWD/target/release/libricemath_ht_conv_capi.so" -cp target/java com.ricemath.htconv.PropagationTest
java --enable-native-access=ALL-UNNAMED -Dricemath.ht-conv.lib="$PWD/target/release/libricemath_ht_conv_capi.so" -cp target/java com.ricemath.htconv.AcceptanceTest
javadoc -quiet -Xdoclint:all -Werror -d target/java-doc java/src/main/java/com/ricemath/htconv/*.java
step "Java: platform jar replay without a library override and Maven metadata"
case "$(uname -m)" in
  x86_64|amd64) java_arch=x86_64 ;;
  aarch64|arm64) java_arch=aarch64 ;;
  *) fail "unsupported Java jar architecture $(uname -m)" ;;
esac
mkdir -p "target/java-native/native/linux-$java_arch"
cp target/release/libricemath_ht_conv_capi.so "target/java-native/native/linux-$java_arch/"
bash java/package.sh

step "C#: required tool, build without a package source, format check, replay tests"
require_tool dotnet
mkdir -p target/csharp
dotnet restore csharp/tests/RiceMath.HtConv.Tests.csproj --source "$PWD/target/csharp" --nologo
dotnet build csharp/tests/RiceMath.HtConv.Tests.csproj --no-restore -c Release --nologo -warnaserror
dotnet format csharp/tests/RiceMath.HtConv.Tests.csproj --verify-no-changes --no-restore
RICEMATH_HT_CONV_LIB="$PWD/target/release/libricemath_ht_conv_capi.so" \
  dotnet target/csharp/RiceMath.HtConv.Tests/bin/Release/net10.0/RiceMath.HtConv.Tests.dll

step "C#: NuGet package for this platform, metadata, and replay from the local package"
bash csharp/pack.sh
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) nuget_rid=linux-x64; nuget_file=libricemath_ht_conv_capi.so ;;
  Linux-aarch64|Linux-arm64) nuget_rid=linux-arm64; nuget_file=libricemath_ht_conv_capi.so ;;
  Darwin-x86_64) nuget_rid=osx-x64; nuget_file=libricemath_ht_conv_capi.dylib ;;
  Darwin-arm64) nuget_rid=osx-arm64; nuget_file=libricemath_ht_conv_capi.dylib ;;
  *) fail "unsupported NuGet platform $(uname -s)-$(uname -m)" ;;
esac
python3 -I csharp/check_nupkg.py target/csharp/pkg Cargo.toml "$nuget_rid" "$nuget_file"

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_ht_conv_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-ht-conv-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_ht_conv_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_ht_conv_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_ht_conv_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-ht-conv-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_ht_conv_wasm.wasm target/wasm/ricemath_ht_conv_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_ht_conv_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-ht-conv-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_ht_conv_wasm.wasm < target/wasm/fixture_results.tsv
node wasm/tests/parity.mjs target/wasm/ricemath_ht_conv_wasm.wasm

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_ht_conv_wasm.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual
if [ -f target/capi/example.expected ]; then
  diff -u target/capi/example.expected target/wasm/example.expected
fi

step "WebAssembly: npm README example, sections and links"
node --test wasm/tests/readme.mjs wasm/tests/number_forms.mjs wasm/tests/fin.mjs wasm/tests/phase_change.mjs wasm/tests/uncertain.mjs

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/${f##*/}" || fail "$f differs from tests/fixtures/${f##*/}"
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
# Gates in other worktrees can run at the same time: wait for the golangci-lint lock, do not fail.
# The default cache directory may be unwritable (sandbox, other user): fall back to a temp directory.
if [ -z "${GOLANGCI_LINT_CACHE:-}" ] && ! mkdir -p "${XDG_CACHE_HOME:-$HOME/.cache}/golangci-lint" 2>/dev/null; then
  export GOLANGCI_LINT_CACHE="${TMPDIR:-/tmp}/golangci-lint-cache-$(id -u)"
  mkdir -p "$GOLANGCI_LINT_CACHE"
fi
(cd go && golangci-lint run --allow-serial-runners --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar HEAD go > "$tmp/go.tar"
tar -xf "$tmp/go.tar" -C "$tmp"
(cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 &&
  test "$(go list -m)" = ricemath.com/ht-conv &&
  go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$tmp"

step "Ada: every C uncertainty form has an Ada form (coverage check; a name or a bad input stops the gate)"
ada_missing=$(python3 -I tools/check_ada_uncertain_coverage.py capi/include/ricemath_ht_conv_uncertain.h ada) ||
  fail "Ada coverage check failed; missing: ${ada_missing:-bad input}"
[ -z "$ada_missing" ] || fail "Ada uncertainty forms missing: $ada_missing"
step "Ada: gate regression tests"
node --test ada/tests/gate.mjs
node ada/tests/gate.mjs --run
step "Python: package name prefix is pyrmath"
# The old prefix is written in two parts so that this file does not name it.
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python && ruff format --config tools/lint/ruff.toml --check python
step "Python: generated number-form overloads"
PYTHONPATH=python pyright python/pyrmathhtconv/__init__.pyi python/tests/number_types.py
step "Python: public types are complete (pyright --verifytypes, 100 percent)"
PYTHONPATH=python pyright --verifytypes pyrmathhtconv --ignoreexternal
step "Python: pyo3 module (python/pyo3): fmt, clippy, release build, exception classes"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_HT_CONV_LIB="$PWD/target/release/libricemath_ht_conv_capi.so" RICEMATH_HT_CONV_PYO3="$PWD/python/pyo3/target/release/lib_native_pyo3.so" python3 -m pytest -q -p no:cacheprovider python/tests/test_pyo3_errors.py
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-ht-conv-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_HT_CONV_LIB="$PWD/target/release/libricemath_ht_conv_capi.so" RICEMATH_HT_CONV_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 python3 python/tests/fin_replay.py
step "Python: wheel build (maturin, pyo3 abi3), install and replay"
require_tool maturin
rm -rf target/wheels target/wheel-venv target/wheel-run python/pyrmathhtconv/_lib
mkdir -p target/wheels target/wheel-run python/pyrmathhtconv/_lib
# The wheel holds the pyo3 module and the ctypes layer with its C library in pyrmathhtconv/_lib/.
cp target/release/libricemath_ht_conv_capi.so python/pyrmathhtconv/_lib/
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
(cd python && maturin build --quiet --release --offline --locked -i python3 --out ../target/wheels)
mapfile -t wheels < <(find target/wheels -name '*.whl' | sort)
[ "${#wheels[@]}" -eq 1 ] || fail "wheel: expected exactly one wheel, found ${#wheels[@]}"
python3 -I - "${wheels[0]}" <<'WHEEL_LICENCES'
import pathlib
import sys
import zipfile

wheel = sys.argv[1]
with zipfile.ZipFile(wheel) as archive:
    names = archive.namelist()
problems = []
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    found = [n for n in names if n.endswith(".dist-info/licenses/" + name)]
    if len(found) != 1:
        problems.append(f"{name} appears {len(found)} times")
        continue
    with zipfile.ZipFile(wheel) as archive:
        if archive.read(found[0]) != pathlib.Path(name).read_bytes():
            problems.append(f"{name} in the wheel differs from the root file")
if problems:
    sys.exit("wheel licence files: " + "; ".join(problems))
WHEEL_LICENCES
case "$(basename "${wheels[0]}")" in
  pyrmathhtconv-0.1.2-cp311-abi3-*.whl) ;;
  *) fail "wheel: ${wheels[0]} is not a cp311-abi3 platform wheel" ;;
esac
wheel_listing="$(python3 -m zipfile -l "${wheels[0]}")"
grep -q '^pyrmathhtconv/_native_pyo3\.abi3\.so ' <<<"$wheel_listing" \
  || fail "wheel: ${wheels[0]} has no abi3 pyo3 module pyrmathhtconv/_native_pyo3.abi3.so"
grep -q '^pyrmathhtconv/_lib/[^ ]*ricemath_ht_conv_capi' <<<"$wheel_listing" \
  || fail "wheel: ${wheels[0]} has no C library in pyrmathhtconv/_lib/"
for part in __init__.py _native.py _functions.py _errors.py __init__.pyi py.typed; do
  grep -q "^pyrmathhtconv/$part " <<<"$wheel_listing" || fail "wheel: ${wheels[0]} has no pyrmathhtconv/$part"
done
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "${wheels[0]}"
wheel_root="$PWD"
(
  cd target/wheel-run
  env -u RICEMATH_HT_CONV_LIB -u RICEMATH_HT_CONV_PYO3 -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
    "$wheel_root/target/wheel-venv/bin/python" -I -c '
import pathlib
import struct
import sysconfig
import pyrmathhtconv
native = pyrmathhtconv._impl
site_packages = pathlib.Path(sysconfig.get_path("platlib")).resolve()
assert pathlib.Path(pyrmathhtconv.__file__).resolve().is_relative_to(site_packages)
assert native.__name__ == "pyrmathhtconv._native_pyo3"
assert pathlib.Path(native.__file__).resolve().is_relative_to(site_packages)
plain = pyrmathhtconv.colburn_nusselt(10000.0, 0.7)
compiled = native.colburn_nusselt(10000.0, 0.7)
assert struct.pack("d", plain.value) == struct.pack("d", compiled.value)
assert plain.out_of_range == compiled.out_of_range' || fail "wheel: pyrmathhtconv._native_pyo3 of the wheel is not the module in use"
  env -u RICEMATH_HT_CONV_LIB -u RICEMATH_HT_CONV_PYO3 -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
    RICEMATH_HT_CONV_RESULTS="$wheel_root/target/python/fixture_results.tsv" \
    RICEMATH_HT_CONV_REQUIRE_PYO3=1 \
    "$wheel_root/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --rootdir . "$wheel_root/python/tests/test_replay.py"
  env -u PYTHONPATH "$wheel_root/target/wheel-venv/bin/python" "$wheel_root/python/tests/fin_replay.py"
)
rm -rf python/pyrmathhtconv/_lib

step "Python: source package (keep.rs is current, contents, install with no C library, free-threaded check)"
python3 -I tools/gen_keep.py --check
# The licence files of the root crate go into the source package; a copy in python/ would clash.
rm -rf target/sdist-out python/LICENSE-MIT python/LICENSE-APACHE python/NOTICE python/pyrmathhtconv/_lib
mkdir -p target/sdist-out
(cd python && maturin sdist --out ../target/sdist-out)
python3 -I - target/sdist-out <<'SDIST_CONTENTS'
import pathlib
import sys
import tarfile

archives = sorted(pathlib.Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"source package: expected one .tar.gz, found {len(archives)}")
with tarfile.open(archives[0]) as archive:
    names = [name.split("/", 1)[1] for name in archive.getnames() if "/" in name]
problems = []
for part in ("src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
             "Cargo.toml", "capi/Cargo.toml", "python/pyo3/Cargo.toml", "Cargo.lock",
             "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE"):
    if part not in names:
        problems.append(f"missing {part}")
banned = (".so", ".dylib", ".dll", ".a", ".lib", ".pyd")
problems += [f"built file {name}" for name in names if name.endswith(banned)]
if problems:
    sys.exit("source package: " + "; ".join(problems))
SDIST_CONTENTS
bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv
cargo check --offline --locked $J --no-default-features --features free-threaded --manifest-path python/pyo3/Cargo.toml

step "Perl: standalone CPAN tarball outside the checkout"
python3 -I - <<'PERL_STANDALONE'
import os
import pathlib
import shutil
import subprocess
import tarfile
import tempfile

root = pathlib.Path.cwd()
names = ("libricemath_ht_conv_capi.so", "libricemath_ht_conv_capi.dylib",
         "ricemath_ht_conv_capi.dll", "libricemath_ht_conv_capi.dll")
library = next(path for name in names if (path := root / "target/release" / name).is_file())
env = os.environ.copy()
for key in tuple(env):
    if key.startswith("RICEMATH_") and key.endswith("_RESULTS"):
        del env[key]
env["RICEMATH_HTCONV_LIB"] = str(library)
# Avoid resolving the checkout through a caller's relative Perl include path.
env["PERL5LIB"] = os.pathsep.join(
    str(pathlib.Path(path).resolve()) for path in env.get("PERL5LIB", "").split(os.pathsep) if path
)
with tempfile.TemporaryDirectory(prefix="htconv-cpan-build-") as build, \
        tempfile.TemporaryDirectory(prefix="htconv-cpan-test-") as unpack:
    dist = pathlib.Path(build) / "perl"
    shutil.copytree(root / "perl", dist)
    for command in (["perl", "Makefile.PL"], ["make", "distcheck"], ["make", "dist"]):
        subprocess.run(command, cwd=dist, env=env, check=True)
    with tarfile.open(dist / "Math-RiceMath-HtConv-v0.1.2.tar.gz") as bundle:
        bundle.extractall(unpack, filter="data")
    for command in (["perl", "Makefile.PL"], ["make", "test"]):
        subprocess.run(command, cwd=pathlib.Path(unpack) / "Math-RiceMath-HtConv-v0.1.2",
                       env=env, check=True)
PERL_STANDALONE

mapfile -t perl_files < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
step "Perl: perl -c and podchecker (perl/)"
for f in "${perl_files[@]}"; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if ! pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$pod_output"
      exit 1
    fi
    if [[ "$pod_output" == *"*** WARNING"* || "$pod_output" == *"*** ERROR"* ]]; then
      printf '%s\n' "$pod_output"
      exit 1
    fi
  fi
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perl -ne '
  if (/\#\#\s*no\s+critic\b/x &&
      !/\#\# [ ] no [ ] critic [ ] \(
        [A-Za-z]\w*(?:::\w+)+
        (?:\s*,\s*[A-Za-z]\w*(?:::\w+)+)*
        \) [ ] -- [ ] \S/x) {
    die "$ARGV:$.: lint exception requires a named policy and -- reason\n";
  }
  close ARGV if eof;
' "${perl_files[@]}"
perlcritic --profile perl/.perlcriticrc "${perl_files[@]}"
step "Perl: perltidy -st shows no change"
for f in "${perl_files[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done
step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-ht-conv-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-ht-conv-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_HT_CONV_LIB="$PWD/target/release/libricemath_ht_conv_capi.so" RICEMATH_HT_CONV_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if grep -rnE 'mh:ignore_style *($|--[[:space:]]*$)|pragma Justify *\([^"]*("[^"]*")? *\)' --include='*.m' matlab/src matlab/tests; then
  echo "a lint exception needs a reason"; exit 1
fi
if grep -rnE 'mh:ignore_style' --include='*.m' matlab/src matlab/tests | grep -v -- ' -- [^ ]'; then
  echo "mh:ignore_style needs ' -- <reason>'"; exit 1
fi
(cd matlab && mh_style .)
(cd matlab && mh_lint .)
(cd matlab && mh_metric --ci .)

step "MATLAB: MEX gateway C lint"
MI="-Icapi/include -Imatlab/src -Imatlab/generated"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Werror $MI -isystem "$(mkoctfile -p OCTINCLUDEDIR)" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MI -isystem "$(mkoctfile -p OCTINCLUDEDIR)"
# cppcheck does not read the Octave headers: it cannot parse their C++ code.
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MI matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-ht-conv-capi
mkdir -p target/matlab
CFLAGS="-O1 -std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_ht_conv_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_htconv_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-ht-conv-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_HT_CONV_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "no excel/tools/addin.mjs: functions.json check not applicable"
fi
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'EXCEL_LINT'
import pathlib
import re
import sys

bad = False
for path in sorted(pathlib.Path("excel").rglob("*")):
    if path.suffix not in (".ts", ".js", ".mjs"):
        continue
    text = path.read_text()
    tokens = r'''"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|`(?:\\.|[^`\\])*`|(//[^\n]*|/\*[\s\S]*?\*/)'''
    for match in re.finditer(tokens, text):
        comment = match.group(1)
        if comment and "eslint-disable" in comment and not re.fullmatch(
            r"// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*", comment
        ):
            number = text.count("\n", 0, match.start()) + 1
            print(f"{path}:{number}: lint exception requires a named rule and -- reason")
            bad = True
sys.exit(int(bad))
EXCEL_LINT
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "no excel/manifest.xml: manifest check not applicable"
fi
step "Excel: custom functions under Node over the wasm module"
RICEMATH_HT_CONV_WASM="$PWD/target/wasm/ricemath_ht_conv_wasm.wasm" RICEMATH_HT_CONV_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "no excel/tools/addin.mjs: add-in build not applicable"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -static-libgcc -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-ht-conv-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-ht-conv-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_ht_conv_capi.a"
"$XLL_CC" $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_htconv.xll
"$XLL_CC" $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE=$("$XLL_CC" -print-sysroot)/include
if [ ! -f "$XLL_INCLUDE/windows.h" ]; then XLL_INCLUDE=/usr/x86_64-w64-mingw32/include; fi
# Search target headers after Clang standard headers so standard types retain their providers.
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -idirafter "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-ht-conv-wasm --example fixture_results > target/xll/fixture_results.tsv
# LoadLibraryW searches beside the executable for this module name.
# Keep the repository working directory for the harness documentation checks.
# Wine needs a private, writable runtime directory; fall back to a temp one when the session has none.
if [ -z "${XDG_RUNTIME_DIR:-}" ] || [ ! -d "$XDG_RUNTIME_DIR" ] || [ ! -w "$XDG_RUNTIME_DIR" ]; then
  XDG_RUNTIME_DIR="${TMPDIR:-/tmp}/xdg-runtime-$(id -u)"
  mkdir -p "$XDG_RUNTIME_DIR"
  chmod 700 "$XDG_RUNTIME_DIR"
  export XDG_RUNTIME_DIR
fi
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe ricemath_htconv.xll target/xll/fixture_results.tsv tests/fixtures

step "R: ricemath.htconv calls the C library (.Call)"
export RICEMATH_HT_CONV_ROOT="$PWD"
cargo build --offline --locked $J --release -p ricemath-ht-conv-capi
# R builds write into the package source directory; keep those outputs under target.
mkdir -p target/r-lib target/r-package
cp -R r/. target/r-package/
R CMD INSTALL -l target/r-lib --no-multiarch --preclean target/r-package
Rscript -e 'lib <- c("target/r-lib", .libPaths()); .libPaths(lib); testthat::test_dir("r/tests/testthat", package = "ricemath.htconv", load_package = "installed", stop_on_failure = TRUE)'

step "Fortran and COBOL: generated bindings and reference tests"
python3 -I fortran/tools/gen_binding.py --check
nice -n 10 bash fortran/tools/run_tests.sh
nice -n 10 bash cobol/tools/run_tests.sh

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "user pages: plain words, Languages line and footer (standard-library check with self-test)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

printf '\nGATE GREEN\n'
