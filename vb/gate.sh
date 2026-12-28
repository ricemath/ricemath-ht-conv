#!/usr/bin/env bash
# Visual Basic gate: build the C library, build the VB.NET example and tests, run both, and compare
# the example output with the page vb/README.md.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

cargo build --release --offline --locked -p ricemath-ht-conv-capi
lib="$PWD/target/release/libricemath_ht_conv_capi.so"
[ -f "$lib" ] || { echo "error: $lib was not built" >&2; exit 1; }

# The replay data are the committed files tests/fixtures/*.tsv and tests/data/uncertain_reference.tsv,
# the same files that the C# step reads. The step writes no data file.
mkdir -p target/vb target/vb/nosrc
src="$PWD/target/vb/nosrc"
for proj in vb/example/Example.vbproj vb/tests/RiceMath.HtConv.Vb.Tests.vbproj; do
  dotnet restore "$proj" --nologo "-p:RestoreSources=$src"
  dotnet build "$proj" --no-restore -c Release --nologo -warnaserror
done

export RICEMATH_HT_CONV_LIB="$lib"
dotnet target/vb/RiceMath.HtConv.Vb.Tests/bin/Release/net10.0/RiceMath.HtConv.Vb.Tests.dll
dotnet target/vb/Example/bin/Release/net10.0/Example.dll > target/vb/example.out

# The page holds the example and its output: compare both.
python3 -I - target/vb/example.out <<'PY'
import re
import sys

page = open("vb/README.md", encoding="utf-8").read().replace("\r\n", "\n")
code = re.search(r"## Example\n\n```vb\n(.*?)```\n\nOutput:\n\n```\n(.*?)```", page, re.S)
if code is None:
    sys.exit("error: vb/README.md has no Example section with code and Output")
source = open("vb/example/Program.vb", encoding="utf-8").read().replace("\r\n", "\n")
if code[1] != source:
    sys.exit("error: the example on vb/README.md differs from vb/example/Program.vb")
if code[2] != open(sys.argv[1], encoding="utf-8").read():
    sys.exit("error: the output on vb/README.md differs from the output of the example")
print("PASS page example and output")
PY
echo "Visual Basic: tests and example passed"
