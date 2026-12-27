#!/usr/bin/env bash
# Gate of the Swift package: generator check, build, tests, and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { echo "Swift gate: $*" >&2; exit 1; }

python3 -I tools/gen_swift.py --check || fail "the generated files differ; run python3 tools/gen_swift.py"
cargo build --release --offline --locked -p ricemath-ht-conv-capi
lib="$PWD/target/release"
[ -f "$lib/libricemath_ht_conv_capi.so" ] || fail "libricemath_ht_conv_capi.so was not built"
mkdir -p target/swift
flags=(--package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$lib" -Xlinker -rpath -Xlinker "$lib")

swift test "${flags[@]}" 2>&1 | tee target/swift/test.log
count=$(grep -E "Executed [0-9]+ tests?," target/swift/test.log | tail -1 | sed -E 's/.*Executed ([0-9]+) tests?,.*/\1/')
[ -n "$count" ] && [ "$count" -gt 0 ] || fail "no executed XCTest test"
grep -q "with 0 failures" target/swift/test.log || fail "a test failed"
if grep -qiE "skipped|warning:" target/swift/test.log; then fail "a test was skipped or the build gave a warning"; fi

swift build "${flags[@]}" --product RiceMathHtConvExample
python3 -I - <<'PY' || fail "the example of the page differs from the program or its output"
import pathlib
import re
import subprocess
import sys

page = pathlib.Path("swift/README.md").read_text(encoding="utf-8")
code = re.search(r"## Example.*?```swift\n(.*?)```.*?```text\n(.*?)```", page, re.S)
if code is None:
    sys.exit("no example on the page")
source = pathlib.Path("swift/Sources/RiceMathHtConvExample/main.swift").read_text(encoding="utf-8")
if source != code[1]:
    sys.exit("the program differs from the page")
lib = str(pathlib.Path("target/release").resolve())
binary = subprocess.run(
    ["swift", "build", "--package-path", "swift", "--scratch-path", "target/swift",
     "-Xswiftc", "-warnings-as-errors", "-Xlinker", "-L", "-Xlinker", lib, "--product",
     "RiceMathHtConvExample", "--show-bin-path"],
    check=True, capture_output=True, text=True).stdout.strip()
run = subprocess.run([binary + "/RiceMathHtConvExample"], check=True, capture_output=True,
                     text=True, env={"LD_LIBRARY_PATH": lib})
if run.stdout != code[2]:
    sys.exit("output differs:\n" + run.stdout + "\nPage:\n" + code[2])
PY
echo "Swift: $count tests and the example of the page passed"
